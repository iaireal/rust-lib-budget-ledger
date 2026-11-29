# Envelope budgeting: design

Date: 2026-11-29. Size: a small change, built in three steps, one pull request each.

## Intent

Give the library the envelope method: money is assigned to categories month by month,
and what is left over or overspent in a category carries into the next month. The
library already knows accounts, transactions and balances. This design adds time (dates
and months) and the budget rules on top of them.

## Goals

- The library can answer three questions for any month: how much was spent in a
  category, how much is available in a category, and how much money is still waiting to
  be assigned.
- Carry-over cannot go wrong. Changing an old transaction or an old assignment changes
  every later month's answer without any extra step.
- Each step is small enough to read and understand in one sitting.

## Non-goals

- Targets and goals for a category ("save R$ 200,00 a month").
- Special handling of credit card payments.
- Budget periods other than the calendar month.
- Time of day and time zones. A date is a calendar day.
- Storing or loading anything.

## Anti-goals

- A budget number that disagrees with the ledger.
- Money spent without landing in an envelope.
- The library stopping the program (a panic) because of something a user typed.
- The library seeing readable personal data.

## Constraints

- **Rules only.** The library does not store data.
- **Private by design.** The library works with identifiers, amounts and dates only.
  Names and descriptions never reach it.
- **No new dependencies.** The standard library is enough, so the library has its own
  small date type.
- The author is new to Rust: small steps, every new idea explained, tests written first.

## Decided by the author

An envelope is an expense account. "Groceries" is the account that receives the legs of
a purchase and is also the category that money is assigned to. A purchase names one
thing, not two.

## Approaches

1. **The budget is computed from the ledger (chosen).** The library keeps no budget
   numbers. Functions take the assignments and the transactions and add them up, from
   the beginning up to the month asked about. Carry-over needs no step of its own: what
   is available in March is everything assigned through March minus everything spent
   through March. Chosen because the budget can never disagree with the ledger.
2. **Each month is closed and its leftovers are written down.** A month ends with a
   stored "carried over" amount per category. Rejected: a correction to an old
   transaction would leave every later month wrong until it is closed again.
3. **Envelopes are accounts inside the ledger.** Assigning money is a transaction between
   budget accounts. Rejected: it mixes budget money into the record of what the user owns
   and owes, and it needs a second set of accounts beside the expense accounts.

## Design

### Step 1: dates and months

- **`Date`**: a calendar day (year, month, day). `Date::new(year, month, day)` refuses a
  day that does not exist, such as 30 February or month 13, with a `DateError`. Leap
  years follow the usual calendar rule. Dates can be compared: an earlier day is smaller.
- **`Month`**: a year and a month, such as December 2026. `Month::new(year, month)`
  refuses a month outside 1 to 12. Months can be compared. A `Date` can say which `Month`
  it is in.
- Years from 1 to 9999 are accepted.
- **A transaction gets a date.** `Transaction::new(date, legs)`; the date can be read
  back with `date()`. The rules about legs do not change.
- `balance` does not change: it still adds every transaction it is given.

### Step 2: assignments, spent and available

- **`Assignment`**: an amount assigned to one category in one month.
  `Assignment::new(account, month, amount)` takes an `Account` and refuses one that is
  not an expense account, with an `AssignmentError`. It also refuses an amount of zero.
  A negative amount is allowed: it takes money back out of the envelope. Moving money
  from one envelope to another is two assignments, one negative and one positive.
- **`spent(category, month, transactions)`**: the sum of the category's legs in
  transactions dated in that month. A purchase adds to it and a refund subtracts from
  it.
- **`available(category, month, assignments, transactions)`**: everything assigned to
  the category in that month or earlier, minus everything spent in it in that month or
  earlier. It is negative when the category is overspent, and that negative amount
  carries into the next month like a leftover does.

Both functions take the category as an `AccountId` and return `Money`, or a
`BudgetError` when the amount does not fit, as `balance` does.

Example, Groceries:

| Month | Assigned | Spent | Available |
| ----- | -------- | ----- | --------- |
| October | 600,00 | 550,00 | 50,00 |
| November | 600,00 | 700,00 | -50,00 |
| December | 600,00 | 0,00 | 550,00 |

### Step 3: ready to assign

**`ready_to_assign(month, accounts, assignments, transactions)`**: the money that has
come in and has not been given to an envelope yet, as of that month.

- Money that has come in is the legs of income accounts and of equity accounts (opening
  balances), in transactions dated in that month or earlier. Those legs are negative
  when money enters the user's accounts, so the function turns the sign around.
- From that it subtracts every assignment, including the assignments of later months.
- The function needs the list of `Account`s to know which accounts are income and
  equity. A leg or an assignment whose account is not in the list is an error.

A result of zero means every real has a job. A negative result means more was assigned
than came in.

Example: a salary of R$ 3.000,00 arrives in December and R$ 600,00 is assigned to
Groceries. Ready to assign in December is R$ 2.400,00.

## Calls made by the builder, not decided by the author

- The library has its own `Date` and `Month` instead of a date library.
- Years 1 to 9999.
- An assignment may be negative and may not be zero.
- Opening balances (equity) count as money to assign, so money the user already had when
  they started can be budgeted. An opening debt lowers the amount to assign.
- Income counts in the month it arrives, not the month after.
- `spent` and `available` ignore assignments and transactions dated after the month
  asked about.

Changed after the code review of step 3:

- `ready_to_assign` subtracts the assignments of later months too. Money assigned ahead
  is already spoken for; if an earlier month still showed it as free, it could be
  assigned twice. Income of later months is still not counted.
- An account missing from the list given to `ready_to_assign` is an error
  (`UnknownAccount`), not skipped. A number worked out without knowing an account's kind
  could disagree with the ledger.

## Left to the builder

File layout inside `src/`, the names of functions that read values back, and the wording
of error messages.
