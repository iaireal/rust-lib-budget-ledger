//! Transactions, which move money between accounts.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leg_keeps_its_account_and_amount() {
        let leg = Leg::new(AccountId::new(1), Money::from_centavos(-5000));

        assert_eq!(leg.account(), AccountId::new(1));
        assert_eq!(leg.amount(), Money::from_centavos(-5000));
    }
}
