//! What goes over: steps of changes, and what the other end asks for, as JSON.

use std::fmt::Write;

use crate::dom::json::{self, Value};
use crate::paint::Translate;

/// The changes of a page from one look at it to the next.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// Counts up by one for each step a [`Source`](super::Source) made. A [`Player`](super::Player) that misses one
    /// needs the whole page again.
    pub number: u64,
    /// The page's own clock ([`Document::time`](crate::Document::time)), in seconds.
    pub time: f64,
    /// Whether it's the whole page, for a player to start from: what it had before goes.
    pub whole: bool,
    /// In the order to make them.
    pub changes: Vec<Change>,
}

/// One change. Elements and texts go by numbers, which the source gives them as it first sends them and never uses
/// again; 0 is the page itself, which the outermost elements are in. In JSON each is a list, its name first.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Change {
    /// The size the page is laid out at, in CSS pixels. `["size", 1280, 720]`
    Size { width: f32, height: f32 },
    /// The page's style sheets, in order, in place of those before. `["sheets", ["p { color: red }"]]`
    Sheets(Vec<String>),
    /// A new element in `parent`, before its child `before` (0: after its last), with its attributes' names and
    /// values. `["element", 7, 2, 0, "p", ["class", "big"]]`
    Element {
        id: u32,
        parent: u32,
        before: u32,
        tag: String,
        attrs: Vec<(String, String)>,
    },
    /// A new text. `["text", 8, 7, 0, "Hello"]`
    Text {
        id: u32,
        parent: u32,
        before: u32,
        text: String,
    },
    /// Another text in place of a text's own. `["write", 8, "Bye"]`
    Write { id: u32, text: String },
    /// An attribute has another value, or went away. `["attr", 7, "class", "small"]`, `["attr", 7, "class", null]`
    Attr {
        id: u32,
        name: String,
        value: Option<String>,
    },
    /// An element or text, with what's in it, goes elsewhere. `["move", 8, 2, 0]`
    Move { id: u32, parent: u32, before: u32 },
    /// The app moved an element's box ([`Document::set_offset`](crate::Document::set_offset)): pixels, then percent
    /// of its own size. `["offset", 7, 10, 20, 0, 0]`
    Offset { id: u32, by: Translate },
    /// How far an element is scrolled. `["scroll", 7, 0, 120]`
    Scroll { id: u32, x: f32, y: f32 },
    /// What a field, a slider or a select has. Never sent for a field that is or was a password's. `["value", 7, "Ada"]`
    Value { id: u32, value: String },
    /// Whether a checkbox or radio button is checked. `["checked", 7, true]`
    Checked { id: u32, on: bool },
    /// It's gone, with what's in it. `["remove", 7]`
    Remove { id: u32 },
    /// An element's animations start again. `["restart", 7]`
    Restart { id: u32 },
    /// In a whole page: the element's animation `name` began `seconds` ago, its delay included. `pseudo` is empty, or
    /// the element's generated box it's on (`::before`), and `nth` how many more of that name the element has after
    /// it. `["animation", 7, "", "spin", 0, 3.25]`
    Animation {
        id: u32,
        pseudo: String,
        name: String,
        nth: u32,
        seconds: f64,
    },
}

/// What someone at the other end did, for the page's own app to decide about: see
/// [`Source::answer`](super::Source::answer).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Ask {
    /// They clicked an element. `["activate", 7]`
    Activate { id: u32 },
    /// They set a field, a slider or a select. `["value", 7, "Ada"]`
    Value { id: u32, value: String },
}

/// Why a text isn't a step or an ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable(String);

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unreadable {}

impl From<json::ParseError> for Unreadable {
    fn from(e: json::ParseError) -> Unreadable {
        Unreadable(e.to_string())
    }
}

fn wrong(what: &str) -> Unreadable {
    Unreadable(what.to_owned())
}

/// Seconds, to the millisecond.
fn millis(v: f64) -> f64 {
    if v.is_finite() {
        (v * 1000.0).round() / 1000.0
    } else {
        0.0
    }
}

