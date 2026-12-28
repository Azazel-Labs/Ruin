//! What a terminal sends: keys, the mouse, pasted text, and its answers to what it's asked.
//!
//! Keys come as text and as escape sequences, in the way every terminal has sent them since the VT100, or in Kitty's
//! (<https://sw.kovidgoyal.net/kitty/keyboard-protocol/>), which tells apart what those can't: Escape from the start
//! of a sequence, Ctrl+I from Tab, a key let go from one pressed.

use crate::document::{Button, Modifiers};

/// The longest answer or key kept waiting for its end. A paste may be any length.
const LONGEST: usize = 64 * 1024;

/// Something the terminal said.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Heard {
    Key(Press),
    Mouse {
        /// Where, from the top left corner: cells, or pixels when it was asked for those.
        at: (u32, u32),
        mods: Modifiers,
        did: Mouse,
    },
    Paste(String),
    Focus(bool),
    /// The color of its text (10) or its background (11), as OSC numbers them.
    Color(u8, [u8; 3]),
    /// It changed to a dark theme, or a light one.
    Dark(bool),
    /// What it is (DA1): the numbers of what it can do. Every terminal answers it.
    Attributes(Vec<u32>),
    /// A cell's size in pixels.
    CellSize(u32, u32),
    /// The size of its text area, which changed: columns, rows, and those in pixels.
    Resized {
        cells: (u32, u32),
        pixels: (u32, u32),
    },
    /// Whether it has a mode, by its number (DECRQM).
    Mode(u32, bool),
    /// Kitty's keyboard protocol is there, with these parts of it on.
    KittyKeys(u32),
    /// Kitty's graphics: whether it took what it was sent.
    Graphics(bool),
    /// A setting it was asked for (DECRQSS), such as its colors (`…m`).
    Setting(String),
    /// It's done with all that was sent before it was asked (DSR).
    Done,
}

/// What the mouse did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mouse {
    Moved,
    Down(Button),
    Up(Button),
    /// The wheel, in notches, right and down.
    Wheel(f32, f32),
}

/// A key pressed, held or let go.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Press {
    /// What it means, as [`crate::KeyEvent::key`] names it.
    pub key: String,
    /// Which key it is, where that's known.
    pub code: String,
    /// What it types.
    pub text: Option<String>,
    pub mods: Modifiers,
    pub how: How,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum How {
    /// Pressed, by a terminal that won't say when it's let go.
    #[default]
    Tapped,
    Down,
    Repeated,
    Up,
}

impl Press {
    fn named(key: &str, code: &str) -> Press {
        Press {
            key: key.to_owned(),
            code: code.to_owned(),
            text: None,
            mods: Modifiers::NONE,
            how: How::Tapped,
        }
    }

    /// The key that types `c`.
    fn typing(c: char) -> Press {
        Press {
            text: Some(c.to_string()),
            mods: Modifiers {
                shift: c.is_uppercase(),
                ..Modifiers::NONE
            },
            ..Press::named(c.encode_utf8(&mut [0; 4]), &code_of(c))
        }
    }

    /// Ctrl with the key that types `c`.
    fn control(c: char) -> Press {
        Press {
            mods: Modifiers {
                ctrl: true,
                ..Modifiers::NONE
            },
            ..Press::named(c.encode_utf8(&mut [0; 4]), &code_of(c))
        }
    }

    fn with(mut self, mods: Modifiers, how: How) -> Press {
        self.mods = mods;
        self.how = how;
        self
    }
}

/// The key `c` is on, on most keyboards, as [`crate::KeyEvent::code`] names it: letters, digits and the space bar.
fn code_of(c: char) -> String {
    match c.to_ascii_uppercase() {
        c @ 'A'..='Z' => format!("Key{c}"),
        c @ '0'..='9' => format!("Digit{c}"),
        ' ' => "Space".to_owned(),
        _ => String::new(),
    }
}

/// Reads what a terminal sends as it comes, however it's cut.
#[derive(Default)]
pub(crate) struct Parser {
    waiting: Vec<u8>,
    /// The text of a paste that hasn't ended.
    paste: Option<Vec<u8>>,
}

/// What's at the start of the bytes waiting.
enum Next {
    /// This, in so many bytes; `None` for what's of no use here.
    Is(usize, Option<Heard>),
    /// A paste begins, after so many bytes.
    Paste(usize),
    /// It may go on.
    More,
}

impl Parser {
    /// Takes in `bytes`, and tells what they say.
    pub(crate) fn feed(&mut self, bytes: &[u8], heard: &mut Vec<Heard>) {
        self.waiting.extend_from_slice(bytes);
        self.read(false, heard);
    }

