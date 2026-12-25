//! What `<input type="date">` and its kin, and `<input type="color">`, open to choose a value from: a calendar, or
//! sliders for a color's hue, saturation and value. Each is a `ruin-picker` in the input, shown as a popover, so it's
//! drawn over the page, and Escape or a press outside closes it.
//!
//! A calendar is a `ruin-calendar-head` (two `ruin-calendar-step`s around a `ruin-calendar-title`) over
//! `ruin-calendar-days`: seven `ruin-weekday`s, and a `ruin-day` for each day of six weeks. A month's input has its
//! twelve months there instead. The arrow keys move through the days and on to the next month, Page Up and Page Down
//! move by a month, and Enter or Space chooses.
//!
//! A color's has three `ruin-slider`s and a `ruin-field` with its hex code.
//!
//! It opens from the `ruin-picker-icon` in the field, with Alt and Down, from code ([`Document::show_picker`]), or for a
//! user who types on Ruin's own keyboard, where that would have opened.

pub(crate) mod color;

use crate::dom::{ElementState, NodeId, NodeKind, Span};
use crate::layout::Rect;
use crate::style::selector::dates::{DateKind, civil, days, month_length};

use crate::document::controls::Kind;
use crate::document::focus::{FocusFrom, Key, KeyOutcome};
use crate::document::{Document, User};

/// What a calendar calls its months and days, and the day its weeks start on: English, and Sunday, until the app says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarNames {
    /// January first.
    pub months: [String; 12],
    /// Short, Sunday first.
    pub weekdays: [String; 7],
    /// The first of a week: 0 for Sunday, 1 for Monday.
    pub first_day: u8,
}

impl Default for CalendarNames {
    fn default() -> CalendarNames {
        CalendarNames {
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(String::from),
            weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(String::from),
            first_day: 0,
        }
    }
}

/// A box of a calendar's: a day or a month, and the text node it's written in.
#[derive(Clone, Copy, Debug)]
struct Cell {
    node: NodeId,
    text: NodeId,
}

#[derive(Debug)]
struct Calendar {
    kind: DateKind,
    title: NodeId,
    steps: [NodeId; 2],
    cells: Vec<Cell>,
    /// The first cell's day, from 1970, or month, from January 1970.
    first: i64,
    /// What the keys are on: a day or a month.
    active: i64,
}

#[derive(Debug)]
struct Colors {
    /// Hue, saturation and value.
    sliders: [NodeId; 3],
    hex: NodeId,
    hsv: [f32; 3],
}

#[derive(Debug)]
enum Shape {
    Calendar(Calendar),
    Colors(Colors),
}

/// An input's `ruin-picker`, kept in it once it has been opened.
#[derive(Debug)]
struct Panel {
    input: NodeId,
    node: NodeId,
    shape: Shape,
}

/// The document's calendars and color pickers.
#[derive(Debug, Default)]
pub(crate) struct Pickers {
    list: Vec<Panel>,
    names: CalendarNames,
    /// The day it is, from 1970, when the app has said.
    today: Option<i64>,
}

impl Pickers {
    /// The input that `node`, an open popover, is the picker of.
    pub(crate) fn owner(&self, node: NodeId) -> Option<NodeId> {
        self.list.iter().find(|p| p.node == node).map(|p| p.input)
    }
}

impl Document {
    /// Sets what calendars call their months and days, and the day their weeks start on.
    pub fn set_calendar_names(&mut self, names: CalendarNames) {
        self.pickers.names = names;
        for i in 0..self.pickers.list.len() {
            self.fill_calendar(i);
        }
    }

    /// Says what day it is, as `2026-12-25`: the one a calendar opens at when its field is empty, and marks (`.today`).
    /// Without it that's the system's clock's, by UTC, or on the web, 1 January 2026. Returns whether it's a date.
    pub fn set_today(&mut self, date: &str) -> bool {
        let day = DateKind::Date.number(date).map(|s| (s / 86_400.0) as i64);
        if day.is_some() {
            self.pickers.today = day;
        }
        day.is_some()
    }

