//! Transactions, which move money between accounts.

use std::error::Error;
use std::fmt;

use crate::account::AccountId;
use crate::date::Date;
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
    /// There were fewer than two legs. A transaction needs a leg where money
    /// leaves and a leg where it enters, so one leg is never enough.
    TooFewLegs,

    /// A leg had an amount of zero. A leg that moves nothing is a mistake.
    ZeroLeg,

    /// A leg, or the sum of all the legs, was an amount too large or too
    /// negative to store.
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

/// Money moving between accounts on one day.
///
/// A transaction is a date and a list of legs that obeys the bookkeeping
/// rules. The only way to make one is [`Transaction::new`], which checks the
/// rules, and the legs cannot be changed afterwards. So any `Transaction`
/// that exists is valid, and code that receives one never has to check it
/// again.
///
/// # Example
///
/// Buying R$ 50,00 of groceries with the checking account:
///
/// ```
/// use budget_ledger::{AccountId, Date, Leg, Money, Transaction, TransactionError};
///
/// let today = Date::new(2026, 12, 5).unwrap();
/// let checking = AccountId::new(1);
/// let groceries = AccountId::new(2);
///
/// // R$ 50,00 leaves checking and enters groceries: the legs sum to zero.
/// let purchase = Transaction::new(today, vec![
///     Leg::new(checking, Money::from_centavos(-5000)),
///     Leg::new(groceries, Money::from_centavos(5000)),
/// ]);
/// assert!(purchase.is_ok());
///
/// // R$ 50,00 leaves checking but only R$ 40,00 arrives: refused.
/// let mistake = Transaction::new(today, vec![
///     Leg::new(checking, Money::from_centavos(-5000)),
///     Leg::new(groceries, Money::from_centavos(4000)),
/// ]);
/// let sum = Money::from_centavos(-1000);
/// assert_eq!(mistake, Err(TransactionError::DoesNotSumToZero { sum }));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    date: Date,
    legs: Vec<Leg>,
}

impl Transaction {
    /// Creates a transaction from the day it happened and its legs, if the
    /// legs obey the rules.
    ///
    /// The date needs no check here: a [`Date`] that exists is always a real
    /// day. The rules for the legs, checked in this order:
    ///
    /// 1. There are at least two legs.
    /// 2. No leg has an amount of zero.
    /// 3. No leg, and not the sum of all the legs, is too large or too
    ///    negative to store.
    /// 4. The legs sum to zero.
    ///
    /// The order of the legs never changes the answer.
    ///
    /// # Errors
    ///
    /// Returns the [`TransactionError`] of the first rule that is broken.
    pub fn new(date: Date, legs: Vec<Leg>) -> Result<Transaction, TransactionError> {
        if legs.len() < 2 {
            return Err(TransactionError::TooFewLegs);
        }

        if legs.iter().any(|leg| leg.amount.is_zero()) {
            return Err(TransactionError::ZeroLeg);
        }

        // The smallest `i64` has no positive opposite, so such a leg could
        // never be reversed. It is refused like any other amount that is too
        // large.
        if legs.iter().any(|leg| leg.amount.centavos() == i64::MIN) {
            return Err(TransactionError::AmountTooLarge);
        }

        // The legs are added as `i128`, a number type twice as wide as the
        // `i64` inside `Money`. The total can never be too large for it, so
        // the order of the legs cannot change the result.
        let total: i128 = legs
            .iter()
            .map(|leg| i128::from(leg.amount.centavos()))
            .sum();

        // Back to `i64`. This fails only when the true sum does not fit.
        let centavos = i64::try_from(total).map_err(|_| TransactionError::AmountTooLarge)?;
        let sum = Money::from_centavos(centavos);

        if !sum.is_zero() {
            return Err(TransactionError::DoesNotSumToZero { sum });
        }

        Ok(Transaction { date, legs })
    }

