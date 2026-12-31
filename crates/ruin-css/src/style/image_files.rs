//! The image files that declarations name, before anything is styled: a host reads them while the page opens. A name in a
//! custom property or a function counts where a declaration that shows images may get it.

use std::sync::Arc;

use super::address::{here, within};
use super::computed::{MaskImage, ShapeOutside};
use super::props::{self, Decl, ShapeDecl};
use super::sheet::{Declaration, StyleSheet};
use super::token::{Tok, Token, name_eq, name_value, tokenize, unescape};
use super::values::BgImage;
use crate::hash::{FastSet, SlimMap};

/// Whether CSS text may name an image file.
pub fn may_name(css: &str) -> bool {
    css.contains("url(") || css.contains("image-set(")
}

/// What the custom properties and functions of a page may stand for, wherever they're set.
pub struct Named {
    /// Whether an image file may be named through one. On most pages none is, and there's nothing in `values`.
    any: bool,
    values: SlimMap<Arc<str>, Vec<Arc<str>>>,
}

impl Named {
    /// Those of `sheets` and of `inline` styles, and `registered` ones' initial values.
    pub fn gather<'a>(
        sheets: &'a [StyleSheet],
        inline: impl Iterator<Item = &'a [Declaration]> + Clone,
        registered: &'a [Arc<super::property::Registration>],
    ) -> Self {
        let declarations = || {
            let rules = sheets.iter().flat_map(|s| &s.rules).map(|r| &*r.declarations);
            let frames = sheets.iter().flat_map(|s| &s.keyframes).flat_map(|k| &k.frames);
            rules
                .chain(frames.map(|k| &*k.declarations))
                .chain(inline.clone())
                .flatten()
        };
        let each = |f: &mut dyn FnMut(&Arc<str>, &Arc<str>)| {
            for d in declarations() {
                if let Decl::Custom(name, value) = &d.decl {
                    f(name, value);
                }
            }
            let own = sheets.iter().flat_map(|s| &s.properties).map(|r| &r.registration);
            for r in own.chain(registered) {
                if let Some(value) = &r.initial_text {
                    f(&r.name, value);
                }
            }
            // One name may be a function's and a property's: then either is read as both, which only finds more.
            for function in sheets.iter().flat_map(|s| &s.functions) {
                let defaults = function.parameters.iter().filter_map(|p| p.default.as_ref());
                for value in defaults.chain(function.body.iter().map(|l| &l.value)) {
                    f(&function.name, value);
                }
            }
        };
        // An `image-set()` takes a file's address as a string too, which may be all that a property has.
        let set = |d: &Declaration| matches!(&d.decl, Decl::Pending { value, .. } if value.contains("image-set("));
        let mut any = declarations().any(set);
        each(&mut |_, value| any |= may_name(value));
        let mut values = SlimMap::<_, Vec<_>>::default();
        if any {
            each(&mut |name, value| values.entry(name.clone()).or_default().push(value.clone()));
        }
        Self { any, values }
    }

    /// Whether an image file may be named through one of them.
    pub fn any(&self) -> bool {
        self.any
    }

    /// For the declarations of one page, in turn.
    pub fn files(&self) -> Files<'_> {
        Files {
            named: self,
            seen: SlimMap::default(),
        }
    }
}

/// The properties and functions that were read, each with whether that was in an `image-set()`.
type Seen = FastSet<(Arc<str>, bool)>;

/// How what a declaration shows is used: by a border, by a mask, or otherwise.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Use {
    Plain,
    Border,
    Mask,
}

/// The image files that a page's declarations name. What a property stands for is read once for all that use it alike: only
/// the first of them has its files.
pub struct Files<'n> {
    named: &'n Named,
    /// What was read, for the sheet of what uses it.
    seen: SlimMap<(Option<Arc<str>>, Use), Seen>,
}

impl Files<'_> {
    /// Calls `f` with the address of every image file that `d`, of the sheet at `sheet`, may show, and whether a border does.
    pub fn each(&mut self, d: &Decl, sheet: Option<&Arc<str>>, f: &mut dyn FnMut(&str, bool)) {
        match d {
            Decl::BackgroundImage(Some(layers)) => layers.iter().for_each(|l| l.each_file(&mut |src| f(src, false))),
            Decl::MaskImage(Some(layers)) => {
                for layer in layers.iter() {
                    if let MaskImage::Image(image) = layer {
                        image.each_file(&mut |src| f(src, false));
                    }
                }
            }
            Decl::Content(content) => content.images().for_each(|i| i.each_file(&mut |src| f(src, false))),
            Decl::BorderImageSource(Some(image)) => image.each_file(&mut |src| f(src, true)),
            Decl::ListStyleImage(Some(image)) => image.each_file(&mut |src| f(src, false)),
            Decl::FloatShape(ShapeDecl::Outside(ShapeOutside::Image(image))) => {
                image.each_file(&mut |src| f(src, false));
            }
            Decl::Pending { name, value } if self.named.any || may_name(value) => {
                let used = match *name {
                    "background" | "background-image" | "content" | "list-style" | "list-style-image"
                    | "shape-outside" => Use::Plain,
                    "mask" | "mask-image" => Use::Mask,
                    "border-image" | "border-image-source" => Use::Border,
                    _ => return,
                };
                let seen = self.seen.entry((sheet.cloned(), used)).or_default();
                // An address is from the sheet that uses it, whichever one the variable it's in is from.
                within(sheet, || {
                    self.named.read(value, seen, &mut |src| {
                        // `url(#id)` is an svg's `mask` in the page, and no file.
                        if !(used == Use::Mask && src.starts_with('#')) {
                            f(src, used == Use::Border);
                        }
                    })
                });
            }
            _ => {}
        }
    }
}

