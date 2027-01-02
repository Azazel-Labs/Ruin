//! A Stream Deck MK.2 that isn't there: Linux's `uhid` lets a program be a USB device's other end, so the kernel, the USB
//! library and the sample all see one plugged in. It answers as Elgato's protocol says
//! (<https://docs.elgato.com/streamdeck/hid/stream-deck-classic>), and keeps a list of what a real one wouldn't take.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use image::{ImageFormat, RgbImage};

pub const KEYS: usize = 15;
const SIZE: u32 = 72;

/// `struct uhid_event` of `linux/uhid.h`: its kind, then what that kind has, up to `uhid_create2_req`'s 4,372 bytes.
const EVENT: usize = 4 + 4372;
const DESTROY: u32 = 1;
const OUTPUT: u32 = 6;
const GET_REPORT: u32 = 9;
const GET_REPORT_REPLY: u32 = 10;
const CREATE2: u32 = 11;
const INPUT2: u32 = 12;
const SET_REPORT: u32 = 13;
const SET_REPORT_REPLY: u32 = 14;

const USB: u16 = 3;
const ELGATO: u32 = 0x0fd9;
const MK2: u32 = 0x0080;

/// The sizes Elgato gives for each kind of report, with its number in front.
const INPUT_SIZE: usize = 512;
const OUTPUT_SIZE: usize = 1024;
const FEATURE_SIZE: usize = 32;

/// What the device says its reports are: a vendor's own bytes, of the sizes above.
fn descriptor() -> Vec<u8> {
    let mut d = vec![
        0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08,
    ];
    let mut report = |id: u8, size: usize, kind: u8| {
        let [low, high] = (size as u16 - 1).to_le_bytes();
        d.extend([0x85, id, 0x96, low, high, 0x09, 0x01, kind, 0x02]);
    };
    report(0x01, INPUT_SIZE, 0x81);
    report(0x02, OUTPUT_SIZE, 0x91);
    for id in 0x03..=0x0a {
        report(id, FEATURE_SIZE, 0xb1);
    }
    d.push(0xc0);
    d
}

#[derive(Clone, Default)]
pub struct Seen {
    /// Each key's picture, the way up it's seen, and how many have come.
    pub keys: Vec<Option<RgbImage>>,
    pub pictures: usize,
    pub reports: usize,
    pub brightness: Option<u8>,
    pub resets: usize,
    pub wrong: Vec<String>,
    /// The picture that's coming in: its key, its next part's number, and its bytes so far.
    coming: Option<(u8, u16, Vec<u8>)>,
}

impl Seen {
    fn output(&mut self, report: &[u8]) -> Result<(), String> {
        self.reports += 1;
        if report.len() != OUTPUT_SIZE || report[..2] != [0x02, 0x07] {
            return Err(format!(
                "{} bytes that begin with {:02x?}",
                report.len(),
                &report[..report.len().min(8)]
            ));
        }
        let (key, last) = (report[2], report[3]);
        let size = usize::from(u16::from_le_bytes([report[4], report[5]]));
        let part = u16::from_le_bytes([report[6], report[7]]);
        if usize::from(key) >= KEYS || last > 1 || size > OUTPUT_SIZE - 8 {
            return Err(format!("key {key}, last {last}, {size} bytes"));
        }
        let (at, next, mut bytes) = self.coming.take().unwrap_or((key, 0, Vec::new()));
        if (at, next) != (key, part) {
            return Err(format!(
                "part {part} of key {key}, with part {next} of key {at} to come"
            ));
        }
        bytes.extend(&report[8..8 + size]);
        if last == 0 {
            self.coming = Some((key, part + 1, bytes));
            return Ok(());
        }
        let picture = image::load_from_memory_with_format(&bytes, ImageFormat::Jpeg);
        let picture = picture.map_err(|e| format!("key {key}: {e}"))?.into_rgb8();
        if picture.dimensions() != (SIZE, SIZE) {
            return Err(format!("key {key}'s picture is {:?}", picture.dimensions()));
        }
        // Its screen is upside down.
        self.keys[usize::from(key)] = Some(image::imageops::rotate180(&picture));
        self.pictures += 1;
        Ok(())
    }

    fn set(&mut self, report: &[u8]) -> Result<(), String> {
        match report {
            [0x03, 0x02, ..] => {
                self.resets += 1;
                self.keys = vec![None; KEYS];
            }
            [0x03, 0x08, percent @ 0..=100, ..] => self.brightness = Some(*percent),
            _ => {
                return Err(format!(
                    "a setting that begins with {:02x?}",
                    &report[..report.len().min(8)]
                ));
            }
        }
        Ok(())
    }
}

