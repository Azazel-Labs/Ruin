//! A Linux desktop's settings portal, over D-Bus: just enough of it to ask for a setting and hear of a change. The
//! session bus is a Unix socket, and its messages are little records
//! (<https://dbus.freedesktop.org/doc/dbus-specification.html>).

use std::io::{self, Read, Write};
use std::os::linux::fs::MetadataExt;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::{SocketAddr, UnixStream};

use crate::document::{ColorScheme, Contrast, SystemAccent, UserSettings};
use crate::style::values::Color;

const APPEARANCE: &str = "org.freedesktop.appearance";
const GNOME: &str = "org.gnome.desktop.interface";

/// The longest message read: far more than a setting takes.
const LONGEST: usize = 1 << 20;

/// The desktop's settings portal.
pub(super) struct Portal {
    bus: UnixStream,
    serial: u32,
    /// Whether one of the settings changed since they were last read.
    changed: bool,
}

/// A setting's value, of the kinds they come in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Value {
    Whole(u32),
    Bool(bool),
    Number(f64),
    Color([f64; 3]),
}

impl Portal {
    /// Greets the bus at the other end of `bus`, and asks it for the portal's changes. A bus without a portal is found out
    /// as the settings are read.
    pub(super) fn over(bus: UnixStream) -> io::Result<Portal> {
        let mut portal = Portal {
            bus,
            serial: 0,
            changed: false,
        };
        let uid: String = std::fs::metadata("/proc/self")?
            .st_uid()
            .to_string()
            .bytes()
            .map(|b| format!("{b:02x}"))
            .collect();
        portal.bus.write_all(format!("\0AUTH EXTERNAL {uid}\r\n").as_bytes())?;
        // One line, read a byte at a time so that nothing after it is taken.
        let mut line = Vec::new();
        while !line.ends_with(b"\r\n") {
            let mut b = [0];
            portal.bus.read_exact(&mut b)?;
            line.push(b[0]);
            if line.len() > 1000 {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        if !line.starts_with(b"OK ") {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        portal.bus.write_all(b"BEGIN\r\n")?;
        const BUS: [&str; 3] = ["org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus"];
        portal.call(BUS, "Hello", &[])?;
        // Listened for before they're read, so that no change is missed.
        let changes = "type='signal',interface='org.freedesktop.portal.Settings',member='SettingChanged',\
                       path='/org/freedesktop/portal/desktop'";
        portal.call(BUS, "AddMatch", &[changes])?;
        Ok(portal)
    }

    /// Gives `hear` the settings, and again whenever one changes, until it returns false or the bus is gone.
    pub(super) fn follow(mut self, mut hear: impl FnMut(UserSettings) -> bool) {
        loop {
            self.changed = false;
            let Ok(now) = self.read() else { return };
            if !hear(now) {
                return;
            }
            while !self.changed {
                if self.next(None).is_err() {
                    return;
                }
            }
        }
    }

    fn read(&mut self) -> io::Result<UserSettings> {
        let accent = match self.get(APPEARANCE, "accent-color")? {
            Some(Value::Color(c)) => accent(c.into()),
            _ => None,
        };
        let whole = |v| match v {
            Some(Value::Whole(v)) => Some(v),
            _ => None,
        };
        let still = match whole(self.get(APPEARANCE, "reduced-motion")?) {
            Some(v) => Some(v == 1),
            None => match self.get(GNOME, "enable-animations")? {
                Some(Value::Bool(on)) => Some(!on),
                _ => None,
            },
        };
        Ok(UserSettings {
            accent,
            text_scale: match self.get(GNOME, "text-scaling-factor")? {
                Some(Value::Number(scale)) => Some(scale as f32),
                _ => None,
            },
            reduced_motion: still,
            color_scheme: whole(self.get(APPEARANCE, "color-scheme")?).map(|v| match v {
                1 => ColorScheme::Dark,
                _ => ColorScheme::Light,
            }),
            contrast: whole(self.get(APPEARANCE, "contrast")?).map(|v| match v {
                1 => Contrast::More,
                _ => Contrast::NoPreference,
            }),
        })
    }

    /// One setting; `None` for one the desktop doesn't have. Fails when the bus is gone.
    fn get(&mut self, group: &str, key: &str) -> io::Result<Option<Value>> {
        const PORTAL: [&str; 3] = [
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        ];
        let answer = self.call(PORTAL, "ReadOne", &[group, key])?;
        Ok(answer.and_then(|body| body.reader().variant()))
    }

    /// Calls `method` of the object at `to` (its owner, path and interface) with strings, and waits for the answer:
    /// `None` when it's an error.
    fn call(&mut self, to: [&str; 3], method: &str, args: &[&str]) -> io::Result<Option<Body>> {
        self.serial += 1;
        self.bus.write_all(&message(self.serial, to, method, args))?;
        loop {
            if let Some(answer) = self.next(Some(self.serial))? {
                return Ok(answer);
            }
        }
    }

    /// Reads the next message: gives the answer to call `serial` when it's that, and notes a change of a setting.
    fn next(&mut self, serial: Option<u32>) -> io::Result<Option<Option<Body>>> {
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        let mut head = [0; 16];
        self.bus.read_exact(&mut head)?;
        let big = head[0] == b'B';
        let number = |at: usize| {
            let b = [head[at], head[at + 1], head[at + 2], head[at + 3]];
            (if big {
                u32::from_be_bytes(b)
            } else {
                u32::from_le_bytes(b)
            }) as usize
        };
        let (body, fields) = (number(4), number(12));
        if body > LONGEST || fields > LONGEST {
            return Err(bad());
        }
        let start = (16 + fields).next_multiple_of(8);
        let mut all = head.to_vec();
        all.resize(start + body, 0);
        self.bus.read_exact(&mut all[16..])?;
        let mut r = Reader {
            bytes: &all[..16 + fields],
            at: 16,
            big,
        };
        let (mut answers, mut member) = (None, None);
        while r.at < r.bytes.len() {
            r.align(8);
            let field = r.byte().ok_or_else(bad)?;
            let kind = r.signature().ok_or_else(bad)?;
            match (field, kind) {
                (5, "u") => answers = Some(r.u32().ok_or_else(bad)?),
                (3, "s") => member = Some(r.string().ok_or_else(bad)?),
                (_, "s" | "o") => _ = r.string().ok_or_else(bad)?,
                (_, "g") => _ = r.signature().ok_or_else(bad)?,
                (_, "u") => _ = r.u32().ok_or_else(bad)?,
                _ => return Err(bad()),
            }
        }
        let kind = head[1];
        let changed = kind == 4 && member == Some("SettingChanged");
        let body = Body {
            bytes: all.split_off(start),
            big,
        };
        if changed && matches!(body.reader().string(), Some(APPEARANCE | GNOME)) {
            self.changed = true;
        }
        Ok(match kind {
            2 if serial.is_some() && answers == serial => Some(Some(body)),
            3 if serial.is_some() && answers == serial => Some(None),
            _ => None,
        })
    }
}

/// The session bus, where the environment says it is, or where systemd has it.
pub(super) fn connect() -> io::Result<UnixStream> {
    let given = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_else(|_| {
        let run = std::env::var("XDG_RUNTIME_DIR").unwrap_or_default();
        format!("unix:path={run}/bus")
    });
    for address in given.split(';') {
        for (key, value) in address
            .strip_prefix("unix:")
            .unwrap_or_default()
            .split(',')
            .filter_map(|p| p.split_once('='))
        {
            let value = unescape(value);
            let stream = match key {
                "path" => UnixStream::connect(std::ffi::OsStr::from_bytes(&value)),
                "abstract" => SocketAddr::from_abstract_name(value).and_then(|a| UnixStream::connect_addr(&a)),
                _ => continue,
            };
            if let Ok(stream) = stream {
                return Ok(stream);
            }
        }
    }
    Err(io::ErrorKind::NotFound.into())
}

/// An address's value, whose odd characters are `%` and two digits.
fn unescape(value: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some((plain, after)) = rest.split_once('%') {
        out.extend(plain.bytes());
        let code = after.get(..2).and_then(|h| u8::from_str_radix(h, 16).ok());
        let Some(code) = code else { return out };
        out.push(code);
        rest = &after[2..];
    }
    out.extend(rest.bytes());
    out
}

/// A method call, its arguments strings.
fn message(serial: u32, to: [&str; 3], method: &str, args: &[&str]) -> Vec<u8> {
    fn string(out: &mut Vec<u8>, s: &str) {
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
        out.push(0);
    }
    let mut body = Vec::new();
    for a in args {
        string(&mut body, a);
    }
    let mut out = vec![b'l', 1, 0, 1];
    out.extend((body.len() as u32).to_le_bytes());
    out.extend(serial.to_le_bytes());
    out.extend([0; 4]);
    for (field, kind, value) in [(1, b'o', to[1]), (2, b's', to[2]), (3, b's', method), (6, b's', to[0])] {
        out.resize(out.len().next_multiple_of(8), 0);
        out.extend([field, 1, kind, 0]);
        string(&mut out, value);
    }
    if !args.is_empty() {
        out.resize(out.len().next_multiple_of(8), 0);
        out.extend([8, 1, b'g', 0, args.len() as u8]);
        out.extend(args.iter().map(|_| b's'));
        out.push(0);
    }
    let fields = out.len() as u32 - 16;
    out[12..16].copy_from_slice(&fields.to_le_bytes());
    out.resize(out.len().next_multiple_of(8), 0);
    out.extend(body);
    out
}

/// What a message says, past its header.
struct Body {
    bytes: Vec<u8>,
    big: bool,
}

impl Body {
    fn reader(&self) -> Reader<'_> {
        Reader {
            bytes: &self.bytes,
            at: 0,
            big: self.big,
        }
    }
}

/// Reads D-Bus's values, each at a multiple of its size.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    big: bool,
}

impl<'a> Reader<'a> {
    fn align(&mut self, to: usize) {
        self.at = self.at.next_multiple_of(to);
    }

    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let b = self.bytes.get(self.at..self.at + N)?;
        self.at += N;
        b.try_into().ok()
    }

