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
para exercitá-lo. Para superar o PHP, o plano também precisa reduzir o custo
de dispatch, cópia, acesso a arrays e operações de ownership — não apenas
preservar a correção do interpretador.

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

O contrato deve registrar também custo de cópia, custo de acesso, alinhamento,
validade do payload, comportamento em OOM e quais variantes podem viver em
região, request, heap ou armazenamento persistente.

### 1.3 Ownership explícito e referências diretas versus handles

Não devemos transformar handles universais em uma decisão definitiva. Há um
trade-off real:

| Estratégia | Benefício | Custo |
| --- | --- | --- |
| ponteiro direto não móvel | menos indireção e melhor localidade | `unsafe`, ponteiros obsoletos e validação difícil |
| índice + geração | segurança lógica e detecção de use-after-free | indireção e pressão adicional no cache |
| híbrida | otimiza o caminho quente sem perder handles em fronteiras | maior complexidade de implementação |

O conjunto mínimo de operações semânticas deve ser:

| Operação | Função |
| --- | --- |
| `move` | transfere ownership sem incrementar refcount |
| `retain` | adquire ownership adicional |
| `release` | libera ownership e pode destruir |
| `borrow` | acesso temporário sem adquirir ownership |
| `replace` | destrói o destino e instala o novo valor |
| `ensure_unique` | garante exclusividade antes de mutar |
| `separate` | cria armazenamento independente |
| `materialize` | transforma valor virtual em armazenamento real |
| `promote` | move temporário para o lifetime apropriado |
| `invalidate` | marca slot/valor como não utilizável após transferência |

**Escolha inicial:** `HeapRef` abstrato, implementado primeiro como índice +
geração em slabs tipados segmentados. Só medir ponteiros diretos depois que o
interpretador estiver correto. O bytecode não deve conhecer o formato físico
do `HeapRef`.

