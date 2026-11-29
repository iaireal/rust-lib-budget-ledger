//! Dates and months: when a transaction happened and which month a budget
//! is for.

use std::error::Error;
use std::fmt;

/// Why a year, month and day were refused as a date or a month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateError {
    /// The year was not between 1 and 9999.
    YearOutOfRange,

    /// The month was not between 1 (January) and 12 (December).
    MonthOutOfRange,

    /// The day does not exist in that month, such as 30 February.
    DayOutOfRange,
}

/// Turns the error into a sentence, for logs and for `to_string()`.
impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DateError::YearOutOfRange => {
                write!(f, "the year must be between 1 and 9999")
            }
            DateError::MonthOutOfRange => {
                write!(f, "the month must be between 1 and 12")
            }
            DateError::DayOutOfRange => {
                write!(f, "the day does not exist in that month")
            }
        }
    }
}

/// Marks `DateError` as an error type, so it works with the rest of Rust's
/// error handling.
impl Error for DateError {}

/// One month of one year, such as December 2026.
///
/// A budget is made month by month, so this is the unit the budget
/// functions work with.
///
/// Months can be compared with `<`, `>` and `==`: an earlier month is
/// smaller. Rust writes that comparison for us (`PartialOrd`, `Ord` in the
/// `derive` below) by comparing the fields from top to bottom, which is why
/// `year` comes before `month`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: u16,
    month: u8,
}

impl Month {
    /// Creates a month from a year and a month number (1 is January, 12 is
    /// December).
    ///
    /// # Errors
    ///
    /// Returns [`DateError::YearOutOfRange`] if the year is not between 1
    /// and 9999, or [`DateError::MonthOutOfRange`] if the month is not
    /// between 1 and 12. The year is checked first.
    pub fn new(year: u16, month: u8) -> Result<Month, DateError> {
        if !(1..=9999).contains(&year) {
            return Err(DateError::YearOutOfRange);
        }

        if !(1..=12).contains(&month) {
            return Err(DateError::MonthOutOfRange);
        }

        Ok(Month { year, month })
    }

    /// Returns how many days this month has: 28 to 31.
    fn days(self) -> u8 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if is_leap_year(self.year) => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// Returns the year.
    pub fn year(self) -> u16 {
        self.year
    }

    /// Returns the month number: 1 is January, 12 is December.
    pub fn number(self) -> u8 {
        self.month
    }
}