fn whole_number(v: &Value) -> Option<u32> {
    let n = v.as_f64()?;
    (n.trunc() == n && (0.0..=f64::from(u32::MAX)).contains(&n)).then_some(n as u32)
}

impl Step {
    /// `{"step":12,"time":3.5,"whole":false,"changes":[...]}`, on one line.
    pub fn to_json(&self) -> String {
        let mut out = format!(
            "{{\"step\":{},\"time\":{},\"whole\":{},\"changes\":[",
            self.number,
            millis(self.time),
            self.whole
        );
        for (i, c) in self.changes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            c.write(&mut out);
        }
        out.push_str("]}");
        out
    }

    /// Reads what [`Step::to_json`] wrote. A kind of change this Ruin doesn't know is left out.
    pub fn from_json(text: &str) -> Result<Step, Unreadable> {
        let v = json::parse(text)?;
        let number = v.at("step").as_f64().filter(|n| *n >= 0.0);
        let mut changes = Vec::new();
        for c in v.at("changes").items() {
            changes.extend(Change::read(c)?);
        }
        Ok(Step {
            number: number.ok_or_else(|| wrong("a step without its number"))? as u64,
            time: v.at("time").as_f64().unwrap_or(0.0),
            whole: v.at("whole").as_bool().unwrap_or(false),
            changes,
        })
    }
}

impl Change {
    fn write(&self, out: &mut String) {
        let quote = json::string;
        let number = json::number;
        // Writing to a string can't fail.
        _ = match self {
            Change::Size { width, height } => write!(out, "[\"size\",{},{}]", number(*width), number(*height)),
            Change::Sheets(sheets) => {
                let all: Vec<String> = sheets.iter().map(|s| quote(s)).collect();
                write!(out, "[\"sheets\",[{}]]", all.join(","))
            }
            Change::Element {
                id,
                parent,
                before,
                tag,
                attrs,
            } => {
                let all: Vec<String> = attrs.iter().flat_map(|(n, v)| [quote(n), quote(v)]).collect();
                let tag = quote(tag);
                write!(out, "[\"element\",{id},{parent},{before},{tag},[{}]]", all.join(","))
            }
            Change::Text {
                id,
                parent,
                before,
                text,
            } => write!(out, "[\"text\",{id},{parent},{before},{}]", quote(text)),
            Change::Write { id, text } => write!(out, "[\"write\",{id},{}]", quote(text)),
            Change::Attr { id, name, value } => {
                let value = value.as_ref().map_or("null".into(), |v| quote(v));
                write!(out, "[\"attr\",{id},{},{value}]", quote(name))
            }
            Change::Move { id, parent, before } => write!(out, "[\"move\",{id},{parent},{before}]"),
            Change::Offset { id, by } => write!(
                out,
                "[\"offset\",{id},{},{},{},{}]",
                number(by.x),
                number(by.y),
                number(by.x_percent),
                number(by.y_percent)
            ),
            Change::Scroll { id, x, y } => write!(out, "[\"scroll\",{id},{},{}]", number(*x), number(*y)),
            Change::Value { id, value } => write!(out, "[\"value\",{id},{}]", quote(value)),
            Change::Checked { id, on } => write!(out, "[\"checked\",{id},{on}]"),
            Change::Remove { id } => write!(out, "[\"remove\",{id}]"),
            Change::Restart { id } => write!(out, "[\"restart\",{id}]"),
            Change::Animation {
                id,
                pseudo,
                name,
                nth,
                seconds,
            } => write!(
                out,
                "[\"animation\",{id},{},{},{nth},{}]",
                quote(pseudo),
                quote(name),
                millis(*seconds)
            ),
        };
    }

