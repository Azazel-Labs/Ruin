//! The page: compiled nodes and styles, laid out by Ruin's flexbox layout, with a list that scrolls.
use crate::flow::*;
use crate::{Area, Compiled};
use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

/// No node.
pub const NONE: u8 = 255;
/// `auto`, for a length.
pub const AUTO: i16 = i16::MIN;

pub struct Node {
    pub first: u8,
    pub next: u8,
    pub text: u8,
    /// The row it's in, which can have the focus.
    pub row: u8,
    /// The element it's in, or is, with a second set of classes.
    pub flag: u8,
    /// The picture it shows first, for an `img`.
    pub picture: u8,
    /// Its style: plain, with its row focused, with the second classes, and with both.
    pub styles: [u8; 4],
}

/// A picture an `img` shows, drawn ahead of time in black and white.
pub struct Picture {
    pub width: u16,
    pub height: u16,
    /// Its rows, each starting on a byte, with the leftmost dot in the highest bit. 1 is white.
    pub bits: &'static [u8],
}

/// A computed style, as the page compiler writes it. Lengths are in pixels.
pub struct St<C> {
    /// A flex row; if not, a column.
    pub row: bool,
    pub border_box: bool,
    pub scrolls: bool,
    pub items: AlignItems,
    pub justify: AlignContent,
    pub grow: f32,
    pub shrink: f32,
    pub size: [i16; 2],
    pub pad: [i16; 4],
    pub margin: [i16; 4],
    pub gap: [i16; 2],
    pub border: [i16; 4],
    pub radius: i16,
    pub face: u8,
    pub line: i16,
    pub bg: C,
    pub border_color: C,
    /// Its text's.
    pub color: C,
}

/// A size and weight of text's letters.
pub struct Face {
    /// Above and below the baseline, in pixels.
    pub ascent: i8,
    pub descent: i8,
    /// The letters it has, in order.
    pub letters: &'static [char],
    /// How far each letter moves the pen, in [`PARTS`] of a pixel.
    pub advances: &'static [i16],
    /// How much further it moves before each other letter, a row of them for each letter, in the same parts. With letters
    /// on whole pixels, that makes it a whole number of pixels from one to the next.
    pub kerns: &'static [i8],
    /// Letters are drawn ahead of time at `1 << fine` places in a pixel: 2 for quarters of one, 0 for whole pixels.
    pub fine: u8,
    /// Where each letter's pictures start in the page's `GLYPHS`, one for each of those places. Each has its left and top
    /// from the pen, its size, then its rows, each starting on a byte.
    pub starts: &'static [u16],
}

/// How many parts of a pixel text is measured in.
pub const PARTS: i32 = 16;

impl Face {
    /// The place of a letter in the tables. One that isn't there is a question mark, or nothing without one of those.
    pub fn index(&self, c: char) -> Option<usize> {
        let place = |c| self.letters.binary_search(&c);
        place(c).or_else(|_| place('?')).ok()
    }

    /// How far the pen moves from one letter to the next, by their places in the tables, in [`PARTS`] of a pixel.
    fn step(&self, letter: usize, next: usize) -> i32 {
        self.advances[letter] as i32 + self.kerns[letter * self.letters.len() + next] as i32
    }

    /// Where to draw the letters of a line, given their places in the tables: where the picture of each starts in the
    /// page's `GLYPHS`, and its pen, in pixels from the line's start.
    #[inline]
    pub fn place(&self, letters: impl Iterator<Item = usize>) -> impl Iterator<Item = (usize, i32)> {
        let (mut pen, mut last) = (0, None);
        letters.map(move |i| {
            if let Some(last) = last.replace(i) {
                pen += self.step(last, i);
            }
            // The nearest place there's a picture for. Shifts, as some of these chips can't divide.
            let bits = PARTS.trailing_zeros() - self.fine as u32;
            let at = (pen + (1 << bits >> 1)) >> bits;
            let picture = (i << self.fine) + (at as usize & ((1 << self.fine) - 1));
            (self.starts[picture] as usize, at >> self.fine)
        })
    }
}