/// How many `image-set()`s that aren't whole may be around one that's still tried: each takes reading what's in it.
const TRIED: usize = 8;

/// A text being read for files.
struct Text<'a> {
    toks: Vec<Token<'a>>,
    /// Where each function in it ends, after its `)`.
    ends: Vec<usize>,
    /// The next token.
    at: usize,
    /// Whether what names it is in an `image-set()`, where strings are files too.
    in_set: bool,
    /// Where the `image-set()`s that `at` is in end.
    sets: Vec<usize>,
}

impl<'a> Text<'a> {
    fn new(text: &'a str, in_set: bool) -> Self {
        let toks = tokenize(text);
        #[cfg(test)]
        tests::READ.set(tests::READ.get() + toks.len());
        let mut ends = vec![toks.len(); toks.len()];
        let mut open = Vec::new();
        for (i, t) in toks.iter().enumerate() {
            match t.tok {
                Tok::Function(_) | Tok::LParen => open.push(i),
                Tok::RParen => {
                    if let Some(from) = open.pop() {
                        ends[from] = i + 1;
                    }
                }
                _ => {}
            }
        }
        Self {
            toks,
            ends,
            at: 0,
            in_set,
            sets: Vec::new(),
        }
    }
}

impl Named {
    /// Finds the files in `text`, and in what it names that isn't `seen`, in the order they're written.
    fn read<'a>(&'a self, text: &'a str, seen: &mut Seen, f: &mut dyn FnMut(&str)) {
        // A list of what's being read, not a function that calls itself: a page may name one property through any number.
        let mut open = vec![Text::new(text, false)];
        // The values still to read, last first, each with how many texts are open around it.
        let mut left: Vec<(usize, &'a str, bool)> = Vec::new();
        loop {
            if let Some(&(depth, value, in_set)) = left.last()
                && depth == open.len()
            {
                left.pop();
                open.push(Text::new(value, in_set));
            }
            let Some(text) = open.last_mut() else { return };
            let named = self.next_named(text, f);
            let Some((name, in_set)) = named else {
                open.pop();
                continue;
            };
            let Some((name, values)) = self.values.get_key_value(&*name) else {
                continue;
            };
            if seen.insert((name.clone(), in_set)) {
                left.extend(values.iter().rev().map(|v| (open.len(), &**v, in_set)));
            }
        }
    }

    /// Reads on in `text` to the next name in it that a property or function may have, and says whether that's in an
    /// `image-set()`. Calls `f` with the files before it.
    fn next_named<'a>(
        &self,
        text: &mut Text<'a>,
        f: &mut dyn FnMut(&str),
    ) -> Option<(std::borrow::Cow<'a, str>, bool)> {
        while text.at < text.toks.len() {
            let from = text.at;
            text.at += 1;
            while text.sets.last().is_some_and(|&end| end <= from) {
                text.sets.pop();
            }
            let in_set = text.in_set || !text.sets.is_empty();
            match text.toks[from].tok {
                Tok::Url(_) => {
                    files(&text.toks[from..text.at], f);
                }
                Tok::Str(s) if in_set => f(&here(unescape(s).into())),
                Tok::Function(name) if name_eq(name, "url") => {
                    text.at = text.ends[from];
                    files(&text.toks[from..text.at], f);
                }
                Tok::Function(name) if name_eq(name, "type") => text.at = text.ends[from],
                Tok::Function(name) if name_eq(name, "image-set") || name_eq(name, "-webkit-image-set") => {
                    let to = text.ends[from];
                    // One that's whole says itself which of its images Ruin reads.
                    if text.sets.len() < TRIED && files(&text.toks[from..to], f) {
                        text.at = to;
                    } else {
                        text.sets.push(to);
                    }
                }
                Tok::Ident(name) | Tok::Function(name) => return Some((name_value(name), in_set)),
                _ => {}
            }
        }
        None
    }
}

/// Calls `f` with the files of the image that `toks` are, and says whether they are one.
fn files(toks: &[Token<'_>], f: &mut dyn FnMut(&str)) -> bool {
    let Ok(decls) = props::parse("background-image", toks) else {
        return false;
    };
    for d in &decls {
        if let Decl::BackgroundImage(Some(layers)) = d {
            layers.iter().for_each(|l: &BgImage| l.each_file(f));
        }
    }
    true
}

#[cfg(test)]
mod tests {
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
}