    /// Returns the day the transaction happened.
    pub fn date(&self) -> Date {
        self.date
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

    /// A date for the tests that are not about dates.
    fn day() -> Date {
        Date::new(2026, 12, 5).unwrap()
    }

    #[test]
    fn a_transaction_keeps_its_date() {
        let date = Date::new(2026, 11, 30).unwrap();

        let transaction = Transaction::new(date, vec![leg(1, -5000), leg(2, 5000)]).unwrap();

        assert_eq!(transaction.date(), date);
    }

    /// Builds a leg from plain numbers, to keep the tests short.
    fn leg(account: u128, centavos: i64) -> Leg {
        Leg::new(AccountId::new(account), Money::from_centavos(centavos))
    }

    #[test]
    fn accepts_two_legs_that_sum_to_zero() {
        let transaction = Transaction::new(day(), vec![leg(1, -5000), leg(2, 5000)]).unwrap();

        assert_eq!(transaction.legs(), [leg(1, -5000), leg(2, 5000)]);
    }

    #[test]
    fn accepts_a_split_across_three_accounts() {
        let result = Transaction::new(day(), vec![leg(1, -5000), leg(2, 3000), leg(3, 2000)]);

        assert!(result.is_ok());
    }

    #[test]
    fn accepts_the_same_account_in_every_leg() {
        let result = Transaction::new(day(), vec![leg(1, -5000), leg(1, 5000)]);

        assert!(result.is_ok());
    }

    #[test]
    fn refuses_no_legs() {
        let result = Transaction::new(day(), vec![]);

        assert_eq!(result, Err(TransactionError::TooFewLegs));
    }

    #[test]
    fn refuses_a_single_leg() {
        let result = Transaction::new(day(), vec![leg(1, 5000)]);

        assert_eq!(result, Err(TransactionError::TooFewLegs));
    }

    #[test]
    fn refuses_a_leg_of_zero_among_legs_that_balance() {
        let result = Transaction::new(day(), vec![leg(1, -5000), leg(2, 5000), leg(3, 0)]);

        assert_eq!(result, Err(TransactionError::ZeroLeg));
    }

    #[test]
    fn refuses_a_leg_of_zero() {
        let result = Transaction::new(day(), vec![leg(1, 0), leg(2, 0)]);

        assert_eq!(result, Err(TransactionError::ZeroLeg));
    }

    #[test]
    fn refuses_legs_that_do_not_sum_to_zero() {
        let result = Transaction::new(day(), vec![leg(1, -5000), leg(2, 4000)]);

        let sum = Money::from_centavos(-1000);
        assert_eq!(result, Err(TransactionError::DoesNotSumToZero { sum }));
    }

    #[test]
    fn accepts_huge_legs_that_sum_to_zero_in_any_order() {
        let grouped = Transaction::new(
            day(),
            vec![
                leg(1, i64::MAX),
                leg(2, i64::MAX),
                leg(3, -i64::MAX),
                leg(4, -i64::MAX),
            ],
        );
        let alternated = Transaction::new(
            day(),
            vec![
                leg(1, i64::MAX),
                leg(3, -i64::MAX),
                leg(2, i64::MAX),
                leg(4, -i64::MAX),
            ],
        );

        assert!(grouped.is_ok());
        assert!(alternated.is_ok());
    }

    #[test]
    fn refuses_a_sum_too_large_to_store() {
        let result = Transaction::new(day(), vec![leg(1, i64::MAX), leg(2, i64::MAX)]);

        assert_eq!(result, Err(TransactionError::AmountTooLarge));
    }

    #[test]
    fn refuses_a_sum_too_negative_to_store() {
        let result = Transaction::new(day(), vec![leg(1, -i64::MAX), leg(2, -i64::MAX)]);

        assert_eq!(result, Err(TransactionError::AmountTooLarge));
    }

    #[test]
    fn refuses_the_smallest_amount_in_a_leg() {
        let result = Transaction::new(day(), vec![leg(1, i64::MIN), leg(2, i64::MAX), leg(3, 1)]);

        assert_eq!(result, Err(TransactionError::AmountTooLarge));
    }

    #[test]
    fn refuses_the_smallest_amount_in_a_leg_before_the_sum() {
        let result = Transaction::new(day(), vec![leg(1, i64::MIN), leg(2, i64::MAX)]);

        assert_eq!(result, Err(TransactionError::AmountTooLarge));
    }

    #[test]
    fn reports_a_zero_leg_before_an_amount_too_large() {
        let result = Transaction::new(day(), vec![leg(1, i64::MAX), leg(2, i64::MAX), leg(3, 0)]);

        assert_eq!(result, Err(TransactionError::ZeroLeg));
    }

    #[test]
    fn reports_an_amount_too_large_before_the_sum() {
        let result = Transaction::new(day(), vec![leg(1, i64::MAX), leg(2, i64::MAX), leg(3, 5)]);

        assert_eq!(result, Err(TransactionError::AmountTooLarge));
    }

    #[test]
    fn reports_too_few_legs_before_a_zero_leg() {
        let result = Transaction::new(day(), vec![leg(1, 0)]);

        assert_eq!(result, Err(TransactionError::TooFewLegs));
    }

    #[test]
    fn reports_a_zero_leg_before_the_sum() {
        let result = Transaction::new(day(), vec![leg(1, 5000), leg(2, 0)]);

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
