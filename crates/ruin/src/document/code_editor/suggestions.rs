//! The list of suggestions: under the line that's typed in, or over it, and past the editor's edges when it needs to. What's
//! known about the chosen one is in a box of its own beside it.
//!
//! [`Editor`] has all of its state, as it has the find box's. A long list has elements for the rows in view alone.

use super::super::field::lines::Rows;
use super::hover::colored;
use super::*;
use crate::code::{Command, Message, PAGE, Suggestion, SuggestionKind};
use crate::layout::Rect;

/// How long someone who asked for suggestions waits before they're told that it's loading, in seconds.
const PATIENCE: f64 = 0.25;

/// How wide the list is where there's room, and what's said about the chosen one.
const WIDE: f32 = 430.0;
const DETAILS_WIDE: f32 = 330.0;
/// The least that the chosen one's box is.
const LEAST_WIDE: f32 = 220.0;
/// What's left free between these boxes and the window's edges, across and down, and how thick their borders are.
const BESIDE: f32 = 14.0;
const AROUND: f32 = 22.0;
const BORDER: f32 = 1.0;

/// The part of the chosen one's box that says more, by how it's written.
const SAID: [&str; 2] = ["ruin-code-details-text", "ruin-code-details-markdown"];

/// How much of what's said about a suggestion is shown.
const MOST_SAID: usize = 100_000;

/// How each kind is shown, in the order of [`SuggestionKind`]: its name for a reader, the one that its color has in a theme,
/// the color without a theme (`None` is the icons' own), and the lines of its picture on a grid of 16 by 16.
#[rustfmt::skip]
const KINDS: [(&str, &str, Option<&str>, &str); 25] = [
    ("Method", "method", PURPLE, CUBE),
    ("Function", "function", PURPLE, "M11.5 3.5C9 2 8.2 4 8 5.5L7 11C6.7 13 5.5 13.8 4 13M5 7H10.5"),
    ("Constructor", "constructor", PURPLE, CUBE),
    ("Field", "field", BLUE, "M2.5 6.5L9 4L13.5 6V9.5L7 12.5L2.5 10.5ZM2.5 6.5L7 8.5L13.5 6M7 8.5V12.5"),
    ("Variable", "variable", BLUE, "M5 3.5H2.5V12.5H5M11 3.5H13.5V12.5H11M6 6L10 10M10 6L6 10"),
    ("Class", "class", ORANGE, "M2.5 5L5 2.5L7.5 5L5 7.5ZM7 5H10M8.5 5V11H10M10 3.5H13.5V6.5H10ZM10 9.5H13.5V12.5H10Z"),
    ("Struct", "struct", None, "M2.5 3H13.5V6.5H2.5ZM2.5 9.5H7V13H2.5ZM9 9.5H13.5V13H9Z"),
    ("Interface", "interface", BLUE, "M2 8H6.5M6.5 8A3.5 3.5 0 1 0 13.5 8A3.5 3.5 0 1 0 6.5 8"),
    ("Module", "module", None, "M6 3C4 3 5.5 8 3 8C5.5 8 4 13 6 13M10 3C12 3 10.5 8 13 8C10.5 8 12 13 10 13"),
    ("Property", "property", None, "M3 13L8 8M8 8A3 3 0 0 1 11.5 3.5L10 5.5L10.5 6L12.5 4.5A3 3 0 0 1 8 8"),
    ("Event", "event", ORANGE, "M9 2L4 9H7.5L6.5 14L12 6.5H8.5Z"),
    ("Operator", "operator", None, "M2.5 5H6.5M4.5 3V7M9.5 5H13.5M3 10L6 13M6 10L3 13M9.5 10.5H13.5M9.5 12.5H13.5"),
    ("Unit", "unit", None, "M2 5.5H14V10.5H2ZM5 5.5V8M8 5.5V8.5M11 5.5V8"),
    ("Value", "value", None, "M2.5 3H13.5V13H2.5ZM6.5 6.5L8 5.5V10.5M6.5 10.5H9.5"),
    ("Constant", "constant", None, "M2.5 3.5H13.5V12.5H2.5ZM5.5 6.5H10.5M5.5 9.5H10.5"),
    ("Enum", "enumerator", ORANGE, "M6.5 9.5H2.5V3H9.5V6.5M6.5 6.5H13.5V13H6.5ZM8.5 8.5H11.5M8.5 11H11.5"),
    ("Enum Member", "enumeratorMember", BLUE, "M2.5 4.5H13.5V11.5H2.5ZM5.5 8H10.5"),
    ("Keyword", "keyword", None, "M2.5 4H7M9.5 4H13.5M2.5 8H9M11.5 8H13.5M2.5 12H5M7.5 12H13.5"),
    ("Text", "text", None, "M3 5V3.5H13V5M8 3.5V12.5M6 12.5H10"),
    ("Color", "color", None, "M8 2.5C4.5 2.5 2.5 5 2.5 8C2.5 11 5 13.5 8 13.5C10 13.5 8 10.5 9.5 9.5C11 9 13.5 10 13.5 8C13.5 5 11.5 2.5 8 2.5ZM5.5 8V8.5M7.5 5V5.5M10.5 6V6.5"),
    ("File", "file", None, "M3.5 2H9L12.5 5.5V14H3.5ZM9 2V5.5H12.5"),
    ("Reference", "reference", None, "M7.5 3.5H12.5V8.5M12.5 3.5L6.5 9.5M9.5 12.5H3.5V6.5"),
    ("Folder", "folder", None, "M2 4H6L7.5 5.5H14V12.5H2Z"),
    ("Type Parameter", "typeParameter", None, "M4.5 4.5L2 8L4.5 11.5M11.5 4.5L14 8L11.5 11.5M6 6H10M8 6V10.5"),
    ("Snippet", "snippet", None, "M2.5 10.5V3H13.5V10.5M2.5 13H4.5M6.5 13H9.5M11.5 13H13.5"),
];
const PURPLE: Option<&str> = Some("#652d90, #b180d7");
const BLUE: Option<&str> = Some("#007acc, #75beff");
const ORANGE: Option<&str> = Some("#d67e00, #ee9d28");
const CUBE: &str = "M8 2L13 4.5V11L8 14L3 11V4.5ZM3 4.5L8 7.5L13 4.5M8 7.5V14";

