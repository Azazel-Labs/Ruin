use super::*;
use crate::style::sheet::parse_sheet;
use std::cell::Cell;

/// `text` compiled as `css!` compiles it, kept for the test's process as a program keeps its own.
fn compile(text: &str) -> &'static CompiledSheet {
    let mut atoms = Atoms::default();
    let sheet = parse_sheet(text, SourceId(0), 0, Origin::Author, &mut atoms, &mut Vec::new());
    let written = write(text, &sheet, &atoms).expect("a parsed sheet is written");
    Box::leak(Box::new(CompiledSheet::new(
        Box::leak(text.into()),
        Box::leak(written.extra.into()),
        Box::leak(written.rules.into()),
        written.version,
    )))
}

/// The sheet and the names, parsed and then read, into tables that already have names.
#[track_caller]
fn same(text: &str) {
    let compiled = compile(text);
    let table = || {
        let mut atoms = Atoms::default();
        ["body", "wide", "card"].iter().for_each(|n| _ = atoms.intern(n));
        atoms
    };
    let (mut parsed_atoms, mut read_atoms) = (table(), table());
    let source = SourceId(7);
    let parsed = parse_sheet(text, source, 0, Origin::User, &mut parsed_atoms, &mut Vec::new());
    let read = compiled
        .read(source, Origin::User, &mut read_atoms)
        .expect("this version's");
    assert!(
        parsed_atoms.names().eq(read_atoms.names()),
        "names differ, reading {text}"
    );
    let (parsed, read) = (format!("{parsed:?}"), format!("{read:?}"));
    if parsed != read {
        let at = parsed.bytes().zip(read.bytes()).take_while(|(a, b)| a == b).count();
        let from = parsed.floor_char_boundary(at.saturating_sub(200));
        let near = |s: &str| s[from..s.floor_char_boundary(at + 100)].to_owned();
        panic!("parsed\n{}\nread\n{}\nof {text}", near(&parsed), near(&read));
    }
}

/// Every sheet this crate's tests parse is compiled and read back too: called by the parser.
pub(crate) fn check_parsed(text: &str) {
    thread_local!(static CHECKING: Cell<bool> = const { Cell::new(false) });
    if !CHECKING.replace(true) {
        same(text);
        CHECKING.set(false);
    }
}

#[test]
fn a_compiled_sheet_is_the_parsed_one() {
    same("");
    same(
        "@layer base, app;
         @layer base { a.card, #x > b + i ~ [data-k=\"v\" i]:lang(fr, en):dir(rtl):state(open) { color: red !important } }
         @media (width > 600px) and (not (hover)) { .wide { width: calc(100% - 2em); margin: 0 auto -1.5px } }
         @container side (inline-size > 20em) { p:nth-child(2n+1 of .a):has(> img):not(.b) { padding: 1cqw } }
         @keyframes spin { from { rotate: 0deg } 50%, to { rotate: 1turn; animation-timing-function: linear(0, .3 20%, 1) } }
         @property --gap { syntax: '<length>'; inherits: true; initial-value: 4px }
         @counter-style stars { system: cyclic; symbols: '*' '\\2605'; suffix: ' ' }
         @font-face { font-family: Body; src: url(body.woff2); font-weight: 200 900; unicode-range: U+0-7F }
         @position-try --above { bottom: anchor(top) }
         .esc\\61 ped { --a: { x: 1 }; width: var(--a, 3px); content: 'a\\'b' counter(n, stars); inset: inherit }
         .tip { position-anchor: --menu; top: calc(anchor(--menu bottom, 5px) + 1px); grid-area: 1 / span 2 / main }
         .g { grid-template: [a] 'x y' 1fr [b] / repeat(auto-fill, minmax(10px, 1fr)) auto;
              background: linear-gradient(in oklch longer hue, #f00, lab(50% 1 2 / .5) 40%), url(a.png) center / cover;
              transform: translate(10%, 1em) matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1); font-feature-settings: 'ss01' 2 }",
    );
}

#[test]
fn the_user_agent_sheet_and_a_big_one_read_back() {
    same(crate::style::USER_AGENT_CSS);
}

#[test]
fn numbers_keep_their_bits() {
    for v in (0..=255).map(|v| v as f32 / 255.0).chain([
        0.0,
        0.25,
        0.07,
        2.55,
        2.56,
        252.0,
        253.0,
        -0.0,
        1.0,
        254.0,
        255.0,
        256.0,
        0.1,
        -3.0,
        f32::INFINITY,
        f32::NAN,
        f32::MIN_POSITIVE,
        1e9,
    ]) {
        let mut w = Writer::new("");
        v.write(&mut w);
        let mut atoms = Atoms::default();
        let mut r = Reader::new(Box::leak(w.out.into()), SourceId(0), &mut atoms);
        assert_eq!(f32::read(&mut r).to_bits(), v.to_bits(), "{v}");
        assert!(r.at_end());
    }
    for v in [0, 1, -1, 63, 64, -65, i32::MAX, i32::MIN] {
        let mut w = Writer::new("");
        (v, v as u32).write(&mut w);
        let mut atoms = Atoms::default();
        let mut r = Reader::new(Box::leak(w.out.into()), SourceId(0), &mut atoms);
        assert_eq!(<(i32, u32)>::read(&mut r), (v, v as u32));
    }
}

/// Another version's bytes, and a user-agent sheet, are the text's to parse.
#[test]
fn what_cant_be_read_is_left() {
    let compiled = compile(".a { color: red }");
    let mut atoms = Atoms::default();
    let old = CompiledSheet {
        version: "0.1.0",
        ..*compiled
    };
    assert!(old.read(SourceId(0), Origin::Author, &mut atoms).is_none());
    assert!(compiled.read(SourceId(0), Origin::UserAgent, &mut atoms).is_none());
    assert_eq!(atoms.len(), 0);
}

#[test]
fn it_is_text_where_text_is_asked_for() {
    let compiled = compile(".a { color: red }");
    let text: &str = compiled;
    assert_eq!(text, ".a { color: red }");
    assert_eq!(compiled, ".a { color: red }");
    assert_eq!(compiled.to_string(), text);
    for css in [
        Css::from(compiled),
        text.into(),
        (&text.to_owned()).into(),
        (&Cow::from(text)).into(),
    ] {
        assert_eq!(css.text(), text);
    }
}
