//! What a snippet's variables are, by VS Code's names for them: what's around the cursor, the file, the time and the rest.

use std::hash::{BuildHasher, Hasher, RandomState};

use ruin_css::{Change, SetError};

use super::Editor;
use super::motion::indentation;
use super::text::{Selection, plain};
use super::words;

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

#[rustfmt::skip]
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

/// What the app says that some are.
#[derive(Debug, Default)]
pub(super) struct Variables(Vec<(String, String)>);

impl Variables {
    fn get(&self, name: &str) -> Option<&str> {
        let found = self.0.iter().find(|(known, _)| known == name);
        found.map(|(_, value)| value.as_str())
    }

    /// One that the editor can't know by itself: the app says what it is, or it's read from another that the app says.
    fn of_app(&self, name: &str) -> Option<String> {
        if let Some(value) = self.get(name) {
            return Some(value.to_owned());
        }
        let file = || self.get("TM_FILEPATH").map(split);
        let value = match name {
            "TM_FILENAME" => file()?.1,
            "TM_FILENAME_BASE" => {
                let (_, name) = file()?;
                match name.rfind('.') {
                    None | Some(0) => name,
                    Some(dot) => &name[..dot],
                }
            }
            "TM_DIRECTORY" => file()?.0,
            "TM_DIRECTORY_BASE" => split(file()?.0).1,
            "RELATIVE_FILEPATH" => {
                let path = self.get("TM_FILEPATH")?;
                let inside = self.get("WORKSPACE_FOLDER").and_then(|folder| {
                    let rest = path.strip_prefix(folder.trim_end_matches(is_slash))?;
                    rest.strip_prefix(is_slash)
                });
                inside.unwrap_or(path)
            }
            "WORKSPACE_NAME" => split(self.get("WORKSPACE_FOLDER")?.trim_end_matches(is_slash)).1,
            _ => return self.time(name),
        };
        Some(value.to_owned())
    }

    fn time(&self, name: &str) -> Option<String> {
        let name = name.strip_prefix("CURRENT_")?;
        let zone = self.get("CURRENT_TIMEZONE_OFFSET").and_then(minutes).unwrap_or(0);
        let now = || match self.get("CURRENT_MILLISECONDS_UNIX") {
            Some(given) => given.parse().ok(),
            None => now(),
        };
        let time = || Some(Time::new(now()? + zone * 60_000));
        let two = |n: i64| format!("{n:02}");
        Some(match name {
            "MILLISECONDS_UNIX" => now()?.to_string(),
            "SECONDS_UNIX" => now()?.div_euclid(1000).to_string(),
            "TIMEZONE_OFFSET" => "+00:00".to_owned(),
            "TIMEZONE_NAME" if zone == 0 => "UTC".to_owned(),
            "YEAR" => time()?.year.to_string(),
            "YEAR_SHORT" => two(time()?.year.rem_euclid(100)),
            "MONTH" => two(time()?.month as i64 + 1),
            "MONTH_NAME" => MONTHS[time()?.month].to_owned(),
            "MONTH_NAME_SHORT" => MONTHS[time()?.month][..3].to_owned(),
            "DATE" => two(time()?.date),
            "DAY_NAME" => DAYS[time()?.day].to_owned(),
            "DAY_NAME_SHORT" => DAYS[time()?.day][..3].to_owned(),
            "HOUR" => two(time()?.rest / 3_600_000),
            "MINUTE" => two(time()?.rest / 60_000 % 60),
            "SECOND" => two(time()?.rest / 1000 % 60),
            "MILLISECOND" => format!("{:03}", time()?.rest % 1000),
            _ => return None,
        })
    }
}

fn is_slash(c: char) -> bool {
    c == '/' || c == '\\'
}

/// A path's folder and the name in it.
fn split(path: &str) -> (&str, &str) {
    match path.rfind(is_slash) {
        // The slash is the folder's own name when nothing is before it.
        Some(0) => (&path[..1], &path[1..]),
        Some(last) => (&path[..last], &path[last + 1..]),
        None => ("", path),
    }
}

/// How many minutes a time zone such as `+05:30` is ahead.
fn minutes(zone: &str) -> Option<i64> {
    let (sign, rest) = match zone.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, zone.strip_prefix('+').unwrap_or(zone)),
    };
    let (hours, minutes) = rest.split_once(':')?;
    let (hours, minutes): (i64, i64) = (hours.parse().ok()?, minutes.parse().ok()?);
    ((0..=24).contains(&hours) && (0..60).contains(&minutes)).then_some(sign * (hours * 60 + minutes))
}

/// Milliseconds since 1970, or nothing where there's no clock.
fn now() -> Option<i64> {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    return None;
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        since.ok()?.as_millis().try_into().ok()
    }
}

struct Time {
    year: i64,
    /// From 0.
    month: usize,
    date: i64,
    /// Of the week, from Sunday.
    day: usize,
    /// Milliseconds since midnight.
    rest: i64,
}