const MARKUP: &str = r#"<ruin-code-suggestions>
<ruin-code-suggested role="listbox" aria-label="Suggest"><ruin-code-suggested-space></ruin-code-suggested-space></ruin-code-suggested>
<ruin-code-suggest-message role="status"></ruin-code-suggest-message>
</ruin-code-suggestions>"#;
const DETAILS: &str = r#"<ruin-code-details role="note" aria-label="Details">
<ruin-code-button aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M3.5 3.5L12.5 12.5M12.5 3.5L3.5 12.5"/></svg></ruin-code-button>
<ruin-code-details-type></ruin-code-details-type><ruin-code-details-text></ruin-code-details-text><ruin-code-details-markdown></ruin-code-details-markdown>
</ruin-code-details>"#;
const ROW: &str = r#"<ruin-code-suggestion role="option"><ruin-code-suggestion-icon aria-hidden="true"><svg viewBox="0 0 16 16"><path/></svg></ruin-code-suggestion-icon><ruin-code-suggestion-label></ruin-code-suggestion-label><ruin-code-suggestion-more></ruin-code-suggestion-more><ruin-code-suggestion-side></ruin-code-suggestion-side><ruin-code-button aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M6 4L10 8L6 12"/></svg></ruin-code-button></ruin-code-suggestion>"#;

/// The boxes of one editor's list.
pub(super) struct ListBox {
    root: NodeId,
    /// What scrolls, and what's as tall as all the rows.
    list: NodeId,
    space: NodeId,
    message: NodeId,
    rows: Vec<Row>,
    details: NodeId,
    close: NodeId,
    detail: NodeId,
    text: NodeId,
    markdown: NodeId,
    /// The Markdown that's in it, and the theme whose colors its code has.
    written: (String, Option<String>),
    /// The row that was chosen last, and how many there were: another one comes into view.
    was: (usize, usize),
    /// Since when it's loading.
    waits: Option<f64>,
    /// Since when the app is asked about the chosen one.
    asks: Option<f64>,
    /// It's over the line, and not under it.
    above: bool,
    /// It's shown, and so is what's known about the chosen one.
    on: bool,
    detailed: bool,
}