/// Whether what's in an element can't change its width, and its height, given whether that's so of what it's in.
fn is_fixed<P: Compiled>(node: &Node, parent: &Node, parent_fixed: [bool; 2]) -> [bool; 2] {
    if node.text != NONE {
        return [false; 2];
    }
    // Plain, and with the second classes, which mustn't make a difference to it.
    let [s, s2] = [0, 2].map(|i| &P::STYLES[node.styles[i] as usize]);
    let [p, p2] = [0, 2].map(|i| &P::STYLES[parent.styles[i] as usize]);
    let same = (s.size, s.margin, s.pad, s.border, s.border_box)
        == (s2.size, s2.margin, s2.pad, s2.border, s2.border_box)
        && (s.grow, s.shrink) == (s2.grow, s2.shrink)
        && (p.row, p.items) == (p2.row, p2.items);
    if !same {
        return [false; 2];
    }
    [0, 1].map(|axis| {
        let main = p.row == (axis == 0);
        // A size of its own, which a row or column doesn't stretch or squeeze; or one that fills what it's in.
        if s.size[axis] != AUTO {
            !main || s.grow == 0.0 && s.shrink == 0.0
        } else {
            let margins = if axis == 0 {
                [s.margin[1], s.margin[3]]
            } else {
                [s.margin[0], s.margin[2]]
            };
            !main && p.items == AlignItems::NORMAL && parent_fixed[axis] && !margins.contains(&AUTO)
        }
    })
}

fn px(v: i16) -> f32 {
    v as f32
}

fn round(v: f32) -> i32 {
    let t = (v + 0.5) as i32;
    if t as f32 > v + 0.5 { t - 1 } else { t }
}

fn sides<T>(v: [i16; 4], f: impl Fn(i16) -> T) -> Rect<T> {
    Rect {
        top: f(v[0]),
        right: f(v[1]),
        bottom: f(v[2]),
        left: f(v[3]),
    }
}

/// A style, or an anonymous text box's.
#[derive(Clone, Copy)]
pub struct S<C: 'static>(Option<&'static St<C>>);

/// What the page's styles don't set. The layout code's own defaults make a whole `Style` to read one of its fields, and
/// drop it again, which is big and slow where it isn't optimized out.
static DEFAULTS: Style<String> = Style::DEFAULT;

impl<C: Copy + 'static> CoreStyle for S<C> {
    type CustomIdent = String;
    fn position(&self) -> Position {
        DEFAULTS.position
    }
    fn inset(&self) -> Rect<LengthPercentageAuto> {
        DEFAULTS.inset
    }
    fn min_size(&self) -> Size<LengthPercentageAuto> {
        DEFAULTS.min_size
    }
    fn max_size(&self) -> Size<LengthPercentageAuto> {
        DEFAULTS.max_size
    }
    fn aspect_ratio(&self) -> Option<f32> {
        None
    }
    fn is_block(&self) -> bool {
        false
    }
    fn overflow(&self) -> Point<Overflow> {
        let y = if self.0.is_some_and(|s| s.scrolls) {
            Overflow::Scroll
        } else {
            Overflow::Visible
        };
        Point { x: y, y }
    }
    fn box_sizing(&self) -> BoxSizing {
        match self.0 {
            Some(s) if !s.border_box => BoxSizing::ContentBox,
            _ => BoxSizing::BorderBox,
        }
    }
    fn size(&self) -> Size<Dimension> {
        let d = |v| {
            if v == AUTO {
                Dimension::auto()
            } else {
                Dimension::length(px(v))
            }
        };
        let [width, height] = self.0.map_or([AUTO; 2], |s| s.size);
        Size {
            width: d(width),
            height: d(height),
        }
    }
    fn margin(&self) -> Rect<LengthPercentageAuto> {
        let d = |v| {
            if v == AUTO {
                LengthPercentageAuto::auto()
            } else {
                LengthPercentageAuto::length(px(v))
            }
        };
        sides(self.0.map_or([0; 4], |s| s.margin), d)
    }
    fn padding(&self) -> Rect<LengthPercentage> {
        sides(self.0.map_or([0; 4], |s| s.pad), |v| LengthPercentage::length(px(v)))
    }
    fn border(&self) -> Rect<LengthPercentage> {
        sides(self.0.map_or([0; 4], |s| s.border), |v| LengthPercentage::length(px(v)))
    }
}
impl<C: Copy + 'static> FlexboxContainerStyle for S<C> {
    fn flex_direction(&self) -> FlexDirection {
        if self.0.is_some_and(|s| !s.row) {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        }
    }
    fn gap(&self) -> Size<LengthPercentage> {
        let g = self.0.map_or([0; 2], |s| s.gap);
        Size {
            width: LengthPercentage::length(px(g[0])),
            height: LengthPercentage::length(px(g[1])),
        }
    }
    fn flex_wrap(&self) -> FlexWrap {
        DEFAULTS.flex_wrap
    }
    fn flex_line_count(&self) -> u16 {
        DEFAULTS.flex_line_count
    }
    fn align_content(&self) -> AlignContent {
        DEFAULTS.align_content
    }
    fn align_items(&self) -> AlignItems {
        self.0.map_or(AlignItems::NORMAL, |s| s.items)
    }
    fn justify_content(&self) -> JustifyContent {
        self.0.map_or(AlignContent::NORMAL, |s| s.justify)
    }
}
impl<C: Copy + 'static> FlexboxItemStyle for S<C> {
    fn flex_basis(&self) -> Dimension {
        DEFAULTS.flex_basis
    }
    fn align_self(&self) -> Option<AlignSelf> {
        None
    }
    fn flex_grow(&self) -> f32 {
        self.0.map_or(0.0, |s| s.grow)
    }
    fn flex_shrink(&self) -> f32 {
        self.0.map_or(1.0, |s| s.shrink)
    }
}

