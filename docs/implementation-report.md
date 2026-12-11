# Relatório de Implementação

## Resumo

Foi implementada a primeira fundação modular do PXP, um runtime experimental de PHP escrito em Rust.

O objetivo desta etapa foi substituir arquivos monolíticos por módulos pequenos, organizados por assunto, com interfaces públicas documentadas e testes separados da implementação.

Commit publicado:

```text
abc9297 :art: split runtime modules by subject
```

## Estrutura implementada

```text
modules/
├── syntax/
│   ├── src/ (expression, function, program, statement, lib)
│   └── tests/ast.rs
├── compiler/
│   ├── src/ (hir, mir, lowering, lib)
│   └── tests/lowering.rs
├── core/
│   ├── src/ (value, tag, heap_ref, ownership, error, lib)
│   └── tests/ (value, ownership)
└── bytecode/
    ├── src/ (instruction, codec, verify, disassemble, error, lib)
    └── tests/ (codec, validation, disassembly)
```

Os arquivos `lib.rs` agora funcionam apenas como pontos de composição e reexportação. A implementação principal está distribuída por responsabilidade.

## Módulo `syntax`

Foi criado o AST inicial do PXP:

- `Program`: conjunto de funções.
- `Function`: nome e corpo da função.
- `Statement`: inicialmente suporta `Return`.
- `Expression`: suporta inteiros e adição.

Exemplo representado:

```text
function main() {
    return 20 + 22;
}
```

## Módulo `compiler`

Foi implementado o pipeline inicial:

```text
AST → HIR → MIR
```

O HIR normaliza programas, funções, statements e expressões. O MIR transforma expressões em instruções baseadas em registradores: `Const`, `Add` e `Return`.

Para `20 + 22`, a sequência é equivalente a:

```text
r0 = const 20
r1 = const 22
r2 = add r0, r1
return r2
```

## Módulo `core`

### `Value`

`Value` utiliza duas palavras de máquina: uma para tag e flags e outra para o payload. As tags atuais são `Null`, `Bool`, `Int`, `Float`, `Heap` e `Invalid`.

O layout esperado de 16 bytes em plataformas de 64 bits é validado por teste.

### `HeapRef`

Foi criado um identificador opaco baseado em índice e geração do slot, preparando a futura implementação de slabs tipados e handles geracionais.

### Ownership

Foram definidos os métodos `move_value`, `retain`, `release`, `borrow`, `replace`, `ensure_unique`, `separate`, `materialize`, `promote` e `invalidate`.

Operações que dependem de um heap real retornam `ValueError::Unsupported` em vez de simular um coletor ou uma política de memória inexistente.

## Módulo `bytecode`

Foi criada uma representação independente de valores de runtime para bytecode registrador.

Instruções atuais:

- `LoadInt`;
- `AddInt`;
- `Move`;
- `Return`.

Também foram implementados:

- codificação em palavras de 32 bits;
- decodificação de instruções;
- palavra estendida para inteiros;
- validação de registradores;
- detecção de opcode desconhecido;
- detecção de instrução truncada;
- disassembly legível.

## Testes implementados

Os testes ficam em `modules/*/tests/`, separados dos arquivos de produção.

| Módulo | Cobertura |
|---|---|
| `syntax` | Construção do AST |
| `compiler` | AST para HIR e HIR para MIR |
| `core` | Layout de `Value`, tags e ownership |
| `bytecode` | Codec, validação e disassembly |

Resultado atual:

```text
12 testes passaram
0 testes falharam
```

## Documentação de código

Foram adicionados docblocks Rust para módulos públicos, tipos exportados, variantes de enums, campos públicos, funções públicas, operações de ownership, erros e contratos de validação.

## Workspace

Os quatro crates fazem parte do workspace principal:

```text
pxp-bytecode
pxp-compiler
pxp-core
pxp-syntax
```

O `Cargo.lock` principal é compartilhado pelo workspace e locks duplicados foram removidos.

## Validações executadas

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps --document-private-items
git diff --check
```

Todas as verificações passaram.

## O que ainda não foi implementado

Esta etapa ainda não implementa:

- parser de PHP e lexer completo;
- máquina virtual executável;
- execução de bytecode;
- heap tipado e reference counting real;
- arrays e copy-on-write;
- objetos, closures e cycle collector;
- fibers e isolates;
- profiling adaptativo e JIT com Cranelift;
- FFI ou compatibilidade com extensões Zend.

## Próxima etapa recomendada

A próxima implementação deve conectar o MIR ao bytecode através de um lowering mínimo e criar um interpretador registrador capaz de executar:

```text
const → add → return
```

Esse será o primeiro vertical slice executável do runtime. Heap, GC e JIT devem continuar separados até que esse fluxo tenha testes de execução próprios.