/// An element for a row in view.
struct Row {
    row: usize,
    node: NodeId,
    icon: NodeId,
    path: NodeId,
    label: NodeId,
    /// The pieces of the label, each second of which is what's typed.
    pieces: Vec<NodeId>,
    /// What's right after the label, and at the other end.
    more: NodeId,
    side: NodeId,
    button: NodeId,
}

/// What of the list was pressed.
enum Part {
    Row(usize),
    /// What shows more about the chosen one, or hides it.
    Details,
}

impl Document {
    fn make_list_box(&mut self, editor: NodeId) -> Option<ListBox> {
        let root = self.insert_own(editor, MARKUP)?;
        let details = self.insert_own(editor, DETAILS)?;
        Some(ListBox {
            root,
            list: self.part(root, "ruin-code-suggested")?,
            space: self.part(root, "ruin-code-suggested-space")?,
            message: self.part(root, "ruin-code-suggest-message")?,
            rows: Vec::new(),
            details,
            close: self.part(details, "ruin-code-button")?,
            detail: self.part(details, "ruin-code-details-type")?,
            text: self.part(details, SAID[0])?,
            markdown: self.part(details, SAID[1])?,
            written: Default::default(),
            was: (0, 0),
            waits: None,
            asks: None,
            above: false,
            on: false,
            detailed: false,
        })
    }

    pub(super) fn part(&self, root: NodeId, tag: &str) -> Option<NodeId> {
        self.tree.descendants(root).find(|&n| self.tag_name(n) == Some(tag))
    }

    fn make_suggestion(&mut self, space: NodeId) -> Option<Row> {
        let node = self.insert_own(space, ROW)?;
        Some(Row {
            row: 0,
            node,
            icon: self.part(node, "ruin-code-suggestion-icon")?,
            path: self.part(node, "path")?,
            label: self.part(node, "ruin-code-suggestion-label")?,
            pieces: Vec::new(),
            more: self.part(node, "ruin-code-suggestion-more")?,
            side: self.part(node, "ruin-code-suggestion-side")?,
            button: self.part(node, "ruin-code-button")?,
        })
    }

    /// Has the list show what its editor suggests, and says whether that changed anything. Where it goes is for
    /// [`Document::place_list_box`].
    pub(super) fn sync_list_box(&mut self, view: &mut View) -> bool {
        // Whoever goes to something else has no use for it.
        let here = self.users_in(view.node);
        if !here && std::mem::replace(&mut view.doing.here, here) {
            view.editor.close_suggestions();
        }
        view.doing.here = here;
        let open = view.editor.is_suggesting();
        if view.list_box.is_none() {
            if !open {
                return false;
            }
            view.list_box = self.make_list_box(view.node);
        }
        let Some(mut shown) = view.list_box.take() else {
            return false;
        };
        let changed = self.show_list(view, &mut shown, open);
        view.list_box = Some(shown);
        changed
    }

    fn show_list(&mut self, view: &mut View, shown: &mut ListBox, open: bool) -> bool {
        let message = view.editor.suggestions_message();
        let says = match message {
            Some(Message::Nothing) => "No suggestions.",
            _ if self.has_waited(&mut shown.waits, message == Some(Message::Loading)) => "Loading...",
            _ => "",
        };
        let count = view.editor.suggestion_count();
        let on = open && (count > 0 || !says.is_empty());
        let mut changed = self.set_class(shown.root, "on", on).changed();
        let editor = &view.editor;
        let details = editor
            .chosen_suggestion()
            .filter(|_| on && editor.has_suggestion_details());
        let mut details = details.cloned();
        let asks = details.is_some() && editor.waits_for_details();
        let waited = self.has_waited(&mut shown.asks, asks);
        // What's said about the last one stays for as long as an answer takes, so that the box doesn't flicker.
        let keeps = asks && !waited && shown.detailed;
        if let Some(details) = details.as_mut().filter(|s| waited && !has_details(s)) {
            details.documentation = "Loading...".to_owned();
        }
        let details = details.filter(|s| keeps || has_details(s));
        changed |= self.set_class(shown.details, "on", details.is_some()).changed();
        (shown.on, shown.detailed) = (on, details.is_some());
        if !on {
            shown.was = (0, 0);
            return changed;
        }
        changed |= self.set_text(shown.message, says).changed();
        changed |= self.set_class(shown.root, "says", count == 0).changed();
        changed |= self.set_class(shown.root, "open", details.is_some()).changed();
        if let Some(details) = details.filter(|_| !keeps) {
            changed |= self.say_details(shown, &details, view.theme.as_deref());
        }
        changed | self.show_suggestions(view, shown, count)
    }