pub struct Page<P: Compiled> {
    /// Which elements have their second set of classes.
    pub alt: Vec<bool>,
    /// The focused row.
    pub focus: usize,
    /// How far the list has scrolled, in pixels, and how far it can.
    pub scroll: i32,
    pub most: i32,
    pub in_list: Vec<bool>,
    /// Which of the page's pictures each `img` shows. A page's pictures of one element are all of one size, so changing
    /// it moves nothing.
    pub pictures: Vec<u8>,
    texts: Vec<Cow<'static, str>>,
    /// Each node's place in its parent, and its size.
    pub local: Vec<[f32; 4]>,
    /// Each node's place on the page before the list scrolls, in whole pixels.
    pub areas: Vec<Area>,
    /// Which nodes the layout has put somewhere else in their parents, or sized differently.
    moved: Vec<bool>,
    /// Where each node is on the page, before it's rounded.
    places: Vec<[f32; 2]>,
    /// What laying out each node gave before, but for the empty ones: a page can have a lot of those, a cache is most of
    /// what a node takes, and they're quick to lay out.
    caches: Vec<Cache>,
    /// Which of the caches is each node's, or [`NONE`].
    cached: Vec<u8>,
    spill: CacheSpill,
    /// The elements whose size nothing in them can change.
    walls: Vec<bool>,
    /// The ones to lay out again, in order. An element's number is above that of the one it's in, so the outer ones come
    /// first.
    todo: Vec<u8>,
    /// The element each node is in, whose style text takes.
    pub owner: Vec<u8>,
    compiled: PhantomData<P>,
}

impl<P: Compiled> Default for Page<P> {
    fn default() -> Page<P> {
        Page::new()
    }
}

/// The layout keeps its lists for the next one, in statics, as a device's program mostly never ends. Where it does and the
/// firmware goes on, such as on a Flipper Zero, they'd stay in its memory.
impl<P: Compiled> Drop for Page<P> {
    fn drop(&mut self) {
        crate::flow::compute::flexbox::empty_pools();
    }
}

