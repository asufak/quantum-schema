//! Evaluates simple integer constant expressions, such as `2 << 17` or
//! `1024 * 1024`, without compiling anything.

use std::collections::BTreeMap;
use syn::{BinOp, Expr, Lit, UnOp};

/// The value of `expr` if it is built only from integer literals, named
/// constants in `known`, parentheses, casts, negation and the operators
/// `+ - * / % << >>`. Anything else, and any overflow or division by zero,
/// gives `None`: the caller must not guess.
pub fn evaluate(expr: &Expr, known: &BTreeMap<String, i128>) -> Option<i128> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Int(int) => int.base10_parse::<i128>().ok(),
            _ => None,
        },
        Expr::Paren(inner) => evaluate(&inner.expr, known),
        Expr::Group(inner) => evaluate(&inner.expr, known),
        // `as u64` and the like do not change a value that fits.
        Expr::Cast(cast) => evaluate(&cast.expr, known),
        Expr::Unary(unary) => match unary.op {
            UnOp::Neg(_) => evaluate(&unary.expr, known)?.checked_neg(),
            _ => None,
        },
        Expr::Path(path) => {
            let name = path.path.get_ident()?.to_string();
            known.get(&name).copied()
        }
        Expr::Binary(binary) => {
            let left = evaluate(&binary.left, known)?;
            let right = evaluate(&binary.right, known)?;
            match binary.op {
                BinOp::Add(_) => left.checked_add(right),
                BinOp::Sub(_) => left.checked_sub(right),
                BinOp::Mul(_) => left.checked_mul(right),
                BinOp::Div(_) => left.checked_div(right),
                BinOp::Rem(_) => left.checked_rem(right),
                BinOp::Shl(_) => {
                    let shift = u32::try_from(right).ok().filter(|s| *s < 64)?;
                    left.checked_mul(1i128 << shift)
                }
                BinOp::Shr(_) => {
                    let shift = u32::try_from(right).ok().filter(|s| *s < 64)?;
                    Some(left >> shift)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(text: &str) -> Option<i128> {
        let known = BTreeMap::from([("KB".to_string(), 1024)]);
        evaluate(&syn::parse_str::<Expr>(text).unwrap(), &known)
    }

    #[test]
    fn the_expressions_the_pilot_met() {
        assert_eq!(value("2 << 17"), Some(262_144));
        assert_eq!(value("1024 * 1024"), Some(1_048_576));
        assert_eq!(value("131072"), Some(131_072));
    }

    #[test]
    fn literals_with_suffixes_underscores_and_other_bases() {
        assert_eq!(value("1_000u64"), Some(1000));
        assert_eq!(value("0x40"), Some(64));
        assert_eq!(value("0b1000"), Some(8));
    }

    #[test]
    fn precedence_parentheses_casts_and_named_constants() {
        assert_eq!(value("2 + 3 * 4"), Some(14));
        assert_eq!(value("(2 + 3) * 4"), Some(20));
        assert_eq!(value("(64 * KB) as usize"), Some(65_536));
        assert_eq!(value("-(1 << 4)"), Some(-16));
    }

    #[test]
    fn what_cannot_be_evaluated_is_none() {
        assert_eq!(value("UNKNOWN * 2"), None);
        assert_eq!(value("size_of::<u64>()"), None);
        assert_eq!(value("1 / 0"), None);
        assert_eq!(value("1 << 200"), None);
        assert_eq!(value("1.5"), None);
        assert_eq!(value("a == b"), None);
    }
}
