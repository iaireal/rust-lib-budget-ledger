# The Transaction Rule Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A `Transaction` that can only be created from legs that obey the bookkeeping rules, with an error that says which rule broke.

**Architecture:** `Transaction::new` is the only way to make a transaction and its fields are private, so an invalid one cannot exist. Bad input is returned as a `TransactionError` value. Accounts are opaque identifiers.

**Tech Stack:** Rust 2024 edition, standard library only.

**Spec:** `docs/superpowers/specs/2026-11-29-accounts-and-transactions-design.md` (this plan covers its Step 1 only).

## Global Constraints

- No new dependencies. `[dependencies]` in `Cargo.toml` stays empty.
- The library never panics because of input. Bad input is answered with an error value.
- No names, descriptions or dates anywhere in the types.
- The placeholder `add` in `src/lib.rs` and the existing `+` on `Money` stay unchanged.
- Every public item has a doc comment in plain words; the author is new to Rust.
- Tests are written first and seen to fail before the code is written.
- Each task ends with `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` all passing.
- Work happens on the branch `add-transaction`. Commit messages end with the session's attribution lines.

## Review Focus

1. An empty list of legs, or a single leg: refused with `TooFewLegs`, not a panic.
2. Legs whose total is zero but whose running sum overflows on the way (`i64::MAX`, `i64::MAX`, then negatives): refused with `AmountTooLarge`, not a panic.
3. A leg of `i64::MIN`, which has no positive opposite: refused with an error, not a panic.
4. Several rules broken at once: the error is the first in the order `TooFewLegs`, `ZeroLeg`, `AmountTooLarge`, `DoesNotSumToZero`.
5. The same account in every leg: accepted when the legs sum to zero.

## File structure

| File | Responsibility |
| ---- | -------------- |
| `src/money.rs` (modify) | `Money`, gaining `checked_add` and `is_zero` |
| `src/account.rs` (create) | `AccountId` |
| `src/transaction.rs` (create) | `Leg`, `Transaction`, `TransactionError` |
| `src/lib.rs` (modify) | Declares the modules and re-exports the public types |
| `README.md` (modify) | Status, usage example and the file table |

---

### Task 1: `Money::checked_add` and `Money::is_zero`

**Files:**
- Modify: `src/money.rs`

**Interfaces:**
- Produces: `pub fn checked_add(self, other: Money) -> Option<Money>` and `pub fn is_zero(self) -> bool`, both on `Money`.

- [ ] **Step 1: Write the failing tests** in the `tests` module of `src/money.rs`

```rust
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
```

- [ ] **Step 2: Run `cargo test --locked`.** Expected: does not compile, "no method named `checked_add`".
- [ ] **Step 3: Implement both methods** in `impl Money`. The `Add` implementation keeps its own behavior (it still stops the program on overflow).
- [ ] **Step 4: Run the three checks from Global Constraints.** Expected: all pass, 11 tests.
- [ ] **Step 5: Commit** `src/money.rs` with the message "Add checked_add and is_zero to Money".

### Task 2: `AccountId` and `Leg`

**Files:**
- Create: `src/account.rs`, `src/transaction.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Produces, in `src/account.rs`: `pub struct AccountId` with one private `u128` field, deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`; `pub fn new(value: u128) -> AccountId`; `pub fn value(self) -> u128`.
- Produces, in `src/transaction.rs`: `pub struct Leg` with private fields `account: AccountId` and `amount: Money`, deriving `Debug, Clone, Copy, PartialEq, Eq`; `pub fn new(account: AccountId, amount: Money) -> Leg`; `pub fn account(self) -> AccountId`; `pub fn amount(self) -> Money`.
- `src/lib.rs` re-exports `AccountId` and `Leg` the same way it re-exports `Money`.

- [ ] **Step 1: Write the failing tests**

In `src/account.rs`:

```rust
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
```

In `src/transaction.rs`:

```rust
#[test]
fn a_leg_keeps_its_account_and_amount() {
    let leg = Leg::new(AccountId::new(1), Money::from_centavos(-5000));
    assert_eq!(leg.account(), AccountId::new(1));
    assert_eq!(leg.amount(), Money::from_centavos(-5000));
}
```

- [ ] **Step 2: Run `cargo test --locked`.** Expected: does not compile, `AccountId` and `Leg` not found.
- [ ] **Step 3: Implement the two types and the re-exports.** The doc comment on `Leg` states: a positive amount means money enters the account, a negative amount means money leaves it.
- [ ] **Step 4: Run the three checks.** Expected: all pass, 15 tests.
- [ ] **Step 5: Commit** with the message "Add AccountId and Leg".

### Task 3: `Transaction` and `TransactionError`

