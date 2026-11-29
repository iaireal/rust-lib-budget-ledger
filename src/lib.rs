//! The bookkeeping rules of iaireal.

mod account;
mod balance;
mod budget;
mod date;
mod money;
mod transaction;

pub use account::{Account, AccountId, AccountKind};
pub use balance::{BalanceError, balance};
pub use budget::{Assignment, AssignmentError, BudgetError, available, ready_to_assign, spent};
pub use date::{Date, DateError, Month};
pub use money::Money;
pub use transaction::{Leg, Transaction, TransactionError};

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