    /// Whether it `waits` for long enough to say so. The page is drawn again when that's so.
    fn has_waited(&mut self, since: &mut Option<f64>, waits: bool) -> bool {
        if !waits {
            *since = None;
            return false;
        }
        let now = self.media.time;
        let until = *since.get_or_insert(now) + PATIENCE;
        if now < until {
            self.wake_at(until);
        }
        now >= until
    }

    fn say_details(&mut self, shown: &mut ListBox, chosen: &Suggestion, theme: Option<&str>) -> bool {
        let end = chosen.detail.char_indices().nth(MOST_SAID);
        let detail = &chosen.detail[..end.map_or(chosen.detail.len(), |(at, _)| at)];
        // One of several lines that are indented is code, which reads best as it is.
        let keeps = detail.lines().any(|line| line.starts_with([' ', '\t']));
        let mut changed = self.set_text(shown.detail, detail).changed();
        changed |= self.set_class(shown.detail, "keeps", keeps).changed();
        changed |= self.set_class(shown.detail, "on", !detail.is_empty()).changed();
        let (text, markdown) = match chosen.documentation_is_markdown {
            true => ("", chosen.documentation.as_str()),
            false => (chosen.documentation.as_str(), ""),
        };
        changed |= self.set_text(shown.text, text).changed();
        changed |= self.set_class(shown.text, "on", !text.is_empty()).changed();
        changed |= self.write_details(shown, markdown, theme);
        changed | self.set_class(shown.markdown, "on", !markdown.is_empty()).changed()
    }

    fn write_details(&mut self, shown: &mut ListBox, text: &str, theme: Option<&str>) -> bool {
        let theme = theme.filter(|_| !text.is_empty());
        if shown.written.0 == text && shown.written.1.as_deref() == theme {
            return false;
        }
        shown.written = (text.to_owned(), theme.map(str::to_owned));
        for old in self.tree.children(shown.markdown).collect::<Vec<_>>() {
            let _ = self.remove(old);
        }
        if !text.is_empty() {
            let extensions = self.code.extensions.clone();
            let html = markdown::markup(text, |code, language| colored(code, language, &extensions, theme));
            self.insert_own(shown.markdown, &html);
        }
        true
    }

    /// Has an element for each row in view, which shows it.
    fn show_suggestions(&mut self, view: &mut View, shown: &mut ListBox, count: usize) -> bool {
        let (height, tall) = (view.height, count.min(PAGE) as f32 * view.height);
        let chosen = view.editor.chosen_row().unwrap_or(0);
        let all = count as f32 * height;
        let mut changed = self
            .set_attr(shown.space, "style", Some(&format!("height: {all}px")))
            .changed();
        let mut top = self.media.scroll_offset(shown.list).1;
        // The list may be less tall than it'd be where there's room.
        let tall = self
            .drawn_rect(shown.list)
            .map_or(tall, |r| r.h.clamp(height, tall.max(height)));
        if shown.was != (chosen, count) {
            let y = chosen as f32 * height;
            top = top.min(y).max(y + height - tall).max(0.0);
            changed |= self.current.is_some() && self.scroll_set(shown.list, (0.0, top));
            // A list that was just opened can't be scrolled until it's laid out.
            if self.current.is_none() || (self.media.scroll_offset(shown.list).1 - top).abs() < 1.0 {
                shown.was = (chosen, count);
            }
        }
        let first = ((top / height) as usize).min(count);
        let last = (((top + tall) / height).ceil() as usize).min(count);
        let rows = first..last;
        while shown.rows.len() < rows.len() {
            let Some(row) = self.make_suggestion(shown.space) else {
                break;
            };
            shown.rows.push(row);
            changed = true;
        }
        // A reader hears them in their order, so the elements are in it too.
        let frozen = view.editor.suggestions_are_frozen();
        let used = rows.len();
        for (i, row) in shown.rows.iter_mut().enumerate() {
            changed |= self.set_class(row.node, "used", i < used).changed();
            if i >= used {
                continue;
            }
            row.row = first + i;
            let found = match frozen {
                true => Vec::new(),
                false => view.editor.found_in_suggestion(row.row),
            };
            let Some(s) = view.editor.suggestion(row.row) else {
                continue;
            };
            let down = Some((0.0, row.row as f32 * height));
            changed |= self.set_translate(row.node, down).changed();
            let detailed = view.editor.has_suggestion_details();
            changed |= self.show_suggestion(row, s, &found, (row.row == chosen, detailed), count);
        }
        changed
    }

