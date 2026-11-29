//! Transactions, which move money between accounts.

use std::error::Error;
use std::fmt;

use crate::account::AccountId;
use crate::money::Money;

/// One side of a transaction: an amount of money and the account it moves
/// in or out of.
///
/// A positive amount means money enters the account. A negative amount
/// means money leaves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leg {
    account: AccountId,
    amount: Money,
}

impl Leg {
    /// Creates a leg.
    pub fn new(account: AccountId, amount: Money) -> Leg {
        Leg { account, amount }
    }

    /// Returns the account the money moves in or out of.
    pub fn account(self) -> AccountId {
        self.account
    }

    /// Returns the amount: positive when money enters the account, negative
    /// when it leaves.
    pub fn amount(self) -> Money {
        self.amount
    }
}

/// Why a list of legs was refused as a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionError {
    /// There were fewer than two legs. Money has to leave one account and
    /// enter another, so one leg is never enough.
    TooFewLegs,

    /// A leg had an amount of zero. A leg that moves nothing is a mistake.
    ZeroLeg,

    /// Adding the legs gave an amount too large to store.
    AmountTooLarge,

    /// The legs did not sum to zero, so money would appear or disappear.
    DoesNotSumToZero {
        /// What the legs summed to instead of zero.
        sum: Money,
    },
}

/// Turns the error into a sentence, for logs and for `to_string()`.
impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransactionError::TooFewLegs => {
                write!(f, "a transaction needs at least two legs")
            }
            TransactionError::ZeroLeg => {
                write!(f, "a leg cannot have an amount of zero")
            }
            TransactionError::AmountTooLarge => {
                write!(f, "the legs add up to an amount that is too large")
            }
            TransactionError::DoesNotSumToZero { sum } => {
                write!(f, "the legs sum to {} centavos, not zero", sum.centavos())
            }
        }
    }
}

/// Marks `TransactionError` as an error type, so it works with the rest of
/// Rust's error handling.
impl Error for TransactionError {}

/// Money moving between accounts.
///
/// A transaction is a list of legs that obeys the bookkeeping rules. The only
/// way to make one is [`Transaction::new`], which checks the rules, and the
/// legs cannot be changed afterwards. So any `Transaction` that exists is
/// valid, and code that receives one never has to check it again.
///
/// # Example
///
/// Buying R$ 50,00 of groceries with the checking account:
///
/// ```
/// use budget_ledger::{AccountId, Leg, Money, Transaction, TransactionError};
///
/// let checking = AccountId::new(1);
/// let groceries = AccountId::new(2);
///
/// // R$ 50,00 leaves checking and enters groceries: the legs sum to zero.
/// let purchase = Transaction::new(vec![
///     Leg::new(checking, Money::from_centavos(-5000)),
///     Leg::new(groceries, Money::from_centavos(5000)),
/// ]);
/// assert!(purchase.is_ok());
///
/// // R$ 50,00 leaves checking but only R$ 40,00 arrives: refused.
/// let mistake = Transaction::new(vec![
///     Leg::new(checking, Money::from_centavos(-5000)),
///     Leg::new(groceries, Money::from_centavos(4000)),
/// ]);
/// let sum = Money::from_centavos(-1000);
/// assert_eq!(mistake, Err(TransactionError::DoesNotSumToZero { sum }));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    legs: Vec<Leg>,
}

impl Transaction {
    /// Creates a transaction from its legs, if they obey the rules.
    ///
    /// The rules, checked in this order:
    ///
    /// 1. There are at least two legs.
    /// 2. No leg has an amount of zero.
    /// 3. The sum of the legs is not too large to store.
    /// 4. The legs sum to zero.
    ///
    /// # Errors
    ///
    /// Returns the [`TransactionError`] of the first rule that is broken.
    pub fn new(legs: Vec<Leg>) -> Result<Transaction, TransactionError> {
        if legs.len() < 2 {
            return Err(TransactionError::TooFewLegs);
        }

        if legs.iter().any(|leg| leg.amount.is_zero()) {
            return Err(TransactionError::ZeroLeg);
        }

        let mut sum = Money::from_centavos(0);
        for leg in &legs {
            sum = sum
                .checked_add(leg.amount)
                .ok_or(TransactionError::AmountTooLarge)?;
        }

        if !sum.is_zero() {
            return Err(TransactionError::DoesNotSumToZero { sum });
        }

        Ok(Transaction { legs })
    }

