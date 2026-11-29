//! Envelope budgeting: assigning money to categories month by month.
//!
//! A category (an "envelope") is an expense account. Money is put into it
//! with an [`Assignment`] and taken out of it by spending, which is any
//! transaction leg on that account.
//!
//! Nothing here keeps a running number. Every answer is added up from the
//! assignments and the transactions each time, from the beginning up to the
//! month asked about. That is how leftovers and overspending carry over: a
//! month's answer already contains every month before it.

use std::error::Error;
use std::fmt;

use crate::account::{Account, AccountId, AccountKind};
use crate::date::Month;
use crate::money::Money;
use crate::transaction::Transaction;

/// Why an assignment was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentError {
    /// The account was not an expense account. Only expense accounts are
    /// envelopes.
    NotAnExpenseAccount,

    /// The amount was zero. An assignment that moves nothing is a mistake.
    ZeroAmount,

    /// The amount was the smallest number the library can hold. It has no
    /// positive opposite, so the assignment could never be undone.
    AmountTooLarge,
}

/// Turns the error into a sentence, for logs and for `to_string()`.
impl fmt::Display for AssignmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AssignmentError::NotAnExpenseAccount => {
                write!(f, "money can only be assigned to an expense account")
            }
            AssignmentError::ZeroAmount => {
                write!(f, "an assignment cannot have an amount of zero")
            }
            AssignmentError::AmountTooLarge => {
                write!(f, "the assigned amount is too large")
            }
        }
    }
}

/// Marks `AssignmentError` as an error type, so it works with the rest of
/// Rust's error handling.
impl Error for AssignmentError {}

/// Money put into one category for one month.
///
/// A positive amount puts money into the envelope. A negative amount takes
/// it back out. Moving money from one envelope to another is two
/// assignments in the same month: a negative one and a positive one.
///
/// The only way to make one is [`Assignment::new`], which checks the rules,
/// so any `Assignment` that exists is valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assignment {
    category: AccountId,
    month: Month,
    amount: Money,
}

impl Assignment {
    /// Creates an assignment, if it obeys the rules.
    ///
    /// The rules, checked in this order:
    ///
    /// 1. The account is an expense account.
    /// 2. The amount is not zero.
    /// 3. The amount is not too negative to store.
    ///
    /// # Errors
    ///
    /// Returns the [`AssignmentError`] of the first rule that is broken.
    pub fn new(
        account: Account,
        month: Month,
        amount: Money,
    ) -> Result<Assignment, AssignmentError> {
        if account.kind() != AccountKind::Expense {
            return Err(AssignmentError::NotAnExpenseAccount);
        }

        if amount.is_zero() {
            return Err(AssignmentError::ZeroAmount);
        }

        // The smallest `i64` has no positive opposite, so such an assignment
        // could never be undone. A transaction refuses it in a leg for the
        // same reason.
        if amount.centavos() == i64::MIN {
            return Err(AssignmentError::AmountTooLarge);
        }

        Ok(Assignment {
            category: account.id(),
            month,
            amount,
        })
    }

    /// Returns the category the money was assigned to: the identifier of an
    /// expense account.
    pub fn category(self) -> AccountId {
        self.category
    }

    /// Returns the month the money was assigned in.
    pub fn month(self) -> Month {
        self.month
    }

    /// Returns the amount: positive when money goes into the envelope,
    /// negative when it is taken back out.
    pub fn amount(self) -> Money {
        self.amount
    }
}

/// Why a budget amount could not be worked out.
///
/// [`spent`] and [`available`] only ever return `AmountTooLarge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetError {
    /// The amount was too large or too negative to store.
    AmountTooLarge,

    /// A leg or an assignment named an account that was not in the list of
    /// accounts given to [`ready_to_assign`]. Without the account's kind the
    /// function cannot tell whether the money is income, so it refuses to
    /// answer with a number that might be wrong.
    UnknownAccount {
        /// The account that was not in the list.
        account: AccountId,
    },
}

/// Turns the error into a sentence, for logs and for `to_string()`.
impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetError::AmountTooLarge => {
                write!(f, "the budget amount is too large")
            }
            BudgetError::UnknownAccount { account } => {
                write!(
                    f,
                    "account {} is not in the list of accounts",
                    account.value()
                )
            }
        }
    }
}

