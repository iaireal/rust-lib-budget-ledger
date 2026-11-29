# Account Kinds and Balances Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Accounts that know what kind they are, and a function that works out an account's balance from a list of transactions.

**Architecture:** Both are plain values and functions with no stored state. A balance is computed from the transactions every time; nothing keeps a running total.

**Tech Stack:** Rust 2024 edition, standard library only.

**Spec:** `docs/superpowers/specs/2026-11-29-accounts-and-transactions-design.md` (Steps 2 and 3).

## Global Constraints

- No new dependencies. `[dependencies]` in `Cargo.toml` stays empty.
- The library never panics because of input. Bad input is answered with an error value.
- No names, descriptions or dates anywhere in the types.
- Every public item has a doc comment in plain words; the author is new to Rust.
- Tests are written first and seen to fail before the code is written.
- Each task ends with `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` all passing.
- One branch and one pull request per task: `add-account-kinds` (from `add-transaction`), then `add-balances` (from `add-account-kinds`). Do not merge.

## Review Focus

1. A balance over no transactions, or for an account that appears in none: zero, not an error.
2. Transactions whose legs for the account pass through a total that overflows `i64` but end at one that fits: the balance is returned, whatever the order of the transactions.
3. A balance whose true total does not fit in `i64`, positive or negative: `BalanceError::AmountTooLarge`, not a panic.
4. The account appears in several legs of one transaction: every leg counts.
5. Legs of other accounts in the same transactions: never counted.

---

### Task 1: `AccountKind` and `Account`

**Files:**
- Modify: `src/account.rs`, `src/lib.rs`, `README.md`

**Interfaces:**
- Produces: `pub enum AccountKind { Asset, Liability, Income, Expense, Equity }` deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`.
- Produces: `pub struct Account` with private fields `id: AccountId` and `kind: AccountKind`, deriving `Debug, Clone, Copy, PartialEq, Eq`; `pub fn new(id: AccountId, kind: AccountKind) -> Account`; `pub fn id(self) -> AccountId`; `pub fn kind(self) -> AccountKind`.
- `src/lib.rs` re-exports `Account` and `AccountKind`.

The doc comment on each kind says what it is and which sign its balance normally has, given that a positive leg means money enters the account:

| Kind | Meaning | Usual balance |
| ---- | ------- | ------------- |
| `Asset` | What the user owns: a bank account, cash | Positive |
| `Liability` | What the user owes: a credit card, a loan | Negative |
| `Income` | Where money comes from: a salary | Negative, because money leaves it to enter an asset |
| `Expense` | Where money goes: groceries, rent | Positive |
| `Equity` | The starting point: the other side of an opening balance | Negative when the user starts with more than they owe |

- [ ] **Step 1: Write the failing tests** in `src/account.rs`

```rust
#[test]
fn an_account_keeps_its_id_and_kind() {
    let account = Account::new(AccountId::new(7), AccountKind::Asset);
    assert_eq!(account.id(), AccountId::new(7));
    assert_eq!(account.kind(), AccountKind::Asset);
}

#[test]
fn accounts_with_different_kinds_are_different() {
    let id = AccountId::new(7);
    assert_ne!(Account::new(id, AccountKind::Asset), Account::new(id, AccountKind::Expense));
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
```

- [ ] **Step 2: Run `cargo test --locked`.** Expected: does not compile, `Account` and `AccountKind` not found.
- [ ] **Step 3: Implement the two types and the re-exports.**
- [ ] **Step 4: Update `README.md`**: add `Account` and `AccountKind` to the Status list, and say account kinds are implemented.
- [ ] **Step 5: Run the three checks.** Expected: all pass, 36 unit tests and 1 doc test.
- [ ] **Step 6: Commit** with the message "Add Account and AccountKind", push, open a pull request titled "Add account kinds" with base `add-transaction`.

### Task 2: `balance`

**Files:**
- Create: `src/balance.rs`
- Modify: `src/lib.rs`, `README.md`

**Interfaces:**
- Consumes: `AccountId`, `Leg::account`, `Leg::amount`, `Transaction::legs`, `Money::centavos`, `Money::from_centavos`.
- Produces: `pub fn balance(account: AccountId, transactions: &[Transaction]) -> Result<Money, BalanceError>`.
- Produces: `pub enum BalanceError { AmountTooLarge }` deriving `Debug, Clone, Copy, PartialEq, Eq`, implementing `std::fmt::Display` (message exactly `the balance is an amount that is too large`) and `std::error::Error`.
- `src/lib.rs` re-exports `balance` and `BalanceError`.

The balance is the sum of the amounts of every leg, in every transaction given, whose account is the one asked for. The legs are added as `i128` and converted to `i64` at the end, so the order of the transactions never changes the answer.

- [ ] **Step 1: Write the failing tests** in `src/balance.rs`, with this helper, where accounts are `checking = 1`, `groceries = 2`, `salary = 3`:

```rust
fn transaction(legs: &[(u128, i64)]) -> Transaction {
    let legs = legs
        .iter()
        .map(|&(account, centavos)| Leg::new(AccountId::new(account), Money::from_centavos(centavos)))
        .collect();
    Transaction::new(legs).unwrap()
}
```

| Test name | Transactions | Account | Expected |
| --------- | ------------ | ------- | -------- |
| `no_transactions_gives_zero` | none | 1 | `Ok` 0 |
| `an_account_in_no_transaction_has_zero` | `[(1, -5000), (2, 5000)]` | 3 | `Ok` 0 |
| `adds_the_legs_of_the_account_across_transactions` | `[(3, -300000), (1, 300000)]`, `[(1, -5000), (2, 5000)]` | 1 | `Ok` 295000 |
| `ignores_the_legs_of_other_accounts` | same two | 2 | `Ok` 5000 |
| `a_balance_can_be_negative` | same two | 3 | `Ok` -300000 |
| `counts_every_leg_of_the_account_in_one_transaction` | `[(1, -3000), (1, -2000), (2, 5000)]` | 1 | `Ok` -5000 |
| `the_order_of_the_transactions_does_not_matter` | `[(1, MAX), (2, -MAX)]`, `[(1, MAX), (2, -MAX)]`, `[(1, -MAX), (2, MAX)]` | 1 | `Ok` `i64::MAX` |
| `refuses_a_balance_too_large_to_store` | `[(1, MAX), (2, -MAX)]` twice | 1 | `Err(AmountTooLarge)` |
| `refuses_a_balance_too_negative_to_store` | same two | 2 | `Err(AmountTooLarge)` |
| `the_error_message_says_what_went_wrong` | — | — | `BalanceError::AmountTooLarge.to_string()` equals the message above |

`MAX` is `i64::MAX`.

- [ ] **Step 2: Run `cargo test --locked`.** Expected: does not compile, `balance` not found.
- [ ] **Step 3: Implement `BalanceError` and `balance`.**
- [ ] **Step 4: Add a doc test on `balance`** (salary of R$ 3.000,00 in, R$ 50,00 of groceries out, checking balance R$ 2.950,00) and the same example in `README.md`; update the Status list and the file table.
- [ ] **Step 5: Run the three checks.** Expected: all pass, 46 unit tests and 2 doc tests.
- [ ] **Step 6: Commit** with the message "Add balance, the sum of an account's legs", push, open a pull request titled "Add balances" with base `add-account-kinds`.
