//! What a page's translators will find: text nobody asks them for, and text with no room for a longer language.
//! `ruin check --pseudo` prints both.

use super::{Document, Viewport};
use crate::bind::{Model, Said, has_words};
use crate::dom::NodeId;
use crate::dom::diag::Diagnostic;
use crate::hash::FastMap;
use crate::layout::{Rect, TextLayout};
use crate::style::computed::Position;

/// The attributes whose text a player sees or hears.
const SPOKEN: &[&str] = &[
    "alt",
    "aria-description",
    "aria-label",
    "aria-placeholder",
    "aria-roledescription",
    "aria-valuetext",
    "label",
    "placeholder",
    "title",
];

/// Elements whose text isn't shown.
const UNSEEN: &[&str] = &["head", "script", "style", "title"];

/// How a text doesn't fit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Misfit {
    /// The box it's cut off by or runs out of; none at the page's edge.
    of: Option<NodeId>,
    cut: bool,
    /// How far past it the text goes, in CSS pixels.
    past: f32,
}

impl Document {
    /// Puts the page in a made-up language, before a model is bound to it: each message it asks a translator for is
    /// shown as [`Translation::pseudo`](crate::bind::Translation::pseudo) has it, with the arguments' names where their
    /// values go. `ruin render --pseudo` draws a page so.
    pub fn show_pseudo(&mut self) {
        let said = Model::said(self);
        self.say(&said, true);
    }

    /// Warnings for what a translated page would get wrong, laid out in `viewport` by a page no model is bound to yet:
    ///
    /// - `untranslated`: text, or an attribute that's shown or read out, that asks no translator for its words.
    ///   What's the same in every language, such as a name, goes in an element with `translate="no"`.
    /// - `no-room-to-translate`: a message whose words fit, but are cut off or run out of their box once they're as long as in
    ///   [a made-up language](crate::bind::Translation::pseudo), which has the length that real ones do.
    ///
    /// The page stays in the made-up language afterwards ([`Document::show_pseudo`]).
    pub fn translation_lints(&mut self, viewport: Viewport) -> Vec<Diagnostic> {
        let said = Model::said(self);
        let mut out = self.untranslated(&said);
        self.say(&said, false);
        self.update(viewport);
        let before = self.misfits(&said);
        self.say(&said, true);
        self.update(viewport);
        let after = self.misfits(&said);
        for (i, s) in said.iter().enumerate() {
            let Some(misfit) = after.get(&i).filter(|_| !before.contains_key(&i)) else {
                continue;
            };
            let n = self.tree.node(s.node);
            let Some(source) = n.source else { continue };
            let by = match misfit.of {
                Some(b) => format!("by its {}", self.called(b)),
                None => "at the page's edge".to_owned(),
            };
            let past = misfit.past.ceil();
            let message = match (misfit.cut || misfit.of.is_none(), misfit.of) {
                (true, _) if past > 0.0 => {
                    format!("a longer translation of `{}` is cut off {by}, {past}px short", s.key)
                }
                (true, _) => format!("a longer translation of `{}` is cut off {by}", s.key),
                (false, of) => {
                    let of = of.map_or_else(String::new, |b| self.called(b));
                    format!("a longer translation of `{}` runs {past}px out of its {of}", s.key)
                }
            };
            out.push(Diagnostic::warning("no-room-to-translate", source, n.span, message).with_help(
                "let the box grow with its text (`min-width` and `min-height` rather than `width` and `height`), or let the \
                 text wrap; `ruin render --pseudo` shows it",
            ));
        }
        out
    }

    /// Shows `said` in the page's own words, or in the made-up language.
    fn say(&mut self, said: &[Said], made_up: bool) {
        for s in said {
            let text = s.text(made_up);
            match &s.attribute {
                Some(name) => _ = self.set_attr(s.node, name, Some(&text)),
                None => _ = self.set_text(s.node, &text),
            }
        }
    }

    /// The text that no translator is asked for.
    fn untranslated(&self, said: &[Said]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let mut warn = |node: NodeId, message: String, help: String| {
            let n = self.tree.node(node);
            if let Some(source) = n.source {
                out.push(Diagnostic::warning("untranslated", source, n.span, message).with_help(help));
            }
        };
        let asked =
            |node: NodeId, name: Option<&str>| said.iter().find(|s| s.node == node && s.attribute.as_deref() == name);
        // Each node with whether its text is to translate.
        let mut nodes = vec![(self.tree.root(), true)];
        while let Some((node, mut translate)) = nodes.pop() {
            let n = self.tree.node(node);
            if let Some(text) = n.text() {
                let plain = asked(node, None).map_or_else(|| has_words(text), Said::has_plain_words);
                if translate && plain {
                    warn(
                        node,
                        format!("no translator is asked for \"{}\"", short(text)),
                        format!(
                            "give it a key, `{{{{t('key', '{}')}}}}`, or, for a name that's the same in every language, give its \
                             element `translate=\"no\"`",
                            quotable(text)
                        ),
                    );
                }
                continue;
            }
            if let Some(e) = n.element() {
                if UNSEEN.contains(&self.atoms.name(e.tag)) {
                    continue;
                }
                match self.attr(node, "translate").map(str::trim) {
                    Some(t) if t.eq_ignore_ascii_case("no") => translate = false,
                    Some(t) if t.is_empty() || t.eq_ignore_ascii_case("yes") => translate = true,
                    Some(t) => warn(
                        node,
                        format!(
                            "`translate=\"{t}\"` isn't a value Ruin knows; the text is to translate as what's around it is"
                        ),
                        "`translate` is `yes` or `no`".into(),
                    ),
                    None => {}
                }
                let button = matches!(self.attr(node, "type"), Some("button" | "submit" | "reset"));
                for &name in SPOKEN.iter().chain(button.then_some(&"value")) {
                    if let Some(text) = self.attr(node, name)
                        && translate
                        && has_words(text)
                        && asked(node, Some(name)).is_none_or(Said::has_plain_words)
                    {
                        warn(
                            node,
                            format!("no translator is asked for the `{name}` \"{}\"", short(text)),
                            format!("give it a key: `{name}=\"{{{{t('key', '{}')}}}}\"`", quotable(text)),
                        );
                    }
                }
            }
            let from = nodes.len();
            nodes.extend(self.tree.children(node).map(|c| (c, translate)));
            nodes[from..].reverse();
        }
        out
    }

