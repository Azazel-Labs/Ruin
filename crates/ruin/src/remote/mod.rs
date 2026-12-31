//! Remote inspection: a page that runs somewhere else (a phone, a console's development kit, a headset, another
//! program), looked into from the computer you develop on.
//!
//! The app that shows the page has a [`Device`], a debug module that answers over a [`Link`]: TCP ([`TcpHost`]), or
//! whatever bytes the platform has, such as a serial port or a console's debug channel. The computer has a [`Viewer`],
//! or `ruin inspect <address>`, which shows what it hears in the inspector's own panel.
//!
//! ```
//! use ruin::remote::{Device, PageFrame, Viewer, ViewerEvent, pipe};
//! use ruin::{Document, Viewport};
//!
//! let (here, there) = pipe(); // A link inside this program; `TcpHost::here(7878)` and `TcpLink::connect` over TCP.
//! let mut device = Device::new("My game", here);
//! let mut viewer = Viewer::new(there, None);
//!
//! let mut hud = Document::from_html("hud.html", r#"<body style="background: teal"><p>Hi</p></body>"#);
//! let viewport = Viewport { width: 64.0, height: 32.0, auto_height: false };
//! let mut captured = None;
//! while captured.is_none() {
//!     // The game's frame:
//!     hud.update(viewport);
//!     device.follow("hud", &mut hud, PageFrame::new(1.0));
//!     device.poll();
//!     // The computer's:
//!     for event in viewer.poll() {
//!         match event {
//!             ViewerEvent::Connected => _ = viewer.capture(viewer.pages()[0].id),
//!             ViewerEvent::Captured { capture, .. } => captured = Some(capture),
//!             other => panic!("{other:?}"),
//!         }
//!     }
//! }
//! // The frame by value, as `FrameCapture::next_frame` would have it there: drawn again here, or saved.
//! assert_eq!(captured.unwrap().size, (64, 32));
//! ```
//!
//! # Safety
//!
//! Whoever is on the link can read the page. So the feature `remote` is off by default, and is not for what ships.
//! With it, nothing listens until the app makes a link. [`TcpHost::here`] is heard on the device alone, and
//! [`TcpHost::network`], which others can reach, takes a code that the device shows ([`Device::code`]).

mod change;
mod code;
mod device;
mod link;
mod message;
mod packet;
mod tcp;
mod viewer;
mod watch;

pub use change::Change;
pub use device::{BUDGET, Device, GUESSES, PageFrame};
pub use link::{Link, Pipe, pipe};
pub use message::PROTOCOL;
pub use tcp::{Listen, PORT, TcpHost, TcpLink};
pub use viewer::{PickBy, Viewer, ViewerEvent};
pub use watch::{Happened, Watch};

pub use crate::outline::cascade::CascadeAsk;
pub use crate::outline::{BoxSizes, BuiltBy, Details, Line, SourceLocation};

#[cfg(test)]
mod tests;

/// What a device says of itself when a viewer comes.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfo {
    /// The version of what goes over the link: [`PROTOCOL`] there.
    pub protocol: u32,
    /// Ruin's version there.
    pub ruin: String,
    /// The app's name, as [`Device::new`] was given it.
    pub app: String,
    /// The system it runs on, and the processor: `android (aarch64)`.
    pub system: String,
    pub can: Abilities,
    /// The pages it shows now.
    pub pages: Vec<PageInfo>,
}

/// What a build on a device can do for a viewer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Abilities(pub u32);

impl Abilities {
    /// It captures frames ([`Viewer::capture`]).
    pub const CAPTURE: Abilities = Abilities(1);
    /// It says what's new of a page as it runs ([`Viewer::watch`]), and which element is where ([`Viewer::pick`]).
    pub const WATCH: Abilities = Abilities(2);
    /// It lets the pages be changed ([`Viewer::change`]).
    pub const CHANGE: Abilities = Abilities(4);

    /// Whether it can do all of `what`.
    pub fn has(self, what: Abilities) -> bool {
        self.0 & what.0 == what.0
    }
}

/// A page an app shows.
#[derive(Clone, Debug, PartialEq)]
pub struct PageInfo {
    /// Its number, for what's asked of it: the same as long as the app shows it.
    pub id: u32,
    /// Its name, as the app calls it.
    pub name: String,
    /// The size it's laid out at, in CSS pixels, and device pixels per CSS pixel.
    pub size: (f32, f32),
    pub scale: f32,
}

/// Why a device won't talk to a viewer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// The device shows a code: give it to [`Viewer::new`].
    NeedsCode,
    /// The code given isn't the one the device shows.
    WrongCode,
    /// Wrong codes were given too often ([`GUESSES`]): the app has to make another ([`Device::renew_code`]), as it does
    /// when it's started again.
    Locked,
    /// It speaks another version of the protocol, of Ruin `ruin`: both need the same.
    Protocol { device: u32, ruin: String },
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NeedsCode => f.write_str("the device shows a code, which it asks for"),
            Refusal::WrongCode => f.write_str("that isn't the code the device shows"),
            Refusal::Locked => write!(
                f,
                "{GUESSES} wrong codes were given, so the device answers nobody until the app is started again"
            ),
            Refusal::Protocol { device, ruin } => write!(
                f,
                "the device's Ruin {ruin} speaks version {device} of the debug link and this one version {PROTOCOL}: \
                 build both with the same Ruin"
            ),
        }
    }
}