Slabs devem reutilizar slots com free lists intrusivas, preservar segmentos já
existentes e validar geração, tipo, isolate e overflow de geração. Se um
ponteiro direto for testado depois, não deve ser convertido livremente para
inteiro e reconstruído: a documentação de pointer provenance do Rust alerta
que perder provenance pode tornar a dereferência inválida ([Rust pointer
provenance](https://doc.rust-lang.org/core/ptr/index.html)).

### 1.4 Contextos separados

`RuntimeContext` estava acumulando responsabilidades demais. A divisão deve
ser explícita:

| Contexto | Responsabilidade |
| --- | --- |
| `Engine` | código compilado, configuração e metadados compartilháveis |
| `Isolate` | heap mutável, globals, GC, object store e orçamento |
| `ExecutionContext` | frames, registradores, exceções e pilha de chamadas |
| `RequestContext` | recursos, temporários e estado de uma requisição |

O `core` fornece o contrato de raízes ao GC; não conhece frames nem instruções
da VM. `ExecutionContext` registra suas raízes por essa interface explícita.
Múltiplas fibers compartilham o `Isolate`, mas cada uma mantém frames e raízes
suspensas no `ExecutionContext` apropriado.

Metadados imutáveis podem ser compartilhados entre isolates. Isolate não é
sandbox de segurança: código nativo/FFI precisa de uma política separada.

### 1.5 HIR e MIR antes do bytecode

O compilador deve ter uma HIR que represente explicitamente:

- efeitos colaterais;
- aliases e referências;
- coerções PHP;
- exceções;
- criação/destruição de valores;
- pontos de chamada e retorno.

Depois da HIR, introduzir uma MIR simples desde o início. A MIR representa
control flow, temporários, ownership, efeitos, lifetimes e pontos de exceção.
Passes de liveness, constant folding, dead-code elimination e movimentação de
ownership podem melhorar o bytecode interpretado mesmo sem JIT.

```text
AST → HIR → MIR → lowering → bytecode registrador
                 └──────────→ SSA/CLIF quando necessário
```

O bytecode é uma representação de execução, não o lugar para esconder toda a
análise de ownership. SSA é uma forma de análise/otimização sobre MIR, não o
formato público da VM.

### 1.6 VM e execução adaptativa

A direção de registradores é adequada, mas a codificação fixa de 32 bits deve
ser adiada. O formato inicial deve suportar opcode compacto, registradores,
constantes, saltos, palavras estendidas, debug e validação.

O interpretador genérico é a implementação de referência. Especializações só
entram com contador, guard, fallback e desotimização testados. Superinstruções e
direct threading ficam para depois de provar que dispatch é um gargalo.

### 1.7 JIT opcional e seletivo

Não tratar três tiers como requisito. Cada tier adiciona profiling, caches,
metadados, custo de compilação e caminhos de manutenção. A sequência possível
é:

1. Tier 0: interpretador registrador, obrigatório;
2. Tier 0.5: guards, inline caches e especialização local;
3. Tier 1: baseline JIT com Cranelift, experimental;
4. Tier 2: JIT otimizador, condicionado a benchmarks.

Cranelift é o candidato inicial para Tier 1 porque é uma biblioteca Rust para
geração de código JIT/AOT ([Cranelift](https://cranelift.dev/)). Ele não fornece
sozinho deotimização, integração de GC ou gerenciamento do code cache; esses
mecanismos pertencem ao PXP. Cranelift oferece stack maps associados a
safepoints, mas o produtor CLIF continua responsável por identificar e
materializar os valores vivos ([user stack maps](https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/user_stack_maps.html)).

O plano deve distinguir:

| Mecanismo | Responsabilidade |
| --- | --- |
| guard failure | hipótese de tipo deixou de ser válida |
| interpreter fallback | executa a operação genérica |
| cache invalidation | descarta especialização inválida |
| side exit | abandona um trecho compilado |
| deoptimization | reconstrói estado para continuar interpretando |
| OSR | transfere execução em andamento entre níveis |

O interpretador adaptativo pode começar com guards e fallback local, sem
implementar deotimização completa. Um único backend JIT pode receber diferentes
configurações de otimização; não é necessário manter dois compiladores
independentes.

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

A semântica obrigatória é a cópia de valor de arrays, preservando referências
internas. COW é uma implementação eficiente dessa semântica, não um requisito
físico: o runtime pode separar ou copiar por outra estratégia desde que o
resultado observável seja igual.

```text
$a = [1, 2, 3]
$b = $a
$b[0] = 10   # separa somente quando necessário
```

As operações semânticas devem ser compartilhadas pelo interpretador e pelo JIT.
Separar o armazenamento de um array não pode separar as células de referência
compartilhadas por seus elementos. O manual do PHP registra que a cópia de um
array preserva o estado de referência de seus membros ([arrays no PHP](https://www.php.net/manual/en/language.types.array.php)).

O runtime deve distinguir array storage, reference cell, object identity,
string value e immutable constant. Uma cópia física só acontece quando a
mutação observar compartilhamento e puder preservar essas identidades.

### 1.10 Representações de arrays

Arrays são centrais para o PHP e não devem ser adiados até a fase de otimização.
As três primeiras representações fazem parte do núcleo; as demais são
experimentais:

| Representação | Uso |
| --- | --- |
| `EmptyArray` | armazenamento compartilhado de arrays vazios |
| `PackedArray` | chaves inteiras sequenciais |
| `OrderedHashArray` | chaves arbitrárias preservando ordem de inserção |
| `SmallArray` | coleções pequenas, se profiling justificar |
| `IntArray` | armazenamento homogêneo experimental |
| `FloatArray` | armazenamento homogêneo experimental |

As transições devem preservar ordem, aliases, células de referência, iteração,
conversão de chaves e comportamento de COW. Typed arrays não podem ser usados
como atalho para mudar a semântica de um array PHP.

### 1.11 Destruição e GC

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
| MIR | Adotar imediatamente | Permite liveness, ownership e otimizações antes do JIT. |
| Bytecode fixo de 32 bits | Adiar | Pode limitar operandos e metadados sem prova de ganho. |
| `Value` de 16 bytes | Adotar como hipótese mensurável | Dá contrato de layout sem impedir alternativas futuras. |
| Handles universais | Rejeitar como dogma | Comparar handle, índice e ponteiro direto encapsulado. |
| Handles geracionais | Adotar primeiro | Favorecem correção e testes; medir custo depois. |
| `Engine`/`Isolate`/`ExecutionContext`/`RequestContext` | Adotar | Separa código, heap, frames e request. |
| Move-aware ownership | Adotar no bytecode/MIR | Evita retain/release redundantes em retornos e temporários. |
| COW | Adotar como estratégia inicial | A semântica é cópia de valor; a implementação pode mudar. |
| Array storage adaptativo | Adotar na fase de arrays | A representação inicial influencia CPU e memória. |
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
├── syntax/
│   ├── lexer/
│   ├── parser/
│   └── ast/
├── compiler/
│   ├── semantic/
│   ├── hir/
│   ├── mir/
│   ├── analysis/
│   │   ├── liveness/
│   │   ├── alias/
│   │   ├── effects/
│   │   └── ownership/
│   └── lowering/
├── bytecode/
│   ├── instruction/
│   ├── encoding/
│   ├── verifier/
│   └── disassembler/
├── core/
│   ├── docs/
│   └── src/
│       ├── value/           layout, tags e células de referência
│       ├── heap/            slabs, HeapRef e gerações
│       ├── ownership/       move, COW, retain/release e destrutores
│       ├── collections/     Empty/Packed/OrderedHashArray
│       ├── object_store/    identidade e lifecycle de objetos
│       ├── allocator/       bytes, orçamento e métricas
│       ├── gc/              raízes, traversal e ciclos
│       └── arena/           regiões temporárias
├── runtime/
│   ├── engine/
│   ├── isolate/
│   ├── execution/
│   ├── request/
│   ├── fiber/
│   ├── exception/
│   ├── finalization/
│   └── resource/
├── vm/
│   ├── registers/
│   ├── frame/
│   ├── interpreter/
│   ├── profiling/
│   ├── inline_cache/
│   ├── specialization/
│   └── jit_adapter/
├── jit/
│   ├── cranelift/
│   ├── safepoints/
│   ├── code_cache/
│   └── deoptimization/
├── ffi/
└── opcache/
```

Dependências:

```text
syntax → compiler → bytecode → vm → runtime → core
ffi ─────────────────────────────────────────→ core
opcache → compiler + core
```

`core` não depende da VM, do compilador ou do frontend. `Engine`, `Isolate`,
`ExecutionContext` e `RequestContext` ficam em `runtime`; o GC recebe raízes
por uma interface, sem conhecer frames ou instruções.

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

- Criar `Engine`, `Isolate`, `ExecutionContext` e `RequestContext` mínimos.
- Implementar `Value` escalar com layout testado.
- Criar HIR e MIR mínimas para constantes, operações, ownership e retorno.
- Criar bytecode registrador pequeno, verificador e disassembler.
- Implementar interpretador com constantes, aritmética, chamadas, retorno,
  `move`, `retain` e `release` explícitos.
- Produzir saída observável e comparar com o baseline.

**Não fazer:** GC completo, JIT, allocator externo ou layouts especializados.

### Fase 2 — Heap, ownership e COW

- Implementar `HeapRef` como índice + geração em slabs tipados segmentados.
- Adicionar strings e arrays genéricos refcountados.
- Implementar `move`, `retain`, `release`, `borrow`, `replace`, `ensure_unique`,
  `separate`, `materialize`, `promote` e `invalidate`.
- Definir destrutor por tipo e comportamento de OOM falível.
- Implementar a semântica de cópia de arrays; usar COW inicialmente e testar
  aliases, mutação e referências internas.
- Contabilizar bytes por isolate e por domínio.

### Fase 3 — Arrays e referências

- Implementar `EmptyArray`, `PackedArray` e `OrderedHashArray`.
- Preservar ordem, aliases, células de referência, iteração e conversão de
  chaves durante transições de representação.
- Adicionar `SmallArray`, `IntArray` e `FloatArray` somente atrás de profiling.
- Comparar instruções e bytes por elemento contra o formato genérico.

### Fase 4 — Objetos e ciclo de vida

- Implementar object store, identidade, propriedades e closures básicas.
- Definir reentrada, ressurreição, destrutor único e shutdown.
- Adicionar referências fracas e recursos nativos opacos.
- Manter frames e temporários rastreáveis.

### Fase 5 — Cycle collector

- Definir uma interface de root enumeration para globals, frames, closures,
  recursos e handles externos.
- Registrar possíveis raízes em candidate buffer.
- Definir traversal de referências fortes e condicionais, incluindo WeakMap.
- Implementar trial deletion/mark-scan stop-the-world.
- Implementar finalização, reentrada, ressurreição e reclamação em fases
  distintas.
- Testar ciclos em arrays, objetos e referências.
- Medir raízes, nós visitados, ciclos, destrutores e pausas.

### Fase 6 — Fibers, regiões e memória persistente

- Implementar arenas para frontend, HIR, compiler e temporários de frame.
- Exigir promoção explícita para valores que escapam.
- Definir regiões de request, persistent e shared.
- Implementar fibers e registrar frames suspensos como raízes do isolate.
- Definir bytecode e metadados relocáveis antes de cache persistente.

### Fase 7 — Otimizações estáticas e interpretador adaptativo

- Aplicar liveness, constant folding, dead-code elimination e movimentação de
  ownership na MIR.
- Adicionar contadores por opcode e call site.
- Criar inline caches e handlers especializados.
- Exigir guard, fallback e desotimização para cada especialização.
- Experimentar superinstruções somente após medir dispatch.

### Fase 8 — Memory optimization

- Comparar allocator padrão, ZendMM conceitual, mimalloc e jemalloc.
- Medir slabs, packed arrays, mapas pequenos e strings curtas.
- Adicionar typed arrays apenas como representação interna comprovadamente
  reversível para o formato genérico.

### Fase 9 — Baseline JIT experimental

- Selecionar funções/blocos quentes.
- Traduzir genericamente para Cranelift.
- Definir helpers do runtime, safepoints, exceções, fallback, side exits e
  code cache.
- Usar stack maps de usuário do Cranelift para descrever raízes; o produtor
  CLIF ainda precisa identificar e materializar os valores vivos em cada
  safepoint ([Cranelift user stack maps](https://docs.rs/cranelift-codegen/latest/cranelift_codegen/ir/user_stack_maps/index.html)).
- Medir tempo de compilação, memória de código e ganho líquido.

### Fase 10 — JIT otimizador opcional

- Introduzir SSA interna.
- Adicionar inlining limitado, constant folding e eliminação de checks.
- Implementar invalidação e deotimização antes de otimizações agressivas.
- Avaliar escape analysis, scalar replacement e RC elision com testes de alias,
  destrutor e efeito observável.

### Fase 11 — Persistência e interoperabilidade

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
- `move` não gera retain/release redundante quando a MIR provar transferência;
- `replace` destrói o valor anterior exatamente uma vez;
- COW preserva células de referência compartilhadas durante a separação;
- transições de array preservam ordem, aliases e iteração;
- destrutores não executam duas vezes indevidamente;
- exceções liberam valores durante unwind;
- fibers mantêm seus frames e raízes vivos;
- FFI não expõe ponteiros Rust nem ownership implícito;
- `unsafe` fica concentrado em allocator, heap, JIT e adapter.

Ferramentas: testes diferenciais, fuzzing de lexer/parser/bytecode, Miri,
AddressSanitizer e UndefinedBehaviorSanitizer quando aplicáveis.

## 6. Métricas e critérios de parada

Medir RSS, bytes vivos por objeto, bytes alocados, número de alocações, custo de
RC, contagem de `move`/`retain`/`release`, pausas de GC, tempo de interpretação,
instruções por operação, branch misses, cache misses, tempo de compilação JIT,
tamanho do code cache, throughput e p99.

Os workloads devem separar dispatch, chamadas, ownership/COW, arrays, objetos,
strings, ciclos e workers persistentes. Comparar PHP sem OPcache, PHP com
OPcache/JIT, PXP interpretado, PXP adaptativo e PXP JIT. Uma otimização só é
aceita se o ganho líquido sobreviver a mais de um workload e não aumentar
regressões de memória ou latência.

## 7. Compatibilidade e interoperabilidade

“Compatibilidade com PHP” deve ser medida em camadas diferentes:

| Camada | Significado |
| --- | --- |
| linguagem | valores, coerções, arrays, referências e destrutores |
| biblioteca | funções, classes e comportamento da standard library |
| extensões | módulos como PDO, cURL e OpenSSL |
| API nativa | nova API C do PXP para adapters |
| ABI Zend | compatibilidade binária com extensões existentes |

Um adapter C com handles opacos não é compatibilidade binária com a ABI Zend.
Essa compatibilidade só deve ser assumida se houver um contrato de layout e
ownership compatível, além de uma estratégia para macros e estruturas internas.

As metas de reduzir RAM em 20–40% ou aumentar throughput em 30–100% são
hipóteses de pesquisa, não critérios iniciais. A primeira meta é compatibilidade
semântica no subconjunto declarado. Uma otimização só entra quando melhora uma
métrica em workload reproduzível sem alterar os testes diferenciais.

## 8. Execução paralela por workstreams

O trabalho pode ser distribuído, mas somente depois de congelar os contratos
que cruzam módulos. A paralelização deve acontecer por diretórios e interfaces
proprietárias, não por várias pessoas editando o mesmo arquivo central.

### Contratos que precisam ser congelados primeiro

Antes da primeira onda paralela, publicar uma especificação curta para:

- layout e invariantes de `Value`;
- `HeapRef`, geração, tipo, isolate e invalidação;
- semântica de `move`, `retain`, `release`, `borrow`, `replace`, COW e `promote`;
- `Engine`, `Isolate`, `ExecutionContext` e `RequestContext`;
- formato lógico de instruções e representação de erro/exception;
- interface de roots do GC;
- política de OOM falível e orçamento por isolate.

Esses contratos devem mudar somente por RFC/PR coordenado. Sem isso, o trabalho
paralelo produzirá implementações incompatíveis.

### Workstreams

| ID | Frente | Escopo exclusivo | Depende de | Entrega verificável |
| --- | --- | --- | --- | --- |
| A | Contrato semântico | `docs/contracts/`, matriz PHP e casos mínimos | nenhuma | especificações e testes de comportamento |
| B | Harness e benchmarks | `tests/conformance/`, `benchmarks/`, scripts de comparação | A | baseline PHP e runner diferencial |
| C | Value e ownership | `modules/core/src/value/`, `ownership/` | A | `Value`, operações de ownership e testes unitários |
| D | Heap e allocator | `modules/core/src/heap/`, `allocator/` | A, C | slabs, `HeapRef`, orçamento e OOM falível |
| E | Collections | `modules/core/src/collections/` | C, D | arrays vazios/packed/hash e COW |
| F | Compiler | `modules/syntax/`, `modules/compiler/` | A, C | AST → HIR → MIR e passes básicos |
| G | Bytecode | `modules/bytecode/` | A, C, F | instruções, encoder, verifier e disassembler |
| H | Runtime e contexts | `modules/runtime/` | A, C, D | Engine/isolate/execution/request e erros |
| I | VM interpreter | `modules/vm/` | C, G, H | execução de bytecode escalar e chamadas |
| J | Object model e finalização | `modules/core/src/object_store/`, `modules/runtime/finalization/` | C, D, H | objetos, closures, destrutores e shutdown |
| K | Cycle collector | `modules/core/src/gc/` | C, D, H, J | roots, traversal, WeakMap e ciclos |
| L | Regiões e fibers | `modules/core/src/arena/`, `modules/runtime/fiber/` | C, D, H, I | checkpoints e frames suspensos rastreáveis |
| M | Profiling e adaptação | `modules/vm/profiling/`, `inline_cache/`, `specialization/` | G, I, B | counters, guards e fallback local |
| N | JIT | `modules/jit/` | I, M, K, L | baseline Cranelift, safepoints e code cache |
| O | FFI e persistência | `modules/ffi/`, `modules/opcache/` | C, D, G, H, N | adapter opaco e cache relocável |

### Grafo de dependências

```text
Onda 0: A ──┬── B
            └── contratos aprovados

Onda 1: C ──┬── D ──┬── E
            ├── F ──┬── G ──┐
            └── H ─────────┤
                            └── I

Onda 2: E + I ──┬── J ──┬── K
                └── L   └── testes diferenciais ampliados

Onda 3: I + B ── M ──┬── N
                     └── métricas de adaptação

Onda 4: K + L + N ── O
```

### Onda 0 — contratos e observabilidade

Os workstreams A e B podem trabalhar em paralelo. B usa um runner simples para
o PHP de referência e não depende da VM do PXP; seus testes podem começar como
fixtures e comandos esperados.

**Gate:** nenhum workstream de implementação começa sem `Value`, ownership,
contexts, bytecode e OOM documentados.

### Onda 1 — fundações independentes

C, F e H podem começar em paralelo sobre os contratos. D inicia quando C
publicar a primeira definição de `HeapRef`; G inicia quando F publicar a forma
da MIR e a tabela de instruções; I só integra quando G e H estiverem prontos.

- C implementa a semântica sem conhecer bytecode.
- F implementa análise sem conhecer slabs ou Cranelift.
- H implementa contexts e erro sem conhecer instruções concretas.
- D implementa armazenamento e orçamento sem conhecer arrays ou objetos.
- G implementa encoding/verifier com valores abstratos.

**Gate:** `cargo test --workspace`, bytecode válido/inválido verificado e um
programa escalar executável pelo interpretador.

### Onda 2 — semântica de dados e ciclo de vida

E, J e L podem avançar em paralelo depois que C/D/H tiverem interfaces estáveis.
K deve aguardar J apenas para o object model; a interface de roots pode ser
desenvolvida antes com doubles de arrays e objetos.

- E não cria uma nova política de ownership; usa C.
- J não implementa seu próprio destrutor; usa C e H.
- K não acessa frames diretamente; usa a interface de roots de H/I.
- L não mantém referências ocultas; registra frames e temporários como roots.

**Gate:** arrays, objetos, exceções, destrutores, ciclos e frames suspensos
passam os testes diferenciais do subconjunto definido em A.

### Onda 3 — adaptação e eficiência

M pode trabalhar sobre o interpretador I enquanto B mede workloads. N só começa
quando M tiver counters e fallback local, e quando K/L tiverem uma política de
roots para safepoints.

O workstream N deve começar com um único backend e uma configuração baseline.
Otimizações agressivas, OSR e deotimização completa ficam fora da primeira
entrega do JIT.

**Gate:** ganho líquido de um workload quente, sem regressão semântica, e custo
de compilação/code cache medido.

### Onda 4 — interoperabilidade

O só começa após C/D/G/H e, para cache de código, N. FFI e persistência devem
usar contratos opacos; não podem acessar estruturas internas por convenção.

**Gate:** ownership documentado em cada função C, bytecode relocável validado e
nenhum ponteiro Rust cru persistido ou exposto.

### Regras de merge

- Um workstream não altera arquivos pertencentes a outro sem PR coordenado.
- Alterações em contratos exigem atualizar consumidores e testes na mesma PR.
- Cada workstream mantém testes próximos à sua interface pública.
- Integração acontece diariamente em uma branch de integração, não por cópia
  manual de módulos.
- Um workstream pode entregar um adapter temporário, mas deve marcar claramente
  o que é provisório e qual contrato substitui o adapter.

### O que não deve ser paralelo

- Não implementar GC final antes de definir a interface de roots e destrutores.
- Não implementar JIT antes do interpretador ser a referência correta.
- Não otimizar typed arrays antes das três representações genéricas de arrays.
- Não escolher mimalloc/jemalloc antes de workloads e métricas comparáveis.
- Não criar uma crate por diretório apenas para permitir paralelismo; crates
  devem seguir fronteiras de dependência reais.

## Decisão recomendada

Começar pela Fase 0 e implementar a Fase 1 como um vertical slice executável.
O próximo marco não é “um memory manager completo”; é executar um programa PHP
pequeno através de HIR, MIR, bytecode e interpretador, usando um `Value` mínimo
e `Engine`/`Isolate`/`ExecutionContext`/`RequestContext` separados. Depois,
COW, slabs, destrutores e GC entram no mesmo pipeline em incrementos testáveis.

Não há benchmark real do PXP ainda. A escolha entre ponteiros diretos,
índices/handles e allocator externo permanece experimental até que o
interpretador e a matriz de conformidade produzam dados.