impl<P: Compiled> Page<P> {
    pub fn new() -> Page<P> {
        let mut owner = alloc::vec![0; P::NODES.len()];
        for (i, n) in P::NODES.iter().enumerate() {
            let mut c = n.first;
            while c != NONE {
                owner[c as usize] = i as u8;
                c = P::NODES[c as usize].next;
            }
        }
        let mut in_list = alloc::vec![false; P::NODES.len()];
        for i in 1..P::NODES.len() {
            in_list[i] = owner[i] as usize == P::LIST || in_list[owner[i] as usize];
        }
        let mut fixed = alloc::vec![[true; 2]; P::NODES.len()];
        for i in 1..P::NODES.len() {
            fixed[i] = is_fixed::<P>(&P::NODES[i], &P::NODES[owner[i] as usize], fixed[owner[i] as usize]);
        }
        let mut count = 0;
        let cached = P::NODES.iter().enumerate().map(|(i, n)| {
            let empty = i != 0 && n.first == NONE && n.text == NONE;
            let cache = if empty { NONE } else { count };
            count += u8::from(!empty);
            cache
        });
        let cached = cached.collect();
        Page {
            alt: alloc::vec![false; P::NODES.len()],
            focus: NONE as usize,
            scroll: 0,
            most: 0,
            in_list,
            pictures: P::NODES.iter().map(|n| n.picture).collect(),
            texts: P::TEXTS.iter().map(|&t| Cow::Borrowed(t)).collect(),
            local: alloc::vec![[0.0; 4]; P::NODES.len()],
            areas: alloc::vec![Area::EMPTY; P::NODES.len()],
            moved: alloc::vec![true; P::NODES.len()],
            places: alloc::vec![[0.0; 2]; P::NODES.len()],
            caches: (0..count).map(|_| Cache::new()).collect(),
            cached,
            spill: CacheSpill::default(),
            walls: fixed.iter().map(|f| *f == [true; 2]).collect(),
            todo: alloc::vec![0],
            owner,
            compiled: PhantomData,
        }
    }

