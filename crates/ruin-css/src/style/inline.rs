//! Declarations of an element's own, as a value: what a `style` attribute says, already parsed, so that setting it
//! writes no text and restyling reads none.

use std::sync::{Arc, OnceLock};

use crate::dom::{Atoms, Diagnostic, SourceId, Span};
use crate::style::compiled::wire::{Reader, Wire, Writer};
use crate::style::compiled::{VERSION, Written, read_from, seal};
use crate::style::props::Decl;
use crate::style::sheet::{Declaration, InlineScratch, parse_inline_into};
use crate::style::token::tokenize;
use crate::style::values::has_container_units;

/// A block of declarations, as in a rule's braces or a `style` attribute, for `ruin::Document::set_style`: made of
/// CSS compiled with the program (`ruin::style!`), CSS text ([`InlineStyle::parse`]) or values ([`InlineStyle::of`]).
///
/// It's a handle: a clone is the same block, and any number of elements, in any document, on any thread, take it
/// without a copy. It holds no names of a document's, so there's nothing to register, and it outlives a reload.
#[derive(Clone, Debug)]
pub struct InlineStyle {
    declarations: Arc<[Declaration]>,
    /// Whether a length is in a container unit.
    container_units: bool,
}

impl InlineStyle {
    /// The block `css` is (`width: 40px; color: red`), or what Ruin doesn't read in it.
    pub fn parse(css: &str) -> Result<InlineStyle, Vec<Diagnostic>> {
        let mut diagnostics = Vec::new();
        let block = InlineStyle::parse_reported(css, &mut diagnostics);
        if diagnostics.is_empty() {
            Ok(block)
        } else {
            Err(diagnostics)
        }
    }

    /// The block `css` is without what Ruin doesn't read in it, which `diagnostics` gets.
    fn parse_reported(css: &str, diagnostics: &mut Vec<Diagnostic>) -> InlineStyle {
        let mut declarations = Vec::new();
        let container_units = parse_inline_into(
            css,
            SourceId(0),
            0,
            diagnostics,
            &mut InlineScratch::default(),
            &mut declarations,
        );
        InlineStyle {
            declarations: declarations.into(),
            container_units,
        }
    }

    /// The block of declarations made in Rust, each a longhand's: `InlineStyle::of([Decl::Width(Size::Length(
    /// Length::Px(40.0)))])`. They're taken as they are, in order.
    pub fn of(declarations: impl IntoIterator<Item = Decl>) -> InlineStyle {
        let declarations: Arc<[_]> = declarations
            .into_iter()
            .map(|decl| Declaration {
                decl,
                span: Span::default(),
                important: false,
            })
            .collect();
        let container_units = uses_container_units(&declarations);
        InlineStyle {
            declarations,
            container_units,
        }
    }

    pub fn declarations(&self) -> &[Declaration] {
        &self.declarations
    }

    pub(crate) fn container_units(&self) -> bool {
        self.container_units
    }

    /// Where its declarations are: different for each block that's held.
    pub(crate) fn address(&self) -> usize {
        self.declarations.as_ptr().addr()
    }
}

/// Whether two blocks declare the same: at once when they're the same block.
impl PartialEq for InlineStyle {
    fn eq(&self, other: &InlineStyle) -> bool {
        Arc::ptr_eq(&self.declarations, &other.declarations)
            || self.declarations.len() == other.declarations.len()
                && self
                    .declarations
                    .iter()
                    .zip(&*other.declarations)
                    .all(|(a, b)| a.important == b.important && a.decl == b.decl)
    }
}

impl From<&InlineStyle> for InlineStyle {
    fn from(block: &InlineStyle) -> InlineStyle {
        block.clone()
    }
}

/// Whether a length in `declarations` is in a container unit. The writer that compiles blocks looks at every length
/// there is, in a `calc()` too; what's still text is read.
fn uses_container_units(declarations: &[Declaration]) -> bool {
    let mut w = Writer::new("");
    declarations.iter().any(|d| match &d.decl {
        Decl::Pending { value, .. } | Decl::Custom(_, value) => has_container_units(&tokenize(value)),
        decl => {
            decl.write(&mut w);
            w.container_units
        }
    })
}

impl Wire for InlineStyle {
    fn write(&self, w: &mut Writer<'_>) {
        let InlineStyle {
            declarations,
            container_units,
        } = self;
        declarations.write(w);
        container_units.write(w);
    }
    fn read(r: &mut Reader<'_>) -> Self {
        InlineStyle {
            declarations: <_>::read(r),
            container_units: <_>::read(r),
        }
    }
}

