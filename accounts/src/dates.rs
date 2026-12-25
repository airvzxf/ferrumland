//! The days of the calendar, and the lines that `ferrumland restore` uses to
//! keep the dates of the accounts. Everything is in UTC.

use std::{fmt, str::FromStr};
use uuid::Uuid;

/// A day, counted from the first one of 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(pub i64);

impl Day {
    /// The day of a moment, in Unix seconds.
    pub fn of(time: i64) -> Self { Self(time.div_euclid(24 * 60 * 60)) }

    /// The year, the month and the day of the month, both from 1.
    pub fn date(self) -> (i64, usize, i64) {
        // In years that start in March, the day that some have is the last one. All
        // the cycles of 400 years, of 146097 days, are the same.
        // <https://howardhinnant.github.io/date_algorithms.html#civil_from_days>
        let days = self.0 + 719_468;
        let (cycle, day) = (days.div_euclid(146_097), days.rem_euclid(146_097));
        let year = (day - day / 1460 + day / 36524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let (month, next_year) = if month < 10 {
            (month + 3, 0)
        } else {
            (month - 9, 1)
        };
        let month = usize::try_from(month).expect("it is from 1 to 12");
        (cycle * 400 + year + next_year, month, day)
    }
}

/// As `2027-01-07`.
impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.date();
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

/// The dates of an account that decide when it is deleted. As a text, they are
/// its uuid and the three columns of the database, with `-` for the empty ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dates {
    pub uuid: Uuid,
    pub last_used: Option<i64>,
    pub delete_requested: bool,
    pub request_changed_at: Option<i64>,
}

impl fmt::Display for Dates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = |date: Option<i64>| date.map_or("-".to_owned(), |date| date.to_string());
        write!(
            f,
            "{} {} {} {}",
            self.uuid,
            text(self.last_used),
            u8::from(self.delete_requested),
            text(self.request_changed_at)
        )
    }
}

impl FromStr for Dates {
    /// There is only one: the line is not valid.
    type Err = ();

    fn from_str(line: &str) -> Result<Self, ()> {
        let date = |text: &str| match text {
            "-" => Ok(None),
            _ => text
                .parse()
                .ok()
                .filter(|date| *date >= 0)
                .map(Some)
                .ok_or(()),
        };
        let fields: Vec<&str> = line.split(' ').collect();
        let [uuid, last_used, delete_requested, request_changed_at] = fields[..] else {
            return Err(());
        };
        let dates = Self {
            uuid: uuid.parse().map_err(|_| ())?,
            last_used: date(last_used)?,
            delete_requested: match delete_requested {
                "0" => false,
                "1" => true,
                _ => return Err(()),
            },
            request_changed_at: date(request_changed_at)?,
        };
        // Who asked for the deletion did it at some moment.
        if dates.delete_requested && dates.request_changed_at.is_none() {
            return Err(());
        }
        Ok(dates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_have_their_date() {
        for (time, date) in [
            (0, "1970-01-01"),
            (-1, "1969-12-31"),
            (951_782_400, "2000-02-29"),
            (951_868_800, "2000-03-01"),
            (1_798_070_400, "2026-12-24"),
            (1_798_761_599, "2026-12-31"),
            (1_798_761_600, "2027-01-01"),
            (1_835_395_200, "2028-02-29"),
            (4_107_542_399, "2100-02-28"),
            (4_107_542_400, "2100-03-01"),
        ] {
            assert_eq!(Day::of(time).to_string(), date, "{time}");
        }
        // One after another, for more than the 400 years of a cycle.
        let mut last = Day(-1).date();
        for day in 0..150_000 {
            let date = Day(day).date();
            let (year, month, _) = last;
            let next = [
                (year, month, last.2 + 1),
                (year, month + 1, 1),
                (year + 1, 1, 1),
            ];
            assert!(next.contains(&date), "{last:?} {date:?}");
            assert!((1..=12).contains(&date.1) && (1..=31).contains(&date.2));
            last = date;
        }
        assert_eq!(last, (2380, 9, 7));
    }

    #[test]
    fn lines_are_read_as_they_are_written() {
        let uuid = "67e55044-10b1-426f-9247-bb680e5fe0c8";
        for dates in ["20811 0 -", "20811 1 1798070400", "- 0 0", "- 0 -"] {
            let line = format!("{uuid} {dates}");
            let read: Dates = line.parse().unwrap();
            assert_eq!(read.to_string(), line);
        }
        for line in [
            "",
            uuid,
            "20811 0 - -",
            &format!("{uuid} 20811 0"),
            &format!("{uuid} 20811 0 - -"),
            &format!("{uuid}  20811 0 -"),
            &format!("{uuid} 20811 0 - "),
            &format!("{uuid} 20811 2 -"),
            &format!("{uuid} 20811 - -"),
            &format!("{uuid} -1 0 -"),
            &format!("{uuid} 20811 0 -1"),
            &format!("{uuid} 20811 0 1.5"),
            &format!("{uuid} 99999999999999999999 0 -"),
            // It waits since nobody knows when.
            &format!("{uuid} 20811 1 -"),
        ] {
            assert_eq!(line.parse::<Dates>(), Err(()), "{line:?}");
        }
    }
}
