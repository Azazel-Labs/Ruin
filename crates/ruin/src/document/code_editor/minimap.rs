//! The minimap: the whole text drawn small at the editor's right edge, with the part of it that's on screen marked.

use super::*;
use crate::code::Severity;
use crate::code::minimap::{BAR, Ink, Layout, Picture, Scrolled, Size};
use crate::document::{KeyOutcome, User};
use crate::style::values::Color;

/// How long the mark is seen after the text was scrolled, in seconds.
const SEEN: f64 = 0.5;

/// Pulled along further than that beside it, in pixels, the mark goes back to where it was, as scrollbars do on Windows.
const BESIDE: f32 = 140.0;

/// Its boxes, and what those were last made for.
#[derive(Default)]
pub(super) struct Shown {
    /// What the page asks for, as it's written there, once that was read.
    asked: Option<String>,
    read: bool,
    off: bool,
    /// How large it is, and where. `None` without one.
    place: Option<Spot>,
    boxes: Option<Boxes>,
    layout: Layout,
    of: Of,
    /// Where the text was scrolled to, and until when the mark is seen for that.
    scrolled: Option<f32>,
    seen: f64,
    pull: Option<Pull>,
}

/// How large it is, and how far from the editor's left side.
#[derive(Clone, Copy, PartialEq)]
struct Spot {
    size: Size,
    left: f32,
    /// How much of the editor it takes from there on, with the scrollbar that's over its other side.
    takes: f32,
}

/// The box for all of it, and the picture and the mark in it.
#[derive(Clone)]
struct Boxes {
    all: NodeId,
    picture: NodeId,
    mark: NodeId,
    /// What has the color of each kind of problem.
    wrong: [NodeId; 3],
    /// The address its picture has.
    source: String,
}

/// What the picture looks as it does for.
#[derive(Default, PartialEq)]
struct Of {
    version: u64,
    /// The lines in it, which are not each after the other where some are folded.
    lines: Vec<usize>,
    size: Option<Size>,
    tab: usize,
    /// Every line in it has its colors.
    colored: bool,
    inks: Option<Inks>,
    selected: Vec<Range<Place>>,
    /// What was found and what's wrong, each after what it's over.
    marks: Vec<(Kind, Range<Place>)>,
}

/// What's marked, each of which is over those before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Info,
    Found,
    Warning,
    Error,
}

/// The colors that the page's style sheets give it.
#[derive(Clone, Copy, PartialEq)]
struct Inks {
    text: [u8; 4],
    selected: [u8; 4],
    /// Of each [`Kind`].
    marks: [[u8; 4]; 4],
    ink: Ink,
}

/// Someone scrolls with it.
#[derive(Clone, Copy)]
struct Pull {
    user: User,
    by: By,
}

#[derive(Clone, Copy)]
enum By {
    /// They have hold of the mark: where the pointer was on it, and what was on screen.
    Mark { from: (f32, f32), layout: Layout, top: f32 },
    /// The mark's middle is under their finger.
    Finger,
}

impl Shown {
    /// How much of the editor's right side it takes.
    pub(super) fn takes(&self) -> f32 {
        self.place.map_or(0.0, |place| place.takes)
    }

    /// Its text looks different now.
    pub(super) fn forget(&mut self) {
        self.of = Of::default();
    }

    /// The address its picture has, once it has one.
    pub(super) fn source(&self) -> Option<&str> {
        self.boxes.as_ref().map(|boxes| boxes.source.as_str())
    }

    pub(super) fn let_go(&mut self) {
        self.pull = None;
    }
}

fn bytes(color: Color) -> [u8; 4] {
    [color.r, color.g, color.b, color.a].map(|part| (part * 255.0).round() as u8)
}