/// Marks `BudgetError` as an error type, so it works with the rest of Rust's
/// error handling.
impl Error for BudgetError {}

/// Turns a total into `Money`, if it fits.
///
/// The functions below add amounts as `i128`, a number type twice as wide as
/// the `i64` inside `Money`, so a total cannot overflow on the way and the
/// order of what is added cannot change the result. This is the way back.
fn to_money(total: i128) -> Result<Money, BudgetError> {
    // This fails only when the true total does not fit in an `i64`.
    let centavos = i64::try_from(total).map_err(|_| BudgetError::AmountTooLarge)?;

    // The smallest `i64` has no positive opposite. A transaction refuses it
    // in a leg for that reason, and a budget amount refuses it too.
    if centavos == i64::MIN {
        return Err(BudgetError::AmountTooLarge);
    }

    Ok(Money::from_centavos(centavos))
}

/// Works out how much was spent in a category during one month.
///
/// It is the sum of the category's legs in the transactions dated in that
/// month. A purchase is a positive leg and adds to it. A refund is a
/// negative leg and subtracts from it, so the result can be negative.
///
/// Transactions of other months and legs of other accounts are ignored.
///
/// The function does not check that the category is an expense account. It
/// adds the legs of whatever account it is given.
///
/// # Errors
///
/// Returns [`BudgetError::AmountTooLarge`] if the amount does not fit in
/// [`Money`].
pub fn spent(
    category: AccountId,
    month: Month,
    transactions: &[Transaction],
) -> Result<Money, BudgetError> {
    // Keep the transactions of the month, look at each of their legs, keep
    // the legs of the category and add their amounts.
    let total: i128 = transactions
        .iter()
        .filter(|transaction| transaction.date().month() == month)
        .flat_map(|transaction| transaction.legs())
        .filter(|leg| leg.account() == category)
        .map(|leg| i128::from(leg.amount().centavos()))
        .sum();

    to_money(total)
}

/// Works out how much is left in a category at the end of a month.
///
/// It is everything assigned to the category in that month or earlier,
/// minus everything spent in it in that month or earlier. So what was left
/// over in earlier months is still there, and what was overspent is still
/// owed: a negative result means the category is overspent, and that
/// negative amount carries into the next month.
///
/// Assignments and transactions of later months are ignored.
///
/// The function does not check that the category is an expense account. An
/// [`Assignment`] can only be made for one, so for any other account the
/// result is just the account's legs with the sign turned around.
///
/// # Errors
///
/// Returns [`BudgetError::AmountTooLarge`] if the amount does not fit in
/// [`Money`].
///
/// # Example
///
/// R$ 600,00 is assigned to groceries in November and again in December.
/// R$ 700,00 is spent in November and nothing in December:
///
/// ```
/// use budget_ledger::{
///     available, Account, AccountId, AccountKind, Assignment, Date, Leg, Money, Month,
///     Transaction,
/// };
///
/// let checking = AccountId::new(1);
/// let groceries = Account::new(AccountId::new(2), AccountKind::Expense);
/// let november = Month::new(2026, 11).unwrap();
/// let december = Month::new(2026, 12).unwrap();
///
/// let assignments = vec![
///     Assignment::new(groceries, november, Money::from_centavos(60000)).unwrap(),
///     Assignment::new(groceries, december, Money::from_centavos(60000)).unwrap(),
/// ];
/// let transactions = vec![
///     Transaction::new(Date::new(2026, 11, 14).unwrap(), vec![
///         Leg::new(checking, Money::from_centavos(-70000)),
///         Leg::new(groceries.id(), Money::from_centavos(70000)),
///     ])
///     .unwrap(),
/// ];
///
/// // November is overspent by R$ 100,00.
/// let left = available(groceries.id(), november, &assignments, &transactions);
/// assert_eq!(left, Ok(Money::from_centavos(-10000)));
///
/// // December starts R$ 100,00 short, so R$ 500,00 of its R$ 600,00 is left.
/// let left = available(groceries.id(), december, &assignments, &transactions);
/// assert_eq!(left, Ok(Money::from_centavos(50000)));
/// ```
pub fn available(
    category: AccountId,
    month: Month,
    assignments: &[Assignment],
    transactions: &[Transaction],
) -> Result<Money, BudgetError> {
    let assigned: i128 = assignments
        .iter()
        .filter(|assignment| assignment.category == category)
        .filter(|assignment| assignment.month <= month)
        .map(|assignment| i128::from(assignment.amount.centavos()))
        .sum();

    // Like `spent`, but from the beginning up to and including the month.
    let spent: i128 = transactions
        .iter()
        .filter(|transaction| transaction.date().month() <= month)
        .flat_map(|transaction| transaction.legs())
        .filter(|leg| leg.account() == category)
        .map(|leg| i128::from(leg.amount().centavos()))
        .sum();

    to_money(assigned - spent)
}