impl Time {
    fn new(millis: i64) -> Time {
        let (days, rest) = (millis.div_euclid(86_400_000), millis.rem_euclid(86_400_000));
        // Years that begin in March have the leap day at their end, and repeat every 400 of them.
        let since = days + 719_468;
        let (era, of_era) = (since.div_euclid(146_097), since.rem_euclid(146_097));
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let from_march = (5 * of_year + 2) / 153;
        let month = (from_march + 2) % 12;
        Time {
            year: year + era * 400 + i64::from(month < 2),
            month: month as usize,
            date: of_year - (153 * from_march + 2) / 5 + 1,
            day: (days + 4).rem_euclid(7) as usize,
            rest,
        }
    }
}

/// A number that's another each time. It's nothing to keep a secret with.
fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

fn is_random(name: &str) -> Option<String> {
    Some(match name {
        "RANDOM" => format!("{:06}", random() % 1_000_000),
        "RANDOM_HEX" => format!("{:06x}", random() & 0xff_ffff),
        "UUID" => {
            let (a, b) = (random(), random());
            format!(
                "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
                a >> 32,
                a >> 16 & 0xffff,
                a & 0xfff,
                b >> 48 & 0x3fff | 0x8000,
                b & 0xffff_ffff_ffff
            )
        }
        _ => return None,
    })
}

/// The cursor that a snippet is put in at.
pub(super) struct At {
    pub(super) selection: Selection,
    pub(super) nth: usize,
    pub(super) of: usize,
}

/// VS Code's, other than those that start with `CURRENT_`.
#[rustfmt::skip]
const KNOWN: &[&str] = &[
    "SELECTION", "CLIPBOARD", "TM_SELECTED_TEXT", "TM_CURRENT_LINE", "TM_CURRENT_WORD", "TM_LINE_INDEX",
    "TM_LINE_NUMBER", "TM_FILENAME", "TM_FILENAME_BASE", "TM_DIRECTORY", "TM_DIRECTORY_BASE", "TM_FILEPATH",
    "CURSOR_INDEX", "CURSOR_NUMBER", "RELATIVE_FILEPATH", "BLOCK_COMMENT_START", "BLOCK_COMMENT_END", "LINE_COMMENT",
    "WORKSPACE_NAME", "WORKSPACE_FOLDER", "RANDOM", "RANDOM_HEX", "UUID",
];

impl Editor {
    /// Says what a variable is in the snippets that are put in from then on. None takes that back.
    ///
    /// Snippets have VS Code's variables. Those about the text, such as `TM_SELECTED_TEXT`, the editor knows by itself.
    /// Those about what's outside it are for you to say, and then these are known too:
    ///
    /// - `TM_FILEPATH`, the file's whole path: `TM_FILENAME`, `TM_FILENAME_BASE`, `TM_DIRECTORY`, `TM_DIRECTORY_BASE` and
    ///   `RELATIVE_FILEPATH`.
    /// - `WORKSPACE_FOLDER`, the project's folder: `WORKSPACE_NAME`.
    /// - `CURRENT_TIMEZONE_OFFSET`, such as `+02:00`: every other about the time, which is UTC without it. Where a program
    ///   has no clock, as in a browser, say `CURRENT_MILLISECONDS_UNIX` too.
    /// - `CLIPBOARD`, which has to be said again when it changes.
    ///
    /// Any other name goes as well, for snippets of your own.
    pub fn set_snippet_variable(&mut self, name: &str, value: Option<&str>) -> Change {
        if name.is_empty() {
            return Change::Failed(SetError::Invalid);
        }
        let all = &mut self.variables.0;
        let at = all.iter().position(|(known, _)| known == name);
        match (at, value) {
            (None, None) => Change::Unchanged,
            (Some(at), Some(value)) if all[at].1 == value => Change::Unchanged,
            (Some(at), Some(value)) => {
                all[at].1 = value.to_owned();
                Change::Changed
            }
            (Some(at), None) => {
                all.remove(at);
                Change::Changed
            }
            (None, Some(value)) => {
                all.push((name.to_owned(), value.to_owned()));
                Change::Changed
            }
        }
    }

    /// Whether a snippet's variable is one that VS Code has or the app gave.
    pub(super) fn knows_variable(&self, name: &str) -> bool {
        name.starts_with("CURRENT_") || KNOWN.contains(&name) || self.variables.get(name).is_some()
    }

