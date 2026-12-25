//! `type="date"`, `"month"`, `"week"`, `"time"` and `"datetime-local"`: what their values are, for whether one is a
//! date, and in its `min`, `max` and `step`. A value is a number in the type's own unit, as HTML has it: seconds, or
//! months.

/// An input that takes a date or a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateKind {
    Date,
    Month,
    Week,
    Time,
    DateTime,
}

/// The types, by their names in `type`.
pub const DATE_TYPES: [(&str, DateKind); 5] = [
    ("date", DateKind::Date),
    ("month", DateKind::Month),
    ("week", DateKind::Week),
    ("time", DateKind::Time),
    ("datetime-local", DateKind::DateTime),
];

const DAY: f64 = 86_400.0;

impl DateKind {
    /// The kind an `input` with `type` is, if it's one.
    pub fn of(type_name: &str) -> Option<DateKind> {
        let t = type_name.trim();
        DATE_TYPES
            .iter()
            .find(|(n, _)| t.eq_ignore_ascii_case(n))
            .map(|&(_, k)| k)
    }

    /// How its value is written, as an empty field says it.
    pub fn hint(self) -> &'static str {
        match self {
            DateKind::Date => "yyyy-mm-dd",
            DateKind::Month => "yyyy-mm",
            DateKind::Week => "yyyy-Www",
            DateKind::Time => "hh:mm",
            DateKind::DateTime => "yyyy-mm-ddThh:mm",
        }
    }

    /// `value` as a number: months from January 1970 for a month, and for the rest, seconds from the start of 1970 (or
    /// of the day). `None` when it isn't written as one, or there's no such day.
    pub fn number(self, value: &str) -> Option<f64> {
        match self {
            DateKind::Date => Some(days(date(value)?) as f64 * DAY),
            DateKind::Month => {
                let (y, m) = month(value)?;
                Some(((y - 1970) * 12 + m - 1) as f64)
            }
            DateKind::Week => {
                let (y, w) = value.split_once("-W")?;
                let (y, w) = (year(y)?, digits(w, 2)?);
                // The week with the year's first Thursday is its first.
                let first = days((y, 1, 4));
                let monday = first - (first + 3).rem_euclid(7);
                let next = days((y + 1, 1, 4));
                let end = next - (next + 3).rem_euclid(7);
                let start = monday + (w - 1) * 7;
                (w >= 1 && start < end).then_some(start as f64 * DAY)
            }
            DateKind::Time => time(value),
            DateKind::DateTime => {
                let (d, t) = value.split_once(['T', ' '])?;
                Some(days(date(d)?) as f64 * DAY + time(t)?)
            }
        }
    }

    /// How far apart values are without a `step`, and what one of a `step` is: a day, a month, a week, a minute; and a
    /// second for a time's.
    pub fn step(self) -> (f64, f64) {
        match self {
            DateKind::Date => (DAY, DAY),
            DateKind::Month => (1.0, 1.0),
            DateKind::Week => (7.0 * DAY, 7.0 * DAY),
            DateKind::Time | DateKind::DateTime => (60.0, 1.0),
        }
    }

    /// Where its steps count from, without a `min`: 1970's first week starts on the Monday before it.
    pub fn base(self) -> f64 {
        match self {
            DateKind::Week => -3.0 * DAY,
            _ => 0.0,
        }
    }
}

fn digits(s: &str, count: usize) -> Option<i64> {
    (s.len() == count && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
}

fn year(s: &str) -> Option<i64> {
    let y = (s.len() >= 4 && s.len() <= 6).then(|| digits(s, s.len()))??;
    (y > 0).then_some(y)
}

fn month(s: &str) -> Option<(i64, i64)> {
    let (y, m) = s.split_once('-')?;
    let (y, m) = (year(y)?, digits(m, 2)?);
    (1..=12).contains(&m).then_some((y, m))
}

fn date(s: &str) -> Option<(i64, i64, i64)> {
    let (ym, d) = s.rsplit_once('-')?;
    let (y, m) = month(ym)?;
    let d = digits(d, 2)?;
    (1..=month_length(y, m)).contains(&d).then_some((y, m, d))
}

/// How many days month `m` (1 to 12) of year `y` has.
pub fn month_length(y: i64, m: i64) -> i64 {
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    match m {
        2 => 28 + i64::from(leap),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The year, month and day `days` from 1970-01-01: what [`days`] is given.
pub fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z.rem_euclid(146_097);
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let m = (5 * of_year + 2) / 153;
    let d = of_year - (153 * m + 2) / 5 + 1;
    let m = if m < 10 { m + 3 } else { m - 9 };
    (year + era * 400 + i64::from(m <= 2), m, d)
}

/// Days from 1970-01-01 in the Gregorian calendar.
pub fn days((y, m, d): (i64, i64, i64)) -> i64 {
    // Years from March, so a leap day is their last.
    let y = if m <= 2 { y - 1 } else { y };
    let (era, m) = (y.div_euclid(400), (m + 9) % 12);
    let of_era = y.rem_euclid(400);
    let of_year = (153 * m + 2) / 5 + d - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// Seconds into the day: `09:30`, `09:30:15` or `09:30:15.250`.
fn time(s: &str) -> Option<f64> {
    let (h, rest) = s.split_once(':')?;
    let (m, seconds) = rest.split_once(':').map_or((rest, None), |(m, s)| (m, Some(s)));
    let (h, m) = (digits(h, 2)?, digits(m, 2)?);
    let seconds = match seconds {
        None => 0.0,
        Some(s) => {
            let (whole, part) = s.split_once('.').map_or((s, None), |(w, p)| (w, Some(p)));
            let whole = digits(whole, 2).filter(|&s| s < 60)? as f64;
            match part {
                None => whole,
                Some(p) if (1..=3).contains(&p.len()) => {
                    whole + digits(p, p.len())? as f64 / 10f64.powi(p.len() as i32)
                }
                Some(_) => return None,
            }
        }
    };
    (h < 24 && m < 60).then_some((h * 3600 + m * 60) as f64 + seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_times_are_read_as_html_reads_them() {
        for (kind, value, want) in [
            (DateKind::Date, "1970-01-01", Some(0.0)),
            (DateKind::Date, "1970-03-01", Some(59.0 * DAY)),
            (DateKind::Date, "2000-02-29", Some(11_016.0 * DAY)),
            (DateKind::Date, "1969-12-31", Some(-DAY)),
            (DateKind::Date, "2001-02-29", None),
            (DateKind::Date, "2001-2-9", None),
            (DateKind::Date, "tomorrow", None),
            (DateKind::Month, "1971-02", Some(13.0)),
            (DateKind::Month, "1971-13", None),
            (DateKind::Week, "1970-W01", Some(-3.0 * DAY)),
            (DateKind::Week, "2020-W53", Some(18_624.0 * DAY)),
            (DateKind::Week, "2021-W53", None),
            (DateKind::Time, "09:30", Some(34_200.0)),
            (DateKind::Time, "09:30:15.25", Some(34_215.25)),
            (DateKind::Time, "24:00", None),
            (DateKind::Time, "9:30", None),
            (DateKind::DateTime, "1970-01-02T00:01", Some(DAY + 60.0)),
        ] {
            assert_eq!(kind.number(value), want, "{value}");
        }
        for day in (-800_000..800_000).step_by(97) {
            assert_eq!(days(civil(day)), day);
        }
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
