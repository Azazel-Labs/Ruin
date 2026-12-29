//! The pictures of a gamepad's buttons, and of keys and the mouse, that an `img` shows by address:
//!
//! - `pad:south`: the button in that place, as the pad the player plays with labels it, or the key or mouse button
//!   that does the same while they play with the keyboard and mouse. `pad:south?key=E` names the key, where the game
//!   has its own, and `pad:right-trigger?mouse=left` the mouse's button.
//! - `pad:xbox/south`, `pad:playstation/south`, and so on: that kind's, whatever is played with.
//! - `pad:key/E`, `pad:mouse/left`, `pad:mouse/4`: always that.
//! - `pad:blank/button?label=P1`: a button with the page's own label on it, or with nothing.
//!
//! An app shows pictures of its own (a console maker's, on its console) by loading an image under an address that
//! always names the same thing: see [`Document::set_image`].
//!
//! The drawings are in [`super::draw`].

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use super::PadKind;
use super::draw::{self, Face};
use crate::document::words::Words;
use crate::document::{Document, NodeId, User, svg_image};
use crate::dom::diag::{self, Diagnostic};
use crate::paint::{Picture, Sprite};

const SCHEME: &str = "pad:";

/// The names of what's on a pad, with what a keyboard has in its place.
const PARTS: [(&str, Instead); 19] = [
    ("south", Instead::Key("Enter")),
    ("east", Instead::Key("Escape")),
    ("west", Instead::Nothing),
    ("north", Instead::Nothing),
    ("left-bumper", Instead::Key("Shift+Tab")),
    ("right-bumper", Instead::Key("Tab")),
    ("left-trigger", Instead::Key("PageUp")),
    ("right-trigger", Instead::Key("PageDown")),
    ("select", Instead::Nothing),
    ("start", Instead::Nothing),
    ("left-stick", Instead::Key("Arrows")),
    ("right-stick", Instead::Mouse("wheel")),
    ("left-stick-press", Instead::Nothing),
    ("right-stick-press", Instead::Nothing),
    ("dpad", Instead::Key("Arrows")),
    ("dpad-up", Instead::Key("ArrowUp")),
    ("dpad-down", Instead::Key("ArrowDown")),
    ("dpad-left", Instead::Key("ArrowLeft")),
    ("dpad-right", Instead::Key("ArrowRight")),
];
/// The button with the maker's logo: Ruin draws a house on it, not the logo.
pub(super) const HOME: &str = "home";

/// The buttons a page labels itself, and what each is called.
const BLANKS: [(&str, &str); 7] = [
    ("button", "Button"),
    ("left-bumper", "Left bumper"),
    ("right-bumper", "Right bumper"),
    ("left-trigger", "Left trigger"),
    ("right-trigger", "Right trigger"),
    ("key", "Key"),
    ("mouse", "Mouse"),
];

const MOUSE: [&str; 6] = ["left", "right", "middle", "wheel", "move", "click"];

/// What the keyboard and mouse have where a pad has a button: what does the same in Ruin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Instead {
    Key(&'static str),
    Mouse(&'static str),
    /// The page has to say. Until it does, the pad's own is shown.
    Nothing,
}

/// What an address names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Address {
    /// What's in this place on the pad played with, or this key or mouse button.
    Playing {
        part: &'static str,
        instead: Option<Shown>,
    },
    Always(Shown),
}