    /// Whether something waits for its end: an Escape by itself is known from the start of a sequence only by nothing
    /// coming after it.
    pub(crate) fn is_waiting(&self) -> bool {
        self.paste.is_none() && !self.waiting.is_empty()
    }

    /// Nothing came after what's waiting: it's keys.
    pub(crate) fn flush(&mut self, heard: &mut Vec<Heard>) {
        self.read(true, heard);
    }

    fn read(&mut self, ended: bool, heard: &mut Vec<Heard>) {
        let mut at = 0;
        while at < self.waiting.len() {
            let bytes = &self.waiting[at..];
            if let Some(paste) = &mut self.paste {
                const END: &[u8] = b"\x1b[201~";
                if let Some(end) = bytes.windows(END.len()).position(|w| w == END) {
                    paste.extend_from_slice(&bytes[..end]);
                    let text = String::from_utf8_lossy(paste).replace("\r\n", "\n").replace('\r', "\n");
                    heard.push(Heard::Paste(text));
                    self.paste = None;
                    at += end + END.len();
                    continue;
                }
                // All but what may be the start of its end.
                let kept = (1..END.len()).rev().find(|&n| bytes.ends_with(&END[..n])).unwrap_or(0);
                let whole = bytes.len() - kept;
                paste.extend_from_slice(&bytes[..whole]);
                at += whole;
                break;
            }
            match next(bytes) {
                Next::Is(n, what) => {
                    heard.extend(what);
                    at += n;
                }
                Next::Paste(n) => {
                    self.paste = Some(Vec::new());
                    at += n;
                }
                Next::More if ended || bytes.len() > LONGEST => {
                    let (n, what) = alone(bytes);
                    heard.extend(what);
                    at += n;
                }
                Next::More => break,
            }
        }
        self.waiting.drain(..at);
    }
}

/// What the start of `bytes` is when nothing comes after them: Escape, or a key with Alt.
fn alone(bytes: &[u8]) -> (usize, Option<Heard>) {
    match bytes {
        [0x1b] => (1, Some(Heard::Key(Press::named("Escape", "Escape")))),
        [0x1b, c, ..] if c.is_ascii_graphic() => (2, Some(Heard::Key(alt(Press::typing(*c as char))))),
        _ => (1, None),
    }
}

/// `press` with Alt, which types nothing.
fn alt(mut press: Press) -> Press {
    press.mods.alt = true;
    press.text = None;
    press
}

fn next(bytes: &[u8]) -> Next {
    let key = |n: usize, press: Press| Next::Is(n, Some(Heard::Key(press)));
    let ctrl = |mut p: Press| {
        p.mods.ctrl = true;
        p
    };
    match bytes[0] {
        0x1b => escape(bytes),
        b'\r' | b'\n' => key(1, Press::named("Enter", "Enter")),
        b'\t' => key(1, Press::named("Tab", "Tab")),
        0x7f => key(1, Press::named("Backspace", "Backspace")),
        // Ctrl+Backspace, where the terminal tells it from Ctrl+H.
        0x08 => key(1, ctrl(Press::named("Backspace", "Backspace"))),
        0 => key(1, Press::control(' ')),
        c @ 1..=26 => key(1, Press::control((c - 1 + b'a') as char)),
        c @ 0x1c..=0x1f => key(1, Press::control(b"\\]^_"[usize::from(c - 0x1c)] as char)),
        _ => match character(bytes) {
            Ok(c) => key(c.len_utf8(), Press::typing(c)),
            Err(true) => Next::More,
            Err(false) => Next::Is(1, None),
        },
    }
}

/// The character at the start of `bytes`; an error says whether more of it may come.
fn character(bytes: &[u8]) -> Result<char, bool> {
    let some = &bytes[..bytes.len().min(4)];
    let good = match std::str::from_utf8(some) {
        Ok(s) => s,
        Err(e) if e.valid_up_to() == 0 => return Err(e.error_len().is_none()),
        Err(e) => std::str::from_utf8(&some[..e.valid_up_to()]).unwrap_or_default(),
    };
    good.chars().next().ok_or(false)
}