pub struct VirtualDeck {
    device: File,
    seen: Arc<Mutex<Seen>>,
    listening: Option<JoinHandle<()>>,
}

fn event(kind: u32) -> Vec<u8> {
    let mut event = vec![0; EVENT];
    event[..4].copy_from_slice(&kind.to_le_bytes());
    event
}

impl VirtualDeck {
    /// Plugs one in. It takes the right to open `/dev/uhid`.
    pub fn plug_in(serial: &str) -> io::Result<VirtualDeck> {
        let mut device = OpenOptions::new().read(true).write(true).open("/dev/uhid")?;
        let descriptor = descriptor();
        let mut create = event(CREATE2);
        let mut put = |at: usize, bytes: &[u8]| create[at..at + bytes.len()].copy_from_slice(bytes);
        put(4, b"Stream Deck MK.2");
        put(196, serial.as_bytes());
        put(260, &(descriptor.len() as u16).to_le_bytes());
        put(262, &USB.to_le_bytes());
        put(264, &ELGATO.to_le_bytes());
        put(268, &MK2.to_le_bytes());
        put(280, &descriptor);
        device.write_all(&create)?;

        let seen = Arc::new(Mutex::new(Seen {
            keys: vec![None; KEYS],
            ..Seen::default()
        }));
        let (mut end, to, serial) = (device.try_clone()?, seen.clone(), serial.to_owned());
        let listening = std::thread::spawn(move || listen(&mut end, &to, &serial).expect("uhid goes on"));
        Ok(VirtualDeck {
            device,
            seen,
            listening: Some(listening),
        })
    }

    pub fn seen(&self) -> Seen {
        self.seen.lock().expect("it listens").clone()
    }

    /// Its keys are like this now.
    pub fn press(&mut self, down: &[bool]) -> io::Result<()> {
        let mut input = event(INPUT2);
        input[4..6].copy_from_slice(&(INPUT_SIZE as u16).to_le_bytes());
        input[6..10].copy_from_slice(&[0x01, 0x00, KEYS as u8, 0x00]);
        for (to, down) in input[10..].iter_mut().zip(down) {
            *to = u8::from(*down);
        }
        self.device.write_all(&input)
    }
}

impl Drop for VirtualDeck {
    fn drop(&mut self) {
        // The listener's told that it stopped, as it's destroyed.
        _ = self.device.write_all(&event(DESTROY));
        if let Some(listening) = self.listening.take() {
            _ = listening.join();
        }
    }
}

fn listen(device: &mut File, seen: &Mutex<Seen>, serial: &str) -> io::Result<()> {
    const STOP: u32 = 3;
    let mut bytes = vec![0; EVENT];
    loop {
        bytes.fill(0);
        _ = device.read(&mut bytes)?;
        let short = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let kind = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let done = match kind {
            STOP => return Ok(()),
            OUTPUT => {
                let size = usize::from(short(4100));
                seen.lock().expect("no test failed").output(&bytes[4..4 + size])
            }
            SET_REPORT => {
                let size = usize::from(short(10));
                let done = seen.lock().expect("no test failed").set(&bytes[12..12 + size]);
                let mut reply = event(SET_REPORT_REPLY);
                reply[4..8].copy_from_slice(&bytes[4..8]);
                device.write_all(&reply)?;
                done
            }
            GET_REPORT => {
                let mut report = vec![0; FEATURE_SIZE];
                report[0] = bytes[8];
                let known = match bytes[8] {
                    0x05 => Some((6, "1.00.000")),
                    0x06 => Some((2, serial)),
                    _ => None,
                };
                if let Some((at, text)) = known {
                    report[1] = (at + text.len() - 2) as u8;
                    report[at..at + text.len()].copy_from_slice(text.as_bytes());
                }
                let mut reply = event(GET_REPORT_REPLY);
                reply[4..8].copy_from_slice(&bytes[4..8]);
                reply[10..12].copy_from_slice(&(FEATURE_SIZE as u16).to_le_bytes());
                reply[12..12 + FEATURE_SIZE].copy_from_slice(&report);
                device.write_all(&reply)?;
                known
                    .map(|_| ())
                    .ok_or_else(|| format!("asked for report {:#04x}", bytes[8]))
            }
            _ => Ok(()),
        };
        if let Err(wrong) = done {
            seen.lock().expect("no test failed").wrong.push(wrong);
        }
    }
}