    fn show_suggestion(
        &mut self,
        row: &mut Row,
        s: &Suggestion,
        found: &[Range<usize>],
        (chosen, detailed): (bool, bool),
        count: usize,
    ) -> bool {
        let (kind, color, plain, path) = KINDS[s.kind as usize];
        let yes = |so: bool| if so { "true" } else { "false" };
        let mut changed = self.set_class(row.node, "on", chosen).changed();
        changed |= self.set_class(row.node, "old", s.deprecated).changed();
        for (name, value) in [
            ("aria-selected", yes(chosen)),
            ("aria-posinset", &(row.row + 1).to_string()),
            ("aria-setsize", &count.to_string()),
            ("aria-label", &spoken(s, kind, chosen && detailed)),
        ] {
            changed |= self.set_attr(row.node, name, Some(value)).changed();
        }
        let swatch = (s.kind == SuggestionKind::Color).then(|| color_of(s)).flatten();
        let style = match &swatch {
            Some(color) => format!("background-color: {color}"),
            None => {
                let icons = "var(--vscode-icon-foreground, light-dark(#424242, #c5c5c5))";
                let plain = plain.map_or(icons.to_owned(), |plain| format!("light-dark({plain})"));
                format!("--ruin-code-kind: var(--vscode-symbolIcon-{color}Foreground, {plain})")
            }
        };
        changed |= self.set_attr(row.icon, "style", Some(&style)).changed();
        changed |= self.set_class(row.icon, "swatch", swatch.is_some()).changed();
        changed |= self.set_attr(row.path, "d", Some(path)).changed();
        changed |= self.show_label(row, &s.label, if s.deprecated { &[] } else { found });
        changed |= self.set_text(row.more, &first_line(&s.label_detail)).changed();
        // What it is goes at the other end for the chosen one alone, unless there's something that is there for all.
        let quiet = s.description.is_empty();
        let side = if quiet { &s.detail } else { &s.description };
        changed |= self.set_text(row.side, &first_line(side)).changed();
        changed |= self.set_class(row.side, "quiet", quiet).changed();
        changed | self.set_class(row.button, "on", chosen && has_details(s)).changed()
    }

    /// Shows a label in pieces, as what's typed stands out in it.
    fn show_label(&mut self, row: &mut Row, label: &str, found: &[Range<usize>]) -> bool {
        let mut changed = false;
        let mut pieces = Vec::with_capacity(found.len() * 2 + 1);
        let mut at = 0;
        for range in found {
            pieces.extend([&label[at..range.start], &label[range.clone()]]);
            at = range.end;
        }
        pieces.push(&label[at..]);
        for (i, piece) in pieces.iter().enumerate() {
            if i == row.pieces.len() {
                let tag = if i % 2 == 0 {
                    "ruin-code-piece"
                } else {
                    "ruin-code-typed"
                };
                row.pieces.push(self.append_element(row.label, tag));
                changed = true;
            }
            changed |= self.set_text(row.pieces[i], &one_line(piece)).changed();
        }
        for &node in &row.pieces[pieces.len()..] {
            changed |= self.set_text(node, "").changed();
        }
        changed
    }

    /// Puts the list by the line that's typed in, where there's the most room, and what's known about the chosen one beside it.
    /// It needs the layout of both. Says whether that changed anything.
    pub(super) fn place_list_box(&mut self, view: &mut View) -> bool {
        let Some(mut shown) = view.list_box.take() else {
            return false;
        };
        let changed = self.place_list(view, &mut shown).unwrap_or(false);
        view.list_box = Some(shown);
        changed
    }