    /// What a variable is at a cursor, after `before` in its snippet.
    pub(super) fn variable(&self, name: &str, before: Option<&str>, at: &At) -> Option<String> {
        let caret = at.selection.caret;
        let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        let comments = &self.rules.comments;
        let value = match name {
            "SELECTION" | "TM_SELECTED_TEXT" => return self.selected(before, at.selection),
            "TM_CURRENT_LINE" => Some(self.text.line(caret.line).to_owned()),
            "TM_CURRENT_WORD" => words::at(&self.text, caret).map(|word| self.text.slice(word)),
            "TM_LINE_INDEX" => Some(caret.line.to_string()),
            "TM_LINE_NUMBER" => Some((caret.line + 1).to_string()),
            "CURSOR_INDEX" => Some(at.nth.to_string()),
            "CURSOR_NUMBER" => Some((at.nth + 1).to_string()),
            "CLIPBOARD" => {
                let copied = self.variables.get(name).and_then(some)?;
                let copied = plain(&copied);
                let lines: Vec<&str> = copied.split('\n').filter(|line| !line.trim().is_empty()).collect();
                // Each cursor gets a line of its own when there are as many.
                Some(if lines.len() == at.of { lines[at.nth] } else { &copied }.to_owned())
            }
            "LINE_COMMENT" => comments.line.as_deref().and_then(some),
            "BLOCK_COMMENT_START" => comments.block.as_ref().and_then(|(start, _)| some(start)),
            "BLOCK_COMMENT_END" => comments.block.as_ref().and_then(|(_, end)| some(end)),
            _ => self.variables.of_app(name).or_else(|| is_random(name)),
        };
        value.map(|value| plain(&value).into_owned())
    }

    /// What's selected, its lines indented as what goes around it.
    fn selected(&self, before: Option<&str>, selection: Selection) -> Option<String> {
        if selection.is_empty() {
            return None;
        }
        let text = self.text.slice(selection.range());
        let start = selection.start();
        let here = indentation(&self.text.line(start.line)[..start.at]);
        let before = before.map_or(here, |text| indentation(text.rsplit('\n').next().unwrap_or("")));
        let common = (before.bytes().zip(here.bytes())).take_while(|(a, b)| a == b).count();
        Some(text.replace('\n', &format!("\n{}", &before[common..])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(all: &[(&str, &str)]) -> Variables {
        Variables(all.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect())
    }

    #[test]
    fn a_path_says_the_rest_about_a_file() {
        let of = |path: &str, folder: &str| {
            let all = said(&[("TM_FILEPATH", path), ("WORKSPACE_FOLDER", folder)]);
            [
                "TM_FILENAME",
                "TM_FILENAME_BASE",
                "TM_DIRECTORY",
                "TM_DIRECTORY_BASE",
                "RELATIVE_FILEPATH",
                "WORKSPACE_NAME",
            ]
            .map(|name| all.of_app(name).unwrap())
            .join("|")
        };
        assert_eq!(
            of("/foo/src/text.d.ts", "/foo"),
            "text.d.ts|text.d|/foo/src|src|src/text.d.ts|foo"
        );
        assert_eq!(
            of("C:\\foo\\.profile", "C:\\bar\\"),
            ".profile|.profile|C:\\foo|foo|C:\\foo\\.profile|bar"
        );
        assert_eq!(of("text", "/foo"), "text|text|||text|foo");
        assert_eq!(said(&[]).of_app("TM_FILENAME"), None);
    }

    #[test]
    fn the_time_is_in_the_apps_zone() {
        let at = |millis: &str, zone: &str| {
            let all = said(&[("CURRENT_MILLISECONDS_UNIX", millis), ("CURRENT_TIMEZONE_OFFSET", zone)]);
            "YEAR YEAR_SHORT MONTH DATE HOUR MINUTE SECOND MILLISECOND DAY_NAME_SHORT MONTH_NAME SECONDS_UNIX"
                .split(' ')
                .map(|name| all.of_app(&format!("CURRENT_{name}")).unwrap())
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(at("0", "+00:00"), "1970 70 01 01 00 00 00 000 Thu January 0");
        assert_eq!(
            at("951782399007", "-00:30"),
            "2000 00 02 28 23 29 59 007 Mon February 951782399"
        );
        assert_eq!(
            at("951782400000", "+05:45"),
            "2000 00 02 29 05 45 00 000 Tue February 951782400"
        );
        assert_eq!(
            at("1798761599999", "+00:00"),
            "2026 26 12 31 23 59 59 999 Thu December 1798761599"
        );
        assert_eq!(said(&[]).of_app("CURRENT_TIMEZONE_OFFSET").unwrap(), "+00:00");
        assert!(said(&[]).of_app("CURRENT_YEAR").unwrap() >= "2026".to_owned());
    }

    #[test]
    fn a_random_one_is_another_each_time() {
        for (name, long) in [("RANDOM", 6), ("RANDOM_HEX", 6), ("UUID", 36)] {
            let (a, b) = (is_random(name).unwrap(), is_random(name).unwrap());
            assert_eq!((a.len(), b.len()), (long, long));
            assert!(name == "RANDOM" || a != b, "{a}");
        }
        let id = is_random("UUID").unwrap();
        assert_eq!((&id[14..15], id.matches('-').count()), ("4", 4));
    }
}
