//! Lints for what a page asks for and never gets: files nobody handed over, rules and classes that name nothing on the
//! page, scripts Ruin doesn't run, and characters no font has.

use crate::document::Document;
use crate::dom::diag::{Diagnostic, suggest};
use crate::dom::{Atom, NodeKind, SourceId, Span};
use crate::hash::FastSet;
use crate::style::Origin;
use crate::style::selector::{Compound, Selector};
use ruin_css::sort::Sort as _;

/// Calls `each` with every compound of `s`, those in its `:is()`, `:not()`, `:has()` and `:nth-child(of)` too.
fn compounds<'a>(s: &'a Selector, each: &mut impl FnMut(&'a Compound)) {
    fn walk<'a>(s: &'a Selector, each: &mut dyn FnMut(&'a Compound)) {
        for (c, _) in &s.parts {
            each(c);
            let inside = (c.logical.iter().flat_map(|l| l.arguments()))
                .chain(c.filtered_nth.iter().flat_map(|n| &n.of))
                .chain(c.has.iter().flat_map(|h| h.arguments()));
            inside.for_each(|s| walk(s, each));
        }
    }
    walk(s, each);
}

/// `name` without its digits: `slot-1` and `slot-2` are two of a kind, not a typo.
fn unnumbered(name: &str) -> String {
    name.chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// Whether `text` has a `{{value}}` in it, which `braces-in-attribute` tells of: it names no file or class.
fn bound(text: &str) -> bool {
    text.contains("{{")
}

/// The expression for what `text` was meant to say: `'img/' + name` for `img/{{name}}`. `None` when it has no
/// `{{value}}`, or has text that can't be put in an expression as it is.
fn expression(text: &str) -> Option<String> {
    let (mut parts, mut rest) = (Vec::new(), text);
    while let Some((before, after)) = rest.split_once("{{") {
        let (value, after) = after.split_once("}}")?;
        if !before.is_empty() {
            parts.push(format!("'{before}'"));
        }
        parts.push(value.trim().to_string());
        rest = after;
    }
    if parts.is_empty() || text.contains(['\'', '"']) {
        return None;
    }
    if !rest.is_empty() {
        parts.push(format!("'{rest}'"));
    }
    Some(parts.join(" + "))
}

impl Document {
    /// Notes that a model was bound to the page, or to part of it.
    #[cfg(feature = "bind")]
    pub(crate) fn note_bound(&mut self) {
        self.bound = true;
    }

    /// Whether one ever was: see [`unbound`](crate::bind::unbound).
    #[cfg(feature = "bind")]
    pub(crate) fn was_bound(&self) -> bool {
        self.bound
    }

    /// `file-not-loaded`: what the page names and nobody loaded or said was missing.
    pub(super) fn unloaded_lints(&self, out: &mut Vec<Diagnostic>) {
        let mut wanted: Vec<(&str, String, SourceId, Span)> = Vec::new();
        for l in self.pending_links.iter().filter(|l| self.tree.get(l.node).is_some()) {
            wanted.push(("style sheet", l.href.clone(), self.page, l.span));
        }
        for w in &self.imports.waiting {
            if let Some(at) = self.sheet_at(w.importer) {
                let (address, span) = (w.address().to_string(), w.import.span);
                wanted.push(("style sheet", address, self.sheets[at].source, span));
            }
        }
        // A file that failed goes on being wanted, with an error where it's named.
        let failed = |code, source, span| {
            let mut found = self.parse_diagnostics.iter();
            found.any(|d| d.code == code && d.source == source && d.span == span)
        };
        for (src, span) in self.animation_sites() {
            if !failed("missing-animation", self.page, span) {
                wanted.push(("animation", src, self.page, span));
            }
        }
        for (src, source, span) in self.image_sites() {
            if !failed("missing-image", source, span) {
                wanted.push(("image", src, source, span));
            }
        }
        for (rule, src) in self.font_sites() {
            wanted.push(("font", src.to_string(), rule.source, rule.span));
        }
        for (what, name, source, span) in wanted {
            if bound(&name) {
                continue;
            }
            let message = format!("the {what} `{name}` was never loaded, so the page is drawn without it");
            out.push(Diagnostic::warning("file-not-loaded", source, span, message).with_help(
                "a page made from text opens no files: give it each one it names (`Document::wanted_images` and the \
                 like; in C, `ruin_document_wanted_file`), or open the page from its file",
            ));
        }
    }

    /// `rule-without-element`: a rule for `body` or `html` on a page that has none; `unknown-class`: an element's class
    /// that no rule has, close to one that's in a rule and on no element.
    pub(super) fn unmatched_lints(&self, out: &mut Vec<Diagnostic>) {
        let (mut on_page, mut tags) = (Vec::<(Atom, Option<(SourceId, Span)>)>::new(), FastSet::default());
        for n in self.tree.descendants(self.tree.root()) {
            let Some(e) = self.tree.element(n) else { continue };
            tags.insert(e.tag);
            // Those an app added have no place in a source, and nothing to correct there.
            let written = self.atoms.get("class").and_then(|a| e.attr(a));
            let at = self.tree.node(n).source.zip(written.map(|a| a.value_span));
            for &c in e.classes.iter() {
                if !on_page.iter().any(|&(seen, _)| seen == c) {
                    on_page.push((c, at));
                }
            }
        }
        let missing: Vec<Atom> = (["html", "body"].iter())
            .filter_map(|t| self.atoms.get(t))
            .filter(|t| !tags.contains(t))
            .collect();
        let mut in_rules: FastSet<Atom> = FastSet::default();
        let mut found: Option<(SourceId, Span, String)> = None;
        for sheet in self.sheets.iter().filter(|s| s.origin != Origin::UserAgent) {
            for rule in &sheet.rules {
                let lost = |s: &Selector| s.parts.iter().find_map(|(c, _)| c.tag.filter(|t| missing.contains(t)));
                let lost: Vec<Atom> = rule.selectors.iter().filter_map(lost).collect();
                if found.is_none() && !lost.is_empty() && lost.len() == rule.selectors.len() {
                    found = Some((sheet.source, rule.span, self.atoms.name(lost[0]).to_string()));
                }
                for s in &rule.selectors {
                    compounds(s, &mut |c| in_rules.extend(c.classes.iter().copied()));
                }
            }
            for scope in &sheet.scopes {
                for s in scope.start.iter().chain([&scope.end]).flat_map(|list| list.iter()) {
                    compounds(s, &mut |c| in_rules.extend(c.classes.iter().copied()));
                }
            }
        }
        if let Some((source, span, tag)) = found {
            let message = format!("the page has no `<{tag}>`, so this rule styles nothing");
            let help = format!("put the page's content in `<{tag}>`: Ruin doesn't add one, as a browser does");
            out.push(Diagnostic::warning("rule-without-element", source, span, message).with_help(help));
        }
        // The rest of the page's rules may come yet.
        if !self.pending_links.is_empty() || !self.imports.waiting.is_empty() {
            return;
        }
        let mut unused: Vec<&str> = (in_rules.iter())
            .filter(|&&c| !on_page.iter().any(|&(p, _)| p == c))
            .map(|&c| self.atoms.name(c))
            .collect();
        unused.order();
        for (class, at) in on_page {
            let name = self.atoms.name(class);
            let Some((source, span)) = at.filter(|_| !in_rules.contains(&class) && !bound(name)) else {
                continue;
            };
            let alike = unnumbered(name);
            let near = suggest(name, unused.iter().copied().filter(|u| unnumbered(u) != alike));
            if let Some(near) = near {
                let message = format!("no rule is for the class `{name}`, and no element has the class `{near}`");
                let help = format!("did you mean `{near}`?");
                out.push(Diagnostic::warning("unknown-class", source, span, message).with_help(help));
            }
        }
    }

    /// `script-not-run`: JavaScript, and the attributes that would run it.
    pub(super) fn script_lints(&self, out: &mut Vec<Diagnostic>) {
        let mut told: Vec<&str> = Vec::new();
        for n in self.tree.descendants(self.tree.root()) {
            let node = self.tree.node(n);
            let (Some(e), Some(source)) = (self.tree.element(n), node.source) else {
                continue;
            };
            let handler = e.attrs.iter().find(|a| {
                let name = self.atoms.name(a.name);
                name.len() > 2 && name.starts_with("on") && name.bytes().all(|b| b.is_ascii_lowercase())
            });
            let kind = self.attr(n, "type").unwrap_or_default().trim();
            let javascript = matches!(kind, "" | "module") || kind.ends_with("/javascript");
            let (what, span) = match handler {
                Some(a) => (self.atoms.name(a.name), a.value_span),
                None if self.atoms.name(e.tag) == "script" && javascript => ("script", node.span),
                None => continue,
            };
            if told.contains(&what) {
                continue;
            }
            told.push(what);
            let message = match handler {
                Some(_) => format!("Ruin runs no JavaScript, so `{what}` does nothing"),
                None => "Ruin runs no JavaScript, so this `<script>` does nothing".to_string(),
            };
            let help = "the app acts on what users do: read the page's events (`Event::Activated`; in C, \
                        `RUIN_EVENT_ACTIVATED`), or name one of its calls in `data-on-activated`";
            out.push(Diagnostic::warning("script-not-run", source, span, message).with_help(help));
        }
    }

    /// `braces-in-attribute`: a `{{value}}` in an attribute, where nothing fills it in. An attribute of the app's own,
    /// `data-…`, may say what it likes.
    pub(super) fn brace_lints(&self, out: &mut Vec<Diagnostic>) {
        for n in self.tree.descendants(self.tree.root()) {
            let node = self.tree.node(n);
            let (Some(e), Some(source)) = (node.element(), node.source) else {
                continue;
            };
            for a in e.attrs.iter() {
                let (name, value) = (self.atoms.name(a.name), a.value.as_str());
                let braces = value.split_once("{{").is_some_and(|(_, after)| after.contains("}}"));
                if !braces || name.starts_with("data-") {
                    continue;
                }
                let message = format!("`{{{{ }}}}` is filled in only in text, so this `{name}` stays as it's written");
                let help = match expression(value) {
                    Some(value) => format!("write `data-attr-{name}=\"{value}\"`"),
                    None => format!("give the whole value as an expression, in `data-attr-{name}`"),
                };
                out.push(Diagnostic::warning("braces-in-attribute", source, a.value_span, message).with_help(help));
            }
        }
    }

    /// `no-glyph`: characters no font here has, which are drawn as empty boxes. Each is reported once.
    pub(super) fn glyph_lints(&mut self, out: &mut Vec<Diagnostic>) {
        let unseen = ["style", "script", "title", "template"].map(|t| self.atoms.get(t));
        let texts = self.tree.descendants(self.tree.root()).filter_map(|n| {
            let node = self.tree.node(n);
            let NodeKind::Text(text) = &node.kind else { return None };
            let of = node.parent().and_then(|p| self.tree.element(p)).map(|e| e.tag);
            (!text.is_ascii() && !(of.is_some() && unseen.contains(&of)))
                .then(|| Some((text.to_string(), node.source?, node.span)))?
        });
        let texts: Vec<(String, SourceId, Span)> = texts.collect();
        let mut told: Vec<char> = Vec::new();
        for (text, source, span) in texts {
            let mut lacks = self.engine.lacks(&text);
            lacks.retain(|c| !told.contains(c));
            if lacks.is_empty() {
                continue;
            }
            told.extend(&lacks);
            let shown: String = lacks.iter().take(8).collect();
            let more = if lacks.len() > 8 { "..." } else { "" };
            let message = format!("no font here has `{shown}{more}`, so it's drawn as empty boxes");
            let installed = if self.engine.system_fonts() {
                ""
            } else {
                "use this machine's fonts with `--system-fonts` (`Document::set_system_fonts` in an app), or "
            };
            out.push(
                Diagnostic::warning("no-glyph", source, span, message).with_help(format!(
                    "{installed}load a font that has it, and name it in `font-family`"
                )),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lints(doc: &mut Document) -> Vec<(&'static str, String)> {
        doc.lints().into_iter().map(|d| (d.code, d.message)).collect()
    }

    fn codes(html: &str) -> Vec<&'static str> {
        let mut doc = Document::from_html("t.html", html);
        lints(&mut doc).into_iter().map(|(code, _)| code).collect()
    }

    /// A file is reported until it's loaded, or said to be missing, which is an error of its own.
    #[test]
    fn a_file_nobody_loaded_is_a_warning() {
        let html = r#"<link rel=stylesheet href=a.css><img src=b.png><p style="background: url(c.png)">x</p><style>@font-face { font-family: E; src: url(e.woff2) }</style>"#;
        let mut doc = Document::from_html("t.html", html);
        let named = |doc: &mut Document| -> Vec<String> {
            let found = doc.lints().into_iter().filter(|d| d.code == "file-not-loaded");
            found
                .map(|d| d.message.split('`').nth(1).unwrap().to_string())
                .collect()
        };
        assert_eq!(named(&mut doc), ["a.css", "b.png", "c.png", "e.woff2"]);
        doc.load_stylesheet("a.css", "@import 'd.css'; p { color: red }");
        doc.image_failed("b.png", "it isn't there");
        assert_eq!(named(&mut doc), ["d.css", "c.png", "e.woff2"]);
        doc.stylesheet_failed("d.css", "it isn't there");
        doc.image_failed("c.png", "it isn't there");
        doc.font_failed("e.woff2", "it isn't there".to_string());
        assert_eq!(named(&mut doc), [""; 0]);
    }

    #[test]
    fn a_rule_for_a_body_the_page_lacks_is_a_warning() {
        let css = "<style>html, body { margin: 0 } body { color: red } body p { margin: 0 }</style>";
        assert_eq!(codes(&format!("{css}<p>x</p>")), ["rule-without-element"], "the first");
        assert_eq!(codes(&format!("{css}<html><body><p>x</p></body></html>")), [""; 0]);
        assert_eq!(
            codes("<style>body, .page { margin: 0 }</style><p class=page>x</p>"),
            [""; 0]
        );
    }

    /// Only a class close to one that's written and nowhere on the page is likely a typo: others are the app's to find
    /// elements by, or to add.
    #[test]
    fn a_class_a_letter_off_is_a_warning() {
        let page =
            |class: &str| format!("<style>.card {{ margin: 0 }} .open {{ margin: 0 }}</style><p class='{class}'>x</p>");
        let mut doc = Document::from_html("t.html", &page("crad"));
        let said = "no rule is for the class `crad`, and no element has the class `card`".to_string();
        assert_eq!(lints(&mut doc), [("unknown-class", said)]);
        for right in ["card", "card crad", "shop"] {
            assert_eq!(codes(&page(right)), [""; 0], "{right}");
        }
        assert_eq!(
            codes("<style>.slot-1 { margin: 0 }</style><p class=slot-2>x</p>"),
            [""; 0]
        );
        let not = "<style>p:not(.crad) { margin: 0 } .card { margin: 0 }</style><p class=crad>x</p>";
        assert_eq!(codes(not), [""; 0], "a rule has it, inside `:not()`");
        let scoped = |prelude: &str| {
            format!("<style>@scope {prelude} {{ p {{ margin: 0 }} }} .card {{ margin: 0 }}</style><p class=crad>x</p>")
        };
        assert_eq!(codes(&scoped("(.shop)")), ["unknown-class"]);
        for has in ["(.crad)", "(.shop) to (.crad)"] {
            assert_eq!(codes(&scoped(has)), [""; 0], "{has}");
        }
    }

    /// It's told of once, and not as a missing file or class too.
    #[test]
    fn a_value_in_an_attribute_is_a_warning() {
        let help = |html: &str| -> Vec<String> {
            let found = Document::from_html("t.html", html).lints();
            assert!(found.iter().all(|d| d.code == "braces-in-attribute"), "{found:?}");
            found.into_iter().map(|d| d.help.unwrap()).collect()
        };
        let css = "<style>.card { margin: 0 }</style>";
        assert_eq!(
            help("<img src='{{ portrait }}'>"),
            [r#"write `data-attr-src="portrait"`"#]
        );
        assert_eq!(
            help(&format!(
                "{css}<p class='card {{{{kind}}}}-x' title='{{{{a}}}}{{{{b}}}}'>x</p>"
            )),
            [
                r#"write `data-attr-class="'card ' + kind + '-x'"`"#,
                r#"write `data-attr-title="a + b"`"#
            ]
        );
        assert_eq!(
            help(r#"<p title="it's {{name}}">x</p>"#),
            ["give the whole value as an expression, in `data-attr-title`"]
        );
        assert_eq!(help("<p title='{{' data-mine='{{x}}'>{{x}}</p>"), [""; 0]);
    }

    #[test]
    fn javascript_is_a_warning() {
        assert_eq!(
            codes("<button onclick='go()'>x</button><button onclick='go()'>y</button>"),
            ["script-not-run"]
        );
        assert_eq!(codes("<script>go()</script>"), ["script-not-run"]);
        assert_eq!(codes("<script type='text/rhai'>go()</script>"), [""; 0]);
        assert_eq!(codes("<button data-on-activated='go()'>x</button>"), [""; 0]);
    }

    #[test]
    fn a_character_no_font_has_is_a_warning() {
        let html =
            "<style>p::before { content: '' } /* \u{4e2d} */</style><p>\u{4e2d}\u{6587} caf\u{e9}</p><p>\u{4e2d}</p>";
        let mut doc = Document::from_html("t.html", html);
        let said = "no font here has `\u{4e2d}\u{6587}`, so it's drawn as empty boxes".to_string();
        assert_eq!(lints(&mut doc), [("no-glyph", said)]);
        let mut doc = Document::from_html("t.html", "<p>\u{645}\u{631}</p>");
        assert_eq!(lints(&mut doc).len(), 1);
        let arabic = include_bytes!("../../../fonts/NotoSansArabic.ttf").to_vec();
        assert!(doc.add_fallback_font(&crate::text::FallbackFont::new(arabic)));
        assert_eq!(lints(&mut doc), []);
    }
}