    /// Returns the legs, in the order they were given.
    pub fn legs(&self) -> &[Leg] {
        &self.legs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leg_keeps_its_account_and_amount() {
        let leg = Leg::new(AccountId::new(1), Money::from_centavos(-5000));

        assert_eq!(leg.account(), AccountId::new(1));
        assert_eq!(leg.amount(), Money::from_centavos(-5000));
    }

    /// Builds a leg from plain numbers, to keep the tests short.
    fn leg(account: u128, centavos: i64) -> Leg {
        Leg::new(AccountId::new(account), Money::from_centavos(centavos))
    }

    #[test]
    fn accepts_two_legs_that_sum_to_zero() {
        let transaction = Transaction::new(vec![leg(1, -5000), leg(2, 5000)]).unwrap();

        assert_eq!(transaction.legs(), [leg(1, -5000), leg(2, 5000)]);
    }

    #[test]
    fn accepts_a_split_across_three_accounts() {
        let result = Transaction::new(vec![leg(1, -5000), leg(2, 3000), leg(3, 2000)]);

        assert!(result.is_ok());
    }

    #[test]
    fn accepts_the_same_account_in_every_leg() {
        let result = Transaction::new(vec![leg(1, -5000), leg(1, 5000)]);

        assert!(result.is_ok());
    }

    #[test]
    fn refuses_no_legs() {
        let result = Transaction::new(vec![]);

        assert_eq!(result, Err(TransactionError::TooFewLegs));
    }

    #[test]
    fn refuses_a_single_leg() {
        let result = Transaction::new(vec![leg(1, 5000)]);

        assert_eq!(result, Err(TransactionError::TooFewLegs));
    }

    #[test]
    fn refuses_a_leg_of_zero() {
        let result = Transaction::new(vec![leg(1, 0), leg(2, 0)]);

        assert_eq!(result, Err(TransactionError::ZeroLeg));
    }

    #[test]
    fn refuses_legs_that_do_not_sum_to_zero() {
        let result = Transaction::new(vec![leg(1, -5000), leg(2, 4000)]);

        let sum = Money::from_centavos(-1000);
        assert_eq!(result, Err(TransactionError::DoesNotSumToZero { sum }));
    }

    #[test]
    fn refuses_a_sum_that_overflows_on_the_way_to_zero() {
        let result = Transaction::new(vec![
            leg(1, i64::MAX),
            leg(2, i64::MAX),
            leg(3, -i64::MAX),
            leg(4, -i64::MAX),
        ]);

        assert_eq!(result, Err(TransactionError::AmountTooLarge));
    }

    #[test]
    fn refuses_the_smallest_amount_without_stopping() {
        let result = Transaction::new(vec![leg(1, i64::MIN), leg(2, i64::MAX)]);

        let sum = Money::from_centavos(-1);
        assert_eq!(result, Err(TransactionError::DoesNotSumToZero { sum }));
    }

    #[test]
    fn reports_too_few_legs_before_a_zero_leg() {
        let result = Transaction::new(vec![leg(1, 0)]);

        assert_eq!(result, Err(TransactionError::TooFewLegs));
    }

    #[test]
    fn reports_a_zero_leg_before_the_sum() {
        let result = Transaction::new(vec![leg(1, 5000), leg(2, 0)]);

        assert_eq!(result, Err(TransactionError::ZeroLeg));
    }

    #[test]
    fn error_messages_say_which_rule_broke() {
        let sum = Money::from_centavos(-1000);

        assert_eq!(
            TransactionError::TooFewLegs.to_string(),
            "a transaction needs at least two legs"
        );
        assert_eq!(
            TransactionError::ZeroLeg.to_string(),
            "a leg cannot have an amount of zero"
        );
        assert_eq!(
            TransactionError::AmountTooLarge.to_string(),
            "the legs add up to an amount that is too large"
        );
        assert_eq!(
            TransactionError::DoesNotSumToZero { sum }.to_string(),
            "the legs sum to -1000 centavos, not zero"
        );
    }
}
