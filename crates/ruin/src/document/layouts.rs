//! Custom layouts a document lays out with (see [`crate::layout::custom`]), and the diagnostic for one a page
//! names that isn't defined.

use super::*;
use crate::Change;
use crate::layout::custom::{CustomLayout, Layouts};

impl Document {
    /// Defines `layout` as `name`: an element styled `display: -ruin-layout(name)` lays its children out with it, its
    /// inputs read from custom properties `--name-<param>` (see [`crate::layout::custom`]). It replaces a layout
    /// defined as `name` before. The next update lays the page out anew.
    ///
    /// ```
    /// # use ruin::document::{Document, Viewport};
    /// use ruin::layout::custom::Radial;
    ///
    /// let mut doc = Document::from_html(
    ///     "page",
    ///     r#"<div style="display: -ruin-layout(radial); --radial-radius: 60px"><p>A</p><p>B</p><p>C</p></div>"#,
    /// );
    /// let page = Viewport { width: 300.0, height: 300.0, auto_height: false };
    /// // Not yet defined: the page says so, and the element is laid out as a flow root.
    /// assert_eq!(doc.frame(page).diagnostics[0].code, "undefined-layout");
    /// doc.define_layout("radial", Radial);
    /// assert!(doc.frame(page).diagnostics.is_empty());
    /// ```
    ///
    /// One of your own:
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    /// use ruin::layout::custom::{CustomLayout, Extent, Items, Room};
    /// use ruin::fx::effect::Param;
    ///
    /// /// Items in a row, each `--steps-rise` pixels lower than the one before.
    /// struct Steps;
    ///
    /// impl CustomLayout for Steps {
    ///     fn params(&self) -> Vec<Param> {
    ///         vec![Param::length("rise", 10.0)]
    ///     }
    ///
    ///     fn layout(&self, items: &mut Items<'_>, _room: Room) -> Extent {
    ///         let rise = items.inputs().number("rise");
    ///         let (mut x, mut bottom) = (0.0f32, 0.0f32);
    ///         for i in 0..items.len() {
    ///             let size = items.measure(i, None);
    ///             let y = rise * i as f32;
    ///             items.place(i, x, y, None);
    ///             x += size.width;
    ///             bottom = bottom.max(y + size.height);
    ///         }
    ///         Extent { width: x, height: bottom }
    ///     }
    /// }
    ///
    /// let mut doc = Document::from_html(
    ///     "page",
    ///     r#"<div id="s" style="display: -ruin-layout(steps); --steps-rise: 20px">
    ///          <p style="width: 30px; height: 10px; margin: 0"></p>
    ///          <p style="width: 30px; height: 10px; margin: 0"></p>
    ///        </div>"#,
    /// );
    /// doc.define_layout("steps", Steps);
    /// let frame = doc.frame(Viewport { width: 200.0, height: 100.0, auto_height: false });
    /// let s = doc.element_by_id("s").unwrap();
    /// let second = doc.tree().children(s).filter(|&c| doc.tree().element(c).is_some()).nth(1).unwrap();
    /// let (row, b) = (frame.layout.box_of(s).unwrap().rect, frame.layout.box_of(second).unwrap().rect);
    /// assert_eq!((b.x - row.x, b.y - row.y), (30.0, 20.0));
    /// assert_eq!(row.h, 30.0);
    /// ```
    pub fn define_layout(&mut self, name: &str, layout: impl CustomLayout) {
        let mut layouts = self.layouter.layouts().clone();
        layouts.define(name, layout);
        self.set_layouts(layouts);
    }

    /// Takes away the layout defined as `name`; returns whether there was one. Elements that named it lay their
    /// children out as `flow-root` does, from the next update.
    pub fn remove_layout(&mut self, name: &str) -> bool {
        let mut layouts = self.layouter.layouts().clone();
        let had = layouts.remove(name);
        if had {
            self.set_layouts(layouts);
        }
        had
    }

    /// Lays out with every layout in `layouts`, in place of those defined before: a host's set, given to each
    /// document it opens. The next update lays the page out anew, unless it's the set the document has.
    pub fn set_layouts(&mut self, layouts: Layouts) -> Change {
        let change = self.layouter.set_layouts(layouts);
        if change.changed() {
            self.current = None;
        }
        change
    }

    /// The custom layouts defined.
    pub fn layouts(&self) -> &Layouts {
        self.layouter.layouts()
    }

