use super::values::Value;

pub(super) fn negate(value: Value) -> Result<Value, String> {
    match value {
        Value::Integer(value) => match value.checked_neg() {
            Some(value) => Ok(Value::Integer(value)),
            None => finite(-(value as f64)),
        },
        Value::Float(value) => finite(-value),
        _ => Err("unsupported unary operand".into()),
    }
}

pub(super) fn add(left: Value, right: Value) -> Result<Value, String> {
    arithmetic(left, right, "+")
}
pub(super) fn subtract(left: Value, right: Value) -> Result<Value, String> {
    arithmetic(left, right, "-")
}
pub(super) fn multiply(left: Value, right: Value) -> Result<Value, String> {
    arithmetic(left, right, "*")
}

pub(super) fn divide(left: Value, right: Value) -> Result<Value, String> {
    if number(&right)? == 0.0 {
        return Err("division by zero".into());
    }
    if let (Value::Integer(left), Value::Integer(right)) = (&left, &right) {
        if let Some(quotient) = left
            .checked_div(*right)
            .filter(|_| left.checked_rem(*right) == Some(0))
        {
            return Ok(Value::Integer(quotient));
        }
        return finite(*left as f64 / *right as f64);
    }
    finite(number(&left)? / number(&right)?)
}

pub(super) fn modulo(left: Value, right: Value) -> Result<Value, String> {
    let left = integer(&left)?;
    let right = integer(&right)?;
    if right == 0 {
        return Err("modulo by zero".into());
    }
    if left == i64::MIN && right == -1 {
        return Ok(Value::Integer(0));
    }
    Ok(Value::Integer(
        left.checked_rem(right).expect("only MIN % -1 can overflow"),
    ))
}

fn arithmetic(left: Value, right: Value, operator: &str) -> Result<Value, String> {
    if let (Value::Integer(left), Value::Integer(right)) = (&left, &right) {
        let result = match operator {
            "+" => left.checked_add(*right),
            "-" => left.checked_sub(*right),
            "*" => left.checked_mul(*right),
            _ => unreachable!(),
        };
        return match result {
            Some(value) => Ok(Value::Integer(value)),
            None => finite(match operator {
                "+" => *left as f64 + *right as f64,
                "-" => *left as f64 - *right as f64,
                "*" => *left as f64 * *right as f64,
                _ => unreachable!(),
            }),
        };
    }
    let (left, right) = (number(&left)?, number(&right)?);
    finite(match operator {
        "+" => left + right,
        "-" => left - right,
        "*" => left * right,
        _ => unreachable!(),
    })
}
fn number(value: &Value) -> Result<f64, String> {
    match value {
        Value::Integer(value) => Ok(*value as f64),
        Value::Float(value) => Ok(*value),
        _ => Err("unsupported numeric operand".into()),
    }
}

fn integer(value: &Value) -> Result<i64, String> {
    match value {
        Value::Integer(value) => Ok(*value),
        Value::Float(value)
            if value.is_finite() && *value >= i64::MIN as f64 && *value < -(i64::MIN as f64) =>
        {
            Ok(*value as i64)
        }
        Value::Float(_) => Err("modulo operand is outside the integer range".into()),
        _ => Err("unsupported modulo operand".into()),
    }
}
fn finite(value: f64) -> Result<Value, String> {
    if value.is_finite() {
        Ok(Value::Float(value))
    } else {
        Err("non-finite float".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_integer_math_and_checks_edges() {
        assert_eq!(
            add(Value::Integer(2), Value::Integer(3)).unwrap(),
            Value::Integer(5)
        );
        assert_eq!(
            divide(Value::Integer(3), Value::Integer(2)).unwrap(),
            Value::Float(1.5)
        );
        assert_eq!(
            divide(Value::Integer(i64::MIN), Value::Integer(-1)).unwrap(),
            Value::Float(9223372036854775808.0)
        );
        assert_eq!(
            negate(Value::Integer(i64::MIN)).unwrap(),
            Value::Float(9223372036854775808.0)
        );
        assert_eq!(
            modulo(Value::Integer(i64::MIN), Value::Integer(-1)).unwrap(),
            Value::Integer(0)
        );
        assert_eq!(
            modulo(Value::Float(-3.8), Value::Integer(2)).unwrap(),
            Value::Integer(-1)
        );
        assert_eq!(
            add(Value::Integer(i64::MAX), Value::Integer(1)).unwrap(),
            Value::Float(9223372036854775808.0)
        );
        assert!(divide(Value::Integer(1), Value::Integer(0))
            .unwrap_err()
            .contains("zero"));
    }
}
