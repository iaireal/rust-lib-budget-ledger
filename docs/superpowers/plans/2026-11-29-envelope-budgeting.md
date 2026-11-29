# Envelope Budgeting Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dates and months, assignments of money to expense accounts, and three functions that answer how much was spent, how much is available and how much is ready to assign.

**Architecture:** Plain values and functions with no stored state. Every budget number is added up from the assignments and transactions each time, from the beginning up to the month asked about, so carry-over needs no step of its own.

**Tech Stack:** Rust 2024 edition, standard library only.

**Spec:** `docs/superpowers/specs/2026-11-29-envelope-budgeting-design.md`.

## Global Constraints

- No new dependencies. `[dependencies]` in `Cargo.toml` stays empty.
- The library never panics because of input. Bad input is answered with an error value.
- No names or descriptions anywhere in the types.
- Every public item has a doc comment in plain words; the author is new to Rust.
- Tests are written first and seen to fail before the code is written.
- Sums are added as `i128` and converted back, so order never changes an answer. A result of `i64::MIN` is refused, as in `balance`.
- Each task ends with `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` all passing.
- One branch and one pull request per task: `add-dates` (from `add-balances`), `add-assignments` (from `add-dates`), `add-ready-to-assign` (from `add-assignments`). Do not merge.

## Review Focus

1. Overspending: `available` is negative and the negative amount carries into later months.
2. Carry-over across a year boundary: December 2026 counts toward January 2027.
3. Assignments and transactions dated after the month asked about: never counted.
4. A refund (a negative leg on the expense account): lowers `spent` and raises `available`.
5. An account listed twice in the accounts given to `ready_to_assign`: its legs count once.

Also checked: 29 February in 2024 and 2000 (exists) and in 2026 and 1900 (does not); totals that overflow `i64` on the way but fit at the end; totals that do not fit (error, not panic).

---

### Task 1: `Date`, `Month` and a dated transaction

**Files:** create `src/date.rs`; modify `src/transaction.rs`, `src/balance.rs` (tests and example only), `src/lib.rs`, `README.md`.

**Interfaces (produces):**

- `pub enum DateError { YearOutOfRange, MonthOutOfRange, DayOutOfRange }` with `Display` and `Error`. Messages: "the year must be between 1 and 9999", "the month must be between 1 and 12", "the day does not exist in that month".
- `pub struct Month` (private `year: u16`, `month: u8`), deriving `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash`. `pub fn new(year: u16, month: u8) -> Result<Month, DateError>`, `pub fn year(self) -> u16`, `pub fn number(self) -> u8`.
- `pub struct Date` (private `year: u16`, `month: u8`, `day: u8`), same derives. `pub fn new(year: u16, month: u8, day: u8) -> Result<Date, DateError>`, `pub fn year(self) -> u16`, `pub fn month(self) -> Month`, `pub fn day(self) -> u8`.
- Checks run in the order year, month, day. The field order makes the derived comparison chronological.
- `Transaction::new(date: Date, legs: Vec<Leg>) -> Result<Transaction, TransactionError>` and `pub fn date(&self) -> Date`.

- [ ] Write the tests in `src/date.rs`: a valid date reads back; year 0 and 10000 refused; month 0 and 13 refused; day 0, 31 April, 30 February, 29 February 2026 and 1900 refused; 29 February 2024 and 2000 accepted; 31 December accepted; dates and months compare chronologically across a year boundary; `date.month()`; the three messages.
- [ ] Run `cargo test date` and see them fail.
- [ ] Implement `src/date.rs`; run and see them pass.
- [ ] Write a failing test `a_transaction_keeps_its_date` in `src/transaction.rs`, then add the date to `Transaction` and update every caller, the examples and the README.
- [ ] Run the three checks. Commit.

### Task 2: `Assignment`, `spent` and `available`

**Files:** create `src/budget.rs`; modify `src/lib.rs`, `README.md`.

**Interfaces:**

- Consumes: `Account`, `AccountKind::Expense`, `Month`, `Transaction::date()`, `Transaction::legs()`.
- `pub enum AssignmentError { NotAnExpenseAccount, ZeroAmount, AmountTooLarge }`, checked in that order. `AmountTooLarge` is an amount of `i64::MIN`. Messages: "money can only be assigned to an expense account", "an assignment cannot have an amount of zero", "the assigned amount is too large".
- `pub struct Assignment` (private `category: AccountId`, `month: Month`, `amount: Money`), deriving `Debug, Clone, Copy, PartialEq, Eq`. `pub fn new(account: Account, month: Month, amount: Money) -> Result<Assignment, AssignmentError>`, `category()`, `month()`, `amount()`.
- `pub enum BudgetError { AmountTooLarge }`. Message: "the budget amount is too large".
- `pub fn spent(category: AccountId, month: Month, transactions: &[Transaction]) -> Result<Money, BudgetError>`: legs of `category` in transactions whose date is in `month`.
- `pub fn available(category: AccountId, month: Month, assignments: &[Assignment], transactions: &[Transaction]) -> Result<Money, BudgetError>`: assignments to `category` with month `<= month`, minus legs of `category` in transactions with `date().month() <= month`.

- [ ] Write the tests: the `Assignment` rules and their order; `spent` counts only the month and the category, a refund lowers it, no transactions gives zero; `available` reproduces the Groceries table of the spec (50,00, then -50,00, then 550,00); year boundary; later months ignored; other categories ignored; overflow cases; messages.
- [ ] See them fail, implement, see them pass, add a doc example and the README section, run the three checks, commit.

### Task 3: `ready_to_assign`

**Files:** modify `src/budget.rs`, `src/lib.rs`, `README.md`.

**Interface:** `pub fn ready_to_assign(month: Month, accounts: &[Account], assignments: &[Assignment], transactions: &[Transaction]) -> Result<Money, BudgetError>`: minus the sum of legs, in transactions with `date().month() <= month`, whose account is listed in `accounts` with kind `Income` or `Equity`; minus every assignment with month `<= month`.

- [ ] Write the tests: the spec example (salary 3.000,00, 600,00 assigned, 2.400,00 ready); nothing gives zero; an opening balance counts; an opening debt lowers it; income of a later month is ignored; an assignment of a later month is ignored; over-assigning gives a negative result; a transfer between two asset accounts changes nothing; an account missing from the list is ignored; an account listed twice counts once; overflow cases.
- [ ] See them fail, implement, see them pass, add a doc example and the README section, run the three checks, commit.