    pub fn style(&self, i: usize) -> Option<&'static St<P::Color>> {
        self.style_number(i).map(|n| &P::STYLES[n])
    }

    /// Which of the page's styles an element has now. Text has none.
    pub fn style_number(&self, i: usize) -> Option<usize> {
        let n = &P::NODES[i];
        let focused = n.row != NONE && n.row as usize == self.focus;
        let alt = n.flag != NONE && self.alt[n.flag as usize];
        let state = usize::from(focused) | usize::from(alt) << 1;
        (n.text == NONE).then(|| n.styles[state] as usize)
    }

    pub fn text(&self, i: usize) -> &str {
        &self.texts[P::NODES[i].text as usize]
    }

    /// The page's texts that aren't what they were compiled as, with their places among them.
    #[cfg(feature = "inspect")]
    pub(crate) fn changed_texts(&self) -> impl Iterator<Item = (usize, &str)> {
        self.texts.iter().enumerate().filter_map(|(i, t)| match t {
            Cow::Owned(t) => Some((i, t.as_str())),
            Cow::Borrowed(_) => None,
        })
    }

    /// Changes the text in element `i`.
    pub fn set_text(&mut self, i: usize, text: String) {
        let t = P::NODES[P::NODES[i].first as usize].text;
        self.texts[t as usize] = Cow::Owned(text);
        self.changed(P::NODES[i].first as usize);
    }

    /// Has the next layout work out a node and what it's in again, up to an element whose size that can't change, which
    /// may be the node itself, and keep the rest.
    pub fn changed(&mut self, mut i: usize) {
        self.cache_clear(NodeId::from(i));
        while i != 0 && !self.walls[i] {
            i = self.owner[i] as usize;
            self.cache_clear(NodeId::from(i));
        }
        self.lay_out_again(i as u8);
    }

    /// Has the next layout work out everything again.
    pub fn forget(&mut self) {
        for c in &mut self.caches {
            *c = Cache::new();
        }
        self.spill = CacheSpill::default();
        self.lay_out_again(0);
    }

    fn lay_out_again(&mut self, i: u8) {
        if let Err(place) = self.todo.binary_search(&i) {
            self.todo.insert(place, i);
        }
    }

    /// Starts from a layout worked out before, which is what `local` was after it: a computer can do the first one as
    /// the program is built, which is much of what a small device has to do to start. It has to be of the same page, with
    /// the same words and second classes.
    pub fn start_from(&mut self, local: &[[f32; 4]]) {
        self.local.copy_from_slice(local);
        self.todo.clear();
    }

    pub fn layout(&mut self) {
        let todo = core::mem::take(&mut self.todo);
        if todo.first() == Some(&0) {
            self.local[0] = [0.0, 0.0, P::WIDTH as f32, P::HEIGHT as f32];
        }
        // The inner ones still have to be done after an outer one: what's between the two may be as it was, and then the
        // outer one's layout stops there.
        for i in todo {
            self.layout_in(i as usize);
        }
        self.place();
    }

    /// Lays out what's in an element, which keeps its size.
    fn layout_in(&mut self, i: usize) {
        let [_, _, w, h] = self.local[i];
        let known = Size {
            width: Some(w),
            height: Some(h),
        };
        self.compute_child_layout(
            NodeId::from(i),
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                known_dimensions: known,
                parent_size: known,
                available_space: Size {
                    width: AvailableSpace::Definite(w),
                    height: AvailableSpace::Definite(h),
                },
                ..LayoutInput::HIDDEN
            },
        );
    }

    /// Works out where what moved is on the page.
    fn place(&mut self) {
        // Parents come before their children. What's in a node that moved moves with it.
        for i in 0..P::NODES.len() {
            let owner = self.owner[i] as usize;
            if !self.moved[i] && !(self.moved[owner] && i != 0) {
                continue;
            }
            self.moved[i] = true;
            let [x, y, w, h] = self.local[i];
            let [px, py] = if i == 0 { [0.0; 2] } else { self.places[owner] };
            let (l, t) = (px + x, py + y);
            self.places[i] = [l, t];
            self.areas[i] = Area([round(l), round(t), round(l + w), round(t + h)]);
        }
        self.moved.fill(false);
        // A page with no list has none that scrolls.
        if P::LIST < P::NODES.len() {
            let last = Children::<P>(P::NODES[P::LIST].first, PhantomData).last().map_or(0, at);
            let pad = self.style(P::LIST).unwrap().pad[2] as i32;
            self.most = (self.area(last).0[3] + pad - self.area(P::LIST).0[3]).max(0);
            self.scroll = self.scroll.min(self.most);
        }
    }

    /// Where a node is before the list scrolls, in whole pixels.
    pub fn area(&self, i: usize) -> Area {
        self.areas[i]
    }

    /// Where a node is on the screen, and the part of `clip` it can be seen in.
    pub fn shown(&self, i: usize, clip: Area) -> (Area, Area) {
        if self.in_list[i] {
            (self.area(i).down(-self.scroll), clip.and(self.area(P::LIST)))
        } else {
            (self.area(i), clip)
        }
    }

    /// The bar that shows how far the list has scrolled.
    pub fn thumb(&self) -> Option<Area> {
        if self.most == 0 {
            return None;
        }
        let Area([_, t, r, b]) = self.area(P::LIST);
        let (track, all) = (b - t - 8, b - t + self.most);
        let long = track * (b - t) / all;
        let top = t + 4 + (track - long) * self.scroll / self.most;
        Some(Area([r - 8, top, r - 4, top + long]))
    }

    fn measure(&self, i: usize, known: Size<Option<f32>>, space: Size<AvailableSpace>) -> Size<f32> {
        let st = self.style(self.owner[i] as usize).unwrap();
        let most = match (known.width, space.width) {
            (Some(w), _) | (None, AvailableSpace::Definite(w)) => w,
            (None, AvailableSpace::MinContent) => 0.0,
            (None, AvailableSpace::MaxContent) => f32::INFINITY,
        };
        let (mut width, mut height) = (0, 0);
        lines::<P>(self.text(i), st, (most + 0.01) as i32, |_, w| {
            width = width.max(w);
            height += st.line as i32;
        });
        Size {
            width: width as f32,
            height: height as f32,
        }
    }
}

/// Breaks text into lines at its spaces, giving each and its width in pixels. All in whole numbers, which are quicker on a
/// chip with no floating point.
pub fn lines<P: Compiled>(text: &str, st: &St<P::Color>, most: i32, mut line: impl FnMut(&str, i32)) {
    let face = &P::FACES[st.face as usize];
    let whole = |width: i32| (width + PARTS - 1) / PARTS;
    // Where the pen is at the last letter, and how wide the line is with it.
    let (mut start, mut pen, mut width) = (0, 0, 0);
    let mut last = None;
    // The last space, how wide the line is before it, and where the pen is after it.
    let mut space: Option<(usize, i32, i32)> = None;
    for (at, c) in text.char_indices() {
        let Some(i) = face.index(c) else { continue };
        if let Some(last) = last.replace(i) {
            pen += face.step(last, i);
            if let Some((s, _, after)) = &mut space
                && *s + 1 == at
            {
                *after = pen;
            }
        }
        let before = width;
        width = pen + face.advances[i] as i32;
        if c == ' ' {
            space = Some((at, before, width));
        } else if whole(width) > most
            && let Some((s, before, after)) = space.take()
        {
            line(text.get(start..s).unwrap_or_default(), whole(before));
            start = s + 1;
            pen -= after;
            width -= after;
        }
    }
    line(text.get(start..).unwrap_or_default(), whole(width));
}

