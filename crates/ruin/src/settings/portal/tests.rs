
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