/// Says whether an account is in the list.
fn is_listed(account: AccountId, accounts: &[Account]) -> bool {
    accounts.iter().any(|listed| listed.id() == account)
}

/// Says whether an account is one that money comes in from: an income
/// account or an equity account in the list.
///
/// The answer is yes or no, so an account that is listed twice still counts
/// once. If an account is listed with two different kinds, it counts when
/// any of its listings says income or equity.
fn brings_money_in(account: AccountId, accounts: &[Account]) -> bool {
    accounts.iter().any(|listed| {
        listed.id() == account && matches!(listed.kind(), AccountKind::Income | AccountKind::Equity)
    })
}

/// Works out how much money has come in and is still waiting to be given to
/// an envelope, as of a month.
///
/// Money that has come in is the legs of income accounts (a salary) and of
/// equity accounts (opening balances: what the user already had, or owed,
/// when they started), in transactions dated in that month or earlier. From
/// that, every assignment is subtracted, including the assignments of later
/// months.
///
/// Later assignments count because that money is already spoken for. If a
/// December salary is assigned to January's rent, December must not show it
/// as free, or it would be assigned a second time.
///
/// A result of zero means every real has been given a job. A negative
/// result means more was assigned than came in.
///
/// The list of accounts tells the function which accounts are income and
/// equity, so it must hold every account that the transactions and the
/// assignments name. An account listed more than once counts once. If it is
/// listed with different kinds, it counts when any listing says income or
/// equity.
///
/// Transactions of later months are ignored: income counts from the month
/// it arrives.
///
/// # Errors
///
/// Returns [`BudgetError::UnknownAccount`] if a leg of any transaction given,
/// or any assignment given, names an account that is not in the list. This
/// is checked first, and for later months too.
///
/// Returns [`BudgetError::AmountTooLarge`] if the amount does not fit in
/// [`Money`].
///
/// # Example
///
/// A salary of R$ 3.000,00 arrives in December and R$ 600,00 of it is
/// assigned to groceries:
///
/// ```
/// use budget_ledger::{
///     ready_to_assign, Account, AccountId, AccountKind, Assignment, Date, Leg, Money, Month,
///     Transaction,
/// };
///
/// let checking = Account::new(AccountId::new(1), AccountKind::Asset);
/// let groceries = Account::new(AccountId::new(2), AccountKind::Expense);
/// let salary = Account::new(AccountId::new(3), AccountKind::Income);
/// let accounts = [checking, groceries, salary];
/// let december = Month::new(2026, 12).unwrap();
///
/// let transactions = vec![
///     Transaction::new(Date::new(2026, 12, 5).unwrap(), vec![
///         Leg::new(salary.id(), Money::from_centavos(-300000)),
///         Leg::new(checking.id(), Money::from_centavos(300000)),
///     ])
///     .unwrap(),
/// ];
/// let assignments = vec![
///     Assignment::new(groceries, december, Money::from_centavos(60000)).unwrap(),
/// ];
///
/// // R$ 2.400,00 still has no job.
/// let waiting = ready_to_assign(december, &accounts, &assignments, &transactions);
/// assert_eq!(waiting, Ok(Money::from_centavos(240000)));
/// ```
pub fn ready_to_assign(
    month: Month,
    accounts: &[Account],
    assignments: &[Assignment],
    transactions: &[Transaction],
) -> Result<Money, BudgetError> {
    // Every account must be known before anything is added. `find` returns
    // the first leg whose account is missing, if there is one, and `if let`
    // runs its block only in that case.
    let unknown_leg = transactions
        .iter()
        .flat_map(|transaction| transaction.legs())
        .find(|leg| !is_listed(leg.account(), accounts));
    if let Some(leg) = unknown_leg {
        let account = leg.account();
        return Err(BudgetError::UnknownAccount { account });
    }

    let unknown_assignment = assignments
        .iter()
        .find(|assignment| !is_listed(assignment.category, accounts));
    if let Some(assignment) = unknown_assignment {
        let account = assignment.category;
        return Err(BudgetError::UnknownAccount { account });
    }

    // Legs of income and equity accounts are negative when money enters the
    // user's accounts (it leaves the salary account to enter checking), so
    // this total is negative when money has come in.
    let income_legs: i128 = transactions
        .iter()
        .filter(|transaction| transaction.date().month() <= month)
        .flat_map(|transaction| transaction.legs())
        .filter(|leg| brings_money_in(leg.account(), accounts))
        .map(|leg| i128::from(leg.amount().centavos()))
        .sum();

    // Every assignment counts, whatever its month.
    let assigned: i128 = assignments
        .iter()
        .map(|assignment| i128::from(assignment.amount.centavos()))
        .sum();

    // `-income_legs` turns the sign around: money that came in, as a
    // positive amount.
    to_money(-income_legs - assigned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;
    use crate::transaction::Leg;

    const MAX: i64 = i64::MAX;

    /// The accounts of the tests: checking is 1, groceries is 2, rent is 4.
    const CHECKING: u128 = 1;
    const GROCERIES: u128 = 2;
    const RENT: u128 = 4;

    fn id(account: u128) -> AccountId {
        AccountId::new(account)
    }

    fn month(year: u16, number: u8) -> Month {
        Month::new(year, number).unwrap()
    }

    /// Builds a transaction from plain numbers, to keep the tests short.
    fn transaction(year: u16, month: u8, day: u8, legs: &[(u128, i64)]) -> Transaction {
        let legs = legs
            .iter()
            .map(|&(account, centavos)| Leg::new(id(account), Money::from_centavos(centavos)))
            .collect();
        Transaction::new(Date::new(year, month, day).unwrap(), legs).unwrap()
    }

    /// Money leaves checking and enters an expense account.
    fn purchase(year: u16, month: u8, day: u8, category: u128, centavos: i64) -> Transaction {
        transaction(
            year,
            month,
            day,
            &[(CHECKING, -centavos), (category, centavos)],
        )
    }

    /// Assigns money to an expense account.
    fn assign(category: u128, year: u16, number: u8, centavos: i64) -> Assignment {
        let account = Account::new(id(category), AccountKind::Expense);
        Assignment::new(account, month(year, number), Money::from_centavos(centavos)).unwrap()
    }

    // Assignment

    #[test]
    fn an_assignment_keeps_its_category_month_and_amount() {
        let groceries = Account::new(id(GROCERIES), AccountKind::Expense);

        let assignment =
            Assignment::new(groceries, month(2026, 12), Money::from_centavos(60000)).unwrap();

        assert_eq!(assignment.category(), id(GROCERIES));
        assert_eq!(assignment.month(), month(2026, 12));
        assert_eq!(assignment.amount(), Money::from_centavos(60000));
    }

    #[test]
    fn accepts_a_negative_assignment() {
        let groceries = Account::new(id(GROCERIES), AccountKind::Expense);

        let result = Assignment::new(groceries, month(2026, 12), Money::from_centavos(-10000));

        assert!(result.is_ok());
    }

    #[test]
    fn refuses_an_assignment_to_an_account_that_is_not_an_expense() {
        let kinds = [
            AccountKind::Asset,
            AccountKind::Liability,
            AccountKind::Income,
            AccountKind::Equity,
        ];

        for kind in kinds {
            let account = Account::new(id(CHECKING), kind);

            let result = Assignment::new(account, month(2026, 12), Money::from_centavos(60000));

            assert_eq!(result, Err(AssignmentError::NotAnExpenseAccount));
        }
    }

    #[test]
    fn refuses_an_assignment_of_zero() {
        let groceries = Account::new(id(GROCERIES), AccountKind::Expense);

        let result = Assignment::new(groceries, month(2026, 12), Money::from_centavos(0));

        assert_eq!(result, Err(AssignmentError::ZeroAmount));
    }

    #[test]
    fn refuses_an_assignment_of_the_smallest_amount() {
        let groceries = Account::new(id(GROCERIES), AccountKind::Expense);

        let result = Assignment::new(groceries, month(2026, 12), Money::from_centavos(i64::MIN));

        assert_eq!(result, Err(AssignmentError::AmountTooLarge));
    }

    #[test]
    fn reports_the_wrong_kind_of_account_before_the_amount() {
        let checking = Account::new(id(CHECKING), AccountKind::Asset);

        let zero = Assignment::new(checking, month(2026, 12), Money::from_centavos(0));
        let smallest = Assignment::new(checking, month(2026, 12), Money::from_centavos(i64::MIN));

        assert_eq!(zero, Err(AssignmentError::NotAnExpenseAccount));
        assert_eq!(smallest, Err(AssignmentError::NotAnExpenseAccount));
    }

    // spent

    #[test]
    fn nothing_spent_gives_zero() {
        let result = spent(id(GROCERIES), month(2026, 12), &[]);

        assert_eq!(result, Ok(Money::from_centavos(0)));
    }

    #[test]
    fn spent_adds_the_purchases_of_the_month() {
        let transactions = [
            purchase(2026, 12, 1, GROCERIES, 5000),
            purchase(2026, 12, 31, GROCERIES, 7000),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(12000)));
    }

    #[test]
    fn spent_ignores_other_months() {
        let transactions = [
            purchase(2026, 11, 30, GROCERIES, 1000),
            purchase(2026, 12, 15, GROCERIES, 5000),
            purchase(2027, 1, 1, GROCERIES, 2000),
            purchase(2025, 12, 15, GROCERIES, 4000),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(5000)));
    }

    #[test]
    fn spent_ignores_other_categories() {
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, 5000),
            purchase(2026, 12, 5, RENT, 150000),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(5000)));
    }

    #[test]
    fn a_refund_lowers_what_was_spent() {
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, 5000),
            purchase(2026, 12, 9, GROCERIES, -2000),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(3000)));
    }

    #[test]
    fn spent_refuses_an_amount_too_large_to_store() {
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, MAX),
            purchase(2026, 12, 6, GROCERIES, MAX),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    #[test]
    fn spent_refuses_the_smallest_amount() {
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, -MAX),
            purchase(2026, 12, 6, GROCERIES, -1),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    // available

    /// The table in the design: R$ 600,00 assigned to groceries in October,
    /// November and December 2026; R$ 550,00 spent in October and R$ 700,00
    /// in November.
    fn three_months_of_groceries() -> (Vec<Assignment>, Vec<Transaction>) {
        let assignments = vec![
            assign(GROCERIES, 2026, 10, 60000),
            assign(GROCERIES, 2026, 11, 60000),
            assign(GROCERIES, 2026, 12, 60000),
        ];
        let transactions = vec![
            purchase(2026, 10, 8, GROCERIES, 55000),
            purchase(2026, 11, 8, GROCERIES, 70000),
        ];
        (assignments, transactions)
    }

    #[test]
    fn nothing_assigned_and_nothing_spent_gives_zero() {
        let result = available(id(GROCERIES), month(2026, 12), &[], &[]);

        assert_eq!(result, Ok(Money::from_centavos(0)));
    }

    #[test]
    fn available_is_what_was_assigned_minus_what_was_spent() {
        let (assignments, transactions) = three_months_of_groceries();

        let result = available(id(GROCERIES), month(2026, 10), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(5000)));
    }

    #[test]
    fn overspending_gives_a_negative_amount() {
        let (assignments, transactions) = three_months_of_groceries();

        let result = available(id(GROCERIES), month(2026, 11), &assignments, &transactions);

        // 50,00 left from October + 600,00 - 700,00.
        assert_eq!(result, Ok(Money::from_centavos(-5000)));
    }

    #[test]
    fn overspending_carries_into_the_next_month() {
        let (assignments, transactions) = three_months_of_groceries();

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &transactions);

        // 50,00 short from November + 600,00.
        assert_eq!(result, Ok(Money::from_centavos(55000)));
    }

    #[test]
    fn a_leftover_carries_into_the_next_year() {
        let assignments = [assign(GROCERIES, 2026, 12, 60000)];
        let transactions = [purchase(2026, 12, 20, GROCERIES, 45000)];

        let result = available(id(GROCERIES), month(2027, 1), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(15000)));
    }

    #[test]
    fn available_ignores_later_months() {
        let assignments = [
            assign(GROCERIES, 2026, 12, 60000),
            assign(GROCERIES, 2027, 1, 60000),
        ];
        let transactions = [
            purchase(2026, 12, 20, GROCERIES, 10000),
            purchase(2027, 1, 3, GROCERIES, 20000),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(50000)));
    }

    #[test]
    fn available_ignores_other_categories() {
        let assignments = [
            assign(GROCERIES, 2026, 12, 60000),
            assign(RENT, 2026, 12, 150000),
        ];
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, 10000),
            purchase(2026, 12, 5, RENT, 150000),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(50000)));
    }

    #[test]
    fn a_negative_assignment_takes_money_out_of_the_envelope() {
        let assignments = [
            assign(GROCERIES, 2026, 12, 60000),
            assign(GROCERIES, 2026, 12, -10000),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &[]);

        assert_eq!(result, Ok(Money::from_centavos(50000)));
    }

    #[test]
    fn a_refund_raises_what_is_available() {
        let assignments = [assign(GROCERIES, 2026, 12, 60000)];
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, 5000),
            purchase(2026, 12, 9, GROCERIES, -2000),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(57000)));
    }

    #[test]
    fn the_order_of_the_assignments_does_not_matter() {
        let assignments = [
            assign(GROCERIES, 2026, 12, MAX),
            assign(GROCERIES, 2026, 12, MAX),
            assign(GROCERIES, 2026, 12, -MAX),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &[]);

        assert_eq!(result, Ok(Money::from_centavos(MAX)));
    }

    #[test]
    fn available_refuses_an_amount_too_large_to_store() {
        let assignments = [
            assign(GROCERIES, 2026, 12, MAX),
            assign(GROCERIES, 2026, 12, MAX),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &[]);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    #[test]
    fn available_refuses_an_amount_too_negative_to_store() {
        let transactions = [
            purchase(2026, 12, 5, GROCERIES, MAX),
            purchase(2026, 12, 6, GROCERIES, MAX),
        ];

        let result = available(id(GROCERIES), month(2026, 12), &[], &transactions);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    #[test]
    fn available_refuses_the_smallest_amount() {
        let assignments = [assign(GROCERIES, 2026, 12, -MAX)];
        let transactions = [purchase(2026, 12, 5, GROCERIES, 1)];

        let result = available(id(GROCERIES), month(2026, 12), &assignments, &transactions);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    // ready_to_assign

    /// More accounts of the tests: salary is 3, opening balances is 5, the
    /// credit card is 6 and savings is 7.
    const SALARY: u128 = 3;
    const OPENING: u128 = 5;
    const CARD: u128 = 6;
    const SAVINGS: u128 = 7;

    fn accounts() -> Vec<Account> {
        vec![
            Account::new(id(CHECKING), AccountKind::Asset),
            Account::new(id(GROCERIES), AccountKind::Expense),
            Account::new(id(SALARY), AccountKind::Income),
            Account::new(id(RENT), AccountKind::Expense),
            Account::new(id(OPENING), AccountKind::Equity),
            Account::new(id(CARD), AccountKind::Liability),
            Account::new(id(SAVINGS), AccountKind::Asset),
        ]
    }

    /// Money leaves the salary account and enters checking.
    fn salary(year: u16, month: u8, day: u8, centavos: i64) -> Transaction {
        transaction(
            year,
            month,
            day,
            &[(SALARY, -centavos), (CHECKING, centavos)],
        )
    }

    #[test]
    fn nothing_at_all_leaves_nothing_to_assign() {
        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &[]);

        assert_eq!(result, Ok(Money::from_centavos(0)));
    }

    #[test]
    fn income_is_ready_to_assign() {
        let transactions = [salary(2026, 12, 5, 300000)];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(300000)));
    }

    #[test]
    fn an_assignment_uses_up_what_is_ready() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [assign(GROCERIES, 2026, 12, 60000)];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(240000)));
    }

    #[test]
    fn assigning_everything_leaves_zero() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [
            assign(GROCERIES, 2026, 12, 150000),
            assign(RENT, 2026, 12, 150000),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(0)));
    }

    #[test]
    fn assigning_more_than_came_in_gives_a_negative_amount() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [assign(GROCERIES, 2026, 12, 350000)];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(-50000)));
    }

    #[test]
    fn taking_money_out_of_an_envelope_makes_it_ready_again() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [
            assign(GROCERIES, 2026, 12, 60000),
            assign(GROCERIES, 2026, 12, -10000),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(250000)));
    }

    #[test]
    fn an_opening_balance_is_ready_to_assign() {
        let transactions = [transaction(
            2026,
            12,
            1,
            &[(OPENING, -200000), (CHECKING, 200000)],
        )];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(200000)));
    }

    #[test]
    fn an_opening_debt_lowers_what_is_ready() {
        let transactions = [
            transaction(2026, 12, 1, &[(OPENING, -200000), (CHECKING, 200000)]),
            transaction(2026, 12, 1, &[(CARD, -80000), (OPENING, 80000)]),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(120000)));
    }

    #[test]
    fn what_was_not_assigned_carries_into_the_next_year() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [assign(GROCERIES, 2026, 12, 60000)];

        let result = ready_to_assign(month(2027, 1), &accounts(), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(240000)));
    }

    #[test]
    fn income_of_a_later_month_is_not_ready_yet() {
        let transactions = [salary(2026, 12, 5, 300000), salary(2027, 1, 5, 300000)];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(300000)));
    }

    #[test]
    fn an_assignment_of_a_later_month_is_counted_too() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [
            assign(GROCERIES, 2026, 12, 60000),
            assign(GROCERIES, 2027, 1, 60000),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &transactions);

        assert_eq!(result, Ok(Money::from_centavos(180000)));
    }

    #[test]
    fn spending_does_not_change_what_is_ready() {
        let transactions = [
            salary(2026, 12, 5, 300000),
            purchase(2026, 12, 6, GROCERIES, 5000),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(300000)));
    }

    #[test]
    fn a_transfer_between_asset_accounts_does_not_change_what_is_ready() {
        let transactions = [
            salary(2026, 12, 5, 300000),
            transaction(2026, 12, 7, &[(CHECKING, -100000), (SAVINGS, 100000)]),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(300000)));
    }

    #[test]
    fn refuses_a_leg_whose_account_is_not_listed() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let without_salary = [Account::new(id(CHECKING), AccountKind::Asset)];

        let result = ready_to_assign(month(2026, 12), &without_salary, &[], &transactions);

        let account = id(SALARY);
        assert_eq!(result, Err(BudgetError::UnknownAccount { account }));
    }

    #[test]
    fn refuses_an_unlisted_account_even_in_a_later_month() {
        let transactions = [salary(2027, 1, 5, 300000)];
        let without_salary = [Account::new(id(CHECKING), AccountKind::Asset)];

        let result = ready_to_assign(month(2026, 12), &without_salary, &[], &transactions);

        let account = id(SALARY);
        assert_eq!(result, Err(BudgetError::UnknownAccount { account }));
    }

    #[test]
    fn reports_an_unlisted_account_before_an_amount_too_large() {
        let transactions = [salary(2026, 12, 5, MAX), salary(2026, 12, 6, MAX)];
        let without_checking = [Account::new(id(SALARY), AccountKind::Income)];

        let result = ready_to_assign(month(2026, 12), &without_checking, &[], &transactions);

        let account = id(CHECKING);
        assert_eq!(result, Err(BudgetError::UnknownAccount { account }));
    }

    #[test]
    fn an_account_listed_twice_is_counted_once() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let mut listed_twice = accounts();
        listed_twice.push(Account::new(id(SALARY), AccountKind::Income));

        let result = ready_to_assign(month(2026, 12), &listed_twice, &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(300000)));
    }

    #[test]
    fn an_account_listed_with_two_kinds_counts_if_one_is_income() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let two_kinds = [
            Account::new(id(CHECKING), AccountKind::Asset),
            Account::new(id(SALARY), AccountKind::Asset),
            Account::new(id(SALARY), AccountKind::Income),
        ];

        let result = ready_to_assign(month(2026, 12), &two_kinds, &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(300000)));
    }

    #[test]
    fn refuses_an_assignment_whose_category_is_not_listed() {
        let assignments = [assign(GROCERIES, 2026, 12, 60000)];
        let without_groceries = [Account::new(id(CHECKING), AccountKind::Asset)];

        let result = ready_to_assign(month(2026, 12), &without_groceries, &assignments, &[]);

        let account = id(GROCERIES);
        assert_eq!(result, Err(BudgetError::UnknownAccount { account }));
    }

    #[test]
    fn money_assigned_twice_across_months_shows_in_both_months() {
        let transactions = [salary(2026, 12, 5, 300000)];
        let assignments = [
            assign(GROCERIES, 2027, 1, 300000),
            assign(RENT, 2026, 12, 300000),
        ];

        let december = ready_to_assign(month(2026, 12), &accounts(), &assignments, &transactions);
        let january = ready_to_assign(month(2027, 1), &accounts(), &assignments, &transactions);

        assert_eq!(december, Ok(Money::from_centavos(-300000)));
        assert_eq!(january, Ok(Money::from_centavos(-300000)));
    }

    #[test]
    fn a_refund_in_a_later_month_gives_a_negative_spent() {
        let transactions = [
            purchase(2026, 11, 28, GROCERIES, 5000),
            purchase(2026, 12, 2, GROCERIES, -2000),
        ];

        let result = spent(id(GROCERIES), month(2026, 12), &transactions);

        assert_eq!(result, Ok(Money::from_centavos(-2000)));
    }

    #[test]
    fn the_order_of_income_does_not_matter() {
        let transactions = [
            salary(2026, 12, 5, MAX),
            salary(2026, 12, 6, MAX),
            salary(2026, 12, 7, -MAX),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Ok(Money::from_centavos(MAX)));
    }

    #[test]
    fn ready_to_assign_refuses_an_amount_too_large_to_store() {
        let transactions = [salary(2026, 12, 5, MAX), salary(2026, 12, 6, MAX)];

        let result = ready_to_assign(month(2026, 12), &accounts(), &[], &transactions);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    #[test]
    fn ready_to_assign_refuses_an_amount_too_negative_to_store() {
        let assignments = [
            assign(GROCERIES, 2026, 12, MAX),
            assign(RENT, 2026, 12, MAX),
        ];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &[]);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    #[test]
    fn ready_to_assign_refuses_the_smallest_amount() {
        let assignments = [assign(GROCERIES, 2026, 12, MAX), assign(RENT, 2026, 12, 1)];

        let result = ready_to_assign(month(2026, 12), &accounts(), &assignments, &[]);

        assert_eq!(result, Err(BudgetError::AmountTooLarge));
    }

    // messages

    #[test]
    fn error_messages_say_what_went_wrong() {
        assert_eq!(
            AssignmentError::NotAnExpenseAccount.to_string(),
            "money can only be assigned to an expense account"
        );
        assert_eq!(
            AssignmentError::ZeroAmount.to_string(),
            "an assignment cannot have an amount of zero"
        );
        assert_eq!(
            AssignmentError::AmountTooLarge.to_string(),
            "the assigned amount is too large"
        );
        assert_eq!(
            BudgetError::AmountTooLarge.to_string(),
            "the budget amount is too large"
        );
        assert_eq!(
            BudgetError::UnknownAccount { account: id(7) }.to_string(),
            "account 7 is not in the list of accounts"
        );
    }
}