    /// `None` for a kind of change this Ruin doesn't know.
    fn read(v: &Value) -> Result<Option<Change>, Unreadable> {
        let v = v.items();
        let kind = v.first().and_then(Value::as_str);
        let kind = kind.ok_or_else(|| wrong("a change without its name"))?;
        let bad = || Unreadable(format!("a `{kind}` that isn't one"));
        let whole = |i: usize| v.get(i).and_then(whole_number).ok_or_else(bad);
        let float = |i: usize| {
            let n = v.get(i).and_then(Value::as_f32);
            n.filter(|n| n.is_finite()).ok_or_else(bad)
        };
        let text = |i: usize| v.get(i).and_then(Value::as_str).map(str::to_owned).ok_or_else(bad);
        let texts = |i: usize| -> Result<Vec<String>, Unreadable> {
            let list = v.get(i).ok_or_else(bad)?.items();
            list.iter()
                .map(|t| t.as_str().map(str::to_owned).ok_or_else(bad))
                .collect()
        };
        Ok(Some(match kind {
            "size" => Change::Size {
                width: float(1)?,
                height: float(2)?,
            },
            "sheets" => Change::Sheets(texts(1)?),
            "element" => {
                let mut attrs = Vec::new();
                let mut all = texts(5)?.into_iter();
                while let Some(name) = all.next() {
                    attrs.push((name, all.next().ok_or_else(bad)?));
                }
                Change::Element {
                    id: whole(1)?,
                    parent: whole(2)?,
                    before: whole(3)?,
                    tag: text(4)?,
                    attrs,
                }
            }
            "text" => Change::Text {
                id: whole(1)?,
                parent: whole(2)?,
                before: whole(3)?,
                text: text(4)?,
            },
            "write" => Change::Write {
                id: whole(1)?,
                text: text(2)?,
            },
            "attr" => Change::Attr {
                id: whole(1)?,
                name: text(2)?,
                value: match v.get(3) {
                    Some(Value::Null) => None,
                    _ => Some(text(3)?),
                },
            },
            "move" => Change::Move {
                id: whole(1)?,
                parent: whole(2)?,
                before: whole(3)?,
            },
            "offset" => Change::Offset {
                id: whole(1)?,
                by: Translate {
                    x: float(2)?,
                    y: float(3)?,
                    x_percent: float(4)?,
                    y_percent: float(5)?,
                },
            },
            "scroll" => Change::Scroll {
                id: whole(1)?,
                x: float(2)?,
                y: float(3)?,
            },
            "value" => Change::Value {
                id: whole(1)?,
                value: text(2)?,
            },
            "checked" => Change::Checked {
                id: whole(1)?,
                on: v.get(2).and_then(Value::as_bool).ok_or_else(bad)?,
            },
            "remove" => Change::Remove { id: whole(1)? },
            "restart" => Change::Restart { id: whole(1)? },
            "animation" => Change::Animation {
                id: whole(1)?,
                pseudo: text(2)?,
                name: text(3)?,
                nth: whole(4)?,
                seconds: v.get(5).and_then(Value::as_f64).ok_or_else(bad)?,
            },
            _ => return Ok(None),
        }))
    }
}

impl Ask {
    /// The ask on one line, as the player in a browser sends it.
    pub fn to_json(&self) -> String {
        match self {
            Ask::Activate { id } => format!("[\"activate\",{id}]"),
            Ask::Value { id, value } => format!("[\"value\",{id},{}]", json::string(value)),
        }
    }

    /// Reads what [`Ask::to_json`] wrote.
    pub fn from_json(text: &str) -> Result<Ask, Unreadable> {
        let v = json::parse(text)?;
        let v = v.items();
        let id = v.get(1).and_then(whole_number);
        let id = id.ok_or_else(|| wrong("an ask without its element"))?;
        match v.first().and_then(Value::as_str) {
            Some("activate") => Ok(Ask::Activate { id }),
            Some("value") => {
                let value = v.get(2).and_then(Value::as_str);
                Ok(Ask::Value {
                    id,
                    value: value.ok_or_else(|| wrong("a value that isn't one"))?.to_owned(),
                })
            }
            _ => Err(wrong("an ask Ruin doesn't know")),
        }
    }
}
