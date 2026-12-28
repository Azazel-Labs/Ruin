use super::parse::{How, Mouse, Parser, Press};
use super::*;
use crate::document::Button;

fn heard(bytes: &[u8]) -> Vec<Heard> {
    let mut parser = Parser::default();
    let mut all = Vec::new();
    parser.feed(bytes, &mut all);
    parser.flush(&mut all);
    // However it's cut, it says the same.
    let mut parser = Parser::default();
    let mut cut = Vec::new();
    for b in bytes {
        parser.feed(&[*b], &mut cut);
    }
    parser.flush(&mut cut);
    assert_eq!(all, cut, "{:?}", String::from_utf8_lossy(bytes));
    all
}

/// The one key `bytes` say: its name, what it types, its modifiers and what was done with it.
fn key(bytes: &[u8]) -> (String, Option<String>, Modifiers, How) {
    match &heard(bytes)[..] {
        [
            Heard::Key(Press {
                key, text, mods, how, ..
            }),
        ] => (key.clone(), text.clone(), *mods, *how),
        other => panic!("{:?}: {other:?}", String::from_utf8_lossy(bytes)),
    }
}

const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::NONE
};
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    ..Modifiers::NONE
};
const ALT: Modifiers = Modifiers {
    alt: true,
    ..Modifiers::NONE
};

#[test]
fn keys_as_terminals_have_always_sent_them() {
    let named = |b: &[u8], name: &str, mods: Modifiers| {
        assert_eq!(key(b), (name.to_owned(), None, mods, How::Tapped));
    };
    let typed = |b: &str, mods| {
        assert_eq!(key(b.as_bytes()), (b.to_owned(), Some(b.to_owned()), mods, How::Tapped));
    };
    typed("a", Modifiers::NONE);
    typed("A", SHIFT);
    typed("é", Modifiers::NONE);
    typed("漢", Modifiers::NONE);
    typed("🙂", Modifiers::NONE);
    named(b"\r", "Enter", Modifiers::NONE);
    named(b"\t", "Tab", Modifiers::NONE);
    named(b"\x1b[Z", "Tab", SHIFT);
    named(b"\x7f", "Backspace", Modifiers::NONE);
    named(b"\x1b", "Escape", Modifiers::NONE);
    named(b"\x03", "c", CTRL);
    named(b"\x1a", "z", CTRL);
    named(b"\x1bx", "x", ALT);
    named(b"\x1b[A", "ArrowUp", Modifiers::NONE);
    named(b"\x1bOB", "ArrowDown", Modifiers::NONE);
    named(b"\x1b[1;5C", "ArrowRight", CTRL);
    named(b"\x1b[5~", "PageUp", Modifiers::NONE);
    named(b"\x1b[3;2~", "Delete", SHIFT);
    named(b"\x1bOP", "F1", Modifiers::NONE);
    named(b"\x1b[[B", "F2", Modifiers::NONE);
    named(b"\x1b[15~", "F5", Modifiers::NONE);
    named(b"\x1b[24~", "F12", Modifiers::NONE);
}

#[test]
fn keys_as_kitty_sends_them() {
    assert_eq!(key(b"\x1b[27u"), ("Escape".into(), None, Modifiers::NONE, How::Down));
    assert_eq!(key(b"\x1b[99;5u"), ("c".into(), None, CTRL, How::Down));
    assert_eq!(key(b"\x1b[32;1:3u").3, How::Up);
    assert_eq!(
        key(b"\x1b[1;1:2B"),
        ("ArrowDown".into(), None, Modifiers::NONE, How::Repeated)
    );
    assert_eq!(
        key(b"\x1b[97:65;2;65u"),
        ("A".into(), Some("A".into()), SHIFT, How::Down)
    );
    assert_eq!(
        key(b"\x1b[57399u"),
        ("0".into(), Some("0".into()), Modifiers::NONE, How::Down)
    );
    // Tab let go, a letter with Caps Lock, an input method's text.
    assert_eq!(key(b"\x1b[9;1:3u"), ("Tab".into(), None, Modifiers::NONE, How::Up));
    assert_eq!(
        key(b"\x1b[97;65;65u"),
        ("A".into(), Some("A".into()), Modifiers::NONE, How::Down)
    );
    assert_eq!(key(b"\x1b[0;;26085:26412u").1, Some("日本".into()));
}

