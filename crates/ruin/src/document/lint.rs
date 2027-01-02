//! Lints: names on the page that lead nowhere, and what it asks for and doesn't get, each likely a mistake, as warnings
//! where they're written. `ruin check` prints them; they aren't among [`Document::diagnostics`], as an app may still add
//! what they name.

mod letters;
pub(super) mod unheard;

use ruin_css::sort::Sort as _;
use std::sync::Arc;

use crate::document::Document;
use crate::dom::diag::{Diagnostic, suggest};
use crate::dom::{SourceId, Span};
use crate::style::Origin;
use crate::style::props::Decl;
use crate::style::values::{GridLine, Track};

/// A name used on the page, and where.
struct Use {
    name: Arc<str>,
    source: SourceId,
    span: Span,
}

/// A `font-family` list, and where.
struct Fonts {
    families: Arc<[Arc<str>]>,
    source: SourceId,
    span: Span,
}

/// The names the page's styles use and the ones they define.
#[derive(Default)]
struct Names {
    animations: Vec<Use>,
    grid_lines: Vec<Use>,
    fonts: Vec<Fonts>,
    /// The names of grid areas and lines.
    grid: Vec<Arc<str>>,
    /// A grid's template is a `var()`'s to give, so its names aren't known.
    grid_unknown: bool,
}

impl Names {
    fn read(&mut self, decl: &Decl, source: SourceId, span: Span) {
        let used = |list: &mut Vec<Use>, name: &Arc<str>| {
            // A shorthand's longhands have its name and place, each.
            if !list
                .iter()
                .any(|u| u.span == span && u.source == source && u.name == *name)
            {
                list.push(Use {
                    name: name.clone(),
                    source,
                    span,
                });
            }
        };
        match decl {
            Decl::AnimationName(names) => names.iter().flatten().for_each(|n| used(&mut self.animations, n)),
            Decl::GridColumnStart(l) | Decl::GridColumnEnd(l) | Decl::GridRowStart(l) | Decl::GridRowEnd(l) => {
                if let GridLine::Named(n) = l {
                    used(&mut self.grid_lines, &n.name);
                }
            }
            Decl::GridTemplateAreas(Some(areas)) => self.grid.extend(areas.areas.iter().map(|a| a.name.clone())),
            Decl::GridTemplateColumns(tracks) | Decl::GridTemplateRows(tracks) => line_names(tracks, &mut self.grid),
            // The same list again says nothing new.
            Decl::FontFamily(list) if !self.fonts.iter().any(|f| f.families == *list) => {
                self.fonts.push(Fonts {
                    families: list.clone(),
                    source,
                    span,
                });
            }
            Decl::Pending { name, .. } if name.starts_with("grid-template") => self.grid_unknown = true,
            _ => {}
        }
    }

    /// Whether a grid on the page has the line `name`: named so, or an area's edge.
    fn has_line(&self, name: &str) -> bool {
        self.grid.iter().any(|g| {
            let edge = |of: &str, line: &str| {
                line.strip_prefix(of)
                    .is_some_and(|end| matches!(end, "" | "-start" | "-end"))
            };
            edge(g, name) || edge(name, g)
        })
    }
}

fn line_names(tracks: &[Track], out: &mut Vec<Arc<str>>) {
    for t in tracks {
        match t {
            Track::Names(names) => out.extend(names.iter().cloned()),
            Track::Repeat(_, inner) => line_names(inner, out),
            Track::Single(_) | Track::Subgrid => {}
        }
    }
}

