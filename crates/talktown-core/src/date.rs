use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a simulation date with year, month, day and time-of-day.
/// Replaces the scattered date handling in Python's Game class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SimDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub time_of_day: TimeOfDay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TimeOfDay {
    Day,
    Night,
}

impl SimDate {
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        Self {
            year,
            month,
            day,
            time_of_day: TimeOfDay::Day,
        }
    }

    pub fn with_time(year: i32, month: u8, day: u8, time_of_day: TimeOfDay) -> Self {
        Self {
            year,
            month,
            day,
            time_of_day,
        }
    }

    /// Returns the ordinal date (days since 0001-01-01), matching Python's date.toordinal().
    pub fn ordinal(&self) -> i64 {
        let y = self.year as i64;
        let m = self.month as i64;
        let d = self.day as i64;

        // Use the same algorithm as Python's datetime
        // Days before year: 365*(y-1) + leap days before year
        let days_before_year = 365 * (y - 1) + (y - 1) / 4 - (y - 1) / 100 + (y - 1) / 400;

        // Days before month in this year
        let days_before_month = match m {
            1 => 0,
            2 => 31,
            3 => 59,
            4 => 90,
            5 => 120,
            6 => 151,
            7 => 181,
            8 => 212,
            9 => 243,
            10 => 273,
            11 => 304,
            12 => 334,
            _ => 0,
        };

        let leap_adj = if m > 2 && Self::is_leap_year(self.year) {
            1
        } else {
            0
        };

        days_before_year + days_before_month + leap_adj + d
    }

    /// Check if a year is a leap year.
    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// Returns the number of days in the given month.
    pub fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 => 31,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            3 => 31,
            4 => 30,
            5 => 31,
            6 => 30,
            7 => 31,
            8 => 31,
            9 => 30,
            10 => 31,
            11 => 30,
            12 => 31,
            _ => panic!("Invalid month: {}", month),
        }
    }

    /// Advance to the next timestep (day->night or night->next day).
    pub fn advance(&mut self) {
        match self.time_of_day {
            TimeOfDay::Day => {
                self.time_of_day = TimeOfDay::Night;
            }
            TimeOfDay::Night => {
                self.time_of_day = TimeOfDay::Day;
                self.day += 1;
                if self.day > Self::days_in_month(self.year, self.month) {
                    self.day = 1;
                    self.month += 1;
                    if self.month > 12 {
                        self.month = 1;
                        self.year += 1;
                    }
                }
            }
        }
    }

    /// Get (month, day) tuple for birthday comparisons.
    pub fn month_day(&self) -> (u8, u8) {
        (self.month, self.day)
    }

    /// Format as a human-readable date string matching Python's get_date().
    pub fn format_long(&self) -> String {
        let month_name = match self.month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "Unknown",
        };
        format!("{} {}, {}", month_name, self.day, self.year)
    }
}

impl fmt::Display for SimDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {}",
            self.year, self.month, self.day, self.time_of_day
        )
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeOfDay::Day => write!(f, "day"),
            TimeOfDay::Night => write!(f, "night"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_date() {
        let d = SimDate::new(1839, 8, 20);
        assert_eq!(d.year, 1839);
        assert_eq!(d.month, 8);
        assert_eq!(d.day, 20);
        assert_eq!(d.time_of_day, TimeOfDay::Day);
    }

    #[test]
    fn test_ordinal_known_date() {
        // Python: datetime.date(1979, 8, 19).toordinal() == 722680
        let d = SimDate::new(1979, 8, 19);
        assert_eq!(d.ordinal(), 722680);
    }

    #[test]
    fn test_ordinal_epoch() {
        // datetime.date(1, 1, 1).toordinal() == 1
        let d = SimDate::new(1, 1, 1);
        assert_eq!(d.ordinal(), 1);
    }

    #[test]
    fn test_ordinal_worldgen_start() {
        // Python: datetime.date(1839, 8, 20).toordinal() == 671547
        let d = SimDate::new(1839, 8, 20);
        assert_eq!(d.ordinal(), 671547);
    }

    #[test]
    fn test_leap_year() {
        assert!(SimDate::is_leap_year(2000));
        assert!(SimDate::is_leap_year(1904));
        assert!(!SimDate::is_leap_year(1900));
        assert!(!SimDate::is_leap_year(1839));
    }

    #[test]
    fn test_days_in_month() {
        assert_eq!(SimDate::days_in_month(2000, 2), 29);
        assert_eq!(SimDate::days_in_month(1900, 2), 28);
        assert_eq!(SimDate::days_in_month(1979, 1), 31);
        assert_eq!(SimDate::days_in_month(1979, 4), 30);
    }

    #[test]
    fn test_advance_day_to_night() {
        let mut d = SimDate::new(1979, 8, 19);
        d.advance();
        assert_eq!(d.time_of_day, TimeOfDay::Night);
        assert_eq!(d.day, 19); // Same day
    }

    #[test]
    fn test_advance_night_to_next_day() {
        let mut d = SimDate::with_time(1979, 8, 19, TimeOfDay::Night);
        d.advance();
        assert_eq!(d.time_of_day, TimeOfDay::Day);
        assert_eq!(d.day, 20);
    }

    #[test]
    fn test_advance_end_of_month() {
        let mut d = SimDate::with_time(1979, 8, 31, TimeOfDay::Night);
        d.advance();
        assert_eq!(d.month, 9);
        assert_eq!(d.day, 1);
    }

    #[test]
    fn test_advance_end_of_year() {
        let mut d = SimDate::with_time(1979, 12, 31, TimeOfDay::Night);
        d.advance();
        assert_eq!(d.year, 1980);
        assert_eq!(d.month, 1);
        assert_eq!(d.day, 1);
    }

    #[test]
    fn test_advance_leap_day() {
        let mut d = SimDate::with_time(2000, 2, 28, TimeOfDay::Night);
        d.advance();
        assert_eq!(d.month, 2);
        assert_eq!(d.day, 29);
        d.advance(); // day -> night
        d.advance(); // night -> March 1
        assert_eq!(d.month, 3);
        assert_eq!(d.day, 1);
    }

    #[test]
    fn test_format_long() {
        let d = SimDate::new(1979, 8, 19);
        assert_eq!(d.format_long(), "August 19, 1979");
    }

    #[test]
    fn test_display() {
        let d = SimDate::new(1979, 8, 19);
        assert_eq!(format!("{}", d), "1979-08-19 day");
    }

    #[test]
    fn test_ordering() {
        let d1 = SimDate::new(1839, 8, 20);
        let d2 = SimDate::new(1979, 8, 19);
        assert!(d1 < d2);
    }

    #[test]
    fn test_month_day() {
        let d = SimDate::new(1979, 2, 29);
        assert_eq!(d.month_day(), (2, 29));
    }
}
