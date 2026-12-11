# Plano de implementação do runtime em Rust

Este plano avalia a proposta de uma VM baseada em registradores, execução
adaptativa, JIT em múltiplos níveis e gerenciamento de memória híbrido para o
pxp.

Conclusão curta: a direção é tecnicamente válida, mas a ordem proposta começa
pelas partes de maior risco. O caminho mais seguro é construir primeiro um
runtime correto e observável, com uma representação de valores estável; só
depois adicionar especialização, JIT e otimizações de alocação.

## 1. Decisões arquiteturais

### 1.1 Linguagem principal: Rust

**Escolha:** implementar o núcleo em Rust desde o início.

**Motivo:** o pxp é um runtime novo, não um patch incremental dentro do
`php-src`. Manter a VM em C só é melhor quando a compatibilidade binária com
extensões existentes é requisito imediato. Em Rust podemos manter segurança de
memória no núcleo e reservar `unsafe` para alocação, JIT e FFI.

**Compatibilidade futura:** expor uma camada C pequena, baseada em `#[repr(C)]`,
handles opacos e funções `extern "C"`. Não expor structs Rust diretamente. A
documentação oficial do Rust recomenda encapsular APIs C inseguras em uma
interface segura e exige representação compatível para structs C ([Rustonomicon,
FFI](https://doc.rust-lang.org/nomicon/ffi.html)).

### 1.2 VM: registradores, mas sem fixar prematuramente o bytecode

**Escolha:** uma VM interna baseada em registradores virtuais, com instruções
compactas e palavras de extensão.

**Motivo:** registradores reduzem movimentação implícita de operandos e tornam
mais direta a entrada para SSA e JIT. Porém, exigir que toda instrução caiba em
32 bits desde o primeiro dia é uma restrição de formato, não uma otimização
comprovada.

O formato inicial deve permitir:

- opcode compacto;
- operandos em registradores virtuais;
- constantes e saltos em tabelas auxiliares;
- palavras estendidas para operandos grandes;
- metadados de debug sem aumentar toda instrução;
- validação e disassembly determinísticos.

A representação de execução não deve ser acoplada à representação serializada
do bytecode. Assim podemos alterar a codificação sem reescrever o interpretador
ou o JIT.

### 1.3 Execução: interpretador primeiro, tiers depois

**Escolha:** três níveis, introduzidos gradualmente:

1. interpretador genérico;
2. baseline JIT;
3. JIT otimizador.

Especialização adaptativa e superinstruções só entram quando houver contadores,
guards, fallback e desotimização testados.

**Motivo:** JIT exige uma semântica estável, pontos de entrada, tratamento de
exceções, chamadas, debugging e invalidação. Implementá-lo antes do
interpretador torna cada bug difícil de localizar.

Para o primeiro backend, Cranelift é uma escolha melhor que LLVM ou um gerador
de código próprio: ele é uma biblioteca Rust para gerar código de máquina a
partir de IR, possui uso em JIT/AOT e suporta x86-64, AArch64, s390x e RISC-V
([Cranelift](https://cranelift.dev/)).

### 1.4 Memória: heap próprio antes de trocar o allocator

**Escolha:** separar quatro problemas:

```text
Allocator de bytes
├── Heap de valores PHP não móvel
├── Regiões temporárias
├── Contagem de referências + destrutores
└── Coletor de ciclos
```

Não escolheria mimalloc como requisito inicial. Um allocator externo pode
melhorar fragmentação ou throughput, mas não resolve refcount, ciclos,
destrutores, memory_limit, memória persistente ou objetos que escapam de uma
região. Primeiro instrumentamos o backend padrão/Rust e comparamos ZendMM,
mimalloc e jemalloc em workloads reais.

### 1.5 Ownership: handles estáveis e não ponteiros móveis

**Escolha:** objetos PHP vivem em um heap não móvel e são referenciados por
handles estáveis dentro do runtime. O handle não deve ser um ponteiro Rust
exposto ao bytecode.

**Motivo:** isso permite detectar handles inválidos, separar identidade de
endereço e manter uma porta para persistência ou compactação futura. Também
evita que uma região temporária contenha um objeto que escapou.

`Rc<T>`/`Weak<T>` são referências úteis para estruturas Rust auxiliares, mas
não devem ser o modelo direto dos valores PHP: `Rc` é single-threaded e ciclos
de referências fortes continuam sendo um problema ([std::rc](https://doc.rust-lang.org/std/rc/),
[Weak](https://doc.rust-lang.org/std/rc/struct.Weak.html)). O runtime precisa
controlar refcounts, destrutores e traversal de valores PHP.

### 1.6 GC: trial deletion primeiro; incremental depois

**Escolha:** começar com contagem de referências e um coletor de ciclos
stop-the-world, inspirado no mecanismo purple/grey/white/black do PHP. Só
adicionar coleta incremental depois de existir uma barreira de mutação correta.

**Motivo:** o coletor incremental exige write barriers, estados intermediários,
reentrada e métricas de pausa. A versão inicial deve priorizar correção e
diagnóstico.

## 2. O que é aproveitado e o que é rejeitado da proposta

| Ideia | Decisão | Ponderação |
| --- | --- | --- |
| VM baseada em registradores | Adotar | Boa ponte para SSA e JIT; manter formato flexível. |
| Bytecode fixo de 32 bits | Adiar como detalhe | Pode economizar cache, mas operandos, constantes e metadados precisam de extensão. |
| Especialização adaptativa | Adotar depois do interpretador | Exige guards, contadores e fallback sem alterar semântica. |
| Superinstruções | Adiar | Benefício menor que o custo de geração, invalidação e debug no início. |
| SSA | Adotar no IR | Não colocar SSA diretamente no bytecode; o IR pode ser reconstruído. |
| Tiered JIT | Adotar em fases | O baseline vem antes do otimizador; ambos dependem de um interpretador correto. |
| LLVM | Não inicialmente | Custo de build e footprint altos para a primeira versão. |
| Cranelift | Preferir como primeiro backend | Integra naturalmente com Rust e reduz código unsafe próprio. |
| mimalloc/jemalloc | Medir antes de escolher | O allocator não substitui o modelo de lifetime do PHP. |
| Regiões | Adotar para temporários | Parser, compiler e frames temporários; não para objetos que escapam. |
| Reference counting | Adotar | Aproxima destruição determinística do PHP e funciona bem no caminho acíclico. |
| RC elision/borrowed refs | Adiar | Exige análise de lifetime e uma definição precisa de pontos observáveis. |
| GC incremental | Adiar | Primeiro implementar ciclo collector correto e instrumentado. |
| Moving GC | Não inicialmente | Complica ponteiros nativos, FFI e identidade de objetos. |
| Typed arrays/unboxed values | Adiar | PHP permite heterogeneidade, referências e mutações que invalidam especializações. |
| Escape analysis | Adiar | Só é segura após semântica de efeitos, destrutores e aliases estar definida. |
| Compatibilidade Zend ABI | Isolar como adapter | Não deve contaminar o modelo interno antes de existir uma necessidade concreta. |

## 3. Estrutura de módulos proposta

```text
modules/
├── core/
│   ├── docs/
│   └── src/
│       ├── allocator/       bytes, limites e métricas
│       ├── value/           valores, tags e headers
│       ├── heap/            handles e armazenamento não móvel
│       ├── ownership/       retain/release e destrutores
│       ├── gc/              raízes, traversal e coleta de ciclos
│       ├── arena/            regiões temporárias
│       └── object_store/    identidade e ciclo de vida de objetos
├── bytecode/
├── compiler/
├── vm/
│   ├── interpreter/
│   ├── specialization/
│   └── jit/
├── ffi/
└── opcache/
```

O `core` não deve depender do compilador, da VM ou do frontend PHP. A direção
das dependências deve ser:

```text
frontend → compiler → bytecode → vm → core
ffi ───────────────────────────────→ core
opcache → compiler + core
```

## 4. Plano por fases

### Fase 0 — Contrato semântico e baseline

- Fixar uma revisão do `php-src` para comparação.
- Criar casos PHPT/diferenciais para valores, arrays, objetos, referências,
  destrutores, exceções e ciclos.
- Definir o que significa compatibilidade: linguagem, extensões, ABI ou apenas
  comportamento observável.
- Medir RSS, alocações, tempo de execução, pausas de GC e falhas.

**Saída:** baseline reproduzível e lista de semânticas que não podem mudar.

### Fase 1 — Value model e heap não móvel

- Definir `Value`/`Zval` interno para escalares e handles heap.
- Definir headers de tipo, flags, identidade e estado de destruição.
- Implementar heap de handles com geração para detectar use-after-free lógico.
- Separar memória de request, persistente e compartilhada no contrato.
- Implementar testes de criação, cópia, release, destrutor e invalidação.

**Não fazer ainda:** JIT, mimalloc, regiões para valores escapáveis ou
otimização de layout.

### Fase 2 — Allocator e instrumentação

- Criar uma interface de allocator atrás do heap.
- Implementar primeiro o backend mais simples e portátil disponível.
- Contabilizar bytes reservados, bytes usados, pico, número de alocações e
  tamanho por classe.
- Adicionar limites e erros de overflow.
- Comparar backends somente após existir workload representativo.

**Critério:** nenhum backend pode alterar a semântica dos valores.

### Fase 3 — Ownership e destrutores

- Implementar `retain/release` para valores refcountados.
- Definir destrutores por tipo e ordem de destruição de campos filhos.
- Testar aliases, referências, objetos com destrutor e reentrada.
- Adicionar handles fracos/não proprietários apenas onde o object model exigir.

### Fase 4 — Regiões temporárias

- Implementar arena/checkpoint para lexer, parser, compiler e temporários de
  execução.
- Exigir uma operação explícita para promover dados para o heap de valores.
- Testar que nenhum handle do heap aponta para memória de arena liberada.

### Fase 5 — Cycle collector

- Registrar possíveis raízes apenas para valores collectable.
- Implementar traversal de filhos por tipo.
- Começar com coleta completa stop-the-world.
- Medir raízes, nós visitados, ciclos encontrados e tempo de destrutores.
- Só depois avaliar threshold e coleta incremental.

### Fase 6 — Bytecode e interpretador

- Definir instruções registradoras genéricas.
- Implementar assembler/disassembler e verificador de bytecode.
- Implementar chamadas, retorno, exceções, variáveis locais e temporários.
- Manter fallback genérico para todos os tipos PHP.
- Criar testes diferenciais contra o baseline.

### Fase 7 — Especialização adaptativa

- Adicionar contadores por opcode/call site.
- Criar inline caches para operações que se beneficiam de tipos estáveis.
- Emitir variantes especializadas com guards.
- Implementar desotimização/fallback quando o tipo observado mudar.
- Só então experimentar superinstruções.

### Fase 8 — Baseline JIT

- Traduzir blocos quentes para Cranelift.
- Compartilhar a mesma semântica de Value, exceções e chamadas do
  interpretador.
- Definir safepoints e retorno seguro ao interpretador.
- Medir custo de compilação, memória de código e ganho real.

### Fase 9 — JIT otimizador

- Introduzir IR SSA com guards explícitos.
- Adicionar inlining limitado, constant folding, eliminação de checks e
  representação especializada de valores.
- Implementar invalidation e deotimização antes de otimizações agressivas.
- Avaliar escape analysis somente com testes de alias/destrutor completos.

### Fase 10 — Persistência e compatibilidade

- Definir representação relocável/serializável de bytecode e metadados.
- Implementar cache persistente sem armazenar ponteiros Rust crus.
- Criar adapter C/FFI com handles opacos e ownership documentado.
- Só depois estudar shared memory e compatibilidade com extensões.

## 5. Critérios de aceitação

Cada fase deve ter:

- testes unitários do módulo;
- testes de integração do pipeline;
- testes diferenciais contra o PHP de referência;
- execução com ASan/UBSan/Miri quando aplicável;
- métricas antes/depois, sem aceitar “mais rápido” sem workload e baseline;
- documentação do comportamento em caso de erro, OOM, exceção e shutdown.

As metas de RSS, throughput e latência do texto original devem ser tratadas
como hipóteses de pesquisa, não como promessas. A meta não negociável da
primeira versão é compatibilidade semântica nos casos suportados.

## 6. Riscos principais

1. **Semântica PHP:** aliases, referências, destrutores e efeitos observáveis
   tornam otimizações aparentemente locais globais.
2. **Rust versus FFI:** ponteiros C, callbacks e ownership externo precisam de
   uma fronteira `unsafe` pequena e auditável.
3. **GC e reentrada:** destrutores podem criar referências e executar código.
4. **JIT:** guards, exceções, debug e invalidation custam mais que a geração de
   código nominal.
5. **Benchmark prematuro:** workloads artificiais podem escolher allocator ou
   representação errados.
6. **Escopo:** VM, memória, extensões e opcache são projetos separados; juntar
   todos na primeira fase aumenta o risco sem gerar um marco verificável.

## Decisão recomendada

Começar pela Fase 0 e pela Fase 1 em Rust: contrato semântico, representação
de valores, heap não móvel e ownership explícito. O primeiro marco deve ser um
interpretador pequeno que execute um subconjunto mensurável do PHP corretamente.
Depois disso, cada otimização deve provar que reduz uma métrica sem quebrar o
mesmo conjunto de testes.
