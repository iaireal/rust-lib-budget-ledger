//! Accounts, the places money sits in or moves between.

/// Identifies one account.
///
/// The library never sees an account's name, because names are private to
/// the user. It only sees this identifier, a 128-bit number, which is the
/// size of a UUID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountId(u128);

impl AccountId {
    /// Creates an identifier from a number.
    pub fn new(value: u128) -> AccountId {
        AccountId(value)
    }

    /// Returns the identifier as a number.
    pub fn value(self) -> u128 {
        self.0
    }
}

/// What kind of thing an account is.
///
/// The kind tells a person, and later the budgeting rules, how to read the
/// account's balance. Remember that a positive leg means money enters an
/// account and a negative leg means money leaves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountKind {
    /// What the user owns: a bank account, cash in a wallet.
    ///
    /// Its balance is normally positive.
    Asset,

    /// What the user owes: a credit card, a loan.
    ///
    /// Its balance is normally negative.
    Liability,

    /// Where money comes from: a salary.
    ///
    /// Its balance is normally negative, because money leaves it to enter
    /// an asset.
    Income,

    /// Where money goes: groceries, rent.
    ///
    /// Its balance is normally positive.
    Expense,

    /// The starting point: the other side of an opening balance.
    ///
    /// When a user starts using the app with R$ 1.000,00 in the bank, that
    /// money enters the bank account and leaves this one. Its balance is
    /// negative when the user starts with more than they owe.
    Equity,
}

/// One account: its identifier and its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Account {
    id: AccountId,
    kind: AccountKind,
}

impl Account {
    /// Creates an account.
    pub fn new(id: AccountId, kind: AccountKind) -> Account {
        Account { id, kind }
    }

    /// Returns the account's identifier.
    pub fn id(self) -> AccountId {
        self.id
    }

    /// Returns the account's kind.
    pub fn kind(self) -> AccountKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_value_it_was_created_with() {
        assert_eq!(AccountId::new(42).value(), 42);
    }

    #[test]
    fn two_ids_with_the_same_value_are_equal() {
        assert_eq!(AccountId::new(42), AccountId::new(42));
        assert_ne!(AccountId::new(42), AccountId::new(43));
    }

    #[test]
    fn holds_the_largest_128_bit_number() {
        assert_eq!(AccountId::new(u128::MAX).value(), u128::MAX);
    }

    #[test]
    fn an_account_keeps_its_id_and_kind() {
        let account = Account::new(AccountId::new(7), AccountKind::Asset);

        assert_eq!(account.id(), AccountId::new(7));
        assert_eq!(account.kind(), AccountKind::Asset);
    }

    #[test]
    fn accounts_with_different_kinds_are_different() {
        let id = AccountId::new(7);

        assert_ne!(
            Account::new(id, AccountKind::Asset),
            Account::new(id, AccountKind::Expense)
        );
    }

    #[test]
    fn there_are_five_kinds_and_they_all_differ() {
        let kinds = [
            AccountKind::Asset,
            AccountKind::Liability,
            AccountKind::Income,
            AccountKind::Expense,
            AccountKind::Equity,
        ];

        let distinct: std::collections::HashSet<AccountKind> = kinds.into_iter().collect();

        assert_eq!(distinct.len(), 5);
    }
}
