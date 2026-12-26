//! What the watch shows: the time here and in ten cities. It changes the page once a minute, and when a button is
//! pressed, so nothing is drawn in between.

use std::time::Duration;

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::{Timestamp, Unit};
use ruin::document::{EventKind, NodeId};
use ruin::{Document, UpdateRate};

/// The cities, by their button's `id`, and what the time zone database calls their time.
const CITIES: [(&str, &str); 10] = [
    ("honolulu", "Pacific/Honolulu"),
    ("los-angeles", "America/Los_Angeles"),
    ("new-york", "America/New_York"),
    ("sao-paulo", "America/Sao_Paulo"),
    ("london", "Europe/London"),
    ("paris", "Europe/Paris"),
    ("nairobi", "Africa/Nairobi"),
    ("mumbai", "Asia/Kolkata"),
    ("tokyo", "Asia/Tokyo"),
    ("sydney", "Australia/Sydney"),
];

/// How long the ring round the screen is, in its own units: 2π times its radius of 48.
const RING: f32 = 301.6;

const SKIES: [&str; 4] = ["night", "dawn", "day", "dusk"];

struct City {
    button: NodeId,
    /// Its line under the name, and its time.
    day: NodeId,
    time: NodeId,
    name: String,
    zone: TimeZone,
}

/// What the user chose, kept between runs as a line of text: `24 tokyo`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub hours_24: bool,
    /// The city shown on the face, by its button's `id`.
    pub pinned: Option<String>,
}

impl Choice {
    pub fn read(line: &str) -> Choice {
        let mut words = line.split_whitespace();
        Choice {
            hours_24: words.next() == Some("24"),
            pinned: words
                .next()
                .filter(|id| CITIES.iter().any(|(city, _)| city == id))
                .map(str::to_owned),
        }
    }

    pub fn line(&self) -> String {
        let hours = if self.hours_24 { "24" } else { "12" };
        format!("{hours} {}", self.pinned.as_deref().unwrap_or(""))
    }
}

pub struct Clock {
    here: TimeZone,
    cities: Vec<City>,
    choice: Choice,
    /// What the page last showed: the minute, by the clock, and whether the screen was dimmed.
    shown: Option<(i64, bool)>,
}

impl Clock {
    /// The clock on `doc`, which is `page.html`, for someone in the time zone `here`.
    pub fn new(doc: &mut Document, here: TimeZone, choice: Choice) -> Clock {
        doc.set_event_log(true);
        let cities = CITIES
            .iter()
            .filter_map(|(id, zone)| {
                let button = doc.element_by_id(id)?;
                let mut parts = doc.tree().children(button);
                let (name, day, time) = (parts.next()?, parts.next()?, parts.next()?);
                let name = doc.tree().children(name).next()?;
                Some(City {
                    button,
                    day,
                    time,
                    name: doc.tree().node(name).text()?.to_owned(),
                    // A watch whose database lacks a zone leaves its city out.
                    zone: TimeZone::get(zone).ok()?,
                })
            })
            .collect();
        Clock {
            here,
            cities,
            choice,
            shown: None,
        }
    }

    pub fn choice(&self) -> &Choice {
        &self.choice
    }

    /// Takes in what was pressed since the last call, and shows `now`. Returns whether the user chose something.
    pub fn update(&mut self, doc: &mut Document, now: Timestamp) -> bool {
        let mut chose = false;
        let pressed: Vec<NodeId> = doc
            .events()
            .iter()
            .filter(|event| event.kind == EventKind::Activated)
            .map(|event| event.node)
            .collect();
        for button in pressed {
            let id = doc.attr(button, "id").unwrap_or_default().to_owned();
            if id == "face" {
                self.choice.hours_24 = !self.choice.hours_24;
            } else if self.choice.pinned.as_ref() == Some(&id) {
                self.choice.pinned = None;
            } else {
                self.choice.pinned = Some(id);
            }
            chose = true;
        }
        let dimmed = doc.media_screen().update == UpdateRate::Slow;
        let minute = now.as_second().div_euclid(60);
        if chose || self.shown != Some((minute, dimmed)) {
            self.shown = Some((minute, dimmed));
            self.show(doc, now);
        }
        chose
    }

    fn show(&self, doc: &mut Document, now: Timestamp) {
        let here = now.to_zoned_datetime(self.here.clone());
        put(doc, "day", &here.strftime("%a %-d %b").to_string());
        put(doc, "time", &self.time(here.time()));
        if let Some(ring) = doc.element_by_id("past") {
            let old = RING * f32::from(here.minute()) / 60.0;
            // A round end at no length would be a dot.
            let color = if old == 0.0 { "; stroke: none" } else { "" };
            doc.set_attr(ring, "style", Some(&format!("stroke-dasharray: {old:.1} 1000{color}")));
        }
        let mut pinned = String::new();
        for city in &self.cities {
            let there = now.to_zoned_datetime(city.zone.clone());
            let time = self.time(there.time());
            let day = which_day(there.date(), here.date());
            let apart = apart(there.offset().seconds() - here.offset().seconds());
            doc.set_text(city.day, &format!("{day}, {apart}"));
            doc.set_text(city.time, &time);
            for sky in SKIES {
                doc.set_class(city.button, sky, sky == sky_at(there.hour()));
            }
            let on = self.choice.pinned.is_some() && doc.attr(city.button, "id") == self.choice.pinned.as_deref();
            doc.set_class(city.button, "on", on);
            if on {
                pinned = format!("{} {time}", city.name);
            }
        }
        put(doc, "pinned", &pinned);
    }

    fn time(&self, time: Time) -> String {
        if self.choice.hours_24 {
            time.strftime("%H:%M").to_string()
        } else {
            time.strftime("%-I:%M").to_string()
        }
    }
}

/// How long until the minute after `now` starts.
pub fn next_minute(now: Timestamp) -> Duration {
    let into = now.as_millisecond().rem_euclid(60_000);
    // A little past it, as a timer may be early.
    Duration::from_millis((60_000 - into) as u64 + 20)
}

fn put(doc: &mut Document, id: &str, text: &str) {
    if let Some(node) = doc.element_by_id(id) {
        doc.set_text(node, text);
    }
}

fn which_day(there: Date, here: Date) -> &'static str {
    match here.until((Unit::Day, there)).map(|days| days.get_days()) {
        Ok(1) => "Tomorrow",
        Ok(-1) => "Yesterday",
        _ => "Today",
    }
}

/// How far a clock there is ahead: `+5½h`.
fn apart(seconds: i32) -> String {
    let sign = if seconds < 0 { "−" } else { "+" };
    let minutes = seconds.unsigned_abs() / 60;
    let part = match minutes % 60 {
        0 => "",
        15 => "¼",
        30 => "½",
        45 => "¾",
        _ => "~",
    };
    match minutes / 60 {
        0 if part.is_empty() => "same time".to_owned(),
        0 => format!("{sign}{part}h"),
        hours => format!("{sign}{hours}{part}h"),
    }
}

fn sky_at(hour: i8) -> &'static str {
    match hour {
        5..=7 => "dawn",
        8..=16 => "day",
        17..=19 => "dusk",
        _ => "night",
    }
}