**Files:**
- Modify: `src/transaction.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `Money::checked_add`, `Money::is_zero` (Task 1); `AccountId`, `Leg` (Task 2).
- Produces: `pub enum TransactionError { TooFewLegs, ZeroLeg, AmountTooLarge, DoesNotSumToZero { sum: Money } }` deriving `Debug, Clone, Copy, PartialEq, Eq`, implementing `std::fmt::Display` and `std::error::Error`.
- Produces: `pub struct Transaction` with one private field `legs: Vec<Leg>`, deriving `Debug, Clone, PartialEq, Eq`; `pub fn new(legs: Vec<Leg>) -> Result<Transaction, TransactionError>`; `pub fn legs(&self) -> &[Leg]`.
- `src/lib.rs` re-exports `Transaction` and `TransactionError`.

Rules, checked in this order; the first one broken is the error returned:

1. Fewer than two legs: `TooFewLegs`.
2. Any leg with a zero amount: `ZeroLeg`.
3. Adding the legs in order with `checked_add` gives no result: `AmountTooLarge`.
4. The sum is not zero: `DoesNotSumToZero { sum }`.

`Display` messages, exactly:

| Variant | Message |
| ------- | ------- |
| `TooFewLegs` | `a transaction needs at least two legs` |
| `ZeroLeg` | `a leg cannot have an amount of zero` |
| `AmountTooLarge` | `the legs add up to an amount that is too large` |
| `DoesNotSumToZero` | `the legs sum to {n} centavos, not zero`, where `{n}` is the sum |

- [ ] **Step 1: Write the failing tests** in `src/transaction.rs`, with this helper:

```rust
fn leg(account: u128, centavos: i64) -> Leg {
    Leg::new(AccountId::new(account), Money::from_centavos(centavos))
}
```

| Test name | Legs given | Expected |
| --------- | ---------- | -------- |
| `accepts_two_legs_that_sum_to_zero` | `(1, -5000)`, `(2, 5000)` | `Ok`, and `legs()` returns those two legs in that order |
| `accepts_a_split_across_three_accounts` | `(1, -5000)`, `(2, 3000)`, `(3, 2000)` | `Ok` |
| `accepts_the_same_account_in_every_leg` | `(1, -5000)`, `(1, 5000)` | `Ok` |
| `refuses_no_legs` | none | `Err(TooFewLegs)` |
| `refuses_a_single_leg` | `(1, 5000)` | `Err(TooFewLegs)` |
| `refuses_a_leg_of_zero` | `(1, 0)`, `(2, 0)` | `Err(ZeroLeg)` |
| `refuses_legs_that_do_not_sum_to_zero` | `(1, -5000)`, `(2, 4000)` | `Err(DoesNotSumToZero { sum })` with `sum` of `-1000` centavos |
| `refuses_a_sum_that_overflows_on_the_way_to_zero` | `(1, i64::MAX)`, `(2, i64::MAX)`, `(3, -i64::MAX)`, `(4, -i64::MAX)` | `Err(AmountTooLarge)` |
| `refuses_the_smallest_amount_without_stopping` | `(1, i64::MIN)`, `(2, i64::MAX)` | `Err(DoesNotSumToZero { sum })` with `sum` of `-1` centavo |
| `reports_too_few_legs_before_a_zero_leg` | `(1, 0)` | `Err(TooFewLegs)` |
| `reports_a_zero_leg_before_the_sum` | `(1, 5000)`, `(2, 0)` | `Err(ZeroLeg)` |
| `error_messages_say_which_rule_broke` | each of the four variants, `DoesNotSumToZero` with `-1000` | `to_string()` equals the message in the table above |

- [ ] **Step 2: Run `cargo test --locked`.** Expected: does not compile, `Transaction` not found.
- [ ] **Step 3: Implement `TransactionError`, its `Display` and `Error`, and `Transaction`.**
- [ ] **Step 4: Run the three checks.** Expected: all pass, 27 tests.
- [ ] **Step 5: Commit** with the message "Add Transaction, whose legs must sum to zero".

### Task 4: README and pull request

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Update the Status section** to list `AccountId`, `Leg` and `Transaction` beside `Money`, and to say that double-entry transactions are implemented while account kinds, balances and envelope budgeting are not.
- [ ] **Step 2: Add a usage example** under "Using it" that builds the R$ 50,00 groceries transaction from the spec and shows the refused one. Add it as a doc test on `Transaction` as well, so `cargo test` proves the example compiles and runs.
- [ ] **Step 3: Add `src/account.rs`, `src/transaction.rs` and `docs/superpowers/`** to the file table.
- [ ] **Step 4: Run the three checks.** Expected: all pass, 27 unit tests and 1 doc test.
- [ ] **Step 5: Commit** with the message "Describe transactions in the README", push the branch and open a pull request titled "Add the transaction rule". Wait for CI to pass. Do not merge.