fn escape(bytes: &[u8]) -> Next {
    let Some(&second) = bytes.get(1) else { return Next::More };
    match second {
        b'[' => csi(bytes),
        b'O' => match bytes.get(2) {
            None => Next::More,
            Some(&c) => match letter(c) {
                Some(press) => Next::Is(3, Some(Heard::Key(press))),
                None => Next::Is(3, None),
            },
        },
        // Strings: OSC, DCS, APC, PM and SOS.
        b']' | b'P' | b'_' | b'^' | b'X' => {
            let bell = |i: &usize| second == b']' && bytes[*i] == 7;
            let end = (2..bytes.len()).find(|i| bell(i) || bytes[*i..].starts_with(b"\x1b\\"));
            let Some(end) = end else { return Next::More };
            let n = end + if bytes[end] == 7 { 1 } else { 2 };
            let text = String::from_utf8_lossy(&bytes[2..end]);
            Next::Is(
                n,
                match second {
                    b']' => osc(&text),
                    b'_' => text
                        .strip_prefix('G')
                        .and_then(|t| Some(Heard::Graphics(t.split_once(';')?.1 == "OK"))),
                    // 0 or 1 says whether it knew the setting, depending on who made it.
                    b'P' => text
                        .split_once("$r")
                        .map(|(_, setting)| Heard::Setting(setting.to_owned())),
                    _ => None,
                },
            )
        }
        0x1b => Next::Is(1, Some(Heard::Key(Press::named("Escape", "Escape")))),
        _ => match next(&bytes[1..]) {
            Next::Is(n, Some(Heard::Key(press))) => Next::Is(n + 1, Some(Heard::Key(alt(press)))),
            Next::Is(n, what) => Next::Is(n + 1, what),
            other => other,
        },
    }
}

/// The key a sequence ends in `c` for.
fn letter(c: u8) -> Option<Press> {
    let (key, code) = match c {
        b'A' => ("ArrowUp", "ArrowUp"),
        b'B' => ("ArrowDown", "ArrowDown"),
        b'C' => ("ArrowRight", "ArrowRight"),
        b'D' => ("ArrowLeft", "ArrowLeft"),
        b'E' => ("Clear", "Numpad5"),
        b'F' => ("End", "End"),
        b'H' => ("Home", "Home"),
        b'P' => ("F1", "F1"),
        b'Q' => ("F2", "F2"),
        b'R' => ("F3", "F3"),
        b'S' => ("F4", "F4"),
        b'M' => ("Enter", "NumpadEnter"),
        _ => return None,
    };
    Some(Press::named(key, code))
}

/// The key a sequence `CSI n ~` is for.
fn tilde(n: u32) -> Option<Press> {
    let key = match n {
        1 | 7 => "Home",
        2 => "Insert",
        3 => "Delete",
        4 | 8 => "End",
        5 => "PageUp",
        6 => "PageDown",
        11..=15 => return function(n - 10),
        17..=21 => return function(n - 11),
        23 | 24 => return function(n - 12),
        29 => return Some(Press::named("ContextMenu", "ContextMenu")),
        _ => return None,
    };
    Some(Press::named(key, key))
}

fn function(n: u32) -> Option<Press> {
    let name = format!("F{n}");
    Some(Press::named(&name, &name))
}

/// Modifiers as a sequence numbers them, a bit each and one more.
fn modifiers(n: u32) -> Modifiers {
    let bits = n.saturating_sub(1);
    Modifiers::NONE
        .with_shift(bits & 1 != 0)
        .with_ctrl(bits & 4 != 0)
        .with_alt(bits & 2 != 0)
        .with_meta(bits & 8 != 0)
}

fn csi(bytes: &[u8]) -> Next {
    // Linux's console says F1 to F5 so.
    if let Some(b'[') = bytes.get(2) {
        return match bytes.get(3) {
            None => Next::More,
            Some(c @ b'A'..=b'E') => Next::Is(4, function(u32::from(c - b'A') + 1).map(Heard::Key)),
            Some(_) => Next::Is(4, None),
        };
    }
    let Some(end) = (2..bytes.len()).find(|&i| !(0x20..=0x3f).contains(&bytes[i])) else {
        return Next::More;
    };
    if !(0x40..=0x7e).contains(&bytes[end]) {
        // Cut short by something else.
        return Next::Is(end, None);
    }
    let text = std::str::from_utf8(&bytes[2..end]).unwrap_or_default();
    if (text, bytes[end]) == ("200", b'~') {
        return Next::Paste(end + 1);
    }
    Next::Is(end + 1, sequence(text, bytes[end]))
}

