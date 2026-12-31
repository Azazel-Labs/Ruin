
use super::*;
use crate::dom::{Atoms, SourceId};
use crate::style::sheet::{Origin, Place, parse_sheet_at};

thread_local! {
    /// How many tokens were read for files.
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The files that `css` names, and how many tokens that took.
fn named(css: &str) -> (Vec<String>, usize) {
    let (mut atoms, mut diags) = (Atoms::default(), Vec::new());
    let place = Place::default();
    let sheets = [parse_sheet_at(
        &place,
        css,
        SourceId(0),
        0,
        Origin::Author,
        &mut atoms,
        &mut diags,
    )];
    let named = Named::gather(&sheets, [].into_iter(), &[]);
    let mut files = named.files();
    let mut out = Vec::new();
    READ.set(0);
    for d in sheets[0].rules.iter().flat_map(|r| r.declarations.iter()) {
        files.each(&d.decl, None, &mut |src, _| out.push(src.to_owned()));
    }
    (out, READ.get())
}

/// A longer page takes work by its length, however its properties name each other, and no more of the stack.
#[test]
fn each_property_is_read_once() {
    let n = 5000;
    let chain: String = (0..n).map(|i| format!("--a{i}:var(--a{});", i + 1)).collect();
    let (files, read) = named(&format!("p{{background:var(--a0)}}:root{{{chain}--a{n}:url(a.png)}}"));
    assert_eq!(files, ["a.png"]);
    assert!(read < 10 * n, "{read} for a chain");

    let (files, read) = named(&".a{--a:url(a.png)}.b{background:var(--a)}".repeat(n));
    assert_eq!((files.len(), &*files[0]), (n, "a.png"));
    assert!(read < 10 * n, "{read} for many that set it and use it");

    let all: String = (0..n).map(|i| format!("var(--a{i})")).collect();
    let sets: String = (0..n)
        .map(|i| format!("--a{i}:url({i}.png) {};", "var(--a1)".repeat(4)))
        .collect();
    let (files, read) = named(&format!("p{{background:{all}}}:root{{{sets}}}"));
    assert_eq!(files.len(), n);
    assert!(read < 40 * n, "{read} for one that uses many");
}

/// Those in each other, too, as deep as functions are read. One that's deeper isn't valid, so it has no files.
#[test]
fn image_sets_in_each_other_are_read() {
    let within = |deep: usize| {
        let (open, close) = ("image-set(".repeat(deep), " 1x)".repeat(deep));
        named(&format!("p{{background:{open}var(--a), 'b.png'{close}}}")).0
    };
    assert_eq!(within(60), ["b.png"]);
    assert!(within(20_000).is_empty());
}