/// Says whether February has 29 days in this year.
///
/// A year is a leap year when it is a multiple of 4, except that a year
/// ending a century (1900, 2000) must also be a multiple of 400.
fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// A calendar day, such as 5 December 2026.
///
/// A date has no time of day and no time zone. The only way to make one is
/// [`Date::new`], which refuses a day that does not exist, so any `Date`
/// that exists is a real day.
///
/// Dates can be compared with `<`, `>` and `==`: an earlier day is smaller.
/// As with [`Month`], Rust compares the fields from top to bottom, which is
/// why they are in the order year, month, day.
///
/// # Example
///
/// ```
/// use budget_ledger::{Date, DateError, Month};
///
/// let payday = Date::new(2026, 12, 5).unwrap();
/// assert_eq!(payday.month(), Month::new(2026, 12).unwrap());
///
/// // February 2026 has 28 days.
/// assert_eq!(Date::new(2026, 2, 30), Err(DateError::DayOutOfRange));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// Creates a date from a year, a month number (1 to 12) and a day.
    ///
    /// # Errors
    ///
    /// Returns the [`DateError`] of the first part that is wrong, checked in
    /// the order year, month, day.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Date, DateError> {
        // `Month::new` checks the year and the month. The `?` hands its
        // error straight back to our caller if there is one.
        let month = Month::new(year, month)?;

        if day < 1 || day > month.days() {
            return Err(DateError::DayOutOfRange);
        }

        Ok(Date {
            year: month.year,
            month: month.month,
            day,
        })
    }

    /// Returns the year.
    pub fn year(self) -> u16 {
        self.year
    }

    /// Returns the month this date is in.
    pub fn month(self) -> Month {
        Month {
            year: self.year,
            month: self.month,
        }
    }

    /// Returns the day of the month, starting at 1.
    pub fn day(self) -> u8 {
        self.day
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_keeps_its_year_month_and_day() {
        let date = Date::new(2026, 12, 5).unwrap();

        assert_eq!(date.year(), 2026);
        assert_eq!(date.month(), Month::new(2026, 12).unwrap());
        assert_eq!(date.day(), 5);
    }

    #[test]
    fn a_month_keeps_its_year_and_number() {
        let month = Month::new(2026, 12).unwrap();

        assert_eq!(month.year(), 2026);
        assert_eq!(month.number(), 12);
    }

    #[test]
    fn accepts_the_first_and_last_year() {
        assert!(Date::new(1, 1, 1).is_ok());
        assert!(Date::new(9999, 12, 31).is_ok());
        assert!(Month::new(1, 1).is_ok());
        assert!(Month::new(9999, 12).is_ok());
    }

    #[test]
    fn refuses_a_year_out_of_range() {
        assert_eq!(Date::new(0, 1, 1), Err(DateError::YearOutOfRange));
        assert_eq!(Date::new(10000, 1, 1), Err(DateError::YearOutOfRange));
        assert_eq!(Month::new(0, 1), Err(DateError::YearOutOfRange));
        assert_eq!(Month::new(10000, 1), Err(DateError::YearOutOfRange));
    }

    #[test]
    fn refuses_a_month_out_of_range() {
        assert_eq!(Date::new(2026, 0, 1), Err(DateError::MonthOutOfRange));
        assert_eq!(Date::new(2026, 13, 1), Err(DateError::MonthOutOfRange));
        assert_eq!(Month::new(2026, 0), Err(DateError::MonthOutOfRange));
        assert_eq!(Month::new(2026, 13), Err(DateError::MonthOutOfRange));
    }

    #[test]
    fn refuses_day_zero() {
        assert_eq!(Date::new(2026, 12, 0), Err(DateError::DayOutOfRange));
    }

    #[test]
    fn accepts_the_last_day_of_every_month() {
        let last_days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

        for (index, last_day) in last_days.into_iter().enumerate() {
            let month = index as u8 + 1;

            assert!(Date::new(2026, month, last_day).is_ok());
            assert_eq!(
                Date::new(2026, month, last_day + 1),
                Err(DateError::DayOutOfRange)
            );
        }
    }

    #[test]
    fn accepts_29_february_in_a_leap_year() {
        assert!(Date::new(2024, 2, 29).is_ok());
        assert_eq!(Date::new(2024, 2, 30), Err(DateError::DayOutOfRange));
    }

    #[test]
    fn a_century_is_a_leap_year_only_when_divisible_by_400() {
        assert!(Date::new(2000, 2, 29).is_ok());
        assert_eq!(Date::new(1900, 2, 29), Err(DateError::DayOutOfRange));
    }

    #[test]
    fn reports_the_year_before_the_month_and_the_month_before_the_day() {
        assert_eq!(Date::new(0, 13, 32), Err(DateError::YearOutOfRange));
        assert_eq!(Date::new(2026, 13, 32), Err(DateError::MonthOutOfRange));
        assert_eq!(Month::new(0, 13), Err(DateError::YearOutOfRange));
    }

    #[test]
    fn an_earlier_date_is_smaller() {
        let new_years_eve = Date::new(2026, 12, 31).unwrap();
        let new_years_day = Date::new(2027, 1, 1).unwrap();

        assert!(new_years_eve < new_years_day);
        assert!(Date::new(2026, 3, 31).unwrap() < Date::new(2026, 4, 1).unwrap());
        assert!(Date::new(2026, 4, 1).unwrap() < Date::new(2026, 4, 2).unwrap());
    }

    #[test]
    fn an_earlier_month_is_smaller() {
        let december = Month::new(2026, 12).unwrap();
        let january = Month::new(2027, 1).unwrap();

        assert!(december < january);
        assert!(Month::new(2026, 11).unwrap() < december);
    }

    #[test]
    fn error_messages_say_what_is_wrong() {
        assert_eq!(
            DateError::YearOutOfRange.to_string(),
            "the year must be between 1 and 9999"
        );
        assert_eq!(
            DateError::MonthOutOfRange.to_string(),
            "the month must be between 1 and 12"
        );
        assert_eq!(
            DateError::DayOutOfRange.to_string(),
            "the day does not exist in that month"
        );
    }
}