/// The sequence `CSI text last`.
fn sequence(text: &str, last: u8) -> Option<Heard> {
    let private = text.starts_with(['?', '<', '>', '=']);
    let (mark, rest) = text.split_at(usize::from(private));
    let params: Vec<u32> = rest
        .trim_end_matches('$')
        .split(';')
        .map(|p| p.split(':').next().and_then(|p| p.parse().ok()).unwrap_or(0))
        .collect();
    let param = |i: usize| params.get(i).copied().unwrap_or(0);
    match (mark, last) {
        ("<", b'M' | b'm') => return mouse(&params, last == b'M'),
        ("?", b'c') => return Some(Heard::Attributes(params)),
        ("?", b'u') => return Some(Heard::KittyKeys(param(0))),
        // 0 is a mode it doesn't know, 3 and 4 ones it can't change.
        ("?", b'y') => return Some(Heard::Mode(param(0), matches!(param(1), 1..=3))),
        ("?", b'n') if param(0) == 997 => return Some(Heard::Dark(param(1) == 1)),
        ("", _) => {}
        _ => return None,
    }
    match last {
        b'I' if text.is_empty() => return Some(Heard::Focus(true)),
        b'O' if text.is_empty() => return Some(Heard::Focus(false)),
        b'n' if text == "0" => return Some(Heard::Done),
        b't' => {
            let at = |i: usize| param(i);
            return match param(0) {
                6 if at(1) > 0 && at(2) > 0 => Some(Heard::CellSize(at(2), at(1))),
                48 if at(1) > 0 && at(2) > 0 => Some(Heard::Resized {
                    cells: (at(2), at(1)),
                    pixels: (at(4), at(3)),
                }),
                _ => None,
            };
        }
        _ => {}
    }

    // A key: `CSI key ; modifiers : how ; text u`, or a letter or a `~` for the older ones.
    let second = rest.split(';').nth(1).unwrap_or("");
    let mut second = second.split(':').map(|p| p.parse::<u32>().unwrap_or(0));
    let mods = modifiers(second.next().unwrap_or(0));
    let how = match second.next() {
        Some(2) => How::Repeated,
        Some(3) => How::Up,
        Some(_) => How::Down,
        None if last == b'u' => How::Down,
        None => How::Tapped,
    };
    let press = match last {
        b'u' => {
            let typed = rest.split(';').nth(2).filter(|t| !t.is_empty());
            let typed: Option<String> = typed.map(|t| {
                let chars = t.split(':').filter_map(|p| p.parse().ok().and_then(char::from_u32));
                chars.collect()
            });
            let mut press = match (param(0), &typed) {
                // Text from an input method, which no one key typed.
                (0, Some(text)) => {
                    let text = Some(text.clone());
                    return Some(Heard::Key(Press {
                        text,
                        ..Press::named("Unidentified", "")
                    }));
                }
                (n, _) => kitty(n)?,
            };
            if let Some(text) = &typed {
                // With Caps Lock or AltGr, the key types another letter than its own.
                if press.text.is_some() && text.chars().count() == 1 {
                    press.key.clone_from(text);
                }
                press.text = Some(text.clone());
            }
            // Shift's letter comes beside the key's own.
            let shifted = rest.split(';').next().and_then(|k| k.split(':').nth(1));
            let shifted = shifted.and_then(|k| k.parse().ok()).and_then(char::from_u32);
            if mods.shift
                && typed.is_none()
                && press.text.is_some()
                && let Some(c) = shifted.or_else(|| upper(&press.key))
            {
                press.key = c.to_string();
                press.text = Some(c.to_string());
            }
            // AltGr is Ctrl and Alt to some, and types.
            let alt_gr = typed.is_some() && mods.ctrl && mods.alt;
            if (mods.ctrl || mods.alt || mods.meta) && !alt_gr {
                press.text = None;
            }
            press
        }
        b'~' => tilde(param(0))?,
        b'Z' => {
            let mods = Modifiers { shift: true, ..mods };
            return Some(Heard::Key(Press::named("Tab", "Tab").with(mods, how)));
        }
        _ => letter(last)?,
    };
    Some(Heard::Key(press.with(mods, how)))
}

/// The capital of a key that's one letter.
fn upper(key: &str) -> Option<char> {
    let mut chars = key.chars();
    let c = chars.next().filter(|c| c.is_lowercase())?;
    chars.next().is_none().then(|| c.to_uppercase().next()).flatten()
}