pub struct Children<P>(u8, PhantomData<P>);
impl<P: Compiled> Iterator for Children<P> {
    type Item = NodeId;
    fn next(&mut self) -> Option<NodeId> {
        let i = self.0;
        (i != NONE).then(|| {
            self.0 = P::NODES[i as usize].next;
            NodeId::from(i as usize)
        })
    }
}

fn at(n: NodeId) -> usize {
    n.into()
}

impl<P: Compiled> TraversePartialTree for Page<P> {
    type ChildIter<'a> = Children<P>;
    fn child_ids(&self, n: NodeId) -> Children<P> {
        Children(P::NODES[at(n)].first, PhantomData)
    }
    fn child_count(&self, n: NodeId) -> usize {
        self.child_ids(n).count()
    }
    fn get_child_id(&self, n: NodeId, i: usize) -> NodeId {
        self.child_ids(n).nth(i).unwrap()
    }
}

impl<P: Compiled> LayoutPartialTree for Page<P> {
    type CoreContainerStyle<'a> = S<P::Color>;
    type CustomIdent = String;
    const HAS_PROPORTIONS: bool = false;
    const HAS_LIMITS: bool = false;
    const HAS_SIZE_KEYWORDS: bool = false;
    const HAS_OUT_OF_FLOW: bool = false;
    const CAN_WRAP: bool = false;
    const GOES_BACKWARDS: bool = false;
    fn get_core_container_style(&self, n: NodeId) -> S<P::Color> {
        S(self.style(at(n)))
    }
    fn set_unrounded_layout(&mut self, n: NodeId, l: &Layout) {
        let to = [l.location.x, l.location.y, l.size.width, l.size.height];
        // As bits, which chips with no floating point compare quicker.
        if to.map(f32::to_bits) != self.local[at(n)].map(f32::to_bits) {
            self.local[at(n)] = to;
            self.moved[at(n)] = true;
        }
    }
    fn compute_child_layout(&mut self, n: NodeId, inputs: LayoutInput) -> LayoutOutput {
        compute_cached_layout(self, n, inputs, |t, n, inputs| match t.style(at(n)) {
            None => compute_leaf_layout(
                inputs,
                &S::<P::Color>(None),
                |_, _| 0.0,
                |known, space| t.measure(at(n), known, space),
            ),
            Some(_) => compute_flexbox_layout(t, n, inputs),
        })
    }
}

impl<P: Compiled> CacheTree for Page<P> {
    fn cache_get(&self, n: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        // No height is a share of the height around it here.
        self.caches
            .get(self.cached[at(n)] as usize)?
            .get(&self.spill, input, || false)
    }
    fn cache_store(&mut self, n: NodeId, input: &LayoutInput, out: LayoutOutput) {
        if let Some(cache) = self.caches.get_mut(self.cached[at(n)] as usize) {
            cache.store(&mut self.spill, input, out);
        }
    }
    fn cache_clear(&mut self, n: NodeId) {
        if let Some(cache) = self.caches.get_mut(self.cached[at(n)] as usize) {
            cache.clear(&mut self.spill);
        }
    }
}

impl<P: Compiled> LayoutFlexboxContainer for Page<P> {
    type FlexboxContainerStyle<'a> = S<P::Color>;
    type FlexboxItemStyle<'a> = S<P::Color>;
    fn get_flexbox_container_style(&self, n: NodeId) -> S<P::Color> {
        S(self.style(at(n)))
    }
    fn get_flexbox_child_style(&self, n: NodeId) -> S<P::Color> {
        S(self.style(at(n)))
    }
}