#[test]
fn the_mouse_a_paste_and_answers() {
    let at = |did, mods| Heard::Mouse { at: (9, 4), mods, did };
    assert_eq!(
        heard(b"\x1b[<0;10;5M"),
        [at(Mouse::Down(Button::Primary), Modifiers::NONE)]
    );
    assert_eq!(
        heard(b"\x1b[<2;10;5m"),
        [at(Mouse::Up(Button::Secondary), Modifiers::NONE)]
    );
    assert_eq!(heard(b"\x1b[<35;10;5M"), [at(Mouse::Moved, Modifiers::NONE)]);
    assert_eq!(heard(b"\x1b[<65;10;5M"), [at(Mouse::Wheel(0.0, 1.0), Modifiers::NONE)]);
    assert_eq!(heard(b"\x1b[<68;10;5M"), [at(Mouse::Wheel(0.0, -1.0), SHIFT)]);
    let pasted = heard(b"a\x1b[200~two\r\nlines \x1b[A\x1b[201~b");
    assert_eq!(pasted[1], Heard::Paste("two\nlines \x1b[A".into()));
    assert_eq!(pasted.len(), 3);
    assert_eq!(heard(b"\x1b[I\x1b[O"), [Heard::Focus(true), Heard::Focus(false)]);
    assert_eq!(
        heard(b"\x1b]11;rgb:1e1e/ffff/0000\x1b\\\x1b]10;rgb:ff/00/80\x07"),
        [Heard::Color(11, [30, 255, 0]), Heard::Color(10, [255, 0, 128])]
    );
    assert_eq!(heard(b"\x1b[?61;4;22c"), [Heard::Attributes(vec![61, 4, 22])]);
    assert_eq!(heard(b"\x1b[6;20;10t"), [Heard::CellSize(10, 20)]);
    assert_eq!(
        heard(b"\x1b_Gi=31;OK\x1b\\\x1b[0n"),
        [Heard::Graphics(true), Heard::Done]
    );
    assert_eq!(
        heard(b"\x1bP1$r0;48:2::1:2:3m\x1b\\"),
        [Heard::Setting("0;48:2::1:2:3m".into())]
    );
    // What's of no use isn't typed into the page.
    assert_eq!(
        heard(b"\x1bP>|Some 1.0\x1b\\\x1b[>0;10;1c\x1b[?2026;2$y"),
        [Heard::Mode(2026, true)]
    );
}

/// A terminal that knows what the encoder writes, to see what it shows.
struct Term {
    cells: Vec<Vec<(String, String)>>,
    at: (usize, usize),
    pen: std::collections::BTreeMap<&'static str, String>,
    cursor: bool,
    written: usize,
}

impl Term {
    fn new(columns: usize, rows: usize) -> Term {
        Term {
            cells: vec![vec![(" ".into(), String::new()); columns]; rows],
            at: (0, 0),
            pen: Default::default(),
            cursor: false,
            written: 0,
        }
    }

    fn pen(&self) -> String {
        self.pen.iter().map(|(k, v)| format!("{k}{v} ")).collect()
    }

