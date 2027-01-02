//! The app: the shelf, and the book that's open. It knows the page and nothing of the e-reader.

use ruin::text::FaceInfo;
use ruin::{Document, EventKind, MediaScreen, NodeId, UpdateRate};

use crate::books::BOOKS;

/// The sizes a book's letters may have, in CSS pixels.
const SIZES: [u32; 6] = [18, 20, 22, 25, 29, 34];
/// How far a finger goes, in CSS pixels, for it to be a swipe and not a tap.
const SWIPE: f32 = 50.0;

/// What a finger does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down(f32, f32),
    Move(f32, f32),
    Up(f32, f32),
}

/// A button of the e-reader's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Back,
    Forward,
    Home,
}

pub struct Reader {
    books: Vec<NodeId>,
    text: Option<NodeId>,
    /// The book that's open.
    open: Option<usize>,
    /// The place in [`SIZES`].
    size: usize,
    /// The first paragraph on the page each book was left at, and how much of the book was read, in percent.
    left: [(usize, u32); BOOKS.len()],
    page: usize,
    pages: usize,
    /// The paragraph to go to once the text is laid out.
    goto: Option<usize>,
    /// The text changed after the last layout, so where it is isn't known yet.
    stale: bool,
    menu: bool,
    /// Where the finger went down.
    down: Option<(f32, f32)>,
    done: bool,
}

pub fn page() -> Document {
    let mut doc = Document::from_html("page.html", include_str!("../page.html"));
    // The page's style can ask for these, with `@media (update: slow)` and `(monochrome)`.
    doc.set_media_screen(MediaScreen {
        update: UpdateRate::Slow,
        monochrome: 4,
        ..MediaScreen::default()
    });
    let serif = include_bytes!("../../../crates/ruin/fonts/STIXTwoMath.woff2");
    if !doc.add_font("Stix", serif.to_vec(), FaceInfo::default()) {
        eprintln!("can't read the books' font");
    }
    doc
}

impl Reader {
    /// Fills the shelf. `kept` is what [`Reader::kept`] said the last time.
    pub fn new(doc: &mut Document, kept: &str) -> Reader {
        doc.set_event_log(true);
        let mut reader = Reader {
            books: Vec::new(),
            text: doc.element_by_id("text"),
            open: None,
            size: 2,
            left: [(0, 0); BOOKS.len()],
            page: 0,
            pages: 1,
            goto: None,
            stale: false,
            menu: false,
            down: None,
            done: false,
        };
        let mut lines = kept.lines();
        if let Some(size) = lines.next().and_then(|l| l.parse::<usize>().ok()) {
            reader.size = SIZES.len().min(size + 1) - 1;
        }
        for (left, line) in reader.left.iter_mut().zip(lines) {
            if let Some((paragraph, part)) = line.split_once(' ')
                && let (Ok(paragraph), Ok(part)) = (paragraph.parse(), part.parse::<u32>())
            {
                *left = (paragraph, part.min(100));
            }
        }
        if let Some(shelf) = doc.element_by_id("books") {
            for book in &BOOKS {
                let html = format!(
                    "<button class=\"book\">{}<b>{}</b><span></span></button>",
                    book.cover, book.name
                );
                reader.books.extend(add(doc, shelf, &html));
            }
        }
        reader.show_size(doc);
        reader.show_left(doc);
        reader
    }