    fn place_list(&mut self, view: &View, shown: &mut ListBox) -> Option<bool> {
        if !shown.on {
            return None;
        }
        // A line that was scrolled out of view has no list by it.
        let at = self.code_place_in_sight(view, view.editor.suggestions_at()?);
        let mut changed = self.set_class(shown.root, "away", at.is_none()).changed();
        changed |= self.set_class(shown.details, "away", at.is_none()).changed();
        let Some(at) = at else { return Some(changed) };
        let window = self.window_rect()?;
        let (height, count) = (view.height, view.editor.suggestion_count());
        let full = count.clamp(1, PAGE) as f32 * height;
        let below = (window.bottom() - at.bottom() - AROUND).min(full);
        let over = (at.y - window.y - AROUND).min(full);
        // One that says something is always under the line.
        shown.above = count > 0 && full > below && over > below;
        let tall = if shown.above { over } else { below };
        let tall = ((tall / height).floor() * height).max(height) + 2.0 * BORDER;
        let wide = if count == 0 { WIDE / 2.0 } else { WIDE };
        let wide = wide.min(window.w - 2.0 * (BORDER + BESIDE)).max(0.0);
        let x = at.x.min(window.right() - wide).max(window.x);
        let y = if shown.above { at.y - tall } else { at.bottom() };
        let list = Rect::new(x, y, wide, tall);
        let style = format!("width: {wide}px; height: {tall}px");
        changed |= self.set_attr(shown.root, "style", Some(&style)).changed();
        changed |= self.move_to(shown.root, (x, y));
        if shown.detailed {
            changed |= self.place_details(shown, list, window, height).unwrap_or(false);
        }
        Some(changed)
    }

    /// Puts what's known about the chosen one beside the list, or under it where there's no room there.
    fn place_details(&mut self, shown: &ListBox, list: Rect, window: Rect, height: f32) -> Option<bool> {
        let drawn = self.drawn_rect(shown.details)?;
        // All of it, when it doesn't fit.
        let size = drawn.h + self.scroll_range(shown.details).map_or(0.0, |(_, h)| h);
        let east = window.right() - list.right() - BORDER - BESIDE;
        let west = list.x - window.x - BORDER - BESIDE;
        let room = match shown.above {
            true => list.y - window.y - AROUND,
            false => window.bottom() - list.bottom() - AROUND,
        };
        let fits = [east - DETAILS_WIDE, west - DETAILS_WIDE, room - size];
        let side = match fits.iter().position(|&fit| fit >= 0.0) {
            Some(side) => side,
            None => (0..3).rev().max_by(|&a, &b| fits[a].total_cmp(&fits[b]))?,
        };
        let down = window.bottom() - list.y - 2.0 * BORDER - AROUND;
        let up = list.bottom() - window.y - 2.0 * BORDER - AROUND;
        let (width, most) = match side {
            0 => (east, down.max(up)),
            1 => (west, down.max(up)),
            _ => (list.w, room),
        };
        let wide = DETAILS_WIDE.min(width).max(LEAST_WIDE.min(width)).max(0.0);
        let most = most.max(2.0 * height).floor();
        let tall = size.min(most);
        // It's in line with the end of the list that's by the text, unless there's no room for it that way.
        let from_top = if shown.above { tall > up } else { tall <= down };
        let y = match (side, shown.above) {
            (2, true) => list.y - tall + BORDER,
            (2, false) => list.bottom() - BORDER,
            _ if from_top => list.y,
            _ => list.bottom() - tall,
        };
        let x = match side {
            0 => list.right() - BORDER,
            1 => list.x - wide + BORDER,
            _ => list.x,
        };
        let style = format!("width: {wide}px; max-height: {most}px");
        let changed = self.set_attr(shown.details, "style", Some(&style)).changed();
        Some(changed | self.move_to(shown.details, (x, y)))
    }

    /// Moves a box that's over the page so that it's drawn at a point of the page.
    pub(super) fn move_to(&mut self, node: NodeId, (x, y): (f32, f32)) -> bool {
        let Some(drawn) = self.drawn_rect(node) else {
            return false;
        };
        let (tx, ty) = self.translate(node).unwrap_or((0.0, 0.0));
        let to = ((x - drawn.x + tx).round(), (y - drawn.y + ty).round());
        self.set_translate(node, Some(to)).changed()
    }