/// One picture.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Shown {
    Pad(PadKind, &'static str),
    /// A key, or several held together with `+` between them, as a page or [`PARTS`] names it.
    Key(String),
    Mouse(&'static str),
    /// A mouse's button by its number, for those past the three with a place: `Mouse 4`.
    MouseNumber(u8),
    /// One of the [`BLANKS`], with the page's label on it.
    Blank(&'static str, String),
}

/// Whether `src` is a button's picture's address, right or wrong.
pub(crate) fn is_address(src: &str) -> bool {
    src.starts_with(SCHEME)
}

fn part(name: &str) -> Option<&'static str> {
    if name == HOME {
        return Some(HOME);
    }
    PARTS.iter().map(|p| p.0).find(|p| *p == name)
}

/// `%20` and the like, decoded.
fn decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&b, after)) = rest.split_first() {
        let hex = |b: u8| (b as char).to_digit(16);
        if b == b'%'
            && let [h, l, ..] = *after
            && let (Some(h), Some(l)) = (hex(h), hex(l))
        {
            bytes.push((h * 16 + l) as u8);
            rest = &after[2..];
        } else {
            bytes.push(b);
            rest = after;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `text` as an address has it, with what would end it or be decoded written as `%25` and the like.
fn encoded(text: &str) -> String {
    text.replace('%', "%25").replace('?', "%3F").replace('&', "%26")
}

/// What's wrong with an address, and what to do about it.
#[derive(Debug)]
struct Wrong {
    message: String,
    help: Option<String>,
}

fn wrong(message: String, near: Option<&str>) -> Wrong {
    Wrong {
        message,
        help: near.map(|n| format!("did you mean `{n}`?")),
    }
}

fn key(label: &str) -> Result<Shown, Wrong> {
    let label = decoded(label);
    let label = label.trim();
    match label.chars().count() {
        0 => Err(wrong("the key's name is missing: `key=E`".into(), None)),
        1..=24 => Ok(Shown::Key(label.into())),
        _ => Err(wrong(format!("`{label}` is too long for a key"), None)),
    }
}

/// A button the page labels: one of the [`BLANKS`], and the address's options.
fn blank(name: &str, query: &str) -> Result<Shown, Wrong> {
    let names = || BLANKS.iter().map(|b| b.0);
    let Some(shape) = names().find(|b| *b == name) else {
        let all = names().collect::<Vec<_>>().join(", ");
        return Err(wrong(
            format!("there's no blank `{name}`: it's one of {all}"),
            diag::suggest(name, names()),
        ));
    };
    let mut label = String::new();
    for option in query.split('&').filter(|o| !o.is_empty()) {
        let Some(("label", said)) = option.split_once('=') else {
            let message = format!("`{option}` isn't an option of a blank button: it has `label=P1`");
            return Err(wrong(message, None));
        };
        label = decoded(said).trim().to_string();
    }
    // A key grows with what's on it; the others don't, and would have to print it too small to read.
    let most = if shape == "key" { 24 } else { 4 };
    if label.chars().count() > most {
        return Err(wrong(
            format!("`{label}` is too long for a blank {shape}: at most {most} letters"),
            None,
        ));
    }
    Ok(Shown::Blank(shape, label))
}

fn mouse(name: &str) -> Result<Shown, Wrong> {
    if let Ok(number @ 1..=99) = name.parse::<u8>() {
        return Ok(match number {
            1 => Shown::Mouse("left"),
            2 => Shown::Mouse("right"),
            3 => Shown::Mouse("middle"),
            _ => Shown::MouseNumber(number),
        });
    }
    match MOUSE.into_iter().find(|m| *m == name) {
        Some(m) => Ok(Shown::Mouse(m)),
        None => Err(wrong(
            format!(
                "a mouse has no `{name}`: it's one of {}, or a button's number, such as 4",
                MOUSE.join(", ")
            ),
            diag::suggest(name, MOUSE),
        )),
    }
}

fn parse(src: &str) -> Result<Address, Wrong> {
    let rest = src.strip_prefix(SCHEME).unwrap_or(src);
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    match path.split_once('/') {
        Some(("key", label)) => return key(label).map(Address::Always),
        Some(("mouse", name)) => return mouse(name).map(Address::Always),
        Some(("blank", name)) => return blank(name, query).map(Address::Always),
        _ => {}
    }
    let (kind, name) = match path.split_once('/') {
        Some((kind, name)) => match PadKind::from_name(kind) {
            Some(kind) => (Some(kind), name),
            None => {
                let kinds = || {
                    PadKind::ALL
                        .into_iter()
                        .map(PadKind::name)
                        .chain(["key", "mouse", "blank"])
                };
                let all = kinds().collect::<Vec<_>>().join(", ");
                let message = format!("`{kind}` isn't a kind of gamepad Ruin draws: it's one of {all}");
                return Err(wrong(message, diag::suggest(kind, kinds())));
            }
        },
        None => (None, path),
    };
    let Some(part) = part(name) else {
        let near = by_label(name).or_else(|| diag::suggest(name, PARTS.iter().map(|p| p.0).chain([HOME])));
        let message = format!(
            "`{name}` isn't a gamepad's button: they're named by their place, as `south`, `east`, `west` and `north`"
        );
        return Err(wrong(message, near));
    };
    let mut instead = None;
    for option in query.split('&').filter(|o| !o.is_empty()) {
        instead = Some(match option.split_once('=') {
            Some(("key", label)) => key(label)?,
            Some(("mouse", name)) => mouse(name)?,
            _ => {
                let message =
                    format!("`{option}` isn't an option of a button's picture: they're `key=E` and `mouse=left`");
                return Err(wrong(message, None));
            }
        });
    }
    Ok(match kind {
        Some(kind) => Address::Always(Shown::Pad(kind, part)),
        None => Address::Playing { part, instead },
    })
}

/// The place of a button that a maker's label, not its place, names.
fn by_label(label: &str) -> Option<&'static str> {
    Some(match label.to_ascii_lowercase().as_str() {
        "a" | "cross" | "bottom" => "south",
        "b" | "circle" => "east",
        "x" | "square" => "west",
        "y" | "triangle" | "top" => "north",
        "lb" | "l1" | "l" => "left-bumper",
        "rb" | "r1" | "r" => "right-bumper",
        "lt" | "l2" | "zl" => "left-trigger",
        "rt" | "r2" | "zr" => "right-trigger",
        "view" | "back" | "share" | "create" | "minus" => "select",
        "menu" | "options" | "plus" => "start",
        "l3" | "ls" => "left-stick-press",
        "r3" | "rs" => "right-stick-press",
        "up" => "dpad-up",
        "down" => "dpad-down",
        "left" => "dpad-left",
        "right" => "dpad-right",
        "guide" | "ps" | "xbox" | "steam" => HOME,
        _ => return None,
    })
}

impl Address {
    /// Its picture, while `with` is played with.
    fn shown(self, with: Option<PadKind>) -> Shown {
        let (part, instead) = match self {
            Address::Always(shown) => return shown,
            Address::Playing { part, instead } => (part, instead),
        };
        if let Some(kind) = with {
            return Shown::Pad(kind, part);
        }
        instead.unwrap_or_else(|| {
            let usual = PARTS.iter().find(|p| p.0 == part).map_or(Instead::Nothing, |p| p.1);
            match usual {
                Instead::Key(k) => Shown::Key(k.into()),
                Instead::Mouse(m) => Shown::Mouse(m),
                Instead::Nothing => Shown::Pad(PadKind::Generic, part),
            }
        })
    }
}

impl Shown {
    /// The address that always names it: what an app loads its own picture under.
    fn address(&self) -> String {
        match self {
            Shown::Pad(kind, part) => format!("{SCHEME}{}/{part}", kind.name()),
            Shown::Key(label) => format!("{SCHEME}key/{}", encoded(label)),
            Shown::Mouse(what) => format!("{SCHEME}mouse/{what}"),
            Shown::MouseNumber(n) => format!("{SCHEME}mouse/{n}"),
            Shown::Blank(shape, label) if label.is_empty() => format!("{SCHEME}blank/{shape}"),
            Shown::Blank(shape, label) => format!("{SCHEME}blank/{shape}?label={}", encoded(label)),
        }
    }

    /// Ruin's picture of it, drawn once however many pages show it.
    fn picture(&self) -> Option<Arc<Picture>> {
        /// Past this many, those a page made up keys for are drawn again.
        const KEPT: usize = 256;
        static DRAWN: LazyLock<Mutex<HashMap<Shown, Arc<Picture>>>> = LazyLock::new(Default::default);
        let drawn = || DRAWN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(p) = drawn().get(self) {
            return Some(Arc::clone(p));
        }
        let svg = match self {
            Shown::Pad(kind, part) => draw::pad(*kind, part),
            Shown::Key(label) => draw::keys(label),
            Shown::Mouse(what) => draw::mouse(what, ""),
            Shown::MouseNumber(n) => draw::blank("mouse", &n.to_string()),
            Shown::Blank(shape, label) => draw::blank(shape, label),
        };
        let picture = Arc::new(svg_image::picture(&self.address(), &svg).ok()?);
        debug_assert!(picture.warnings.is_empty(), "{:?}: {svg}", picture.warnings);
        let mut drawn = drawn();
        if drawn.len() >= KEPT {
            drawn.clear();
        }
        Some(Arc::clone(drawn.entry(self.clone()).or_insert(picture)))
    }

    /// What it's called out loud.
    fn label(&self, words: &Words) -> String {
        match self {
            Shown::Pad(kind, part) => pad_label(*kind, part, words),
            Shown::Key(label) => match label.as_str() {
                "Arrows" => words.get("Arrow keys").into(),
                "WASD" => words.get("W, A, S and D keys").into(),
                _ => {
                    let caps = draw::caps(label).into_iter();
                    let names: Vec<String> = caps.map(|k| draw::spoken(k, words)).collect();
                    let word = if names.len() > 1 { "{1} keys" } else { "{1} key" };
                    words.with(word, [names.join(" + ")])
                }
            },
            Shown::Mouse(what) => words
                .get(match *what {
                    "left" => "Left mouse button",
                    "right" => "Right mouse button",
                    "middle" => "Middle mouse button",
                    "wheel" => "Mouse wheel",
                    "click" => "Mouse click",
                    _ => "Mouse",
                })
                .into(),
            Shown::MouseNumber(n) => words.with("Mouse button {1}", [n]),
            Shown::Blank("mouse", label) if !label.is_empty() => words.with("Mouse button {1}", [label]),
            Shown::Blank("key", label) if !label.is_empty() => Shown::Key(label.clone()).label(words),
            Shown::Blank(_, label) if !label.is_empty() => words.with("{1} button", [label]),
            Shown::Blank(shape, _) => {
                let name = BLANKS.iter().find(|b| b.0 == *shape).map_or("Button", |b| b.1);
                words.get(name).into()
            }
        }
    }
}

/// What a pad's maker calls the button in a place, in `words`.
fn pad_label(kind: PadKind, part: &str, words: &Words) -> String {
    use PadKind::*;
    if let Some(face) = draw::face(kind, part) {
        let name = match face {
            Face::Letter(letter, _) => return words.with("{1} button", [letter]),
            Face::Cross => "Cross",
            Face::Circle => "Circle",
            Face::Square => "Square",
            Face::Triangle => "Triangle",
            Face::Place(at) => ["Bottom", "Right", "Left", "Top"][at],
        };
        return words.with("{1} button", [words.get(name)]);
    }
    if let Some(label) = draw::shoulder(kind, part) {
        return words.with("{1} button", [label]);
    }
    let name = match (part, kind) {
        ("select", Xbox | SteamDeck) => "View button",
        ("select", PlayStation) => "Create button",
        ("select", Switch) => "Minus button",
        ("select", Generic) => "Select button",
        ("start", Xbox | SteamDeck) => "Menu button",
        ("start", PlayStation) => "Options button",
        ("start", Switch) => "Plus button",
        ("start", Generic) => "Start button",
        ("dpad", _) => "D-pad",
        ("dpad-up", _) => "D-pad up",
        ("dpad-down", _) => "D-pad down",
        ("dpad-left", _) => "D-pad left",
        ("dpad-right", _) => "D-pad right",
        ("left-stick", _) => "Left stick",
        ("right-stick", _) => "Right stick",
        ("left-stick-press", _) => "Left stick, pressed",
        ("right-stick-press", _) => "Right stick, pressed",
        _ => "Home button",
    };
    words.get(name).into()
}

impl Document {
    /// Whether an `img` on the page shows a button's picture.
    pub(crate) fn shows_pads(&self) -> bool {
        let src = |&n: &NodeId| self.attr(n, "src").is_some_and(is_address);
        self.imgs.iter().any(src)
    }

    /// Which button's picture `node`, an `img` with address `src`, shows now: its player's.
    fn pad_shown(&self, node: NodeId, src: &str) -> Option<Shown> {
        let user = self.player_of(node).unwrap_or(User::FIRST);
        parse(src).ok().map(|a| a.shown(self.playing_with(user)))
    }

    /// What an `img`, `node`, with address `src` shows: the image loaded under it, or a button's picture.
    pub(crate) fn img_sprite(&self, node: NodeId, src: &str) -> Option<Sprite> {
        let own = self.media.upright_sprite(src);
        if own.is_some() || !is_address(src) {
            return own;
        }
        let shown = self.pad_shown(node, src)?;
        // The app's, where it has its own.
        let own = self.media.upright_sprite(&shown.address());
        own.or_else(|| shown.picture().map(Sprite::picture))
    }

    /// What the button whose picture `node` shows is called: the picture's name for screen readers, without an `alt`.
    pub(crate) fn pad_label(&self, node: NodeId) -> Option<String> {
        let src = self.attr(node, "src").filter(|s| is_address(s))?;
        self.pad_shown(node, src).map(|s| s.label(&self.words))
    }

    /// The addresses of buttons' pictures in the page that are wrong.
    pub(crate) fn pad_problems(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        let Some(name) = self.atoms.get("src") else {
            return found;
        };
        for &n in &self.imgs {
            let Some(a) = self.tree.element(n).and_then(|e| e.attr(name)) else {
                continue;
            };
            if is_address(a.value.as_str())
                && let Err(wrong) = parse(a.value.as_str())
            {
                let d = Diagnostic::error("pad-picture", self.page, a.value_span, wrong.message);
                found.push(match wrong.help {
                    Some(help) => d.with_help(help),
                    None => d,
                });
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Input, KeyEvent, PadButton, Viewport};

    fn all() -> Vec<Shown> {
        let mut all: Vec<Shown> = Vec::new();
        for kind in PadKind::ALL {
            all.extend(PARTS.iter().map(|p| p.0).chain([HOME]).map(|p| Shown::Pad(kind, p)));
        }
        all.extend(MOUSE.map(Shown::Mouse));
        let keys = [
            "E",
            "Space",
            "Shift+Tab",
            "Arrows",
            "WASD",
            "ArrowUp",
            "+",
            "<&>",
            "PageDown",
            "?",
            "50%",
        ];
        all.extend(keys.map(|k| Shown::Key(k.into())));
        all.extend([4, 5, 12].map(Shown::MouseNumber));
        for (shape, _) in BLANKS {
            all.extend(["", "P1", "M12+", "&?%"].map(|l| Shown::Blank(shape, l.into())));
        }
        all
    }

    #[test]
    fn every_button_has_a_picture_and_a_name() {
        for shown in all() {
            let picture = shown.picture().unwrap_or_else(|| panic!("{shown:?}"));
            assert_eq!(picture.size.1, 32.0, "{shown:?}");
            assert_eq!(picture.warnings, [] as [&str; 0], "{shown:?}");
            assert!(!shown.label(&Words::default()).is_empty());
            // The address that names it always names it.
            let address = shown.address();
            assert_eq!(parse(&address).ok(), Some(Address::Always(shown)), "{address}");
        }
    }

    #[test]
    fn addresses_say_what_is_wrong_with_them() {
        let help = |src: &str| parse(src).expect_err(src).help;
        assert_eq!(help("pad:a").as_deref(), Some("did you mean `south`?"));
        assert_eq!(help("pad:L2").as_deref(), Some("did you mean `left-trigger`?"));
        assert_eq!(
            help("pad:playstatoin/south").as_deref(),
            Some("did you mean `playstation`?")
        );
        assert_eq!(help("pad:suoth").as_deref(), Some("did you mean `south`?"));
        assert_eq!(help("pad:south?mouse=lft").as_deref(), Some("did you mean `left`?"));
        assert!(parse("pad:south?color=red").is_err());
        assert!(parse("pad:south?key=").is_err());
        assert_eq!(decoded("%2B%"), "+%");

        let doc = Document::from_html("t", "<img src='pad:cross'><img src='pad:south'>");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["pad-picture"]);
        assert!(doc.wanted_images().is_empty(), "no file is asked for");
    }

    #[test]
    fn a_page_labels_blank_buttons_itself() {
        let shown = |src: &str| match parse(src) {
            Ok(Address::Always(shown)) => shown,
            other => panic!("{src}: {other:?}"),
        };
        assert_eq!(shown("pad:mouse/4").label(&Words::default()), "Mouse button 4");
        assert_eq!(shown("pad:mouse/2"), Shown::Mouse("right"));
        assert_eq!(shown("pad:blank/button?label=P1").label(&Words::default()), "P1 button");
        assert_eq!(shown("pad:blank/key").label(&Words::default()), "Key");
        assert_eq!(
            shown("pad:blank/mouse?label=M%204").label(&Words::default()),
            "Mouse button M 4"
        );
        // Each label is a picture of its own, and an empty one has none of it.
        let picture = |src: &str| shown(src).picture().unwrap();
        assert!(!Arc::ptr_eq(&picture("pad:mouse/4"), &picture("pad:mouse/5")));
        assert!(!draw::blank("button", "").contains("<text"));

        let message = |src: &str| parse(src).expect_err(src).message;
        assert!(message("pad:blank/button?label=Interact").contains("too long"));
        assert!(message("pad:blank/key?key=E").contains("label=P1"));
        assert!(message("pad:mouse/100").contains("a button's number"));
        let help = parse("pad:blank/buton").expect_err("a slip").help;
        assert_eq!(help.as_deref(), Some("did you mean `button`?"));

        // A game's own mouse button, for a player on the keyboard and mouse.
        let mut doc = Document::from_html("t", "<img src='pad:west?mouse=4'>");
        assert_eq!(names(&doc), ["Mouse button 4"]);
        doc.set_pad(User::FIRST, Some(PadKind::Xbox));
        assert_eq!(names(&doc), ["X button"]);
    }

    /// What each `img` shows, by its name.
    fn names(doc: &Document) -> Vec<String> {
        doc.imgs.iter().map(|&n| doc.pad_label(n).unwrap()).collect()
    }

    #[test]
    fn pictures_follow_what_the_player_holds() {
        let html = "<p>Jump <img src='pad:south?key=Space'> <img src='pad:west'></p>\
                    <div player=2><img src='pad:south'></div><img src='pad:switch/south'>";
        let mut doc = Document::from_html("t", html);
        let two = User::new(2).unwrap();
        let view = Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        };
        doc.update(view);
        assert_eq!(names(&doc), ["Space key", "Left button", "Enter key", "B button"]);
        let sprite = |doc: &Document| doc.media.images[&doc.imgs[0]].clone();
        let wide = sprite(&doc).natural_size().0;

        doc.set_pad(User::FIRST, Some(PadKind::Xbox));
        doc.set_pad(two, Some(PadKind::PlayStation));
        assert_eq!(names(&doc), ["A button", "X button", "Cross button", "B button"]);
        let narrow = sprite(&doc).natural_size().0;
        assert!(narrow < wide, "{narrow} {wide}");
        doc.update(view);
        let laid = doc.element_rect(doc.imgs[0]).unwrap();
        assert_eq!((laid.w, laid.h), (24.0, 24.0), "half as big again as the text");

        // A key puts player 1 back on the keyboard; player 2 stays on their pad.
        doc.input(User::FIRST, Input::Key(KeyEvent::down("a", "KeyA")));
        assert_eq!(names(&doc)[..3], ["Space key", "Left button", "Cross button"]);
        let button = PadButton::South;
        doc.input(User::FIRST, Input::Pad { button, down: true });
        assert_eq!(names(&doc)[0], "A button");

        // UI handed to another player shows theirs.
        let p = doc.tree.node(doc.imgs[0]).parent().unwrap();
        doc.set_attr(p, "player", Some("2"));
        assert_eq!(names(&doc)[0], "Cross button");
        let ours = sprite(&doc);

        // The app's own picture of it takes the place of Ruin's.
        let image = crate::image::Image::from_rgba8(1, 1, vec![255; 4]).unwrap();
        doc.set_image("pad:playstation/south", Arc::new(image));
        assert_ne!(sprite(&doc), ours);
        doc.remove_image("pad:playstation/south");
        assert_eq!(sprite(&doc), ours);
    }
}