impl From<&InlineStyle> for Option<InlineStyle> {
    fn from(style: &InlineStyle) -> Self {
        Some(style.clone())
    }
}

/// Declarations parsed when the program was compiled, which `ruin::style!` makes: a [`InlineStyle`] once one is asked
/// for, the same one from then on.
pub struct CompiledStyle {
    text: &'static str,
    extra: &'static str,
    declarations: &'static [u8],
    version: &'static str,
    block: OnceLock<InlineStyle>,
}

impl CompiledStyle {
    /// What `ruin::style!` expands to. Only what [`write_inline`] gives reads back.
    #[doc(hidden)]
    pub const fn new(
        text: &'static str,
        extra: &'static str,
        declarations: &'static [u8],
        version: &'static str,
    ) -> CompiledStyle {
        CompiledStyle {
            text,
            extra,
            declarations,
            version,
            block: OnceLock::new(),
        }
    }

    /// The declarations as they were written.
    pub const fn text(&self) -> &'static str {
        self.text
    }

    /// The block, read the first time.
    pub fn block(&self) -> &InlineStyle {
        self.block.get_or_init(|| {
            if self.version != VERSION {
                return InlineStyle::parse_reported(self.text, &mut Vec::new());
            }
            read_from(
                self.text,
                self.extra,
                self.declarations,
                SourceId(0),
                &mut Atoms::default(),
            )
        })
    }
}

impl std::fmt::Debug for CompiledStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CompiledStyle").field(&self.text).finish()
    }
}

impl From<&CompiledStyle> for InlineStyle {
    fn from(style: &CompiledStyle) -> InlineStyle {
        style.block().clone()
    }
}

impl From<&CompiledStyle> for Option<InlineStyle> {
    fn from(style: &CompiledStyle) -> Self {
        Some(style.into())
    }
}

/// Compiles the declarations `text` is, for [`CompiledStyle`], reporting what Ruin doesn't read.
#[doc(hidden)]
pub fn write_inline(text: &str, diagnostics: &mut Vec<Diagnostic>) -> Result<Written, &'static str> {
    seal(text, &Atoms::default(), &InlineStyle::parse_reported(text, diagnostics))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(text: &str) -> CompiledStyle {
        let mut diagnostics = Vec::new();
        let written = write_inline(text, &mut diagnostics).unwrap();
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        CompiledStyle::new(
            Box::leak(text.into()),
            Box::leak(written.extra.into()),
            Box::leak(written.rules.into()),
            written.version,
        )
    }

    #[test]
    fn a_compiled_block_is_the_parsed_one() {
        for text in [
            "",
            "width: 40px; color: red !important; margin: 0 auto",
            "--gap: 4px; padding: var(--gap); content: 'it\\'s'; inset: calc(1cqw + 2px)",
        ] {
            let parsed = InlineStyle::parse(text).unwrap();
            let compiled = compile(text);
            assert_eq!(format!("{parsed:?}"), format!("{:?}", compiled.block()), "{text}");
            assert_eq!(parsed.container_units, text.contains("cqw"));
            // Read once.
            assert_eq!(compiled.block().address(), InlineStyle::from(&compiled).address());
        }
        let mut old = compile("width: 40px");
        old.version = "0.1.0";
        assert_eq!(*old.block(), InlineStyle::parse("width: 40px").unwrap());
    }

    #[test]
    fn blocks_are_equal_by_what_they_declare() {
        use crate::style::values::{Length, Size};
        let of = |l| InlineStyle::of([Decl::Width(Size::Length(l))]);
        assert_eq!(of(Length::Px(40.0)), InlineStyle::parse("width: 40px").unwrap());
        assert_ne!(
            of(Length::Px(40.0)),
            InlineStyle::parse("width: 40px !important").unwrap()
        );
        assert_ne!(of(Length::Px(40.0)), of(Length::Px(41.0)));
        assert!(!of(Length::Vw(1.0)).container_units());
        assert!(of(Length::Cqw(1.0)).container_units());
        let calc = InlineStyle::parse("width: calc(1px + 2cqh)").unwrap();
        let decls = calc.declarations().iter().map(|d| d.decl.clone());
        assert!(InlineStyle::of(decls).container_units());
        let custom = Decl::Custom("--a".into(), "3cqw".into());
        assert!(InlineStyle::of([custom]).container_units());
        assert!(InlineStyle::parse("width: 40").is_err());
    }
}
