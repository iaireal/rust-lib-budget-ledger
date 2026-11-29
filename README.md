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
- `Date` and `Month`. A date is a calendar day and is only created if the day exists, so
  30 February is refused with a `DateError`. A month is a year and a month, such as
  December 2026. Both can be compared: earlier is smaller.
- `Transaction`, a date and a list of legs that is only created if it obeys the rules: at
  least two legs, no leg of zero, and the legs sum to zero. Otherwise a `TransactionError`
  says which rule broke.
- `balance`, a function that works out how much an account holds by adding its legs
  across a list of transactions.
- `Assignment`, an amount of money put into one category for one month. A category (an
  "envelope") is an expense account, so an assignment to any other kind of account is
  refused with an `AssignmentError`. A negative assignment takes money back out.
- `spent`, a function that works out how much was spent in a category during one month.
- `available`, a function that works out how much is left in a category at the end of a
  month. It counts every month up to that one, so leftovers and overspending carry over.
- `ready_to_assign`, a function that works out how much money has come in (income and
  opening balances) and has not been given to a category yet. Money assigned to a later
  month counts as given. The function needs the list of every account, and answers with
  an error if a transaction or an assignment names one that is missing.
- `add`, a placeholder function that exists so the other iaireal repositories have
  something to depend on while the project's structure is built.

Double-entry transactions, account kinds, balances and envelope budgeting are
implemented. Targets for a category and special handling of credit card payments are not
yet.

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
use budget_ledger::{AccountId, Date, Leg, Money, Transaction, TransactionError};

let today = Date::new(2026, 12, 5).unwrap();
let checking = AccountId::new(1);
let groceries = AccountId::new(2);

// R$ 50,00 leaves checking and enters groceries: the legs sum to zero.
let purchase = Transaction::new(today, vec![
    Leg::new(checking, Money::from_centavos(-5000)),
    Leg::new(groceries, Money::from_centavos(5000)),
]);
assert!(purchase.is_ok());

// R$ 50,00 leaves checking but only R$ 40,00 arrives: refused.
let mistake = Transaction::new(today, vec![
    Leg::new(checking, Money::from_centavos(-5000)),
    Leg::new(groceries, Money::from_centavos(4000)),
]);
let sum = Money::from_centavos(-1000);
assert_eq!(mistake, Err(TransactionError::DoesNotSumToZero { sum }));
```

The same example is in the documentation of `Transaction`, where `cargo test` runs it.

A balance is worked out from the transactions. Here a salary of R$ 3.000,00 arrives in
the checking account, then R$ 50,00 of groceries is paid from it:

```rust
use budget_ledger::{balance, AccountId, Date, Leg, Money, Transaction};

let checking = AccountId::new(1);
let groceries = AccountId::new(2);
let salary = AccountId::new(3);

let transactions = vec![
    Transaction::new(Date::new(2026, 12, 5).unwrap(), vec![
        Leg::new(salary, Money::from_centavos(-300000)),
        Leg::new(checking, Money::from_centavos(300000)),
    ])
    .unwrap(),
    Transaction::new(Date::new(2026, 12, 6).unwrap(), vec![
        Leg::new(checking, Money::from_centavos(-5000)),
        Leg::new(groceries, Money::from_centavos(5000)),
    ])
    .unwrap(),
];

// R$ 3.000,00 came in and R$ 50,00 went out: R$ 2.950,00 is left.
assert_eq!(balance(checking, &transactions), Ok(Money::from_centavos(295000)));
```

This example is in the documentation of `balance`, where `cargo test` runs it too.

A budget is worked out from assignments and transactions. Here R$ 600,00 is assigned to
groceries in November and again in December, R$ 700,00 is spent in November and nothing
in December:

```rust
use budget_ledger::{
    available, Account, AccountId, AccountKind, Assignment, Date, Leg, Money, Month,
    Transaction,
};

let checking = AccountId::new(1);
let groceries = Account::new(AccountId::new(2), AccountKind::Expense);
let november = Month::new(2026, 11).unwrap();
let december = Month::new(2026, 12).unwrap();

let assignments = vec![
    Assignment::new(groceries, november, Money::from_centavos(60000)).unwrap(),
    Assignment::new(groceries, december, Money::from_centavos(60000)).unwrap(),
];
let transactions = vec![
    Transaction::new(Date::new(2026, 11, 14).unwrap(), vec![
        Leg::new(checking, Money::from_centavos(-70000)),
        Leg::new(groceries.id(), Money::from_centavos(70000)),
    ])
    .unwrap(),
];

// November is overspent by R$ 100,00.
let left = available(groceries.id(), november, &assignments, &transactions);
assert_eq!(left, Ok(Money::from_centavos(-10000)));

// December starts R$ 100,00 short, so R$ 500,00 of its R$ 600,00 is left.
let left = available(groceries.id(), december, &assignments, &transactions);
assert_eq!(left, Ok(Money::from_centavos(50000)));
```

This example is in the documentation of `available`, where `cargo test` runs it too.

`ready_to_assign` answers how much money still has no job. Its documentation has an
example: a salary of R$ 3.000,00 arrives, R$ 600,00 is assigned to groceries, and
R$ 2.400,00 is ready to assign.

[lambda-budget-ledger-add](https://github.com/iaireal/lambda-budget-ledger-add) is a
complete example of a program that uses the library.

## Development

Requires [Rust](https://rustup.rs) 1.87 or later (the package uses the 2024 edition and
`is_multiple_of`).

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
| `src/balance.rs` | The `balance` function, `BalanceError` and their tests |
| `src/budget.rs` | Envelope budgeting: `Assignment`, `spent`, `available`, `ready_to_assign`, their errors and their tests |
| `src/date.rs` | `Date`, `Month`, `DateError` and their tests |
| `src/transaction.rs` | `Leg`, `Transaction`, `TransactionError` and their tests |
| `docs/superpowers/` | The design documents and implementation plans behind the code |
| `Cargo.toml` | The Rust package and its dependencies |
| `rust-toolchain.toml` | The Rust version and components rustup installs |
| `.github/workflows/ci.yml` | Runs the formatter, the linter and the tests on every pull request and on every push to `main` |
