use pxp::language::execution::{
    execute_expression, execute_expression_with_memory_limit, execute_program,
    execute_program_with_memory_limit, Value,
};

fn main() {
    rsspec::run(|ctx| {
        ctx.describe("arithmetic expression execution", |ctx| {
            ctx.it("executes arithmetic with PHP operator precedence", || {
                assert_eq!(execute_expression("2 + 3 * 4").unwrap(), Value::Integer(14));
                assert_eq!(execute_expression("8 / 2").unwrap(), Value::Integer(4));
                assert_eq!(execute_expression("3 / 2").unwrap(), Value::Float(1.5));
            });

            ctx.it("promotes integer overflow to float", || {
                assert_eq!(
                    execute_expression("9223372036854775807 + 1").unwrap(),
                    Value::Float(9223372036854775808.0)
                );
                assert_eq!(
                    execute_expression("-9223372036854775808").unwrap(),
                    Value::Float(-9223372036854775808.0)
                );
                assert_eq!(
                    execute_expression("-0x8000000000000000").unwrap(),
                    Value::Float(-9223372036854775808.0)
                );
            });

            ctx.it("converts modulo operands to integers", || {
                assert_eq!(execute_expression("-3.8 % 2").unwrap(), Value::Integer(-1));
                assert_eq!(
                    execute_expression("-9223372036854775808 % -1").unwrap(),
                    Value::Integer(0)
                );
            });

            ctx.it(
                "returns explicit errors for unsupported and invalid operations",
                || {
                    assert!(execute_expression("3 / 0")
                        .unwrap_err()
                        .to_string()
                        .contains("zero"));
                    assert!(execute_expression("true + 1")
                        .unwrap_err()
                        .to_string()
                        .contains("unsupported expression"));
                },
            );

            ctx.it("enforces a per-execution memory limit", || {
                assert_eq!(
                    execute_expression_with_memory_limit("1", 1)
                        .unwrap_err()
                        .to_string(),
                    "execution memory limit exceeded"
                );
                assert_eq!(
                    execute_expression_with_memory_limit("1 + 2", 1024).unwrap(),
                    Value::Integer(3)
                );
            });
        });
        ctx.describe("basic PHP-style program execution", |ctx| {
            ctx.it("executes assignments and emits scalar values in order", || {
                assert_eq!(execute_program("$name = 'PXP'; echo 'hello ', $name, true, null, 3;").unwrap(), "hello PXP13");
            });

            ctx.it("evaluates if branches and short-circuits logical operators", || {
                assert_eq!(execute_program("$x = 0; if (false && ($x = 1)) { echo 'bad'; } elseif (1 < 2) { echo 'yes'; } else { echo 'no'; } echo $x;").unwrap(), "yes0");
                assert_eq!(execute_program("$x = 0; true || ($x = 1); if (null || false || 0 || 0.0 || '' || '0') { echo 'bad'; } else { echo $x; }").unwrap(), "0");
            });

            ctx.it("executes while and for loops with break and continue", || {
                assert_eq!(execute_program("$i = 0; while ($i < 5) { $i = $i + 1; if ($i == 2) { continue; } if ($i == 4) { break; } echo $i; } for ($j = 0; $j < 3; $j = $j + 1) { echo $j; }").unwrap(), "13012");
            });

            ctx.it("runs for initializers, tests, and increments in the specified order", || {
                assert_eq!(execute_program("$i = 0; for ($a = 0, $i = $i + 1; $a < 2; $a = $a + 1, $i = $i + 1) { echo $a; } echo $i;").unwrap(), "013");
                assert_eq!(execute_program("$i = 0; for (;; $i = $i + 1) { if ($i == 2) { break; } } echo $i;").unwrap(), "2");
            });

            ctx.it("handles nested loops and continues for incrementing loops", || {
                assert_eq!(execute_program("for ($i = 0; $i < 3; $i = $i + 1) { if ($i == 1) { continue; } echo $i; }").unwrap(), "02");
                assert_eq!(execute_program("$i = 0; while ($i < 2) { $i = $i + 1; $j = 0; while ($j < 2) { $j = $j + 1; echo $i, $j; break; } }").unwrap(), "1121");
            });

            ctx.it("compares supported same-type scalar values", || {
                assert_eq!(execute_program("echo 1 === 1, 1 != 2, 'a' < 'b', true == true;").unwrap(), "1111");
                assert!(execute_program("echo 1 == '1';").unwrap_err().to_string().contains("mixed-type comparison"));
            });

            ctx.it("rejects undefined variables, out-of-loop control, and unsupported calls", || {
                assert!(execute_program("echo $missing;").unwrap_err().to_string().contains("undefined variable"));
                assert!(execute_program("break;").unwrap_err().to_string().contains("outside a loop"));
                assert!(execute_program("echo f();").unwrap_err().to_string().contains("unsupported expression"));
            });

            ctx.it("rejects unsupported syntax and respects the program bytecode limit", || {
                for source in [
                    "foreach ($items as $item) {}",
                    "switch ($x) {}",
                    "include 'other.php';",
                    "namespace Example;",
                    "if (true): echo 'x'; endif;",
                    "echo \"value $name\";",
                ] {
                    assert!(execute_program(source).is_err(), "{source}");
                }
                assert_eq!(execute_program_with_memory_limit("echo 'ok';", 1).unwrap_err().to_string(), "execution memory limit exceeded");
            });
        });
    });
}