    fn byte(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }

    fn u32(&mut self) -> Option<u32> {
        self.align(4);
        let b = self.take()?;
        Some(if self.big {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    }

    fn f64(&mut self) -> Option<f64> {
        self.align(8);
        let b = self.take()?;
        Some(if self.big {
            f64::from_be_bytes(b)
        } else {
            f64::from_le_bytes(b)
        })
    }

    /// `len` bytes of text, and the 0 after them.
    fn text(&mut self, len: usize) -> Option<&'a str> {
        let end = self.at.checked_add(len)?;
        let s = std::str::from_utf8(self.bytes.get(self.at..end)?).ok()?;
        self.at = end + 1;
        Some(s)
    }

    fn string(&mut self) -> Option<&'a str> {
        let len = self.u32()?;
        self.text(len as usize)
    }

    fn signature(&mut self) -> Option<&'a str> {
        let len = self.byte()?;
        self.text(usize::from(len))
    }

    fn variant(&mut self) -> Option<Value> {
        // One in another is how older portals answer.
        for _ in 0..4 {
            return Some(match self.signature()? {
                "v" => continue,
                "u" => Value::Whole(self.u32()?),
                "b" => Value::Bool(self.u32()? != 0),
                "d" => Value::Number(self.f64()?),
                "(ddd)" => Value::Color([self.f64()?, self.f64()?, self.f64()?]),
                _ => return None,
            });
        }
        None
    }
}

/// The accent color the portal tells: one outside 0 to 1 is for none picked.
pub(crate) fn accent((r, g, b): (f64, f64, f64)) -> Option<SystemAccent> {
    [r, g, b]
        .iter()
        .all(|v| (0.0..=1.0).contains(v))
        .then(|| SystemAccent::both(Color::rgba(r as f32, g as f32, b as f32, 1.0)))
}

#[cfg(test)]
mod tests;