    /// What to keep for the next time.
    pub fn kept(&self) -> String {
        let left = self.left.iter().map(|(at, part)| format!("{at} {part}\n"));
        format!("{}\n{}", self.size, left.collect::<String>())
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Hears of a finger. Returns whether the page is to hear of it too: a book's own pages have nothing to press.
    pub fn touch(&mut self, doc: &mut Document, touch: Touch, width: f32) -> bool {
        if self.open.is_none() {
            return true;
        }
        match touch {
            Touch::Down(x, y) => {
                // Beside the menu, a tap puts it away, and that's all.
                if self.menu {
                    let bars = ["library", "start"].map(|id| doc.element_by_id(id));
                    let bars = bars.map(|b| b.and_then(|b| doc.element_rect(b)));
                    if let [Some(top), Some(bottom)] = bars
                        && (y < top.y + top.h + 24.0 || y > bottom.y - 24.0)
                    {
                        return true;
                    }
                    self.show_menu(doc, false);
                    return false;
                }
                self.down = Some((x, y));
                false
            }
            Touch::Move(..) => self.menu,
            Touch::Up(x, _) => {
                let Some((from, _)) = self.down.take() else { return true };
                match x - from {
                    d if d < -SWIPE => self.turn(doc, true),
                    d if d > SWIPE => self.turn(doc, false),
                    _ if x < width * 0.3 => self.turn(doc, false),
                    _ if x > width * 0.6 => self.turn(doc, true),
                    _ => self.show_menu(doc, true),
                }
                false
            }
        }
    }

    pub fn button(&mut self, doc: &mut Document, button: Button) {
        match button {
            _ if self.open.is_none() => {}
            Button::Home => self.close(doc),
            Button::Back => self.turn(doc, false),
            Button::Forward => self.turn(doc, true),
        }
    }

    /// Goes on after the page was laid out. Returns whether it changed the page, which then has to be laid out again
    /// before it's shown.
    pub fn frame(&mut self, doc: &mut Document) -> bool {
        let pressed: Vec<NodeId> = doc
            .events()
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Activated))
            .map(|e| e.node)
            .collect();
        for node in pressed {
            self.press(doc, node);
        }
        if std::mem::take(&mut self.stale) {
            return true;
        }
        let (Some(goto), Some(text)) = (self.goto, self.text) else {
            return false;
        };
        self.goto = None;
        let Some((reach, _)) = doc.scroll_range(text) else {
            return false;
        };
        let step = self.step(doc);
        self.pages = (reach / step).round() as usize + 1;
        self.go(doc, self.page_of(doc, goto));
        // Not the first one on that page: with each other size of the letters, it would be one further back.
        if let Some(book) = self.open {
            self.left[book].0 = goto;
        }
        true
    }

    fn press(&mut self, doc: &mut Document, node: NodeId) {
        if let Some(book) = self.books.iter().position(|b| *b == node) {
            return self.open(doc, book);
        }
        let is = |id| doc.element_by_id(id) == Some(node);
        if is("close") {
            self.done = true;
        } else if is("library") {
            self.close(doc);
        } else if is("smaller") {
            self.resize(doc, self.size.saturating_sub(1));
        } else if is("larger") {
            self.resize(doc, (self.size + 1).min(SIZES.len() - 1));
        } else if is("start") {
            self.show_menu(doc, false);
            self.go(doc, 0);
        }
    }

    fn open(&mut self, doc: &mut Document, book: usize) {
        let Some(text) = self.text else { return };
        for old in doc.tree().children(text).collect::<Vec<_>>() {
            _ = doc.remove(old);
        }
        add(doc, text, BOOKS[book].text);
        say(doc, "title", BOOKS[book].name);
        say(doc, "name", BOOKS[book].name);
        self.open = Some(book);
        self.goto = Some(self.left[book].0);
        self.stale = true;
        body_class(doc, "reading", true);
    }

    fn close(&mut self, doc: &mut Document) {
        self.open = None;
        self.goto = None;
        self.show_menu(doc, false);
        self.show_left(doc);
        body_class(doc, "reading", false);
    }

    fn turn(&mut self, doc: &mut Document, forward: bool) {
        let to = if forward {
            self.page + 1
        } else {
            self.page.saturating_sub(1)
        };
        if to < self.pages {
            self.go(doc, to);
        }
    }

    /// Shows a page, and keeps where that is.
    fn go(&mut self, doc: &mut Document, page: usize) {
        let (Some(text), Some(book)) = (self.text, self.open) else {
            return;
        };
        self.page = page.min(self.pages - 1);
        // Before the scroll, as it's told from where the text is now.
        let first = self.first_on(doc, self.page);
        let part = 100 * self.page / (self.pages - 1).max(1);
        self.left[book] = (first, part as u32);
        doc.scroll_to(text, (self.page as f32 * self.step(doc), 0.0));
        say(doc, "place", &format!("{} of {}", self.page + 1, self.pages));
    }

    /// Letters of another size, at the paragraph that's being read.
    fn resize(&mut self, doc: &mut Document, size: usize) {
        self.size = size;
        self.show_size(doc);
        if let Some(book) = self.open {
            self.goto = Some(self.left[book].0);
            self.stale = true;
        }
    }

    fn show_size(&self, doc: &mut Document) {
        if let Some(body) = body(doc) {
            doc.set_attr(body, "style", Some(&format!("--book: {}px", SIZES[self.size])));
        }
        say(doc, "size", &(self.size + 1).to_string());
        for (id, off) in [("smaller", self.size == 0), ("larger", self.size + 1 == SIZES.len())] {
            if let Some(button) = doc.element_by_id(id) {
                doc.set_attr(button, "disabled", off.then_some(""));
            }
        }
    }

    /// Who wrote each book on the shelf, and how much of it was read.
    fn show_left(&self, doc: &mut Document) {
        for (i, book) in self.books.iter().enumerate() {
            let Some(line) = doc.tree().children(*book).last() else {
                continue;
            };
            let said = match self.left[i].1 {
                0 => BOOKS[i].by.to_owned(),
                100 => format!("{} · read", BOOKS[i].by),
                part => format!("{} · {part}%", BOOKS[i].by),
            };
            put(doc, line, &said);
        }
    }

    fn show_menu(&mut self, doc: &mut Document, on: bool) {
        self.menu = on;
        body_class(doc, "menu", on);
    }

    /// How far it is from one page to the next.
    fn step(&self, doc: &Document) -> f32 {
        let text = self.text.and_then(|t| doc.element_rect(t));
        // The gap between the columns, as the page's style has it.
        text.map_or(1.0, |t| t.w + 60.0)
    }

    fn paragraphs(&self, doc: &Document) -> Vec<NodeId> {
        let all = self.text.map(|t| doc.tree().children(t));
        all.into_iter()
            .flatten()
            .filter(|n| doc.element_rect(*n).is_some())
            .collect()
    }

    fn page_at(&self, doc: &Document, node: NodeId) -> usize {
        let (Some(text), Some(at)) = (self.text, doc.element_rect(node)) else {
            return 0;
        };
        let left = doc.element_rect(text).map_or(0.0, |t| t.x);
        let along = at.x - left + doc.scroll_offset(text).0;
        ((along + 1.0) / self.step(doc)).max(0.0) as usize
    }

    fn page_of(&self, doc: &Document, paragraph: usize) -> usize {
        let node = self.paragraphs(doc).get(paragraph).copied();
        node.map_or(0, |node| self.page_at(doc, node))
    }

    /// The first paragraph that begins on a page, or the one that fills it.
    fn first_on(&self, doc: &Document, page: usize) -> usize {
        let pages: Vec<usize> = self.paragraphs(doc).iter().map(|p| self.page_at(doc, *p)).collect();
        let on = pages.iter().position(|p| *p == page);
        on.unwrap_or_else(|| pages.iter().rposition(|p| *p < page).unwrap_or(0))
    }
}

fn body(doc: &Document) -> Option<NodeId> {
    doc.tree().node(doc.element_by_id("shelf")?).parent()
}

fn body_class(doc: &mut Document, class: &str, on: bool) {
    if let Some(body) = body(doc) {
        doc.set_class(body, class, on);
    }
}

/// Puts markup at the end of `parent`, and returns its first element.
fn add(doc: &mut Document, parent: NodeId, html: &str) -> Option<NodeId> {
    let made = doc.insert_html(parent, None, html).inspect_err(|e| eprintln!("{e}"));
    made.ok()?.first().copied()
}

fn say(doc: &mut Document, id: &str, text: &str) {
    if let Some(node) = doc.element_by_id(id) {
        put(doc, node, text);
    }
}

/// Puts text in an element, which may have none yet.
fn put(doc: &mut Document, node: NodeId, text: &str) {
    if doc.tree().children(node).next().is_some() {
        doc.set_text(node, text);
    } else if let Err(e) = doc.create_text(node, None, text) {
        eprintln!("{e}");
    }
}