    fn today(&self) -> i64 {
        #[cfg(not(target_arch = "wasm32"))]
        let clock = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| (d.as_secs() / 86_400) as i64);
        #[cfg(target_arch = "wasm32")]
        let clock = days((2026, 1, 1));
        self.pickers.today.unwrap_or(clock)
    }

    /// Opens what form control `node` has to choose its value from, for `user`, as HTML's `showPicker()` does: a
    /// calendar, a color's sliders, or a select's list. Returns whether it opened: not when it's disabled or `readonly`,
    /// is open, or has none (a `time` has none).
    pub fn show_picker(&mut self, user: User, node: NodeId) -> bool {
        if self.is_disabled(node) || self.attr(node, "readonly").is_some() {
            return false;
        }
        if self.select_shape(node).is_some() {
            return self.is_open(node) == Some(false) && self.closed_drop_down(node) && {
                self.activate(user, node);
                true
            };
        }
        let Some(i) = self.panel_for(node) else { return false };
        let panel = self.pickers.list[i].node;
        if self.is_popover_open(panel) {
            return false;
        }
        self.read_panel(i);
        if !self.show_popover(user, panel, Some(node)) {
            return false;
        }
        self.set_state(node, ElementState::OPEN, true);
        // Placed by the update once it's laid out; until then, out of sight.
        self.set_translate(panel, Some((-1e5, -1e5)));
        true
    }

    /// The picker of input `node`, made if it needs one and has none yet.
    fn panel_for(&mut self, node: NodeId) -> Option<usize> {
        if let Some(i) = self.pickers.list.iter().position(|p| p.input == node) {
            return Some(i);
        }
        let kind = self.calendar_kind(node);
        if kind.is_none() && !self.is_color(node) {
            return None;
        }
        let class = if kind.is_some() { "calendar" } else { "colors" };
        let attrs = [("popover", ""), ("class", class), ("tabindex", "-1"), ("navscope", "")];
        let panel = self.build_element("ruin-picker", &attrs);
        let shape = match kind {
            Some(kind) => Shape::Calendar(self.make_calendar(panel, kind)),
            None => Shape::Colors(self.make_colors(panel)),
        };
        self.tree.append(node, panel);
        self.added(node, panel, false);
        self.pickers.list.push(Panel {
            input: node,
            node: panel,
            shape,
        });
        Some(self.pickers.list.len() - 1)
    }

    /// The kind of date input `node` is, when it's one a calendar chooses for.
    pub(crate) fn calendar_kind(&self, node: NodeId) -> Option<DateKind> {
        if !self.is_text_field(node) || self.tag_name(node) != Some("input") {
            return None;
        }
        DateKind::of(self.attr(node, "type")?).filter(|&k| k != DateKind::Time)
    }

    fn make_calendar(&mut self, panel: NodeId, kind: DateKind) -> Calendar {
        let head = self.new_element(panel, "ruin-calendar-head", &[]);
        let step = |doc: &mut Document, by, name| {
            let attrs = [
                ("data-by", by),
                ("tabindex", "0"),
                ("role", "button"),
                ("aria-label", name),
            ];
            doc.new_element(head, "ruin-calendar-step", &attrs)
        };
        let back = step(self, "-1", "Previous");
        let title = self.new_element(head, "ruin-calendar-title", &[]);
        let title = self.empty_text(title);
        let on = step(self, "1", "Next");
        let months = kind == DateKind::Month;
        let class = if months { "months" } else { "days" };
        let grid = self.new_element(panel, "ruin-calendar-days", &[("class", class)]);
        if !months {
            for _ in 0..7 {
                let day = self.new_element(grid, "ruin-weekday", &[]);
                self.empty_text(day);
            }
        }
        let cells = (0..if months { 12 } else { 42 })
            .map(|_| {
                let node = self.new_element(grid, "ruin-day", &[("tabindex", "-1"), ("role", "button")]);
                Cell {
                    node,
                    text: self.empty_text(node),
                }
            })
            .collect();
        Calendar {
            kind,
            title,
            steps: [back, on],
            cells,
            first: 0,
            active: 0,
        }
    }

    fn make_colors(&mut self, panel: NodeId) -> Colors {
        let sliders = [
            ("hue", "360", "Hue"),
            ("saturation", "100", "Saturation"),
            ("value", "100", "Brightness"),
        ];
        let sliders = sliders.map(|(class, max, name)| {
            let attrs = [
                ("class", class),
                ("max", max),
                ("tabindex", "0"),
                ("aria-label", name),
                ("role", "slider"),
            ];
            let slider = self.new_element(panel, "ruin-slider", &attrs);
            self.make_control(slider, Kind::Range);
            slider
        });
        self.set_attr(sliders[0], "autofocus", Some(""));
        let attrs = [
            ("maxlength", "7"),
            ("tabindex", "0"),
            ("aria-label", "Hex code"),
            ("role", "textbox"),
        ];
        let hex = self.new_element(panel, "ruin-field", &attrs);
        self.make_text_field(hex);
        Colors {
            sliders,
            hex,
            hsv: [0.0; 3],
        }
    }

    fn empty_text(&mut self, parent: NodeId) -> NodeId {
        let text = self.tree.create(NodeKind::Text("".into()), Span::default());
        self.tree.append(parent, text);
        text
    }

    /// Takes input `i`'s value into its picker, as it opens.
    fn read_panel(&mut self, i: usize) {
        let input = self.pickers.list[i].input;
        let value = self.value(input).unwrap_or("").to_owned();
        if let Shape::Colors(c) = &self.pickers.list[i].shape {
            let hsv = c.hsv;
            let rgb = color::parse_hex(&value).map_or([0.0; 3], |[r, g, b, _]| [r, g, b]);
            self.show_color(i, color::hsv_kept(rgb, hsv), None);
            return;
        }
        let Shape::Calendar(c) = &mut self.pickers.list[i].shape else {
            return;
        };
        let kind = c.kind;
        let place = |v: f64| match kind {
            DateKind::Month => v as i64,
            _ => (v / 86_400.0).floor() as i64,
        };
        let bound = |name: &str| self.attr(input, name).and_then(|v| kind.number(v.trim())).map(place);
        let now = match kind {
            DateKind::Month => {
                let (y, m, _) = civil(self.today());
                (y - 1970) * 12 + m - 1
            }
            _ => self.today(),
        };
        let nearest = now
            .max(bound("min").unwrap_or(now))
            .min(bound("max").unwrap_or(i64::MAX));
        let active = kind.number(&value).map_or(nearest, place);
        let Shape::Calendar(c) = &mut self.pickers.list[i].shape else {
            return;
        };
        c.active = active;
        self.fill_calendar(i);
    }

    /// Writes calendar `i`'s page: the month its active day is in, or the year its active month is.
    fn fill_calendar(&mut self, i: usize) {
        let Shape::Calendar(c) = &self.pickers.list[i].shape else {
            return;
        };
        let (kind, active, title) = (c.kind, c.active, c.title);
        let input = self.pickers.list[i].input;
        let cells = c.cells.clone();
        let names = self.pickers.names.clone();
        let today = self.today();
        let chosen = self.value(input).and_then(|v| kind.number(v));
        let (first, heading, shown) = if kind == DateKind::Month {
            let year = active.div_euclid(12);
            (year * 12, format!("{}", year + 1970), 0..i64::MAX)
        } else {
            let (y, m, d) = civil(active);
            let start = active - d + 1;
            // 1970 began on a Thursday.
            let first = start - (start + 4 - i64::from(names.first_day % 7)).rem_euclid(7);
            let heading = format!("{} {y}", names.months[m as usize - 1]);
            (first, heading, start..start + month_length(y, m))
        };
        self.set_text(title, &heading);
        if kind != DateKind::Month
            && let Some(grid) = self.tree.node(cells[0].node).parent()
        {
            let headings: Vec<NodeId> = self.tree.children(grid).take(7).collect();
            for (k, h) in headings.into_iter().enumerate() {
                self.set_text(h, &names.weekdays[(k + usize::from(names.first_day)) % 7]);
            }
        }
        for (k, cell) in cells.into_iter().enumerate() {
            let at = first + k as i64;
            let (label, now, full) = if kind == DateKind::Month {
                let (y, m, _) = civil(today);
                let name = &names.months[k];
                let short: String = name.chars().take(3).collect();
                (short, at == (y - 1970) * 12 + m - 1, format!("{name} {heading}"))
            } else {
                let (y, m, d) = civil(at);
                let full = format!("{d} {} {y}", names.months[m as usize - 1]);
                (d.to_string(), at == today, full)
            };
            self.set_text(cell.text, &label);
            self.set_attr(cell.node, "aria-label", Some(&full));
            self.set_class(cell.node, "out", !shown.contains(&at) && kind != DateKind::Month);
            self.set_class(cell.node, "today", now);
            let ok = self.may_choose(input, kind, at);
            self.set_class(cell.node, "off", !ok);
            self.set_attr(cell.node, "aria-disabled", (!ok).then_some("true"));
            let on = chosen.is_some_and(|c| match kind {
                DateKind::Month => c as i64 == at,
                DateKind::Week => ((c / 86_400.0) as i64..(c / 86_400.0) as i64 + 7).contains(&at),
                _ => (c / 86_400.0).floor() as i64 == at,
            });
            self.set_state(cell.node, ElementState::CHECKED, on);
            let active = at == active;
            self.set_attr(cell.node, "tabindex", Some(if active { "0" } else { "-1" }));
            self.set_attr(cell.node, "autofocus", active.then_some(""));
        }
        if let Shape::Calendar(c) = &mut self.pickers.list[i].shape {
            c.first = first;
        }
    }

    /// The value of input `input` that choosing day or month `at` gives it.
    fn chosen_value(&self, input: NodeId, kind: DateKind, at: i64) -> String {
        if kind == DateKind::Month {
            return format!("{:04}-{:02}", at.div_euclid(12) + 1970, at.rem_euclid(12) + 1);
        }
        let (y, m, d) = civil(at);
        match kind {
            DateKind::Week => {
                // The week's Thursday says whose year it is in.
                let thursday = at - (at + 3).rem_euclid(7) + 3;
                let (year, ..) = civil(thursday);
                let week = (thursday - days((year, 1, 1))) / 7 + 1;
                format!("{year:04}-W{week:02}")
            }
            DateKind::DateTime => {
                let time = self.value(input).and_then(|v| v.split_once(['T', ' ']));
                let time = time.map(|(_, t)| t).filter(|t| DateKind::Time.number(t).is_some());
                format!("{y:04}-{m:02}-{d:02}T{}", time.unwrap_or("00:00"))
            }
            _ => format!("{y:04}-{m:02}-{d:02}"),
        }
    }

    /// Whether input `input` takes day or month `at`, by its `min`, `max` and `step`.
    fn may_choose(&self, input: NodeId, kind: DateKind, at: i64) -> bool {
        let value = self.chosen_value(input, kind, at);
        match kind {
            // Its time is still to be typed: any of the day's will do.
            DateKind::DateTime => {
                let day = |name| self.attr(input, name).and_then(|v| kind.number(v.trim()));
                let start = at as f64 * 86_400.0;
                day("min").is_none_or(|m| m < start + 86_400.0) && day("max").is_none_or(|m| m >= start)
            }
            _ => self.date_problem(input, kind, &value).is_none(),
        }
    }

    /// Moves calendar `i`'s keys to day or month `at`, turning its page when that's on another, with `user`'s focus.
    fn go_to(&mut self, user: User, i: usize, at: i64) {
        let Shape::Calendar(c) = &mut self.pickers.list[i].shape else {
            return;
        };
        // Within the years a value can be written in.
        let most = match c.kind {
            DateKind::Month => (days_to_months(1), days_to_months(9999) + 11),
            _ => (days((1, 1, 1)), days((9999, 12, 31))),
        };
        c.active = at.clamp(most.0, most.1);
        self.fill_calendar(i);
        let Shape::Calendar(c) = &self.pickers.list[i].shape else {
            return;
        };
        let cell = usize::try_from(c.active - c.first).ok().and_then(|k| c.cells.get(k));
        if let Some(node) = cell.map(|c| c.node) {
            self.focus(user, Some(node), FocusFrom::Keyboard);
        }
    }

    /// The page `by` pages from calendar `i`'s: its active day or month moved that far.
    fn turned(&self, i: usize, by: i64) -> i64 {
        let Shape::Calendar(c) = &self.pickers.list[i].shape else {
            return 0;
        };
        if c.kind == DateKind::Month {
            return c.active + 12 * by;
        }
        let (y, m, d) = civil(c.active);
        let month = y * 12 + m - 1 + by;
        let (y, m) = (month.div_euclid(12), month.rem_euclid(12) + 1);
        days((y, m, d.min(month_length(y, m))))
    }

    /// The picker `node` is in, or is.
    fn panel_at(&self, node: NodeId) -> Option<usize> {
        if self.pickers.list.is_empty() {
            return None;
        }
        std::iter::once(node)
            .chain(self.tree.ancestors(node))
            .find_map(|n| self.pickers.list.iter().position(|p| p.node == n))
    }

    /// The open picker of input `node`, which a press on the input leaves for it to close.
    pub(crate) fn open_panel_of(&self, node: NodeId) -> Option<NodeId> {
        let p = self.pickers.list.iter().find(|p| p.input == node)?;
        self.is_popover_open(p.node).then_some(p.node)
    }

    /// Chooses day or month `at` of calendar `i`: the input has its value, and the calendar closes.
    fn choose_day(&mut self, user: User, i: usize, at: i64) -> KeyOutcome {
        let Shape::Calendar(c) = &self.pickers.list[i].shape else {
            return KeyOutcome::Pressed;
        };
        let (kind, input, panel) = (c.kind, self.pickers.list[i].input, self.pickers.list[i].node);
        if !self.may_choose(input, kind, at) {
            return KeyOutcome::Pressed;
        }
        let value = self.chosen_value(input, kind, at);
        let changed = self.set_value(input, &value);
        self.hide_popover(user, panel);
        if !changed {
            return KeyOutcome::Pressed;
        }
        self.typed_by_user(input);
        KeyOutcome::Edited(input)
    }

    /// What `user` activating `node` does when it's an input's icon or in a picker. `None` when it's neither.
    pub(crate) fn activate_picker(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        if self.tag_name(node) == Some("ruin-picker-icon") {
            let input = self.tree.node(node).parent()?;
            return Some(self.toggle_picker(user, input));
        }
        let i = self.panel_at(node)?;
        if let Shape::Calendar(c) = &self.pickers.list[i].shape {
            if let Some(k) = c.cells.iter().position(|c| c.node == node) {
                let at = c.first + k as i64;
                return Some(self.choose_day(user, i, at));
            }
            if let Some(k) = c.steps.iter().position(|&s| s == node) {
                let to = self.turned(i, if k == 0 { -1 } else { 1 });
                let Shape::Calendar(c) = &mut self.pickers.list[i].shape else {
                    return None;
                };
                c.active = to;
                self.fill_calendar(i);
                return Some(KeyOutcome::Pressed);
            }
        }
        // On to its day; the picker itself takes what's left, so the input isn't activated by it.
        (self.pickers.list[i].node == node).then_some(KeyOutcome::Pressed)
    }

    /// Opens input `node`'s picker, or closes it.
    pub(crate) fn toggle_picker(&mut self, user: User, node: NodeId) -> KeyOutcome {
        match self.open_panel_of(node) {
            Some(panel) => {
                self.hide_popover(user, panel);
            }
            None => {
                self.show_picker(user, node);
            }
        }
        KeyOutcome::Pressed
    }

    /// What a key of `user`'s does in a picker, or to open one. `None` when it isn't the picker's.
    pub(crate) fn picker_key(&mut self, user: User, key: Key) -> Option<KeyOutcome> {
        let focused = self.focused(user)?;
        if key == Key::Down && self.modifiers(user).alt && self.calendar_kind(focused).is_some() {
            return Some(self.toggle_picker(user, focused));
        }
        let i = self.panel_at(focused)?;
        let c = match &self.pickers.list[i].shape {
            Shape::Calendar(c) => c,
            Shape::Colors(c) => {
                // Left and Right move a slider; Up and Down go to the next.
                let all = [c.sliders[0], c.sliders[1], c.sliders[2], c.hex];
                let at = all.iter().position(|&n| n == focused)?;
                let to = match key {
                    Key::Up => at.checked_sub(1),
                    Key::Down => Some(at + 1).filter(|&t| t < all.len()),
                    _ => return None,
                };
                return Some(match to {
                    Some(t) if self.focus(user, Some(all[t]), FocusFrom::Keyboard) => KeyOutcome::Focused(all[t]),
                    _ => KeyOutcome::Pressed,
                });
            }
        };
        if matches!(key, Key::Enter | Key::Space) {
            return self.activate_picker(user, focused);
        }
        let on_day = c.cells.iter().any(|c| c.node == focused);
        let (active, row) = (c.active, if c.kind == DateKind::Month { 3 } else { 7 });
        let start = active - (active - c.first).rem_euclid(row);
        let to = match key {
            Key::PageUp => self.turned(i, -1),
            Key::PageDown => self.turned(i, 1),
            Key::Down if !on_day => active,
            _ if !on_day => return None,
            Key::Left => active - 1,
            Key::Right => active + 1,
            Key::Up => active - row,
            Key::Down => active + row,
            Key::Home => start,
            Key::End => start + row - 1,
            _ => return None,
        };
        self.go_to(user, i, to);
        self.focused(user).map(KeyOutcome::Focused)
    }

    /// What `out`, which `user`'s input did in a picker, is of the input it's in: a slider moved is the color
    /// changed. A color input activated opens its picker.
    pub(crate) fn of_picker(&mut self, user: User, out: KeyOutcome) -> KeyOutcome {
        if let KeyOutcome::Activated(n) = out
            && self.is_color(n)
        {
            return self.toggle_picker(user, n);
        }
        let (KeyOutcome::Edited(n) | KeyOutcome::Submitted(n)) = out else {
            return out;
        };
        let Some(i) = self.panel_at(n) else { return out };
        let Shape::Colors(c) = &self.pickers.list[i].shape else {
            return out;
        };
        let (sliders, hex, mut hsv) = (c.sliders, c.hex, c.hsv);
        let (input, panel) = (self.pickers.list[i].input, self.pickers.list[i].node);
        if matches!(out, KeyOutcome::Submitted(_)) {
            self.hide_popover(user, panel);
            return KeyOutcome::Pressed;
        }
        if n == hex {
            // Half typed, it isn't one yet.
            let Some([r, g, b, _]) = self
                .value(hex)
                .filter(|v| v.trim_start_matches('#').len() == 6)
                .and_then(color::parse_hex)
            else {
                return KeyOutcome::Pressed;
            };
            hsv = color::hsv_kept([r, g, b], hsv);
        } else {
            for (k, s) in sliders.into_iter().enumerate() {
                let (_, max, _, value) = self.range(s).unwrap_or((0.0, 1.0, 0.0, 0.0));
                hsv[k] = (value / max) as f32;
            }
        }
        self.show_color(i, hsv, Some(n));
        let changed = self.set_value(input, &hex_of(hsv));
        if changed {
            self.set_state(input, ElementState::USER_INTERACTED, true);
        }
        if changed {
            KeyOutcome::Edited(input)
        } else {
            KeyOutcome::Pressed
        }
    }

    /// Shows a color in picker `i`: its sliders where it is, but for `from`, which the user is moving.
    fn show_color(&mut self, i: usize, hsv: [f32; 3], from: Option<NodeId>) {
        let node = self.pickers.list[i].node;
        let Shape::Colors(c) = &mut self.pickers.list[i].shape else {
            return;
        };
        c.hsv = hsv;
        let (sliders, hex) = (c.sliders, c.hex);
        let [h, s, v] = hsv;
        for (slider, (share, max)) in sliders.into_iter().zip([(h, 360.0), (s, 100.0), (v, 100.0)]) {
            if Some(slider) != from {
                self.set_value(slider, &format!("{}", (share * max).round()));
            }
        }
        if Some(hex) != from {
            self.set_value(hex, &hex_of(hsv));
        }
        // What the sliders' tracks run between.
        let style = format!(
            "--ruin-gray: {}; --ruin-pure: {}; --ruin-bright: {}",
            hex_of([h, 0.0, v]),
            hex_of([h, 1.0, v]),
            hex_of([h, s, 1.0])
        );
        self.set_attr(node, "style", Some(&style));
    }

    /// Whether an open picker needs a place.
    pub(crate) fn any_panel_open(&self) -> bool {
        self.pickers.list.iter().any(|p| self.is_popover_open(p.node))
    }

    /// Places each open picker under its input, or over it when there's no room below. Returns whether one moved.
    pub(crate) fn place_panels(&mut self) -> bool {
        let mut moved = false;
        for i in 0..self.pickers.list.len() {
            let (input, panel) = (self.pickers.list[i].input, self.pickers.list[i].node);
            if !self.is_popover_open(panel) {
                continue;
            }
            let (Some(at), Some(drawn)) = (self.drawn_rect(input), self.drawn_rect(panel)) else {
                continue;
            };
            let (tx, ty) = self.translate(panel).unwrap_or((0.0, 0.0));
            let Some((x, y)) = self.beside(at, drawn) else { continue };
            let to = ((x - drawn.x + tx).round(), (y - drawn.y + ty).round());
            moved |= self.set_translate(panel, Some(to));
        }
        moved
    }

    /// Where a box of `size` goes by `at`: under it, or over it when there's no room below and there is above, in what
    /// the window shows of the page.
    fn beside(&self, at: Rect, size: Rect) -> Option<(f32, f32)> {
        let view = self.current().map(|f| f.viewport)?;
        let (sx, sy) = self.page_scroll;
        let x = at.x.min(sx + view.width - size.w).max(sx);
        let below = at.bottom();
        let y = if below + size.h > sy + view.height && at.y - size.h >= sy {
            at.y - size.h
        } else {
            below.min(sy + view.height - size.h).max(sy)
        };
        Some((x, y))
    }

    /// Lets go of the pickers whose inputs were removed from the tree, or are another kind now.
    pub(crate) fn forget_panels(&mut self) {
        let tree = &self.tree;
        self.pickers
            .list
            .retain(|p| tree.get(p.input).is_some() && tree.get(p.node).is_some());
    }
}

/// January of `year`, in months from January 1970.
fn days_to_months(year: i64) -> i64 {
    (year - 1970) * 12
}

/// A color as `<input type="color">` has it: `#rrggbb`.
fn hex_of(hsv: [f32; 3]) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let [r, g, b] = color::rgb_of(hsv).map(byte);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests;