/// A key by Kitty's number for it: its character's, or one of the private ones it gives those without.
fn kitty(n: u32) -> Option<Press> {
    const PAD: [(&str, &str); 14] = [
        ("Enter", "NumpadEnter"),
        ("=", "NumpadEqual"),
        (",", "NumpadComma"),
        ("ArrowLeft", "Numpad4"),
        ("ArrowRight", "Numpad6"),
        ("ArrowUp", "Numpad8"),
        ("ArrowDown", "Numpad2"),
        ("PageUp", "Numpad9"),
        ("PageDown", "Numpad3"),
        ("Home", "Numpad7"),
        ("End", "Numpad1"),
        ("Insert", "Numpad0"),
        ("Delete", "NumpadDecimal"),
        ("Clear", "Numpad5"),
    ];
    const HELD: [(&str, &str); 8] = [
        ("Shift", "ShiftLeft"),
        ("Control", "ControlLeft"),
        ("Alt", "AltLeft"),
        ("Meta", "MetaLeft"),
        ("Shift", "ShiftRight"),
        ("Control", "ControlRight"),
        ("Alt", "AltRight"),
        ("Meta", "MetaRight"),
    ];
    let text = |c: &str, code: String| Press {
        text: Some(c.to_owned()),
        ..Press::named(c, &code)
    };
    Some(match n {
        27 => Press::named("Escape", "Escape"),
        13 => Press::named("Enter", "Enter"),
        9 => Press::named("Tab", "Tab"),
        127 | 8 => Press::named("Backspace", "Backspace"),
        57358 => Press::named("CapsLock", "CapsLock"),
        57359 => Press::named("ScrollLock", "ScrollLock"),
        57360 => Press::named("NumLock", "NumLock"),
        57361 => Press::named("PrintScreen", "PrintScreen"),
        57362 => Press::named("Pause", "Pause"),
        57363 => Press::named("ContextMenu", "ContextMenu"),
        57376..=57398 => return function(n - 57376 + 13),
        57399..=57408 => {
            let digit = (n - 57399).to_string();
            let code = format!("Numpad{digit}");
            text(&digit, code)
        }
        57409 => text(".", "NumpadDecimal".to_owned()),
        57410 => text("/", "NumpadDivide".to_owned()),
        57411 => text("*", "NumpadMultiply".to_owned()),
        57412 => text("-", "NumpadSubtract".to_owned()),
        57413 => text("+", "NumpadAdd".to_owned()),
        57414..=57427 => {
            let (key, code) = PAD[(n - 57414) as usize];
            match key {
                "=" | "," => text(key, code.to_owned()),
                _ => Press::named(key, code),
            }
        }
        57441..=57444 => {
            let (key, code) = HELD[(n - 57441) as usize];
            Press::named(key, code)
        }
        57447..=57450 => {
            let (key, code) = HELD[(n - 57447 + 4) as usize];
            Press::named(key, code)
        }
        57344..=63743 => return None,
        _ => {
            let c = char::from_u32(n).filter(|c| !c.is_control())?;
            Press::typing(c)
        }
    })
}

fn mouse(params: &[u32], down: bool) -> Option<Heard> {
    let &[what, x, y] = params else { return None };
    let mods = Modifiers::NONE
        .with_shift(what & 4 != 0)
        .with_ctrl(what & 16 != 0)
        .with_alt(what & 8 != 0);
    let button = match (what & 128 != 0, what & 3) {
        (false, 0) => Some(Button::Primary),
        (false, 1) => Some(Button::Middle),
        (false, 2) => Some(Button::Secondary),
        (true, 0) => Some(Button::Back),
        (true, 1) => Some(Button::Forward),
        _ => None,
    };
    let did = if what & 64 != 0 {
        match what & 3 {
            0 => Mouse::Wheel(0.0, -1.0),
            1 => Mouse::Wheel(0.0, 1.0),
            2 => Mouse::Wheel(-1.0, 0.0),
            _ => Mouse::Wheel(1.0, 0.0),
        }
    } else if what & 32 != 0 {
        Mouse::Moved
    } else if down {
        Mouse::Down(button?)
    } else {
        Mouse::Up(button?)
    };
    Some(Heard::Mouse {
        at: (x.saturating_sub(1), y.saturating_sub(1)),
        mods,
        did,
    })
}

/// An answer about a color: `11;rgb:1e1e/1e1e/2e2e`.
fn osc(text: &str) -> Option<Heard> {
    let (which, color) = text.split_once(';')?;
    let which = which.parse().ok().filter(|n| matches!(n, 10 | 11))?;
    let channels = color.split_once(':')?.1;
    let mut out = [0; 3];
    let mut parts = channels.split('/');
    for c in &mut out {
        let hex = parts.next().filter(|p| (1..=4).contains(&p.len()))?;
        let most = (1u32 << (4 * hex.len())) - 1;
        *c = (u32::from_str_radix(hex, 16).ok()? * 255 / most) as u8;
    }
    Some(Heard::Color(which, out))
}
