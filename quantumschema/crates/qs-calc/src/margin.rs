//! A new size against a limit.

use crate::{grouped, signed};
use qs_model::{Operator, Unit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comparison {
    /// Limit minus new size. Negative when the new size is over the limit.
    pub margin: i64,
    pub violated: bool,
}

/// Compares a new size with a limit.
///
/// A fixed-size requirement is violated by any other size, larger or
/// smaller. An upper bound is violated only from above, a lower bound only
/// from below.
pub fn compare(operator: Operator, limit: u64, after: u64) -> Comparison {
    let margin = limit as i64 - after as i64;
    let violated = match operator {
        Operator::Exactly => margin != 0,
        Operator::AtMost => margin < 0,
        Operator::AtLeast => margin > 0,
    };
    Comparison { margin, violated }
}

pub fn unit_word(unit: Unit) -> &'static str {
    match unit {
        Unit::Bytes => "bytes",
        Unit::Characters => "characters",
        Unit::Bits => "bits",
        Unit::Items => "items",
    }
}

pub fn operator_word(operator: Operator) -> &'static str {
    match operator {
        Operator::Exactly => "exactly",
        Operator::AtMost => "at most",
        Operator::AtLeast => "at least",
    }
}

/// The comparison written out: `Limit exactly 128. Margin 128 - 4,840 = -4,712.`
pub fn comparison_text(operator: Operator, limit: u64, after: u64) -> String {
    let result = compare(operator, limit, after);
    format!(
        "Limit {} {}. Margin {} - {} = {}.",
        operator_word(operator),
        grouped(limit as i64),
        grouped(limit as i64),
        grouped(after as i64),
        signed(result.margin)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_margins_the_pilot_computed() {
        assert_eq!(
            compare(Operator::Exactly, 128, 4840),
            Comparison {
                margin: -4712,
                violated: true
            }
        );
        assert_eq!(
            compare(Operator::Exactly, 64, 2624),
            Comparison {
                margin: -2560,
                violated: true
            }
        );
        assert_eq!(
            compare(Operator::AtMost, 2704, 2640),
            Comparison {
                margin: 64,
                violated: false
            }
        );
        assert_eq!(
            compare(Operator::AtMost, 2704, 3920),
            Comparison {
                margin: -1216,
                violated: true
            }
        );
    }

    #[test]
    fn a_fixed_size_is_violated_from_either_side() {
        assert!(compare(Operator::Exactly, 64, 32).violated);
        assert!(!compare(Operator::Exactly, 64, 64).violated);
    }

    #[test]
    fn bounds_are_violated_from_one_side_only() {
        assert!(!compare(Operator::AtMost, 100, 100).violated);
        assert!(!compare(Operator::AtMost, 100, 1).violated);
        assert!(compare(Operator::AtLeast, 100, 99).violated);
        assert!(!compare(Operator::AtLeast, 100, 500).violated);
    }

    #[test]
    fn the_comparison_in_words() {
        assert_eq!(
            comparison_text(Operator::Exactly, 128, 4840),
            "Limit exactly 128. Margin 128 - 4,840 = -4,712."
        );
        assert_eq!(
            comparison_text(Operator::AtMost, 2704, 2640),
            "Limit at most 2,704. Margin 2,704 - 2,640 = +64."
        );
    }
}
