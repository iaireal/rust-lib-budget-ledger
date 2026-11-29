# Accounts and transactions: design

Date: 2026-11-29. Size: a small change, built in three steps, one pull request each.

## Intent

Give the library its first real bookkeeping rule: a transaction moves money between
accounts, and its legs always sum to zero. Today the library has only `Money` and the
placeholder `add`. Everything else in iaireal (balances, envelope budgeting, the Lambda
functions) builds on this rule, so it is written and tested here once.

## Goals

- A transaction that breaks a rule cannot exist. Code that holds a `Transaction` never
  has to check it again.
- When a transaction is refused, the caller learns which rule broke.
- Each step is small enough to read and understand in one sitting.

## Non-goals

- Envelope budgeting (categories, monthly carry-over). It comes after this.
- Dates, descriptions and names. See Constraints.
- Storing or loading anything.
- Removing the placeholder `add`. `lambda-budget-ledger-add` still depends on it.

## Anti-goals

- The library stopping the program (a panic) because of something a user typed. Bad
  input is answered with an error value.
- The library seeing readable personal data.

## Constraints

- **Rules only.** The library does not store data, talk to a database or know about the
  web.
- **Private by design.** Names and descriptions are encrypted per user, so the library
  works with identifiers only.
- **No new dependencies.** The standard library is enough.
- The author is new to Rust: small steps, every new idea explained, tests written first.

## Approaches

1. **A transaction is a value that checks itself (chosen).** The caller hands over a list
   of legs; the library returns a `Transaction` only if the rules hold, otherwise an
   error. Accounts are identifiers with a kind. Balances are computed by a function.
   Chosen because it keeps the library to rules only and splits into small steps.
2. **A ledger object that holds everything.** One `Ledger` owns accounts and transactions
   and keeps running balances. Rejected: it makes the library hold data, and it is a much
   larger first step.
3. **Debit and credit columns.** Each leg has a side and a positive amount. Rejected:
   `Money` is already signed and the project states the rule as "legs sum to zero", so
   this would be a second way to say the same thing.

## Design

### Step 1: the transaction rule

- **`AccountId`**: identifies an account. It wraps a 128-bit number, which is the size of
  a UUID, so whatever the database uses as an identifier fits without a dependency.
- **`Leg`**: one account and one `Money` amount. A positive amount means money enters the
  account; a negative amount means money leaves it.
- **`Transaction`**: a list of legs that has passed the rules. It can only be made with
  `Transaction::new(legs)`, and its legs can be read but not changed.
- **`TransactionError`**: why a list of legs was refused.

The rules `Transaction::new` checks:

| Rule | Error |
| ---- | ----- |
| At least two legs | `TooFewLegs` |
| No leg has an amount of zero | `ZeroLeg` |
| The legs sum to zero | `DoesNotSumToZero`, carrying the sum |
| The sum fits in `Money` | `AmountTooLarge` |

The same account may appear in more than one leg.

The rules are checked in this order, and the first one broken is the error returned: too
few legs, a zero leg, an amount too large, a sum other than zero.

Added after the code review of step 1:

- The order of the legs never changes the answer. The legs are added in a wider number
  type, so a running total cannot overflow on the way to a sum that fits.
- A leg of the smallest possible amount (`i64::MIN`) is refused with `AmountTooLarge`. It
  has no positive opposite, so a transaction holding it could never be reversed.

`Money` gains `checked_add`, which returns "no result" when the sum is too large instead
of stopping the program, and `is_zero`. The existing `+` stays as it is.

Example: buying R$ 50,00 of groceries with the checking account.

```
Transaction::new([ (checking, -5000), (groceries, +5000) ])  → Ok
Transaction::new([ (checking, -5000), (groceries, +4000) ])  → Err(DoesNotSumToZero(-1000))
```

### Step 2: account kinds

`AccountKind`: `Asset` (what the user owns), `Liability` (what the user owes), `Income`,
`Expense` and `Equity` (opening balances). An `Account` is an `AccountId` and an
`AccountKind`.

### Step 3: balances

A function that takes an account and a list of transactions and returns the sum of that
account's legs, as `Money`, or an error if it does not fit.

## Calls made by the builder, not decided by the author

- `AccountId` wraps a `u128`.
- A leg with a zero amount is refused.
- The same account may appear in several legs of one transaction.
- The five account kinds listed above.

## Left to the builder

File layout inside `src/`, the exact names of functions that read values back, and the
wording of error messages.