    fn write(&mut self, bytes: &[u8]) {
        self.written = bytes.len();
        let text = std::str::from_utf8(bytes).unwrap();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            let (x, y) = self.at;
            if c != '\x1b' {
                match crate::text::cells_of(c) {
                    0 => self.cells[y][x - 1].0.push(c),
                    n => {
                        let pen = self.pen();
                        self.cells[y][x] = (c.to_string(), pen.clone());
                        if n == 2 {
                            self.cells[y][x + 1] = (String::new(), pen);
                        }
                        self.at.0 += n;
                    }
                }
                continue;
            }
            assert_eq!(chars.next(), Some('['));
            let mut text = String::new();
            let last = loop {
                let c = chars.next().unwrap();
                if c.is_ascii_alphabetic() {
                    break c;
                }
                text.push(c);
            };
            let n = |i: usize| {
                text.split(';')
                    .nth(i)
                    .and_then(|p| p.parse::<usize>().ok())
                    .unwrap_or(1)
            };
            match (last, text.as_str()) {
                ('h' | 'l', "?25") => self.cursor = last == 'h',
                ('h' | 'l', "?2026") => {}
                ('H', _) => self.at = (n(1) - 1, n(0) - 1),
                ('C', _) => self.at.0 += n(0),
                ('K', "") => {
                    let pen = self.pen();
                    self.cells[y][x..].fill((" ".into(), pen));
                }
                ('J', "2") => {
                    let pen = self.pen();
                    self.cells.iter_mut().for_each(|r| r.fill((" ".into(), pen.clone())));
                }
                ('m', _) => self.sgr(&text),
                _ => panic!("CSI {text}{last}"),
            }
        }
    }

    fn sgr(&mut self, text: &str) {
        let mut parts = text.split(';');
        while let Some(p) = parts.next() {
            let mut rest = |n| parts.by_ref().take(n).collect::<Vec<_>>().join(",");
            let (what, how) = match p {
                "0" => {
                    self.pen.clear();
                    continue;
                }
                "1" | "22" => ("bold", if p == "1" { "1".into() } else { String::new() }),
                "3" | "23" => ("italic", if p == "3" { "1".into() } else { String::new() }),
                "9" | "29" => ("strike", if p == "9" { "1".into() } else { String::new() }),
                "24" => ("under", String::new()),
                p if p == "4" || p.starts_with("4:") => ("under", p.to_owned()),
                "59" => ("line", String::new()),
                p if p.starts_with("58:") => ("line", p.to_owned()),
                "38" => ("fg", rest(4)),
                "48" => ("bg", rest(4)),
                "49" => ("bg", String::new()),
                p => panic!("SGR {p}"),
            };
            match how.is_empty() {
                true => self.pen.remove(what),
                false => self.pen.insert(what, how),
            };
        }
    }

    /// What it shows; a blank cell's own color doesn't.
    fn shows(&self) -> Vec<Vec<(String, String)>> {
        let mut cells = self.cells.clone();
        for (text, pen) in cells.iter_mut().flatten() {
            if text == " " && !pen.contains("under") && !pen.contains("strike") {
                *pen = pen.split(' ').filter(|p| p.starts_with("bg")).collect();
            }
        }
        cells
    }

    fn text(&self) -> Vec<String> {
        let row = |r: &Vec<(String, String)>| r.iter().map(|c| c.0.as_str()).collect::<String>();
        self.cells.iter().map(|r| row(r).trim_end().to_owned()).collect()
    }
}