    /// The formulas in the page, which this build has no code or font for, as warnings.
    #[cfg(not(feature = "math"))]
    fn math_diagnostics(&self, out: &mut Vec<Diagnostic>) {
        let Some(math) = self.atoms.get("math") else { return };
        for n in self.tree.descendants(self.tree.root()) {
            if self.tree.element(n).is_some_and(|e| e.tag == math) {
                let node = self.tree.node(n);
                out.push(
                    Diagnostic::warning(
                        "math-feature",
                        node.source.unwrap_or(self.page),
                        node.span,
                        "`<math>` is laid out as a formula only with ruin's `math` feature, which this build is \
                         without: its text is laid out in blocks",
                    )
                    .with_help("build with the `math` feature, which is on by default"),
                );
            }
        }
    }

    /// The first text in the page whose words this build can't find, for lines to break between them, as a warning.
    #[cfg(not(feature = "word-breaks"))]
    fn word_diagnostics(&self, styles: &Styles, out: &mut Vec<Diagnostic>) {
        use crate::style::computed::WordBreak;
        let spaceless =
            |c: char| matches!(c, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}');
        let text = |&n: &NodeId| {
            self.tree
                .node(n)
                .text()
                .is_some_and(|t| !t.is_ascii() && t.contains(spaceless))
                && self
                    .tree
                    .ancestors(n)
                    .find_map(|p| styles.get(p))
                    .is_none_or(|s| !matches!(s.word_break, WordBreak::KeepAll | WordBreak::Manual))
        };
        if let Some(n) = self.tree.descendants(self.tree.root()).find(text) {
            let node = self.tree.node(n);
            out.push(
                Diagnostic::warning(
                    "word-breaks-feature",
                    node.source.unwrap_or(self.page),
                    node.span,
                    "Thai, Lao, Khmer and Burmese write no spaces between words, and lines break between them only with \
                     ruin's `word-breaks` feature. This build breaks them at spaces and explicit breaks.",
                )
                .with_help("build with the `word-breaks` feature, which is on by default, or put `<wbr>` between words"),
            );
        }
    }

    /// The elements whose gaps `layout` has no lines in, as the page would have too many, and the first that isn't in every
    /// column for the same reason, as warnings.
    pub(crate) fn line_diagnostics(&self, layout: &LayoutResult, out: &mut Vec<Diagnostic>) {
        for (n, cells) in layout.without_lines() {
            let node = self.tree.node(n);
            let most = crate::layout::MOST_CELLS;
            let message = format!(
                "no lines are drawn in the gaps of `{}`: it has {cells} cells between them, and lines are drawn for up \
                 to {most} on a page",
                self.selector(n)
            );
            out.push(
                Diagnostic::warning("too-many-lines", node.source.unwrap_or(self.page), node.span, message)
                    .with_help("cells with nothing in them count too: give it fewer rows or columns"),
            );
        }
        if let Some(n) = layout.cut_short() {
            let node = self.tree.node(n);
            let message = format!(
                "`{}` isn't drawn in every column it reaches: the page's boxes are in too many pieces",
                self.selector(n)
            );
            out.push(
                Diagnostic::warning("too-many-pieces", node.source.unwrap_or(self.page), node.span, message)
                    .with_help("give the columns more height, or the boxes in them less"),
            );
        }
    }

    /// The elements `layouter` laid out as `display: -ruin-layout(<name>)` of a layout that isn't defined, styled
    /// `styles`, as warnings: each lays its children out as `flow-root` does until it is.
    pub(crate) fn layout_diagnostics(&self, layouter: &Layouter, styles: &Styles, out: &mut Vec<Diagnostic>) {
        #[cfg(not(feature = "math"))]
        self.math_diagnostics(out);
        #[cfg(not(feature = "word-breaks"))]
        self.word_diagnostics(styles, out);
        let layouts = layouter.layouts();
        for &n in layouter.undefined_layouts() {
            if self.tree.get(n).is_none() {
                continue;
            }
            let Some(name) = styles
                .get(n)
                .filter(|s| s.display == crate::style::computed::Display::Layout)
                .and_then(|s| s.layout_name())
            else {
                continue;
            };
            if layouts.get(name).is_some() {
                continue;
            }
            let node = self.tree.node(n);
            let defined: Vec<&str> = layouts.names().collect();
            let help = match defined.is_empty() {
                true => "define it with `Document::define_layout` (`ruin_document_define_layout` in C) before the \
                         page is laid out"
                    .to_owned(),
                false => format!(
                    "the layouts defined are {}; define this one with `Document::define_layout`",
                    defined.join(", ")
                ),
            };
            out.push(
                Diagnostic::warning(
                    "undefined-layout",
                    node.source.unwrap_or(self.page),
                    node.span,
                    format!(
                        "`{}` is `display: -ruin-layout({name})`, but no layout is defined as `{name}`: it lays its \
                         children out as `flow-root` does",
                        self.selector(n)
                    ),
                )
                .with_help(help),
            );
        }
    }
}
