//! Balances: how much an account holds, worked out from transactions.

use std::error::Error;
use std::fmt;

use crate::account::AccountId;
use crate::money::Money;
use crate::transaction::Transaction;

/// Why a balance could not be worked out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalanceError {
    /// The balance was an amount too large or too negative to store.
    AmountTooLarge,
}

/// Turns the error into a sentence, for logs and for `to_string()`.
impl fmt::Display for BalanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BalanceError::AmountTooLarge => {
                write!(f, "the balance is an amount that is too large")
            }
        }
    }
}

/// Marks `BalanceError` as an error type, so it works with the rest of
/// Rust's error handling.
impl Error for BalanceError {}

/// Works out the balance of one account from a list of transactions.
///
/// The balance is the sum of every leg, in every transaction given, that
/// belongs to the account. Legs of other accounts are ignored. An account
/// that appears in no transaction has a balance of zero.
///
/// The account is given by its [`AccountId`], because that is what a leg
/// holds. The account's kind plays no part in the sum; it only says how to
/// read the result.
///
/// The dates of the transactions play no part: every transaction given is
/// counted.
///
/// Nothing is remembered between calls: the balance is worked out from the
/// transactions each time. The order of the transactions never changes the
/// answer.
///
/// # Errors
///
/// Returns [`BalanceError::AmountTooLarge`] if the balance does not fit in
/// [`Money`].
///
/// # Example
///
/// A salary of R$ 3.000,00 arrives in the checking account, then R$ 50,00
/// of groceries is paid from it:
///
/// ```
/// use budget_ledger::{balance, AccountId, Date, Leg, Money, Transaction};
///
/// let checking = AccountId::new(1);
/// let groceries = AccountId::new(2);
/// let salary = AccountId::new(3);
///
/// let transactions = vec![
///     Transaction::new(Date::new(2026, 12, 5).unwrap(), vec![
///         Leg::new(salary, Money::from_centavos(-300000)),
///         Leg::new(checking, Money::from_centavos(300000)),
///     ])
///     .unwrap(),
///     Transaction::new(Date::new(2026, 12, 6).unwrap(), vec![
///         Leg::new(checking, Money::from_centavos(-5000)),
///         Leg::new(groceries, Money::from_centavos(5000)),
///     ])
///     .unwrap(),
/// ];
///
/// // R$ 3.000,00 came in and R$ 50,00 went out: R$ 2.950,00 is left.
/// assert_eq!(balance(checking, &transactions), Ok(Money::from_centavos(295000)));
/// ```
pub fn balance(account: AccountId, transactions: &[Transaction]) -> Result<Money, BalanceError> {
    // The legs are added as `i128`, a number type twice as wide as the `i64`
    // inside `Money`, so the total cannot overflow on the way and the order
    // of the transactions cannot change the result.
    let total: i128 = transactions
        .iter()
        .flat_map(|transaction| transaction.legs())
        .filter(|leg| leg.account() == account)
        .map(|leg| i128::from(leg.amount().centavos()))
        .sum();

    // Back to `i64`. This fails only when the true balance does not fit.
    let centavos = i64::try_from(total).map_err(|_| BalanceError::AmountTooLarge)?;

    // The smallest `i64` has no positive opposite. A transaction refuses it
    // in a leg for that reason, and a balance refuses it too.
    if centavos == i64::MIN {
        return Err(BalanceError::AmountTooLarge);
    }

    Ok(Money::from_centavos(centavos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;
    use crate::transaction::Leg;

    const MAX: i64 = i64::MAX;

    /// Builds a transaction from plain numbers, to keep the tests short.
    fn transaction(legs: &[(u128, i64)]) -> Transaction {
        let legs = legs
            .iter()
            .map(|&(account, centavos)| {
                Leg::new(AccountId::new(account), Money::from_centavos(centavos))
            })
            .collect();
        Transaction::new(Date::new(2026, 12, 5).unwrap(), legs).unwrap()
    }

    /// A salary of R$ 3.000,00 arrives in checking (1) from salary (3), then
    /// R$ 50,00 of groceries (2) is paid from checking.
    fn salary_then_groceries() -> Vec<Transaction> {
        vec![
            transaction(&[(3, -300000), (1, 300000)]),
            transaction(&[(1, -5000), (2, 5000)]),
        ]
    }

    #[test]
    fn no_transactions_gives_zero() {
        let result = balance(AccountId::new(1), &[]);

        assert_eq!(result, Ok(Money::from_centavos(0)));
    }

    #[test]
    fn an_account_in_no_transaction_has_zero() {
        let transactions = [transaction(&[(1, -5000), (2, 5000)])];

        let result = balance(AccountId::new(3), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(0)));
    }

    #[test]
    fn adds_the_legs_of_the_account_across_transactions() {
        let result = balance(AccountId::new(1), &salary_then_groceries());

        assert_eq!(result, Ok(Money::from_centavos(295000)));
    }

    #[test]
    fn ignores_the_legs_of_other_accounts() {
        let result = balance(AccountId::new(2), &salary_then_groceries());

        assert_eq!(result, Ok(Money::from_centavos(5000)));
    }

    #[test]
    fn a_balance_can_be_negative() {
        let result = balance(AccountId::new(3), &salary_then_groceries());

        assert_eq!(result, Ok(Money::from_centavos(-300000)));
    }

    #[test]
    fn counts_every_leg_of_the_account_in_one_transaction() {
        let transactions = [transaction(&[(1, -3000), (1, -2000), (2, 5000)])];

        let result = balance(AccountId::new(1), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(-5000)));
    }

    #[test]
    fn the_order_of_the_transactions_does_not_matter() {
        let transactions = [
            transaction(&[(1, MAX), (2, -MAX)]),
            transaction(&[(1, MAX), (2, -MAX)]),
            transaction(&[(1, -MAX), (2, MAX)]),
        ];

        let result = balance(AccountId::new(1), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(MAX)));
    }

    #[test]
    fn refuses_a_balance_too_large_to_store() {
        let transactions = [
            transaction(&[(1, MAX), (2, -MAX)]),
            transaction(&[(1, MAX), (2, -MAX)]),
        ];

        let result = balance(AccountId::new(1), &transactions);

        assert_eq!(result, Err(BalanceError::AmountTooLarge));
    }

    #[test]
    fn refuses_a_balance_too_negative_to_store() {
        let transactions = [
            transaction(&[(1, MAX), (2, -MAX)]),
            transaction(&[(1, MAX), (2, -MAX)]),
        ];

        let result = balance(AccountId::new(2), &transactions);

        assert_eq!(result, Err(BalanceError::AmountTooLarge));
    }

    #[test]
    fn refuses_a_balance_of_the_smallest_amount() {
        let transactions = [
            transaction(&[(1, -MAX), (2, MAX)]),
            transaction(&[(1, -1), (2, 1)]),
        ];

        let result = balance(AccountId::new(1), &transactions);

        assert_eq!(result, Err(BalanceError::AmountTooLarge));
    }

    #[test]
    fn the_error_message_says_what_went_wrong() {
        assert_eq!(
            BalanceError::AmountTooLarge.to_string(),
            "the balance is an amount that is too large"
        );
    }
}