/// How light a color looks, from 0 to 1.
fn light(color: Color) -> f32 {
    let linear = |part: f32| {
        if part <= 0.03928 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// Those of `all`, which are in order, that are on a line from `first` to `last`.
fn within(all: &[Range<Place>], first: usize, last: usize) -> &[Range<Place>] {
    let from = all.partition_point(|range| range.end.line < first);
    let to = all.partition_point(|range| range.start.line <= last).max(from);
    &all[from..to]
}

/// Marks what's selected, what was found and what's wrong, as VS Code does: first the whole of each line that has some, once, and then the
/// letters. The line that a selection ends on has those alone.
fn mark(picture: &mut Picture, editor: &Editor, of: &Of, inks: Inks) {
    let rows_of = |range: &Range<Place>| {
        let from = of.lines.partition_point(|&line| line < range.start.line);
        from..of.lines.partition_point(|&line| line <= range.end.line)
    };
    let mut marked = vec![false; of.lines.len()];
    for range in &of.selected {
        for row in rows_of(range) {
            if of.lines[row] != range.end.line && !marked[row] {
                picture.mark_line(row, inks.selected);
            }
            marked[row] = true;
        }
    }
    for (kind, range) in of.marks.iter().rev() {
        for row in rows_of(range) {
            if !std::mem::replace(&mut marked[row], true) {
                picture.mark_line(row, inks.marks[*kind as usize]);
            }
        }
    }
    let selected = of.selected.iter().map(|range| (range, inks.selected));
    let others = (of.marks.iter()).map(|(kind, range)| (range, inks.marks[*kind as usize]));
    for (range, color) in selected.chain(others) {
        for row in rows_of(range) {
            let line = of.lines[row];
            let text = editor.text().line(line);
            let start = if line == range.start.line { range.start.at } else { 0 };
            let end = if line == range.end.line {
                range.end.at
            } else {
                text.len()
            };
            picture.mark(row, text, (start, end), color);
        }
    }
}

impl Document {
    /// Takes in whether there's a minimap, when the page asks for something else than before.
    fn sync_code_minimap_wanted(&mut self, view: &mut View) {
        let asked = self.attr(view.node, "minimap");
        if view.minimap.read && asked == view.minimap.asked.as_deref() {
            return;
        }
        let asked = asked.map(str::to_owned);
        view.minimap.off = match asked.as_deref().map(str::trim) {
            None | Some("" | "on") => false,
            Some("off") => true,
            Some(other) => {
                self.warn_of_code(
                    view.node,
                    "code-minimap",
                    format!("`minimap` is `{other}`, which it can't be"),
                    "it's `on`, as it is without one, or `off`".to_owned(),
                );
                false
            }
        };
        view.minimap.asked = asked;
        view.minimap.read = true;
    }

    /// Finds how large the minimap is, and where: the text has what it leaves.
    pub(super) fn sync_code_minimap_place(&mut self, view: &mut View) {
        self.sync_code_minimap_wanted(view);
        // Without a layout it's where it was, until there is one again.
        if view.minimap.off {
            view.minimap.place = None;
        } else if let Some(place) = self.code_minimap_place(view) {
            view.minimap.place = Some(place).filter(|place| place.size.pixels.0 > 0 && place.size.pixels.1 > 0);
        }
    }

    fn code_minimap_place(&self, view: &View) -> Option<Spot> {
        let (wide, tall) = self.code_view(view)?;
        let (frame, _) = self.current.as_ref()?;
        let gutter = frame.layout.box_of(view.boxes.gutter)?.rect.w;
        let all = frame.layout.box_of(view.boxes.scroll)?.padding_box().w;
        let letter = rows::letter_width(view.editor.text().line_count(), gutter);
        let ratio = f64::from(self.media_resolution().value());
        let ratio = if ratio.is_finite() && ratio > 0.0 { ratio } else { 1.0 };
        let size = Size::of(f64::from(all - gutter), f64::from(tall), f64::from(letter), ratio);
        // The bar is beside the text where it takes room of its own, and else over this.
        let right = f64::from(wide.min(all - BAR as f32));
        // At one of the screen's own pixels, as its picture has them.
        let left = (((right - size.wide) * ratio).round() / ratio).max(0.0) as f32;
        Some(Spot {
            size,
            left,
            takes: (wide - left).max(0.0),
        })
    }

    /// Shows the minimap where the editor is scrolled to now. Says whether that changed anything.
    pub(super) fn sync_code_minimap(&mut self, view: &mut View) -> bool {
        let Some(place) = view.minimap.place else {
            let Some(boxes) = view.minimap.boxes.take() else {
                return false;
            };
            self.remove_image(&boxes.source);
            view.minimap.forget();
            view.minimap.let_go();
            return self.remove(boxes.all).is_ok();
        };
        let Some(((_, tall), range)) = self.code_view(view).zip(self.scroll_range(view.boxes.scroll)) else {
            return false;
        };
        let (x, y) = self.media.scroll_offset(view.boxes.scroll);
        let at = Scrolled {
            top: f64::from(y),
            tall: f64::from(tall),
            all: f64::from(tall + range.1),
            line: f64::from(view.height),
            lines: view.editor.rows(),
        };
        let size = place.size;
        let layout = Layout::of(&size, &at, &view.minimap.layout);
        view.minimap.layout = layout;
        let boxes = self.code_minimap_boxes(view);
        let wide = size.pixels.0 as f64 / size.ratio;
        let high = size.pixels.1 as f64 / size.ratio;
        let style = format!("width: {}px; height: {tall}px", place.takes);
        let mut changed = self.set_attr(boxes.all, "style", Some(&style)).changed();
        changed |= self.set_translate(boxes.all, Some((x + place.left, y))).changed();
        changed |= self.set_class(boxes.all, "behind", x + 0.5 < range.0).changed();
        changed |= self.draw_code_minimap(view, size, &boxes);
        let style = format!(
            "width: {wide}px; height: {high}px; background-image: url({})",
            boxes.source
        );
        if view.minimap.of.size.is_some() {
            changed |= self.set_attr(boxes.picture, "style", Some(&style)).changed();
        }
        changed | self.place_code_minimap_mark(view, y, (boxes.mark, size.wide))
    }

    fn code_minimap_boxes(&mut self, view: &mut View) -> Boxes {
        if let Some(boxes) = &view.minimap.boxes {
            return boxes.clone();
        }
        let all = self.append_element(view.boxes.space, "ruin-code-minimap");
        self.set_attr(all, "aria-hidden", Some("true"));
        let picture = self.append_element(all, "ruin-code-minimap-picture");
        let mark = self.append_element(all, "ruin-code-minimap-mark");
        let wrong =
            ["info", "warning", "error"].map(|kind| self.append_element(all, &format!("ruin-code-minimap-{kind}")));
        self.code.pictures += 1;
        let source = format!("ruin-code-minimap:{}", self.code.pictures);
        let boxes = Boxes {
            all,
            picture,
            mark,
            wrong,
            source,
        };
        view.minimap.boxes.insert(boxes).clone()
    }

    /// The mark of what's on screen: where that is, and whether it's seen.
    fn place_code_minimap_mark(&mut self, view: &mut View, y: f32, (node, wide): (NodeId, f64)) -> bool {
        let map = &mut view.minimap;
        let time = self.media.time;
        if map.scrolled.replace(y).is_some_and(|before| before != y) {
            map.seen = time + SEEN;
        }
        let seen = time < map.seen;
        if seen {
            self.wake_at(map.seen);
        }
        let mark = map.layout.mark;
        let mut changed = self.set_class(node, "on", mark.is_some()).changed();
        changed |= self.set_class(node, "seen", seen).changed();
        changed |= self.set_class(node, "active", map.pull.is_some()).changed();
        if let Some((down, tall)) = mark {
            changed |= self.set_translate(node, Some((0.0, down as f32))).changed();
            let style = format!("width: {wide}px; height: {tall}px");
            changed |= self.set_attr(node, "style", Some(&style)).changed();
        }
        changed
    }

    /// What the page's style sheets have it drawn with. The boxes in it have no text of their own, so that the color of each
    /// is for something else: the selection, how much the letters are seen, and what was found.
    fn code_minimap_inks(&self, view: &View, boxes: &Boxes) -> Option<Inks> {
        let (frame, _) = self.current.as_ref()?;
        let color = |node| frame.styles.get(node).map(|style| style.color);
        let editor = frame.styles.get(view.node)?;
        let behind = editor.background_color.resolve(editor.color);
        // Nothing of its own is behind it: that's likely the other way around than its text.
        let is_light = if behind.a > 0.5 {
            light(behind) >= 0.5
        } else {
            light(editor.color) < 0.5
        };
        Some(Inks {
            text: bytes(editor.color),
            selected: bytes(color(boxes.all)?),
            marks: {
                let [info, warning, error] = boxes.wrong;
                [
                    bytes(color(info)?),
                    bytes(color(boxes.mark)?),
                    bytes(color(warning)?),
                    bytes(color(error)?),
                ]
            },
            ink: Ink {
                light: is_light,
                opacity: color(boxes.picture)?.a,
            },
        })
    }

    /// Draws its picture when that would be another one than it was.
    fn draw_code_minimap(&mut self, view: &mut View, size: Size, boxes: &Boxes) -> bool {
        // They have their colors in the next pass.
        let Some(inks) = self.code_minimap_inks(view, boxes) else {
            return true;
        };
        let layout = view.minimap.layout;
        let lines: Vec<usize> = (layout.first..layout.end)
            .map(|row| view.editor.line_on_row(row))
            .collect();
        let (first, last) = (lines.first().map_or(0, |&l| l), lines.last().map_or(0, |&l| l));
        let colored = view.editor.color(last + 1, rows::MOST_COLORED);
        if !colored {
            self.wake_at(self.media.time);
        }
        let mut selected: Vec<Range<Place>> = (view.editor.selections().iter())
            .filter(|s| !s.is_empty())
            .map(Selection::range)
            .collect();
        selected.sort_by_key(|range| range.start);
        let mut marks: Vec<(Kind, Range<Place>)> = (view.editor.drawn_problems())
            .filter(|(_, range)| range.start.line <= last && first <= range.end.line)
            .filter_map(|(problem, range)| {
                let kind = match problem.severity {
                    Severity::Error => Kind::Error,
                    Severity::Warning => Kind::Warning,
                    Severity::Info => Kind::Info,
                    Severity::Hint => return None,
                };
                Some((kind, range.clone()))
            })
            .collect();
        if view.editor.is_finding() {
            let found = within(view.editor.matches(), first, last);
            marks.extend(found.iter().map(|range| (Kind::Found, range.clone())));
        }
        marks.sort_by_key(|(kind, _)| *kind);
        let of = Of {
            version: view.editor.version(),
            lines,
            size: Some(size),
            tab: view.editor.tabs().width,
            colored,
            inks: Some(inks),
            selected: within(&selected, first, last).to_vec(),
            marks,
        };
        if of == view.minimap.of {
            return false;
        }
        profiling::scope!("ruin code minimap");
        let picture = self.code_minimap_picture(view, &of, size, inks);
        view.minimap.of = of;
        let (wide, tall) = (size.pixels.0 as u32, size.pixels.1 as u32);
        match image::Image::from_premultiplied_rgba8(wide, tall, picture.pixels) {
            Ok(image) => self.set_image(&boxes.source, Arc::new(image)).changed(),
            // It's larger than any picture can be.
            Err(_) => false,
        }
    }

    fn code_minimap_picture(&self, view: &mut View, of: &Of, size: Size, inks: Inks) -> Picture {
        let extensions = self.code.extensions.clone();
        let theme = view.theme.as_deref().and_then(|name| extensions.theme(name));
        let mut picture = Picture::new(size, of.tab);
        let View { editor, looks, .. } = view;
        for (row, &line) in of.lines.iter().enumerate() {
            let text = editor.text().line(line);
            let pieces = rows::pieces(text, editor, line, |scopes| match (theme, editor.highlighter()) {
                (Some(theme), Some(highlighter)) => looks.of(theme, highlighter, scopes),
                _ => 0,
            });
            let colors = pieces.iter();
            let colors = colors.map(|&(end, look)| (end, looks.color(look).unwrap_or(inks.text)));
            picture.line(row, text, colors, inks.ink);
        }
        mark(&mut picture, editor, of, inks);
        picture
    }

    /// A press on the minimap goes to the line there, and one on the mark takes hold of it. `None` when it isn't on either.
    pub(super) fn press_code_minimap(
        &mut self,
        user: User,
        i: usize,
        target: NodeId,
        at: (f32, f32),
    ) -> Option<KeyOutcome> {
        let view = &self.code.list[i];
        let (boxes, place) = (view.minimap.boxes.as_ref()?, view.minimap.place?);
        if !self.tree.is_inside(target, boxes.all) {
            return None;
        }
        let (_, down) = self.point_in(boxes.all, at.0, at.1)?;
        let (_, tall) = self.code_view(view)?;
        let scroll = view.boxes.scroll;
        let (x, top) = self.media.scroll_offset(scroll);
        let layout = view.minimap.layout;
        let out = KeyOutcome::Caret(view.node);
        if target == boxes.mark {
            let by = By::Mark { from: at, layout, top };
            self.code.list[i].minimap.pull = Some(Pull { user, by });
            return Some(out);
        }
        let row = layout.line_at(&place.size, f64::from(down));
        let middle = (row as f32 + 0.5) * view.height;
        self.scroll_set(scroll, (x, (middle - tall / 2.0).max(0.0)));
        Some(out)
    }

    /// A finger on the minimap scrolls to there, and wherever it goes until it's lifted, rather than the text by how far it
    /// goes. That's its editor; `None` when it isn't on one.
    pub(in crate::document) fn touch_code_minimap(
        &mut self,
        user: User,
        target: Option<NodeId>,
        at: (f32, f32),
    ) -> Option<NodeId> {
        let i = self.code_at(target)?;
        let view = &mut self.code.list[i];
        if !self.tree.is_inside(target?, view.minimap.boxes.as_ref()?.all) {
            return None;
        }
        view.minimap.pull = Some(Pull { user, by: By::Finger });
        let node = view.node;
        self.pull_code_minimap(user, i, at);
        Some(node)
    }

    /// Scrolls with what `user` has hold of in the minimap. `None` when that's not what they're doing.
    pub(super) fn pull_code_minimap(&mut self, user: User, i: usize, at: (f32, f32)) -> Option<KeyOutcome> {
        let view = &self.code.list[i];
        let pull = view.minimap.pull.filter(|pull| pull.user == user)?;
        let (node, scroll) = (view.node, view.boxes.scroll);
        let boxes = view.minimap.boxes.as_ref()?;
        // As far as it is on the page that the editor is laid out in, which may be drawn larger.
        let to = self.point_in(boxes.all, at.0, at.1)?;
        let y = match pull.by {
            By::Finger => view.minimap.layout.centered(f64::from(to.1)) as f32,
            By::Mark { from, layout, top } => {
                let from = self.point_in(boxes.all, from.0, from.1)?;
                let (across, down) = (to.0 - from.0, to.1 - from.1);
                if down == 0.0 || (cfg!(windows) && across.abs() > BESIDE) {
                    top
                } else {
                    layout.pulled(f64::from(down)) as f32
                }
            }
        };
        let x = self.media.scroll_offset(scroll).0;
        self.scroll_set(scroll, (x, y.max(0.0)));
        Some(KeyOutcome::Caret(node))
    }
}
