# Auditoria de desempenho da VM

Data: 2026-12-11

## Escopo

Foi investigada a regressão indicada pelo Criterion após a VM passar a consumir
`VerifiedBytecode`. O benchmark mede somente `execute`; codificação e
verificação são preparadas fora de `b.iter`.

## Evidências

O workload permanece equivalente entre as revisões: dois `LoadInt`, uma cadeia
de `AddInt` e um `Return`, nos tamanhos 4, 256 e 4096 instruções.

Uma execução controlada no mesmo ambiente produziu aproximadamente:

| Revisão | execute/4 | execute/256 | execute/4096 |
|---|---:|---:|---:|
| baseline anterior | 37.5 ns | 1.23 µs | 18.69 µs |
| VM verificada | 21 ns | 1.20–2.13 µs | 19.4–20.9 µs |

As medições variam significativamente no WSL2. Portanto, a diferença observada
não é suficiente para atribuir causalidade ao novo tipo `VerifiedBytecode`,
especialmente no caso pequeno, dominado pelo custo fixo de criar o frame.

## Experimento de otimização

Foi testada a remoção das cópias temporárias de `Value` em `AddInt`, preservando
as validações de valor inválido. O resultado foi pior: cerca de 27.8 µs em
`execute/4096`, contra aproximadamente 20.9 µs da implementação original.

A alteração foi revertida. Nenhuma otimização foi integrada sem evidência.

Também não foram removidas as validações de registradores: `VerifiedBytecode`
é verificado com um `register_count`, mas `execute` recebe outro valor. Remover
essa checagem poderia permitir acesso inválido quando esses contratos divergem.

## Conclusão

O resultado atual deve ser tratado como baseline de investigação, não como
prova de regressão estável. O próximo benchmark comparativo deve:

1. usar o mesmo host e a mesma configuração de compilação;
2. criar um baseline novo após a mudança de API;
3. repetir cada caso com amostras suficientes;
4. registrar mediana e intervalo de confiança;
5. separar custo de frame, dispatch e operações de `Value`.

`perf` não estava disponível no ambiente, portanto não há contadores de ciclos,
instruções ou cache misses nesta auditoria.
