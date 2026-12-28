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
mod tests {
    use super::*;
    use std::thread;

    /// A desktop at the other end of a socket: its settings as D-Bus writes them, each a signature and a value.
    struct Desktop {
        bus: UnixStream,
        big: bool,
    }

    impl Desktop {
        fn greet(bus: UnixStream, big: bool) -> Desktop {
            let mut desktop = Desktop { bus, big };
            assert!(desktop.line().starts_with("\0AUTH EXTERNAL "));
            desktop
                .bus
                .write_all(b"OK 0123456789abcdef0123456789abcdef\r\n")
                .unwrap();
            assert_eq!(desktop.line(), "BEGIN");
            desktop
        }

        fn line(&mut self) -> String {
            let mut line = Vec::new();
            while !line.ends_with(b"\r\n") {
                let mut b = [0];
                self.bus.read_exact(&mut b).unwrap();
                line.push(b[0]);
            }
            String::from_utf8(line[..line.len() - 2].to_vec()).unwrap()
        }

        /// The next call: its serial, what it calls, and the strings it gives. `None` once the caller has hung up.
        fn call(&mut self) -> Option<(u32, String, Vec<String>)> {
            let mut head = [0; 16];
            self.bus.read_exact(&mut head).ok()?;
            let number = |at: usize| u32::from_le_bytes(head[at..at + 4].try_into().unwrap());
            let fields = 16 + number(12) as usize;
            let mut all = head.to_vec();
            all.resize(fields.next_multiple_of(8) + number(4) as usize, 0);
            self.bus.read_exact(&mut all[16..]).unwrap();
            let reader = |bytes, at| Reader { bytes, at, big: false };
            let mut r = reader(&all[..fields], 16);
            let mut method = String::new();
            while r.at < fields {
                r.align(8);
                let (field, kind) = (r.byte().unwrap(), r.signature().unwrap());
                let value = if kind == "g" { r.signature() } else { r.string() }.unwrap();
                if field == 3 {
                    method = value.into();
                }
            }
            let mut r = reader(&all, fields.next_multiple_of(8));
            let args = std::iter::from_fn(|| r.string().map(String::from)).collect();
            Some((number(8), method, args))
        }

        fn number(&self, out: &mut Vec<u8>, v: u32) {
            out.resize(out.len().next_multiple_of(4), 0);
            out.extend(if self.big { v.to_be_bytes() } else { v.to_le_bytes() });
        }

        fn string(&self, out: &mut Vec<u8>, s: &str) {
            self.number(out, s.len() as u32);
            out.extend(s.bytes());
            out.push(0);
        }

        /// Sends an answer to call `to`, an error, or a signal of a setting in the group `body` starts with.
        fn send(&mut self, kind: u8, to: u32, body: &[u8]) {
            let mut out = vec![if self.big { b'B' } else { b'l' }, kind, 0, 1];
            self.number(&mut out, body.len() as u32);
            self.number(&mut out, 77);
            self.number(&mut out, 0);
            if kind == 4 {
                out.extend([3, 1, b's', 0]);
                self.string(&mut out, "SettingChanged");
            } else {
                out.extend([5, 1, b'u', 0]);
                self.number(&mut out, to);
            }
            let fields = out.len() as u32 - 16;
            out[12..16].copy_from_slice(&if self.big {
                fields.to_be_bytes()
            } else {
                fields.to_le_bytes()
            });
            out.resize(out.len().next_multiple_of(8), 0);
            out.extend(body);
            let sent = self.bus.write_all(&out);
            // The portal may have hung up by a signal, having heard enough.
            assert!(kind == 4 || sent.is_ok(), "{sent:?}");
        }

        /// A value in a variant.
        fn value(&self, v: Value) -> Vec<u8> {
            let doubles = |out: &mut Vec<u8>, all: &[f64]| {
                out.resize(out.len().next_multiple_of(8), 0);
                for v in all {
                    out.extend(if self.big { v.to_be_bytes() } else { v.to_le_bytes() });
                }
            };
            let mut out = match v {
                Value::Whole(_) => b"\x01u\0".to_vec(),
                Value::Bool(_) => b"\x01b\0".to_vec(),
                Value::Number(_) => b"\x01d\0".to_vec(),
                Value::Color(_) => b"\x05(ddd)\0".to_vec(),
            };
            match v {
                Value::Whole(v) => self.number(&mut out, v),
                Value::Bool(v) => self.number(&mut out, v.into()),
                Value::Number(v) => doubles(&mut out, &[v]),
                Value::Color(v) => doubles(&mut out, &v),
            }
            out
        }
    }

