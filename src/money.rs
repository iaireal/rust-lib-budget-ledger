//! Money, stored as a whole number of centavos.

/// An amount of money in Brazilian reais.
///
/// The amount is kept as a whole number of centavos, never as a number with
/// a decimal point. R$ 12,34 is stored as `1234`.
///
/// The amount can be negative. In double-entry bookkeeping the legs of a
/// transaction sum to zero, so some legs are positive and some are negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    centavos: i64,
}

impl Money {
    /// Creates an amount from a number of centavos.
    ///
    /// `Money::from_centavos(1234)` is R$ 12,34.
    pub fn from_centavos(centavos: i64) -> Money {
        Money { centavos }
    }

    /// Returns the amount as a number of centavos.
    pub fn centavos(self) -> i64 {
        self.centavos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_centavos_it_was_created_with() {
        let price = Money::from_centavos(1234);

        assert_eq!(price.centavos(), 1234);
    }

    #[test]
    fn can_be_negative() {
        let debt = Money::from_centavos(-500);

        assert_eq!(debt.centavos(), -500);
    }

    #[test]
    fn two_equal_amounts_are_equal() {
        let a = Money::from_centavos(1234);
        let b = Money::from_centavos(1234);

        assert_eq!(a, b);
    }
}
