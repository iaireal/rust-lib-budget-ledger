//! Money, stored as a whole number of centavos.

use std::ops::Add;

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

    /// Says whether the amount is exactly zero.
    pub fn is_zero(self) -> bool {
        self.centavos == 0
    }

    /// Adds two amounts, without ever stopping the program.
    ///
    /// The answer is an `Option`: `Some(sum)` when the sum fits in an `i64`,
    /// and `None` when it does not. Use this instead of `+` when the amounts
    /// come from outside the program, so a huge number is answered with an
    /// error instead of a crash.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        let centavos = self.centavos.checked_add(other.centavos)?;
        Some(Money { centavos })
    }
}

/// Lets two amounts be added with `+`.
///
/// `Money::from_centavos(1000) + Money::from_centavos(234)` is R$ 12,34.
impl Add for Money {
    /// The type that `+` produces: adding two amounts gives an amount.
    type Output = Money;

    /// Adds two amounts.
    ///
    /// # Panics
    ///
    /// Stops the program if the sum does not fit in an `i64`. That is more
    /// than 92 quadrillion reais, so it means a bug, and stopping is safer
    /// than carrying on with a wrong amount.
    fn add(self, other: Money) -> Money {
        let centavos = self
            .centavos
            .checked_add(other.centavos)
            .expect("the sum of two amounts does not fit in an i64");
        Money { centavos }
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

    #[test]
    fn adds_two_amounts() {
        let sum = Money::from_centavos(1000) + Money::from_centavos(234);

        assert_eq!(sum, Money::from_centavos(1234));
    }

    #[test]
    fn an_amount_plus_its_opposite_is_zero() {
        let sum = Money::from_centavos(500) + Money::from_centavos(-500);

        assert_eq!(sum, Money::from_centavos(0));
    }

    #[test]
    #[should_panic(expected = "does not fit in an i64")]
    fn stops_when_the_sum_is_too_large() {
        let _ = Money::from_centavos(i64::MAX) + Money::from_centavos(1);
    }

    #[test]
    fn checked_add_gives_the_sum_when_it_fits() {
        let sum = Money::from_centavos(1000).checked_add(Money::from_centavos(234));

        assert_eq!(sum, Some(Money::from_centavos(1234)));
    }

    #[test]
    fn checked_add_gives_nothing_when_the_sum_is_too_large() {
        let sum = Money::from_centavos(i64::MAX).checked_add(Money::from_centavos(1));

        assert_eq!(sum, None);
    }

    #[test]
    fn checked_add_gives_nothing_when_the_sum_is_too_small() {
        let sum = Money::from_centavos(i64::MIN).checked_add(Money::from_centavos(-1));

        assert_eq!(sum, None);
    }

    #[test]
    fn zero_is_zero_and_other_amounts_are_not() {
        assert!(Money::from_centavos(0).is_zero());
        assert!(!Money::from_centavos(1).is_zero());
        assert!(!Money::from_centavos(-1).is_zero());
    }
}
