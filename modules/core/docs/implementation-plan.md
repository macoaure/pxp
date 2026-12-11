# Plano revisado de implementação do PXP

Este plano reavalia a proposta da VM registradora, execução adaptativa, JIT em
tiers e gerenciamento de memória híbrido para um runtime independente escrito
em Rust.

## Conclusão

A proposta é tecnicamente consistente, mas ainda coloca infraestrutura de
memória antes de um pipeline executável. O primeiro marco deve ser vertical:

```text
PHP reduzido → HIR → bytecode → interpretador → resultado observável
```

O gerenciamento de memória deve ser introduzido como contrato mínimo desse
pipeline e aprofundado somente quando houver valores, arrays, chamadas e testes
para exercitá-lo.

## 1. Decisões arquiteturais

### 1.1 Rust no núcleo

O PXP é um runtime novo, não uma substituição incremental dentro do `php-src`.
Portanto, a VM e o modelo de valores devem ser implementados em Rust desde o
início. A compatibilidade com extensões Zend fica para um adapter posterior.

Esse adapter deve usar `#[repr(C)]`, handles opacos e funções `extern "C"`, sem
expor layouts Rust. A [documentação oficial de FFI do Rust](https://doc.rust-lang.org/nomicon/ffi.html)
recomenda encapsular a interface C insegura atrás de uma API segura.

### 1.2 `Value` com contrato explícito

O layout de `Value` precisa ser decidido antes de otimizações. A proposta
inicial é duas palavras de 64 bits, totalizando 16 bytes em plataformas de 64
bits:

```text
Value
├── type_and_flags: u64
└── payload:        u64
```

Isso deve ser verificado com `size_of`, alinhamento e testes de layout; um
`enum` Rust não deve ser presumido como tendo esse tamanho.

Representação inicial:

| Tipo | Representação |
| --- | --- |
| null, bool, int, float | inline |
| string | referência a armazenamento refcountado |
| array | referência a armazenamento COW |
| object | referência ao heap de objetos |
| PHP reference | célula compartilhada mutável |
| weak reference | referência não proprietária validada |
| FFI object | handle opaco |
| constante imutável | índice em armazenamento compartilhado |

Na primeira versão, não adotar NaN boxing ou tagged pointers como requisito.
Eles podem ser comparados depois que o layout de 16 bytes tiver benchmarks.

### 1.3 Referências diretas versus handles

Não devemos transformar handles universais em uma decisão definitiva. Há um
trade-off real:

| Estratégia | Benefício | Custo |
| --- | --- | --- |
| ponteiro direto não móvel | menos indireção e melhor localidade | `unsafe`, ponteiros obsoletos e validação difícil |
| índice + geração | segurança lógica e detecção de use-after-free | indireção e pressão adicional no cache |
| híbrida | otimiza o caminho quente sem perder handles em fronteiras | maior complexidade de implementação |

**Escolha inicial:** `HeapRef` abstrato, implementado primeiro como índice +
geração. Só medir ponteiros diretos depois que o interpretador estiver correto.
O bytecode não deve conhecer o formato físico do `HeapRef`.

### 1.4 Isolates e contextos

Cada execução deve possuir um `RuntimeContext`/isolate com:

- VM e registradores;
- heap mutável;
- orçamento e contabilidade de memória;
- raízes e coletor de ciclos;
- object store;
- filas de exceção e finalização.

Metadados imutáveis podem ser compartilhados depois. Isolate não é sandbox de
segurança: código nativo/FFI precisa de uma política separada.

O contexto deve existir já no núcleo executável, mesmo que inicialmente haja
apenas um isolate e uma thread. Isso evita globals que depois bloqueiam
concorrência e testes isolados.

### 1.5 HIR antes do bytecode

O compilador deve ter uma HIR que represente explicitamente:

- efeitos colaterais;
- aliases e referências;
- coerções PHP;
- exceções;
- criação/destruição de valores;
- pontos de chamada e retorno.

O bytecode é uma representação de execução, não o lugar para esconder toda a
análise de ownership. SSA pode ser construído no IR do compilador depois, sem
ser o formato público da VM.

### 1.6 VM e execução adaptativa

A direção de registradores é adequada, mas a codificação fixa de 32 bits deve
ser adiada. O formato inicial deve suportar opcode compacto, registradores,
constantes, saltos, palavras estendidas, debug e validação.

O interpretador genérico é a implementação de referência. Especializações só
entram com contador, guard, fallback e desotimização testados. Superinstruções e
direct threading ficam para depois de provar que dispatch é um gargalo.

### 1.7 JIT

Manter os tiers propostos, mas em ordem estrita:

1. Tier 0: interpretador;
2. Tier 1: baseline JIT;
3. Tier 2: JIT otimizador.

Cranelift é o candidato inicial para Tier 1 porque é uma biblioteca Rust para
geração de código JIT/AOT ([Cranelift](https://cranelift.dev/)). Ele não fornece
sozinho safepoints, deotimização, integração de GC ou gerenciamento do code
cache; esses mecanismos pertencem ao PXP.

### 1.8 Memória e allocator

Separar os problemas:

```text
allocator de bytes
├── heap de valores não móvel
├── regiões temporárias
├── ownership/refcount e destrutores
└── coletor de ciclos
```

Não adotar mimalloc/jemalloc como requisito inicial. Primeiro usar um backend
portátil e instrumentado, com orçamento por isolate, memória usada, pico,
quantidade de alocações e tamanho por classe. Um allocator não resolve COW,
destrutores, ciclos ou `memory_limit`.

Rust também não garante que toda falha de alocação vire uma exceção recuperável:
o allocator global pode abortar, e `handle_alloc_error` diverge ([GlobalAlloc](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html),
[handle_alloc_error](https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html)).
O PXP precisa de APIs falíveis explícitas para operações que devem produzir
erro de runtime.

### 1.9 COW e ownership

Copy-on-write é parte da semântica de arrays, não uma otimização opcional:

```text
$a = [1, 2, 3]
$b = $a
$b[0] = 10   # separa somente quando necessário
```

As operações semânticas devem ser compartilhadas pelo interpretador e pelo JIT:
`retain`, `release`, `borrow`, `ensure_unique` e `separate`. Uma cópia física
deve acontecer quando a mutação observar compartilhamento, referência ou outra
condição que impeça a alteração in-place.

### 1.10 Destruição e GC

O contrato precisa cobrir antes do GC incremental:

- reentrada de destrutores;
- ressurreição de objetos;
- `WeakMap` e referências fracas;
- frames suspensos de fibers;
- recursos nativos;
- exceções durante unwind;
- ordem de shutdown;
- overflow e saturação de refcount.

O manual do PHP registra que um destrutor que recria referências ao próprio
objeto não é chamado uma segunda vez, e que desde o PHP 8.4 destrutores de
objetos coletados durante uma Fiber podem executar em uma `gc_destructor_fiber`
separada ([manual de destrutores](https://www.php.net/oop5.decon)). Esses casos
devem virar testes do contrato semântico.

Começar com RC + ciclo collector stop-the-world. Só introduzir coleta
incremental depois de existir uma barreira de mutação correta e métricas de
pausa.

## 2. O que adotar, adiar ou rejeitar

| Técnica | Decisão | Ponderação |
| --- | --- | --- |
| VM registradora | Adotar | Boa base para especialização e SSA. |
| HIR | Adotar imediatamente | Centraliza aliases, efeitos, coerções e exceções. |
| Bytecode fixo de 32 bits | Adiar | Pode limitar operandos e metadados sem prova de ganho. |
| `Value` de 16 bytes | Adotar como hipótese mensurável | Dá contrato de layout sem impedir alternativas futuras. |
| Handles universais | Rejeitar como dogma | Comparar handle, índice e ponteiro direto encapsulado. |
| Handles geracionais | Adotar primeiro | Favorecem correção e testes; medir custo depois. |
| Isolates | Adotar como contexto | Evitam estado global; não são sandbox. |
| COW | Adotar no núcleo semântico | Necessário para arrays e atribuição PHP. |
| Regiões | Adotar para temporários | Lexer, compiler, frames e request temporária. |
| mimalloc/jemalloc | Adiar e medir | Backend não substitui política de lifetime. |
| RC | Adotar | Bom caminho para destruição acíclica. |
| GC incremental | Adiar | Exige barreiras, reentrada e estados complexos. |
| Moving GC | Rejeitar inicialmente | Complica FFI, identidade e ponteiros nativos. |
| Arrays tipados/unboxed | Adiar | Heterogeneidade, referências e COW limitam o escopo. |
| Escape analysis/RC elision | Adiar | Dependem de HIR, efeitos e aliases confiáveis. |
| Cranelift | Avaliar no baseline JIT | Evita backend nativo próprio no primeiro JIT. |
| LLVM | Não inicialmente | Custo de build e footprint maiores. |
| ABI Zend | Adapter posterior | Não contaminar o núcleo independente. |

## 3. Estrutura modular

```text
modules/
├── core/
│   ├── docs/
│   └── src/
│       ├── allocator/       bytes, orçamento e métricas
│       ├── value/           layout de Value e tags
│       ├── heap/            HeapRef e armazenamento não móvel
│       ├── ownership/       COW, retain/release e destrutores
│       ├── gc/              raízes, traversal e ciclos
│       ├── arena/           regiões temporárias
│       ├── object_store/    identidade e lifecycle de objetos
│       └── isolate/         RuntimeContext e orçamento
├── frontend/
├── hir/
├── bytecode/
├── compiler/
├── vm/
│   ├── interpreter/
│   ├── specialization/
│   └── jit/
├── ffi/
└── opcache/
```

Dependências:

```text
frontend → hir → compiler → bytecode → vm → core
ffi ─────────────────────────────────────────→ core
opcache → compiler + core
```

`core` não depende da VM, do compilador ou do frontend. O `RuntimeContext`
entra no núcleo para fornecer isolamento, mas não conhece instruções de
bytecode.

## 4. Roadmap vertical

### Fase 0 — Contrato semântico

- Fixar a versão PHP de referência e a plataforma inicial, por exemplo Linux
  x86-64, como decisão explícita e revisável.
- Definir o subconjunto inicial: escalares, strings, arrays, funções, chamadas,
  referências, objetos, exceções e ausência/presença de fibers.
- Criar PHPT/differential tests e baseline reproduzível.
- Definir matriz de conformidade: semântica PHP, extensões, ABI e performance.

**Saída:** casos suportados, incompatibilidades declaradas e métricas base.

### Fase 1 — Executable Nucleus

- Criar `RuntimeContext` com um único isolate e um orçamento simples.
- Implementar `Value` escalar com layout testado.
- Criar HIR mínima para constantes, operações e retorno.
- Criar bytecode registrador pequeno, verificador e disassembler.
- Implementar interpretador com constantes, aritmética, chamadas e retorno.
- Produzir saída observável e comparar com o baseline.

**Não fazer:** GC completo, JIT, allocator externo ou layouts especializados.

### Fase 2 — Heap, ownership e COW

- Implementar `HeapRef` como índice + geração.
- Adicionar strings e arrays genéricos refcountados.
- Implementar `retain`, `release`, `borrow`, `ensure_unique` e `separate`.
- Definir destrutor por tipo e comportamento de OOM falível.
- Implementar COW e testar aliases, mutação e referências.
- Contabilizar bytes por isolate e por domínio.

### Fase 3 — Objetos e ciclo de vida

- Implementar object store, identidade, propriedades e closures básicas.
- Definir reentrada, ressurreição, destrutor único e shutdown.
- Adicionar referências fracas e recursos nativos opacos.
- Manter frames e temporários rastreáveis.

### Fase 4 — Cycle collector

- Enumerar filhos por tipo.
- Registrar possíveis raízes.
- Implementar trial deletion/mark-scan stop-the-world.
- Testar ciclos em arrays, objetos, referências, WeakMap simulado e fibers
  suspensas.
- Medir raízes, nós visitados, ciclos, destrutores e pausas.

### Fase 5 — Regiões e memória persistente

- Implementar arenas para frontend, HIR, compiler e temporários de frame.
- Exigir promoção explícita para valores que escapam.
- Definir regiões de request, persistent e shared.
- Definir bytecode e metadados relocáveis antes de cache persistente.

### Fase 6 — Interpretador adaptativo

- Adicionar contadores por opcode e call site.
- Criar inline caches e handlers especializados.
- Exigir guard, fallback e desotimização para cada especialização.
- Experimentar superinstruções somente após medir dispatch.

### Fase 7 — Memory optimization

- Comparar allocator padrão, ZendMM conceitual, mimalloc e jemalloc.
- Medir slabs, packed arrays, mapas pequenos e strings curtas.
- Adicionar typed arrays apenas como representação interna comprovadamente
  reversível para o formato genérico.

### Fase 8 — Baseline JIT

- Selecionar funções/blocos quentes.
- Traduzir genericamente para Cranelift.
- Definir helpers do runtime, safepoints, exceções, fallback e code cache.
- Medir tempo de compilação, memória de código e ganho líquido.

### Fase 9 — JIT otimizador

- Introduzir SSA interna.
- Adicionar inlining limitado, constant folding e eliminação de checks.
- Implementar invalidação e deotimização antes de otimizações agressivas.
- Avaliar escape analysis, scalar replacement e RC elision com testes de alias,
  destrutor e efeito observável.

### Fase 10 — Persistência e interoperabilidade

- Implementar cache imutável/relocável.
- Adicionar isolates múltiplos e compartilhamento apenas de metadados seguros.
- Criar adapter C com handles opacos e ownership documentado.
- Estudar extensões, SAPIs e shared memory somente com contratos estáveis.

## 5. Contratos de segurança e correção

Cada fase deve provar:

- bytecode inválido é rejeitado antes da execução;
- registradores não inicializados são detectados;
- handles inválidos não são dereferenciados;
- OOM falível produz erro de runtime quando a operação permitir recuperação;
- destrutores não executam duas vezes indevidamente;
- exceções liberam valores durante unwind;
- fibers mantêm seus frames e raízes vivos;
- FFI não expõe ponteiros Rust nem ownership implícito;
- `unsafe` fica concentrado em allocator, heap, JIT e adapter.

Ferramentas: testes diferenciais, fuzzing de lexer/parser/bytecode, Miri,
AddressSanitizer e UndefinedBehaviorSanitizer quando aplicáveis.

## 6. Métricas e critérios de parada

Medir RSS, bytes alocados, número de alocações, custo de RC, pausas de GC,
tempo de interpretação, tempo de compilação JIT, tamanho do code cache,
throughput e p99.

As metas de reduzir RAM em 20–40% ou aumentar throughput em 30–100% são
hipóteses de pesquisa, não critérios iniciais. A primeira meta é compatibilidade
semântica no subconjunto declarado. Uma otimização só entra quando melhora uma
métrica em workload reproduzível sem alterar os testes diferenciais.

## Decisão recomendada

Começar pela Fase 0 e implementar a Fase 1 como um vertical slice executável.
O próximo marco não é “um memory manager completo”; é executar um programa PHP
pequeno através de HIR, bytecode e interpretador, usando um `Value` mínimo e um
`RuntimeContext` isolado. Depois, COW, heap, destrutores e GC entram no mesmo
pipeline em incrementos testáveis.

Não há benchmark real do PXP ainda. A escolha entre ponteiros diretos,
índices/handles e allocator externo permanece experimental até que o
interpretador e a matriz de conformidade produzam dados.