    /// Those of `said`, by index, whose text doesn't fit in the last frame.
    fn misfits(&self, said: &[Said]) -> FastMap<usize, Misfit> {
        let mut found: FastMap<usize, Misfit> = FastMap::default();
        let Some((frame, _)) = self.current.as_ref() else {
            return found;
        };
        // The messages by the element whose text they're in.
        let mut by_element: FastMap<NodeId, Vec<usize>> = FastMap::default();
        for (i, s) in said.iter().enumerate() {
            let element = match s.attribute {
                Some(_) => Some(s.node),
                None => self.tree.node(s.node).parent(),
            };
            if let Some(element) = element {
                by_element.entry(element).or_default().push(i);
            }
        }
        for t in &frame.layout.texts {
            let p = &t.paragraph;
            for (l, line) in p.lines.iter().enumerate() {
                let mut its: Vec<usize> = Vec::new();
                for g in &p.glyphs[line.glyphs.clone()] {
                    let messages = t.node_of(g.style).and_then(|n| by_element.get(&n));
                    for &i in messages.into_iter().flatten() {
                        if !its.contains(&i) {
                            its.push(i);
                        }
                    }
                }
                if its.is_empty() {
                    continue;
                }
                let clamped = (p.clamped && l + 1 == p.lines.len()).then_some(Misfit {
                    of: Some(t.owner),
                    cut: true,
                    past: 0.0,
                });
                let Some(misfit) = self.misfit(t, line_rect(t, line)).or(clamped) else {
                    continue;
                };
                for i in its {
                    let worst = found.entry(i).or_insert(misfit);
                    if worst.past < misfit.past {
                        *worst = misfit;
                    }
                }
            }
        }
        found
    }

    /// How a line of `t`, at `line` on the page, doesn't fit in the boxes it's in.
    fn misfit(&self, t: &TextLayout, line: Rect) -> Option<Misfit> {
        let (frame, _) = self.current.as_ref()?;
        // Which way the text can still be too long: not one that scrolls.
        let (mut across, mut down, mut placed) = (true, true, false);
        for node in std::iter::once(t.owner).chain(self.tree.ancestors(t.owner)) {
            let Some(b) = frame.layout.box_of(node) else { continue };
            let Some(style) = frame.styles.get(node) else { continue };
            let [cut_x, cut_y] = style.clip_axes();
            // Text on a box's padding still shows; past its border it's on something else.
            let within = if cut_x || cut_y { b.padding_box() } else { b.rect };
            let past_x = (within.x - line.x).max(line.right() - within.right());
            let past_y = (within.y - line.y).max(line.bottom() - within.bottom());
            for (on, past, cut, scrolls) in [
                (&mut across, past_x, cut_x, style.overflow_x.scrolls()),
                (&mut down, past_y, cut_y, style.overflow_y.scrolls()),
            ] {
                // A box that's placed by its insets may reach out of those it's in.
                if *on && past > 0.5 && !scrolls && (cut || !placed) {
                    return Some(Misfit {
                        of: Some(node),
                        cut,
                        past,
                    });
                }
                *on &= !scrolls;
            }
            match style.position {
                Position::Static | Position::Relative => {}
                Position::Fixed => break,
                _ => placed = true,
            }
        }
        let past = (-line.x).max(line.right() - frame.layout.size.0);
        (across && past > 0.5).then_some(Misfit {
            of: None,
            cut: true,
            past,
        })
    }

    /// `node` as its page's author knows it: `<button id="play">`.
    fn called(&self, node: NodeId) -> String {
        let Some(e) = self.tree.element(node) else {
            return "page".into();
        };
        let tag = self.atoms.name(e.tag);
        match (self.attr(node, "id"), self.attr(node, "class")) {
            (Some(id), _) => format!("`<{tag} id=\"{id}\">`"),
            (None, Some(class)) => format!("`<{tag} class=\"{class}\">`"),
            (None, None) => format!("`<{tag}>`"),
        }
    }
}

/// Where a line of `t` is on the page, from its first letter to its last.
fn line_rect(t: &TextLayout, line: &crate::text::Line) -> Rect {
    let x = line.x + t.shift(line);
    let r = t.rect_to_page(Rect::new(x, line.top, line.width, line.height));
    Rect::new(r.x + t.rect.x, r.y + t.rect.y, r.w, r.h)
}

/// [`short`] for the quotes of `t('key', '…')`: one with braces or quotes of its own isn't to copy from a message.
fn quotable(text: &str) -> String {
    match text.contains(['{', '\'', '"']) {
        true => "words".into(),
        false => short(text),
    }
}

/// The start of `text`, on one line.
fn short(text: &str) -> String {
    const MOST: usize = 40;
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(MOST) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    }
}

#[cfg(test)]
mod tests;
