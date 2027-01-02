use super::*;
use crate::style::{parse_sheet, read_sheet_in};
use std::cell::Cell;

/// Every sheet this crate's tests parse is written and read back too: called by the parser.
pub(crate) fn check_parsed(place: &Place, text: &str, base: u32, origin: Origin) {
    thread_local!(static CHECKING: Cell<bool> = const { Cell::new(false) });
    if CHECKING.replace(true) {
        return;
    }
    let mut atoms = Atoms::default();
    let mut diagnostics = Vec::new();
    let sheet = parse_sheet_at(place, text, SourceId(3), base, origin, &mut atoms, &mut diagnostics);
    same(text, &atoms, &(sheet, diagnostics));
    CHECKING.set(false);
}

/// A table of names that has some already, as a document's has the user agent's.
fn names() -> Atoms {
    let mut atoms = Atoms::default();
    ["body", "wide", "card"].iter().for_each(|n| _ = atoms.intern(n));
    atoms
}

/// `value`, parsed from `text`, written and read into tables of names with others in them.
#[track_caller]
fn same<T: Wire + std::fmt::Debug>(text: &str, atoms: &Atoms, value: &T) {
    let written = seal(text, atoms, value).expect("what was parsed can be written");
    let mut again = Atoms::default();
    let back: T = read(text, &written.extra, &written.data, SourceId(3), &mut again).expect("it reads back");
    assert!(atoms.names().eq(again.names()), "names differ, reading {text}");
    differ(&format!("{value:?}"), &format!("{back:?}"), text);
}

#[track_caller]
fn differ(parsed: &str, read: &str, text: &str) {
    if parsed != read {
        let at = parsed.bytes().zip(read.bytes()).take_while(|(a, b)| a == b).count();
        let from = parsed.floor_char_boundary(at.saturating_sub(200));
        let near = |s: &str| s[from.min(s.len())..s.floor_char_boundary(at + 100)].to_owned();
        panic!("parsed\n{}\nread\n{}\nof {text}", near(parsed), near(read));
    }
}

