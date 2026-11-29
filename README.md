# rust-lib-budget-ledger

A Rust library for the bookkeeping rules of [iaireal](https://github.com/iaireal), private
personal budgeting for Brazilians. The crate is named `budget-ledger`.

## Status

The library is at its very beginning. Today it has:

- `Money`, an amount in reais stored as a whole number of centavos. Two amounts can be
  added with `+`.
- `AccountId`, a number that identifies an account. The library never sees an account's
  name.
- `Account` and `AccountKind`. An account is an identifier plus its kind: asset (what the
  user owns), liability (what the user owes), income, expense or equity (the other side
  of an opening balance).
- `Leg`, one account and one amount: positive when money enters the account, negative
  when it leaves.
- `Transaction`, a list of legs that is only created if it obeys the rules: at least two
  legs, no leg of zero, and the legs sum to zero. Otherwise a `TransactionError` says
  which rule broke.
- `add`, a placeholder function that exists so the other iaireal repositories have
  something to depend on while the project's structure is built.

Double-entry transactions and account kinds are implemented. Balances and envelope
budgeting are not yet.

## What it is for

iaireal combines two methods, and this library is where their rules will live:

- **Double-entry bookkeeping.** Every real a person owns or owes is tracked. A transaction
  has two or more legs, and the legs always sum to zero: money never appears or
  disappears, it only moves between accounts.
- **Envelope budgeting.** Every real of income is assigned to a category for the month.
  What is left over in a category, or overspent, carries over to the next month.

The library holds only these rules. It does not store data, talk to a database or know
about the web. Programs that do those things, such as the iaireal Lambda functions, call
the library, so the rules are written and tested in one place.

## Using it

The library is not published on crates.io. Depend on it through its git URL in
`Cargo.toml`:

```toml
[dependencies]
budget-ledger = { git = "https://github.com/iaireal/rust-lib-budget-ledger", version = "0.1.0" }
```

In Rust code the crate is called `budget_ledger`, with an underscore. This records buying
R$ 50,00 of groceries with the checking account:

```rust
use budget_ledger::{AccountId, Leg, Money, Transaction, TransactionError};

let checking = AccountId::new(1);
let groceries = AccountId::new(2);

// R$ 50,00 leaves checking and enters groceries: the legs sum to zero.
let purchase = Transaction::new(vec![
    Leg::new(checking, Money::from_centavos(-5000)),
    Leg::new(groceries, Money::from_centavos(5000)),
]);
assert!(purchase.is_ok());

// R$ 50,00 leaves checking but only R$ 40,00 arrives: refused.
let mistake = Transaction::new(vec![
    Leg::new(checking, Money::from_centavos(-5000)),
    Leg::new(groceries, Money::from_centavos(4000)),
]);
let sum = Money::from_centavos(-1000);
assert_eq!(mistake, Err(TransactionError::DoesNotSumToZero { sum }));
```

The same example is in the documentation of `Transaction`, where `cargo test` runs it.

[lambda-budget-ledger-add](https://github.com/iaireal/lambda-budget-ledger-add) is a
complete example of a program that uses the library.

## Development

Requires [Rust](https://rustup.rs) 1.85 or later (the package uses the 2024 edition).

```bash
cargo test                                   # run the tests
cargo fmt                                    # format the code
cargo clippy --all-targets -- -D warnings    # run the linter
```

| Path | Contents |
| ---- | -------- |
| `src/lib.rs` | The library's starting point: lists the modules and what they make public |
| `src/money.rs` | The `Money` type and its tests |
| `src/account.rs` | `AccountId`, `Account`, `AccountKind` and their tests |
| `src/transaction.rs` | `Leg`, `Transaction`, `TransactionError` and their tests |
| `docs/superpowers/` | The design documents and implementation plans behind the code |
| `Cargo.toml` | The Rust package and its dependencies |
| `rust-toolchain.toml` | The Rust version and components rustup installs |
| `.github/workflows/ci.yml` | Runs the formatter, the linter and the tests on every pull request and on every push to `main` |