impl Document {
    /// Warnings for names on the page that lead nowhere, and for what it asks for and doesn't get, each likely a mistake:
    ///
    /// - `unknown-animation`: an `animation` with no `@keyframes` of its name.
    /// - `undefined-function`: a call in `@keyframes` with no `@function` of its name.
    /// - `unknown-grid-line`: a `grid-area`, `grid-row` or `grid-column` naming an area or a line no grid on the
    ///   page has.
    /// - `unknown-label-target`: a `label` whose `for` is no element's `id`.
    /// - `font-not-found`: a `font-family` with none of its fonts here and no `sans-serif` one, so its text is
    ///   drawn in Inter, the built-in font. Each list is reported once.
    /// - `no-glyph`: characters no font here has, so they're drawn as empty boxes. Each is reported once.
    /// - `file-not-loaded`: a style sheet, image, animation or font the page names that it was never given, nor told is missing.
    /// - `rule-without-element`: a rule for `body` or `html` on a page without one, which Ruin doesn't add. The first
    ///   is reported.
    /// - `unknown-class`: an element's class no rule has, a letter or two from a rule's class no element has.
    /// - `single-braces`: a `{gold}` in text or an attribute where the page has a `{{gold}}` or another expression with
    ///   `gold`, and an attribute such as `on:activated="{buy()}"`. Single braces are text. This needs the feature `bind`.
    /// - `script-not-run`: a `<script>` of JavaScript, or an attribute such as `onclick`. Ruin runs none.
    ///
    /// A page is judged as it stands: call it once its styles and fonts are loaded and what the app adds is in. The
    /// first four and `unknown-class` wait for a style sheet that isn't loaded.
    pub fn lints(&mut self) -> Vec<Diagnostic> {
        let mut names = Names::default();
        for sheet in self.sheets.iter().filter(|s| s.origin != Origin::UserAgent) {
            for d in sheet.rules.iter().flat_map(|r| r.declarations.iter()) {
                names.read(&d.decl, sheet.source, d.span);
            }
        }
        let attr = |n, name| self.atoms.get(name).and_then(|a| self.tree.element(n)?.attr(a));
        let mut ids: Vec<&str> = Vec::new();
        let mut labels = Vec::new();
        for n in self.tree.descendants(self.tree.root()) {
            let Some(e) = self.tree.element(n) else { continue };
            if let Some(a) = attr(n, "style") {
                for d in &crate::style::parse_inline(&a.value, self.page, a.value_span.start, &mut Vec::new()) {
                    names.read(&d.decl, self.page, d.span);
                }
            }
            ids.extend(attr(n, "id").map(|a| a.value.as_str()));
            if self.atoms.name(e.tag) == "label" {
                labels.extend(attr(n, "for").map(|a| (a.value.as_str(), a.value_span)));
            }
        }
        let mut out = match &self.index {
            Some(index) if self.pending_links.is_empty() => index.keyframe_problems(&self.sheets),
            _ => Vec::new(),
        };
        let mut lost = |code, source, span, message: String, name: &str, there: &[&str], what: &str| {
            let help = match (suggest(name, there.iter().copied()), there) {
                (Some(near), _) => format!("did you mean `{near}`?"),
                (None, []) => format!("the page has no {what}"),
                (None, _) => format!("the page's {what}: {}", list(there)),
            };
            out.push(Diagnostic::warning(code, source, span, message).with_help(help));
        };
        if self.pending_links.is_empty() && self.imports.waiting.is_empty() {
            let named = |own: bool| -> Vec<&str> {
                let sheets = self.sheets.iter();
                let sheets = sheets.filter(|s| !own || s.origin != Origin::UserAgent);
                sheets.flat_map(|s| s.keyframes.iter().map(|k| &*k.name)).collect()
            };
            let (keyframes, all) = (named(true), named(false));
            for u in names.animations.iter().filter(|u| !all.contains(&&*u.name)) {
                let message = format!("no `@keyframes` is named `{}`, so nothing animates", u.name);
                let what = "`@keyframes`";
                lost(
                    "unknown-animation",
                    u.source,
                    u.span,
                    message,
                    &u.name,
                    &keyframes,
                    what,
                );
            }
            let mut grid: Vec<&str> = names.grid.iter().map(|g| &**g).collect();
            grid.order();
            grid.dedup();
            for u in names.grid_lines.iter().filter(|u| !names.has_line(&u.name)) {
                if names.grid_unknown {
                    break;
                }
                let message = format!("no grid on the page has an area or a line named `{}`", u.name);
                let what = "grid areas and lines";
                lost("unknown-grid-line", u.source, u.span, message, &u.name, &grid, what);
            }
            for (id, span) in labels.into_iter().filter(|(id, _)| !ids.contains(id)) {
                let message = format!("this label is for `{id}`, but no element has that `id`");
                lost("unknown-label-target", self.page, span, message, id, &ids, "`id`s");
            }
        }
        for Fonts { families, source, span } in names.fonts {
            let face = |f: &Arc<str>| {
                let rules = self.sheets.iter().flat_map(|s| &s.font_faces);
                rules.into_iter().any(|r| r.family.eq_ignore_ascii_case(f.trim()))
            };
            // An `@font-face` whose files don't load is an error of its own.
            if families.iter().any(face) || self.engine.has_family(&families) {
                continue;
            }
            let installed = if self.engine.system_fonts() {
                ""
            } else {
                "use this machine's fonts with `--system-fonts` (`Document::set_system_fonts` in an app), "
            };
            let named: Vec<&str> = families.iter().map(|f| &**f).collect();
            let message = format!("{} isn't here, so its text is drawn in Inter", list(&named));
            out.push(
                Diagnostic::warning("font-not-found", source, span, message).with_help(format!(
                    "{installed}load a font file with `@font-face`, or end the list with `sans-serif` if Inter is right"
                )),
            );
        }
        self.glyph_lints(&mut out);
        self.unloaded_lints(&mut out);
        self.unmatched_lints(&mut out);
        self.script_lints(&mut out);
        #[cfg(feature = "bind")]
        crate::bind::leftover_lints(self, &mut out);
        out
    }
}

/// The first few of `names`, quoted.
fn list(names: &[&str]) -> String {
    let mut out: Vec<String> = names.iter().take(6).map(|n| format!("`{n}`")).collect();
    if names.len() > 6 {
        out.push("...".into());
    }
    out.join(", ")
}

#[cfg(test)]
mod tests;