    /// Where a place in the text is drawn: a line at it, as tall as the text's lines. `None` for one that's out of view.
    pub(super) fn code_place_rect(&self, view: &View, place: Place) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let row = view.rows.iter().find(|r| r.line == place.line)?;
        let text = Rows::of(frame, row.node)?;
        let (x, ..) = text.caret(place.at.min(text.shown().len()));
        let b = frame.layout.box_of(row.node)?.padding_box();
        self.drawn_from(row.node, Rect::new(b.x + x, b.y, 1.0, view.height))
    }

    fn users_in(&self, node: NodeId) -> bool {
        User::ALL.iter().any(|&user| self.focused(user) == Some(node))
    }

    /// Which code editor `node` is in the list of.
    fn list_box_of(&self, node: NodeId) -> Option<(usize, &ListBox)> {
        let of = |(i, v): (usize, &'_ View)| Some((i, v.list_box.as_ref()?.root, v.list_box.as_ref()?.details));
        let mut all = self.code.list.iter().enumerate().filter_map(of);
        let (i, ..) =
            all.find(|&(_, root, details)| self.tree.is_inside(node, root) || self.tree.is_inside(node, details))?;
        Some((i, self.code.list[i].list_box.as_ref()?))
    }

    pub(super) fn is_in_list_box(&self, node: NodeId) -> bool {
        self.list_box_of(node).is_some()
    }

    /// The list of the code editor `node` and what's beside it, while they're shown.
    pub(in crate::document) fn open_list_box(&self, node: NodeId) -> Option<(NodeId, Option<NodeId>)> {
        let view = self.code_view_of(node)?;
        let shown = view.list_box.as_ref().filter(|shown| shown.on)?;
        let details = shown.detailed.then_some(shown.details);
        Some((shown.root, details))
    }

    /// What of the list is where a reader is, while it's in code editor `node`.
    pub(in crate::document) fn chosen_suggestion_row(&self, node: NodeId) -> Option<NodeId> {
        let view = self.code_view_of(node)?;
        let chosen = view.editor.chosen_row()?;
        let rows = &view.list_box.as_ref()?.rows;
        rows.iter().find(|r| r.row == chosen).map(|r| r.node)
    }

    /// What keeps the focus when `hit` is pressed in a list of suggestions: the text that it's for.
    pub(in crate::document) fn list_box_focus(&self, hit: NodeId) -> Option<NodeId> {
        self.list_box_of(hit).map(|(i, _)| self.code.list[i].node)
    }

    /// Presses `node` when it's something in a list of suggestions.
    pub(in crate::document) fn press_suggestion(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        let (i, shown) = self.list_box_of(node)?;
        let part = if node == shown.close {
            Part::Details
        } else {
            let row = shown.rows.iter().find(|r| r.node == node || r.button == node)?;
            if row.button == node {
                Part::Details
            } else {
                Part::Row(row.row)
            }
        };
        let command = match part {
            Part::Details => Command::ToggleSuggestionDetails,
            Part::Row(row) => {
                self.code.list[i].editor.choose_suggestion(row);
                Command::AcceptSelectedSuggestion
            }
        };
        Some(self.run_in_code(user, i, command))
    }
}

fn has_details(s: &Suggestion) -> bool {
    !s.detail.is_empty() || !s.documentation.is_empty()
}

/// What a reader says for a row.
fn spoken(s: &Suggestion, kind: &str, detailed: bool) -> String {
    let mut all = one_line(&s.label);
    for (before, more) in [(" ", &s.label_detail), (", ", &s.description)] {
        if !more.is_empty() {
            all += before;
            all += &one_line(more);
        }
    }
    all += ", ";
    all += kind;
    if detailed && has_details(s) {
        all += ", docs: ";
        all += &s.detail;
        all += &s.documentation;
    }
    all
}

/// The first line of a text that goes in a row.
fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or("").to_owned()
}

/// A text with its lines one after the other.
fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], "")
}

/// The color that a suggestion of one is, which it says somewhere: `#ff0080` or `rgb(255 0 128)`.
fn color_of(s: &Suggestion) -> Option<String> {
    let of = |text: &str| {
        let text = text.trim();
        let hex = text.strip_prefix('#').is_some_and(|digits| {
            matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit())
        });
        let plain = |c: char| c.is_ascii_alphanumeric() || " ,./%+-".contains(c);
        let called = ["rgb(", "rgba(", "hsl(", "hsla("]
            .iter()
            .find_map(|name| text.strip_prefix(name)?.strip_suffix(')'));
        (hex || called.is_some_and(|inside| inside.chars().all(plain))).then(|| text.to_owned())
    };
    [&s.label, &s.detail, &s.documentation]
        .into_iter()
        .find_map(|text| of(text))
}
