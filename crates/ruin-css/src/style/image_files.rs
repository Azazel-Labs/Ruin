//! The image files that declarations name, before anything is styled: a host reads them while the page opens. A name in a
//! custom property or a function counts where a declaration that shows images may get it.

use std::sync::Arc;

use super::address::{here, within};
use super::computed::{MaskImage, ShapeOutside};
use super::props::{self, Decl, ShapeDecl};
use super::sheet::{Declaration, StyleSheet};
use super::token::{Tok, Token, name_eq, name_value, tokenize, unescape};
use super::values::BgImage;
use crate::hash::FastMap;

/// Whether CSS text may name an image file.
pub fn may_name(css: &str) -> bool {
    css.contains("url(") || css.contains("image-set(")
}

/// What the custom properties and functions of a page may stand for, wherever they're set.
pub struct Named {
    /// Whether an image file may be named through one. On most pages none is, and there's nothing in `values`.
    any: bool,
    values: FastMap<Arc<str>, Vec<Arc<str>>>,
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
        let mut values = FastMap::<_, Vec<_>>::default();
        if any {
            each(&mut |name, value| values.entry(name.clone()).or_default().push(value.clone()));
        }
        Self { any, values }
    }

    /// Whether an image file may be named through one of them.
    pub fn any(&self) -> bool {
        self.any
    }

    /// Calls `f` with the address of every image file that `d`, of the sheet at `sheet`, may show, and whether a border does.
    pub fn each_file(&self, d: &Decl, sheet: Option<&Arc<str>>, f: &mut dyn FnMut(&str, bool)) {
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
            Decl::Pending { name, value } if self.any || may_name(value) => {
                let border = match *name {
                    "background" | "background-image" | "content" | "list-style" | "list-style-image" | "mask"
                    | "mask-image" | "shape-outside" => false,
                    "border-image" | "border-image-source" => true,
                    _ => return,
                };
                // An address is from the sheet that uses it, whichever one the variable it's in is from.
                within(sheet, || {
                    self.scan(value, false, &mut Vec::new(), &mut |src| {
                        // `url(#id)` is an svg's `mask` in the page, and no file.
                        if !(name.starts_with("mask") && src.starts_with('#')) {
                            f(src, border);
                        }
                    })
                });
            }
            _ => {}
        }
    }

    /// Finds the files in `text`, and in what it names. Strings are files too when it's `in_set`, in an `image-set()`.
    /// `seen` is what was read already.
    fn scan(&self, text: &str, in_set: bool, seen: &mut Vec<(Arc<str>, bool)>, f: &mut dyn FnMut(&str)) {
        let toks = tokenize(text);
        let mut i = 0;
        // Where the `image-set()` that `i` is in ends.
        let mut set = if in_set { toks.len() } else { 0 };
        while i < toks.len() {
            let from = i;
            i += 1;
            match toks[from].tok {
                Tok::Url(_) => {
                    files(&toks[from..i], f);
                }
                Tok::Str(s) if from < set => f(&here(unescape(s).into())),
                Tok::Function(name) if name_eq(name, "url") => {
                    i = end(&toks, from);
                    files(&toks[from..i], f);
                }
                Tok::Function(name) if name_eq(name, "type") => i = end(&toks, from),
                Tok::Function(name) if name_eq(name, "image-set") || name_eq(name, "-webkit-image-set") => {
                    let to = end(&toks, from);
                    // One that's whole says itself which of its images Ruin reads.
                    if files(&toks[from..to], f) {
                        i = to;
                    } else {
                        set = set.max(to);
                    }
                }
                Tok::Ident(name) | Tok::Function(name) => {
                    let Some((name, values)) = self.values.get_key_value(&*name_value(name)) else {
                        continue;
                    };
                    let this = (name.clone(), from < set);
                    if !seen.contains(&this) {
                        seen.push(this);
                        for value in values {
                            self.scan(value, from < set, seen, f);
                        }
                    }
                }
                _ => {}
            }
        }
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

/// Where the function that starts at `from` ends, after its `)`.
fn end(toks: &[Token<'_>], from: usize) -> usize {
    let mut open = 0;
    for (i, t) in toks.iter().enumerate().skip(from) {
        match t.tok {
            Tok::Function(_) | Tok::LParen => open += 1,
            Tok::RParen if open == 1 => return i + 1,
            Tok::RParen => open -= 1,
            _ => {}
        }
    }
    toks.len()
}