const SHEET: &str = "@layer base, app;
    @layer base { a.card, #x > b + i ~ [data-k=\"v\" i]:lang(fr, en):dir(rtl):state(open) { color: red !important } }
    @media (width > 600px) and (not (hover)) { .wide { width: calc(100% - 2em); margin: 0 auto -1.5px } }
    @container side (inline-size > 20em) { p:nth-child(2n+1 of .a):has(> img):not(.b) { padding: 1cqw } }
    @keyframes spin { from { rotate: 0deg } 50%, to { rotate: 1turn; animation-timing-function: linear(0, .3 20%, 1) } }
    @starting-style { .new { opacity: 0 } }
    @property --gap { syntax: '<length>'; inherits: true; initial-value: 4px }
    @counter-style stars { system: cyclic; symbols: '*' '\\2605'; suffix: ' ' }
    @font-face { font-family: Body; src: url(body.woff2); font-weight: 200 900; unicode-range: U+0-7F }
    @font-palette-values --cold { font-family: Body; base-palette: dark; override-colors: 1 #0af }
    @font-feature-values Body { @styleset { round: 1 2 } }
    @position-try --above { bottom: anchor(top) }
    .esc\\61 ped { --a: { x: 1 }; width: var(--a, 3px); content: 'a\\'b' counter(n, stars); inset: inherit }
    .tip { position-anchor: --menu; top: calc(anchor(--menu bottom, 5px) + 1px); grid-area: 1 / span 2 / main }
    .child { place-self: normal auto; width: fit-content(calc(50% - 2px)) }
    .g { grid-template: [a] 'x y' 1fr [b] / repeat(auto-fill, minmax(10px, 1fr)) auto;
         background: linear-gradient(in oklch longer hue, #f00, lab(50% 1 2 / .5) 40%), url(a.png) center / cover;
         transform: translate(10%, 1em) matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1); font-feature-settings: 'ss01' 2 }
    .oops { colr: red; color: 5px }";

const PAGE: &str = "<!DOCTYPE html>\n<html lang=\"en\"><head><meta http-equiv=\"Content-Language\" content=\"fr\"><title>A &amp; B</title><style>p { color: red }</style>
    <link rel=\"stylesheet\" href=\"a.css\"><style media=\"print\">.x { colr: 1 }</style></head>
    <body class=\"a b c d e f g h\"><!-- no --><p id=\"one\" data-n=\"&lt;1&gt;\">text <b>bold</b> &copy; more<br>
    <svg viewBox=\"0 0 1 1\"><path d=\"M0 0\"/></svg><math><mi>x</mi></math>
    <ul><li>one<li>two</ul><textarea>a\n<b></textarea><blink>?</blink></p></body></html>";

#[test]
fn a_sheet_reads_back_as_it_was_parsed() {
    // `parse_sheet` checks each: see `check_parsed`.
    for text in ["", SHEET, USER_AGENT_CSS] {
        for origin in [Origin::Author, Origin::UserAgent] {
            parse_sheet(text, SourceId(0), 12, origin, &mut names(), &mut Vec::new());
        }
    }
}

/// The sheets in Ruin are cooked with it (`cook/own.bin`), by this test when `cargo xtask own-sheets` tells it to.
#[test]
fn ruins_own_sheets_are_cooked() {
    if std::env::var_os("RUIN_BLESS").is_some() {
        if !cfg!(feature = "inspect") {
            panic!(
                "use `cargo xtask own-sheets`: a build without the feature `inspect` leaves out what the inspector needs"
            );
        }
        let cooked = [&types()[..], &own_sheets().pieces()].concat();
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cook/own.bin"), cooked).unwrap();
        return;
    }
    assert!(open_own(OWN).expect(STALE).is_own(), "{STALE}");
}

/// Ones cooked before a type of theirs changed aren't read as what they never were, in any build.
#[test]
fn own_sheets_of_other_types_are_left_alone() {
    let mut old = OWN.to_vec();
    old[3] ^= 1;
    assert!(open_own(old.leak()).is_none());
    assert!(open_own(&OWN[..10]).is_none());
}

#[test]
fn a_page_reads_back_as_it_was_parsed() {
    for text in ["", "text", "<p>", "</p>", PAGE] {
        let mut atoms = Atoms::default();
        let markup = dom::parse(SourceId(3), text, &mut atoms);
        let written = seal(text, &atoms, &markup).unwrap();
        let (mut parsed, mut read) = (names(), names());
        let markup = dom::parse(SourceId(5), text, &mut parsed);
        let back: Markup =
            super::read(text, &written.extra, &written.data, SourceId(5), &mut read).expect("it reads back");
        assert!(parsed.names().eq(read.names()));
        for name in read.names() {
            let atom = read.get(name).unwrap();
            assert_eq!(markup.read_tag(atom), back.read_tag(atom), "{name}");
            assert_eq!(markup.read_attribute(atom), back.read_attribute(atom), "{name}");
        }
        let shown = |m: &Markup| {
            // Each tree counts its generations from a place of its own, which isn't part of the page.
            let first = m.tree.root().to_bits() >> 32;
            [
                format!("{:?}", m.tree),
                format!("{:?}", m.style_blocks),
                format!("{:?}", m.style_links),
            ]
            .map(|s| {
                s.replace(&format!("generation: {first}"), "")
                    .replace(&format!("first: {first},"), "")
            })
        };
        for (parsed, read) in shown(&markup).iter().zip(&shown(&back)) {
            differ(parsed, read, text);
        }
        assert_eq!(markup.diagnostics, back.diagnostics);
    }
}

/// The page's files, by what it calls them.
fn file(address: &str) -> Result<String, String> {
    Ok(match address {
        "a.css" => {
            "@layer one; @import 'in/b.css' layer(two) (width > 100px); @import 'in/b.css'; .a { color: blue }".into()
        }
        "in/b.css" => "@import 'c.css' layer; @import '../a.css'; .b { background: url(b.png) }".into(),
        "in/c.css" => ".c { colr: red }".into(),
        _ => return Err("no such file".into()),
    })
}

#[test]
fn a_page_is_cooked_with_all_it_links_to() {
    let page = page("p.html", PAGE, file);
    let cooked = Cooked::read(page.bytes).unwrap();
    assert!(cooked.markup(SourceId(0), PAGE, &mut Atoms::default()).is_some());
    let mut said: Vec<_> = page
        .diagnostics
        .iter()
        .map(|d| {
            let source = page.sources.get(d.source);
            format!("{}:{} {}", source.name, source.line_col(d.span.start).0, d.code)
        })
        .collect();
    said.sort();
    assert_eq!(
        said,
        [
            "in/c.css:1 unknown-property",
            "in/c.css:1 unknown-property",
            "p.html:3 unknown-property",
            "p.html:4 implied-end-tag",
            "p.html:6 implied-end-tag",
            "p.html:6 implied-end-tag",
            "p.html:7 stray-end-tag",
            "p.html:7 unknown-element"
        ]
    );
    // The page, its two blocks and its sheet; what that imports, twice; and what each of those does. `a.css` imports
    // itself that way, which isn't followed.
    assert_eq!(cooked.pieces.len(), 4 + 2 + 2);
    // Each in its place alone: the sheets the page names, and the same text elsewhere.
    let read = |place: &Place| {
        cooked
            .sheet(
                place,
                &file("a.css").unwrap(),
                SourceId(0),
                0,
                Origin::Author,
                &mut Atoms::default(),
            )
            .map(|s| s.0)
    };
    let sheet = read(&Place::at("a.css")).unwrap();
    assert!(read(&Place::default()).is_none() && read(&Place::at("in/a.css")).is_none());
    // An import's place is the same whether its importer was read or parsed.
    for import in &sheet.imports {
        let css = file(&import.address).unwrap();
        let mut diagnostics = Vec::new();
        assert!(
            cooked
                .sheet(
                    &import.place,
                    &css,
                    SourceId(0),
                    0,
                    Origin::Author,
                    &mut Atoms::default()
                )
                .is_some()
        );
        let mut both = [None, Some(&cooked)].map(|cooked| {
            let atoms = &mut names();
            let (sheet, _) = read_sheet_in(
                cooked,
                &import.place,
                &crate::style::SheetText::whole(&css.as_str().into()),
                SourceId(2),
                0,
                Origin::Author,
                atoms,
                &mut diagnostics,
            );
            format!("{sheet:?}")
        });
        let read = std::mem::take(&mut both[1]);
        differ(&both[0], &read, &css);
    }
}

#[test]
fn a_missing_sheet_is_reported_where_its_named() {
    let html =
        "<head>\n<link rel=\"stylesheet\" href=\"gone.css\">\n<link rel=\"stylesheet\" href=\"ruin:native\"></head>";
    let page = page("p.html", html, file);
    let [d] = &page.diagnostics[..] else {
        panic!("{:?}", page.diagnostics)
    };
    assert_eq!(
        (d.code, page.sources.get(d.source).line_col(d.span.start).0),
        ("missing-stylesheet", 2)
    );
    assert!(Cooked::read(page.bytes).is_ok());
}

/// A changed text, another build's bytes and damaged ones are the text's to parse.
#[test]
fn what_isnt_the_same_isnt_read() {
    let bytes = page("p.html", PAGE, file).bytes;
    let cooked = Cooked::read(bytes.clone()).unwrap();
    let mut atoms = Atoms::default();
    for changed in [PAGE.replace("bold", "bald"), format!("{PAGE} "), String::new()] {
        assert!(cooked.markup(SourceId(0), &changed, &mut atoms).is_none());
    }
    assert_eq!(atoms.len(), 0);
    let read = |bytes: &[u8]| Cooked::read(bytes.to_vec()).map(|_| ()).unwrap_err();
    assert_eq!(read(b""), NotCooked::Other);
    assert_eq!(read(b"<html>"), NotCooked::Other);
    assert_eq!(read(&MAGIC), NotCooked::Damaged);
    let mut other = bytes.clone();
    other[MAGIC.len()] ^= 1;
    assert_eq!(read(&other), NotCooked::Build);
    for at in (MAGIC.len() + 16..bytes.len()).step_by(7) {
        let mut bad = bytes.clone();
        bad[at] ^= 0x10;
        assert_eq!(read(&bad), NotCooked::Damaged, "byte {at}");
        assert_eq!(read(&bytes[..at]), NotCooked::Damaged, "cut at {at}");
    }
}

/// What the digest lets through by chance, or by design, still doesn't panic: it's read or it isn't.
#[test]
fn nothing_read_panics() {
    let mut bytes = page("p.html", PAGE, file).bytes;
    let mut random = 0x9e37_79b9_7f4a_7c15_u64;
    let start = HEAD + 4;
    for _ in 0..3000 {
        random = random.wrapping_mul(0xd134_2543_de82_ef95).wrapping_add(1);
        let at = start + (random >> 40) as usize % (bytes.len() - start);
        let was = std::mem::replace(&mut bytes[at], (random >> 32) as u8);
        let check = digest(&bytes[HEAD..]);
        bytes[HEAD - 8..HEAD].copy_from_slice(&check.to_le_bytes());
        if let Ok(cooked) = Cooked::read(bytes.clone()) {
            for piece in &cooked.pieces {
                let atoms = &mut Atoms::default();
                cooked.open::<Markup>(piece, PAGE, SourceId(0), atoms);
                cooked.open::<(StyleSheet, Vec<Diagnostic>)>(piece, PAGE, SourceId(0), atoms);
            }
        }
        bytes[at] = was;
    }
}

#[test]
fn numbers_keep_their_bits() {
    let usual = (0..=255).map(|v| v as f32 / 255.0);
    let odd = [
        0.25,
        0.07,
        2.55,
        2.56,
        252.0,
        253.0,
        -0.0,
        254.0,
        255.0,
        256.0,
        0.1,
        -3.0,
        f32::INFINITY,
        f32::NAN,
        f32::MIN_POSITIVE,
        1e9,
    ];
    for v in usual.chain(odd) {
        let mut w = Writer::new("");
        v.write(&mut w);
        let mut atoms = Atoms::default();
        let mut r = Reader::new(&w.out, SourceId(0), &mut atoms);
        assert_eq!(f32::read(&mut r).unwrap().to_bits(), v.to_bits(), "{v}");
        assert!(r.at_end());
    }
    for v in [0, 1, -1, 63, 64, -65, i32::MAX, i32::MIN] {
        let mut w = Writer::new("");
        (v, v as u32).write(&mut w);
        let mut atoms = Atoms::default();
        let mut r = Reader::new(&w.out, SourceId(0), &mut atoms);
        assert_eq!(<(i32, u32)>::read(&mut r), Some((v, v as u32)));
    }
}