    /// What `Portal` hears of a desktop, `times` over, whose settings `has` tells: it's given the group, the key and
    /// how often it's been asked for the color scheme.
    fn heard(big: bool, times: usize, has: fn(&str, &str, u32) -> Option<Value>) -> Vec<UserSettings> {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let desktop = thread::spawn(move || {
            let mut desktop = Desktop::greet(theirs, big);
            let mut asked = 0;
            while let Some((serial, method, args)) = desktop.call() {
                if method != "ReadOne" {
                    desktop.send(2, serial, &[]);
                    continue;
                }
                asked += u32::from(args[1] == "color-scheme");
                match has(&args[0], &args[1], asked) {
                    Some(v) => {
                        let v = desktop.value(v);
                        desktop.send(2, serial, &v);
                    }
                    None => desktop.send(3, serial, &[]),
                }
                // The last one asked for: then another group's setting changes, which isn't ours, and one that is.
                if args[1] == "contrast" {
                    for group in ["org.example.other", APPEARANCE] {
                        let mut body = Vec::new();
                        desktop.string(&mut body, group);
                        desktop.send(4, 0, &body);
                    }
                }
            }
        });
        let mut heard = Vec::new();
        Portal::over(ours).unwrap().follow(|s| {
            heard.push(s);
            heard.len() < times
        });
        desktop.join().unwrap();
        heard
    }

    #[test]
    fn a_desktop_is_read_and_its_changes_heard() {
        for big in [false, true] {
            let heard = heard(big, 2, |group, key, asked| match (group, key) {
                (APPEARANCE, "accent-color") => Some(Value::Color([0.25, 0.5, 0.75])),
                (APPEARANCE, "reduced-motion" | "contrast") => Some(Value::Whole(1)),
                (APPEARANCE, "color-scheme") => Some(Value::Whole(asked)),
                (GNOME, "text-scaling-factor") => Some(Value::Number(1.25)),
                _ => None,
            });
            let first = UserSettings {
                accent: accent((0.25, 0.5, 0.75)),
                text_scale: Some(1.25),
                reduced_motion: Some(true),
                color_scheme: Some(ColorScheme::Dark),
                contrast: Some(Contrast::More),
            };
            let then = UserSettings {
                color_scheme: Some(ColorScheme::Light),
                ..first
            };
            assert_eq!(heard, [first, then]);
        }
    }

    #[test]
    fn a_setting_the_desktop_lacks_is_left_alone() {
        let heard = heard(false, 1, |group, key, _| {
            (group == GNOME && key == "enable-animations").then_some(Value::Bool(false))
        });
        let still = UserSettings {
            reduced_motion: Some(true),
            ..UserSettings::default()
        };
        assert_eq!(heard, [still]);
    }

    #[test]
    fn a_bus_that_hangs_up_or_talks_nonsense_is_left() {
        for (big, says) in [
            (false, &b""[..]),
            (false, &[b'l', 2, 0, 1, 255, 255, 255, 255, 1, 0, 0, 0, 0, 0, 0, 0]),
        ] {
            let (ours, theirs) = UnixStream::pair().unwrap();
            let desktop = thread::spawn(move || {
                let mut desktop = Desktop::greet(theirs, big);
                desktop.call();
                desktop.bus.write_all(says).unwrap();
            });
            assert!(Portal::over(ours).is_err());
            desktop.join().unwrap();
        }
    }

    #[test]
    fn a_value_in_a_value_is_read() {
        let bytes = b"\x01v\0\x01u\0\0\0\x07\0\0\0";
        let mut r = Reader {
            bytes,
            at: 0,
            big: false,
        };
        assert_eq!(r.variant(), Some(Value::Whole(7)));
    }

    #[test]
    fn a_socket_with_odd_characters_in_its_name() {
        assert_eq!(unescape("/tmp/a%20b%c3%a9"), "/tmp/a b\u{e9}".as_bytes());
        assert_eq!(unescape("/run/user/1000/bus"), b"/run/user/1000/bus");
    }
}