const PAGE: &str = "<html><head><style>
    body { background: #102030; color: #eee }
    #box { border: 1px solid #888; border-radius: 8px; width: 12ch }
    u { text-decoration-color: red }
  </style></head><body>
  <div id='box'>plain <b>bold</b></div>
  <u>underlined</u> <s>struck</s> <span id='wide'>漢字 x\u{301}</span>
  <p id='p'>words that go on</p><input id='in' value='hi'><button id='go'>Go</button></body></html>";

fn page(html: &str, size: (usize, usize)) -> Host {
    let doc = Document::from_html("test", html);
    assert!(
        doc.diagnostics().is_empty(),
        "{}",
        doc.render_diagnostics(&doc.diagnostics())
    );
    let options = Options {
        colors: Some(Colors::Full),
        ..Options::default()
    };
    Host::new(doc, &options, size)
}

/// Draws a frame, on `term` and from nothing: they show the same.
fn show(host: &mut Host, term: &mut Term) {
    host.draw();
    term.write(&host.out);
    host.out.clear();
    let mut fresh = Term::new(host.size.0, host.size.1);
    let mut out = Vec::new();
    Screen::new(Colors::Full).show(host.painter.cells(), None, &mut out);
    fresh.write(&out);
    assert_eq!(term.shows(), fresh.shows(), "{:#?}\n{:#?}", term.text(), fresh.text());
}

#[test]
fn what_changed_is_written_and_shows_as_a_fresh_screen_does() {
    let mut host = page(PAGE, (40, 12));
    let mut term = Term::new(40, 12);
    show(&mut host, &mut term);
    assert_eq!(
        term.text()[..4],
        [
            "╭────────────╮",
            "│plain bold  │",
            "╰────────────╯",
            "underlined struck 漢字 x\u{301}"
        ]
    );
    let whole = term.written;
    let changes: [&dyn Fn(&mut Document); 6] = [
        &|d| {
            let p = d.element_by_id("p").unwrap();
            d.set_text(p, "words that go in");
        },
        &|d| {
            let p = d.element_by_id("wide").unwrap();
            d.set_text(p, "a漢 b");
        },
        &|d| {
            let p = d.element_by_id("p").unwrap();
            d.set_attr(p, "style", Some("text-align: center; color: #0f0"));
        },
        &|d| {
            let p = d.element_by_id("box").unwrap();
            d.set_attr(p, "style", Some("border: none; margin-left: 3ch; background: #456"));
        },
        &|d| {
            let p = d.element_by_id("box").unwrap();
            d.set_attr(p, "style", Some("display: none"));
        },
        &|_| {},
    ];
    for (i, change) in changes.iter().enumerate() {
        change(&mut host.page.doc);
        show(&mut host, &mut term);
        assert!(term.written < whole, "{i}: {} of {whole}", term.written);
        if i == 0 {
            // One letter, and what holds the frame together.
            assert!(term.written < 60, "{}", term.written);
        }
    }
    assert_eq!(term.written, 0, "nothing changed");
}

#[test]
fn typing_clicking_and_the_text_cursor() {
    let mut host = page(PAGE, (40, 12));
    let mut term = Term::new(40, 12);
    show(&mut host, &mut term);
    assert!(!term.cursor);
    let tell = |host: &mut Host, bytes: &[u8]| {
        let mut said = Vec::new();
        Parser::default().feed(bytes, &mut said);
        said.into_iter().for_each(|h| host.hear(h));
    };
    tell(&mut host, b"\t");
    show(&mut host, &mut term);
    assert!(term.cursor, "a field that's typed into has the cursor");
    let row = term.text().iter().position(|r| r.contains("hi")).unwrap();
    let column = term.text()[row].find("hi").unwrap();
    tell(&mut host, b"\x1b[F yo\x1b[200~u\x1b[201~");
    show(&mut host, &mut term);
    assert!(term.text()[row].contains("hi you"), "{:?}", term.text());
    assert_eq!(term.at, (column + 6, row));

    // A click on the button is heard where it is.
    let go = host.page.doc.element_by_id("go").unwrap();
    let place = host.page.doc.element_rect(go).unwrap();
    let (x, y) = ((place.x / 8.0) as u32 + 2, (place.y / 16.0) as u32 + 1);
    tell(&mut host, format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").as_bytes());
    let clicked = |d: &Document| {
        d.events()
            .iter()
            .any(|e| e.node == go && e.kind == crate::EventKind::Activated)
    };
    assert!(clicked(&host.page.doc));
    // As Enter on it is, by a terminal that never says a key is let go.
    show(&mut host, &mut term);
    assert!(!term.cursor);
    tell(&mut host, b"\r");
    assert!(clicked(&host.page.doc));
    // What the page has no use for is the app's.
    tell(&mut host, b"q");
    assert_eq!(host.page.keys.iter().map(|k| k.key.as_str()).collect::<Vec<_>>(), ["q"]);
    tell(&mut host, b"\x03");
    assert!(host.page.exit);
}

#[test]
fn a_page_longer_than_the_screen_scrolls_by_rows() {
    let rows: String = (1..=30).map(|i| format!("<div>row {i}</div>")).collect();
    let mut host = page(&rows, (20, 10));
    let mut term = Term::new(20, 10);
    show(&mut host, &mut term);
    assert_eq!(term.text()[9], "row 10");
    let keys = [
        ("\x1b[B", "row 2"),
        ("\x1b[6~", "row 10"),
        ("\x1b[F", "row 21"),
        ("\x1b[H", "row 1"),
        ("\x1b[<65;3;3M", "row 4"),
    ];
    for (key, first) in keys {
        let mut said = Vec::new();
        Parser::default().feed(key.as_bytes(), &mut said);
        said.into_iter().for_each(|h| host.hear(h));
        show(&mut host, &mut term);
        assert_eq!(term.text()[0], first, "{key:?}");
    }
}

#[test]
fn fewer_colors() {
    let mut host = page(
        "<html><style>body { color: #ff0000; background: #000 }</style><body>x</body></html>",
        (3, 1),
    );
    for (colors, sgr) in [(Colors::Indexed, "38;5;196;48;5;16"), (Colors::Sixteen, "31;40")] {
        host.can.colors = colors;
        host.draw();
        let out = String::from_utf8(std::mem::take(&mut host.out)).unwrap();
        assert!(out.contains(sgr), "{out:?}");
        host.page.redraw = true;
    }
}

#[test]
fn base64_as_everywhere() {
    let of = |s: &str| {
        let mut out = Vec::new();
        base64(s.as_bytes(), &mut out);
        String::from_utf8(out).unwrap()
    };
    assert_eq!(
        [of(""), of("a"), of("ab"), of("abc"), of("abcd")],
        ["", "YQ==", "YWI=", "YWJj", "YWJjZA=="]
    );
}
