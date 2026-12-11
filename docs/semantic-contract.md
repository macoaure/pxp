# Contrato semântico de execução escalar

Este documento define o comportamento atual do primeiro slice executável do
PXP. Ele descreve o contrato experimental implementado, não compatibilidade
com PHP.

## Pipeline

```text
AST → HIR → MIR → bytecode → verify → VerifiedBytecode → VM → Value
```

O verifier é executado antes da VM. `VerifiedBytecode` retém a quantidade de
registradores validada, e a VM recebe apenas esse contrato; não há um segundo
`register_count` independente nem validações estruturais repetidas em cada
instrução.

## Regras atuais

| Caso | Comportamento atual |
|---|---|
| `LoadInt` | Inicializa o registrador com um inteiro `i32` |
| `AddInt` | Soma dois inteiros `i32` com overflow rejeitado |
| `Move` | Copia um valor já inicializado |
| `Return` | Encerra a execução e retorna o valor do registrador |
| Registrador inválido | Rejeitado pelo verifier |
| Leitura não inicializada | Rejeitada pelo verifier |
| Programa vazio | Rejeitado por ausência de `Return` |
| Programa sem `Return` | Rejeitado pelo verifier |
| Instrução após `Return` | Rejeitada pelo verifier |
| Overflow inteiro | Retorna erro da VM |
| Heap/objeto/string | Ainda não suportado |

## Exemplo válido

```text
LoadInt r0, 20
LoadInt r1, 22
AddInt  r2, r0, r1
Return  r2
```

Resultado:

```text
Value::Int(42)
```

## Exemplos inválidos

```text
Return r0
```

Falha: `r0` não foi inicializado.

```text
LoadInt r0, 1
```

Falha: o programa não possui `Return`.

```text
LoadInt r0, 1
Return r0
LoadInt r0, 2
```

Falha: existem instruções após o retorno.

## Diferença para PHP

| Área | PXP atual | Compatibilidade PHP futura |
|---|---|---|
| Inteiros | `i32` no bytecode | Inteiros de 64 bits conforme plataforma |
| Overflow | Erro explícito | Conversão conforme semântica PHP |
| Tipos | Escalares mínimos | Tipos dinâmicos completos |
| Arrays | Não suportados | Arrays com referências e COW |
| Objetos | Não suportados | Object model completo |
| Exceções | Erros internos tipados | Warnings, notices e exceções PHP |
| Strings | Não suportadas | `zend_string` equivalente |

Nenhum resultado desta etapa deve ser descrito como compatibilidade completa ou
como substituição oficial do PHP.

## Critério de evolução

Antes de adicionar heap, GC ou JIT, cada nova instrução deve definir:

1. quais registradores lê;
2. quais registradores inicializa;
3. quais erros pode produzir;
4. se pode terminar a execução;
5. como é validada pelo verifier;
6. como é executada pela VM;
7. quais testes end-to-end comprovam o resultado.
