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
}
