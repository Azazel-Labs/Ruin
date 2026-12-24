//! The page: baked nodes and styles, laid out by Ruin's block and flexbox layout.
use crate::flow::*;
use crate::page::{FACES, NODES, STYLES, TEXTS};
use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

pub const NONE: u8 = 255;
/// `auto`, for a length.
pub const AUTO: i16 = i16::MIN;

pub struct Node {
    pub first: u8,
    pub next: u8,
    pub style: u8,
    pub alt: u8,
    pub text: u8,
}

/// A computed style, as `bake` writes it. Lengths are in eighths of a pixel.
pub struct St {
    /// 0 a block, 1 a flex row, 2 a flex column.
    pub kind: u8,
    pub border_box: bool,
    pub items: AlignItems,
    pub justify: AlignContent,
    pub grow: f32,
    pub shrink: f32,
    pub size: [i16; 2],
    pub pad: [i16; 4],
    pub margin: [i16; 4],
    pub gap: [i16; 2],
    pub border: i16,
    pub radius: i16,
    pub face: u8,
    pub align: u8,
    pub font: i16,
    pub line: i16,
    /// Alpha, red, green, blue.
    pub bg: u32,
    pub border_color: u32,
    pub color: u32,
}

pub fn px(v: i16) -> f32 {
    v as f32 / 8.0
}

fn sides<T>(v: [i16; 4], f: impl Fn(i16) -> T) -> Rect<T> {
    Rect { top: f(v[0]), right: f(v[1]), bottom: f(v[2]), left: f(v[3]) }
}

/// A style, or an anonymous text box's.
#[derive(Clone, Copy)]
pub struct S(pub Option<&'static St>);

impl CoreStyle for S {
    type CustomIdent = String;
    fn is_block(&self) -> bool {
        self.0.is_none_or(|s| s.kind == 0)
    }
    fn box_sizing(&self) -> BoxSizing {
        match self.0 {
            Some(s) if !s.border_box => BoxSizing::ContentBox,
            _ => BoxSizing::BorderBox,
        }
    }
    fn size(&self) -> Size<Dimension> {
        let d = |v| if v == AUTO { Dimension::auto() } else { Dimension::length(px(v)) };
        let [width, height] = self.0.map_or([AUTO; 2], |s| s.size);
        Size { width: d(width), height: d(height) }
    }
    fn margin(&self) -> Rect<LengthPercentageAuto> {
        let d = |v| if v == AUTO { LengthPercentageAuto::auto() } else { LengthPercentageAuto::length(px(v)) };
        sides(self.0.map_or([0; 4], |s| s.margin), d)
    }
    fn padding(&self) -> Rect<LengthPercentage> {
        sides(self.0.map_or([0; 4], |s| s.pad), |v| LengthPercentage::length(px(v)))
    }
    fn border(&self) -> Rect<LengthPercentage> {
        sides([self.0.map_or(0, |s| s.border); 4], |v| LengthPercentage::length(px(v)))
    }
}
impl FlexboxContainerStyle for S {
    fn flex_direction(&self) -> FlexDirection {
        if self.0.is_some_and(|s| s.kind != 1) { FlexDirection::Column } else { FlexDirection::Row }
    }
    fn gap(&self) -> Size<LengthPercentage> {
        let g = self.0.map_or([0; 2], |s| s.gap);
        Size { width: LengthPercentage::length(px(g[0])), height: LengthPercentage::length(px(g[1])) }
    }
    fn align_items(&self) -> AlignItems {
        self.0.map_or(AlignItems::NORMAL, |s| s.items)
    }
    fn justify_content(&self) -> JustifyContent {
        self.0.map_or(AlignContent::NORMAL, |s| s.justify)
    }
}
impl FlexboxItemStyle for S {
    fn flex_grow(&self) -> f32 {
        self.0.map_or(0.0, |s| s.grow)
    }
    fn flex_shrink(&self) -> f32 {
        self.0.map_or(1.0, |s| s.shrink)
    }
}
impl BlockContainerStyle for S {}
impl BlockItemStyle for S {}

pub struct Page {
    pub alt: Vec<bool>,
    texts: Vec<Cow<'static, str>>,
    /// Each node's place in its parent, then on the page, and its size.
    pub rects: Vec<[f32; 4]>,
    caches: Vec<Cache>,
    spill: CacheSpill,
    /// The element each node is in, whose style text takes.
    pub owner: Vec<u8>,
}

impl Page {
    pub fn new() -> Page {
        let mut owner = alloc::vec![0; NODES.len()];
        for (i, n) in NODES.iter().enumerate() {
            let mut c = n.first;
            while c != NONE {
                owner[c as usize] = i as u8;
                c = NODES[c as usize].next;
            }
        }
        Page {
            alt: alloc::vec![false; NODES.len()],
            texts: TEXTS.iter().map(|&t| Cow::Borrowed(t)).collect(),
            rects: alloc::vec![[0.0; 4]; NODES.len()],
            caches: NODES.iter().map(|_| Cache::new()).collect(),
            spill: CacheSpill::default(),
            owner,
        }
    }

    pub fn style(&self, i: usize) -> Option<&'static St> {
        let n = &NODES[i];
        let s = if self.alt[i] && n.alt != NONE { n.alt } else { n.style };
        (n.text == NONE).then(|| &STYLES[s as usize])
    }

    pub fn text(&self, i: usize) -> &str {
        &self.texts[NODES[i].text as usize]
    }

    /// Changes the text in element `i`.
    pub fn set_text(&mut self, i: usize, text: String) {
        let t = NODES[NODES[i].first as usize].text;
        self.texts[t as usize] = Cow::Owned(text);
    }

    pub fn layout(&mut self) {
        for c in &mut self.caches {
            *c = Cache::new();
        }
        self.spill = CacheSpill::default();
        let (w, h) = (crate::page::W as f32, crate::page::H as f32);
        let known = Size { width: Some(w), height: Some(h) };
        self.compute_child_layout(
            NodeId::new(0),
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                known_dimensions: known,
                parent_size: known,
                available_space: Size { width: AvailableSpace::Definite(w), height: AvailableSpace::Definite(h) },
                ..LayoutInput::HIDDEN
            },
        );
        self.rects[0] = [0.0, 0.0, w, h];
        // Parents come before their children.
        for i in 1..NODES.len() {
            let p = self.rects[self.owner[i] as usize];
            self.rects[i][0] += p[0];
            self.rects[i][1] += p[1];
        }
    }

    /// The front element at a point.
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        (0..NODES.len()).rev().find(|&i| {
            let [l, t, w, h] = self.rects[i];
            NODES[i].text == NONE && x >= l && y >= t && x < l + w && y < t + h
        })
    }

    fn measure(&self, i: usize, known: Size<Option<f32>>, space: Size<AvailableSpace>) -> Size<f32> {
        let st = self.style(self.owner[i] as usize).unwrap();
        let most = match (known.width, space.width) {
            (Some(w), _) | (None, AvailableSpace::Definite(w)) => w,
            (None, AvailableSpace::MinContent) => 0.0,
            (None, AvailableSpace::MaxContent) => f32::INFINITY,
        };
        let mut size = Size { width: 0.0f32, height: 0.0 };
        lines(self.text(i), st, most, |_, w| {
            size.width = size.width.max(w);
            size.height += px(st.line);
        });
        size
    }
}

pub fn advance(c: char, st: &St) -> f32 {
    let f = &FACES[st.face as usize];
    f.advances[crate::paint::index(c)] as f32 * px(st.font) / 2048.0
}

/// Breaks text into lines at its spaces, giving each and its width.
pub fn lines(text: &str, st: &St, most: f32, mut line: impl FnMut(&str, f32)) {
    let (mut start, mut width) = (0, 0.0);
    // The last space, and how wide the line is before and after it.
    let mut space: Option<(usize, f32, f32)> = None;
    for (at, c) in text.char_indices() {
        let a = advance(c, st);
        if c == ' ' {
            space = Some((at, width, width + a));
        } else if width + a > most + 0.01
            && let Some((s, before, after)) = space.take()
        {
            line(&text[start..s], before);
            start = s + 1;
            width -= after;
        }
        width += a;
    }
    line(&text[start..], width);
}

pub struct Children(u8);
impl Iterator for Children {
    type Item = NodeId;
    fn next(&mut self) -> Option<NodeId> {
        let i = self.0;
        (i != NONE).then(|| {
            self.0 = NODES[i as usize].next;
            NodeId::from(i as usize)
        })
    }
}

fn at(n: NodeId) -> usize {
    n.into()
}

impl TraversePartialTree for Page {
    type ChildIter<'a> = Children;
    fn child_ids(&self, n: NodeId) -> Children {
        Children(NODES[at(n)].first)
    }
    fn child_count(&self, n: NodeId) -> usize {
        self.child_ids(n).count()
    }
    fn get_child_id(&self, n: NodeId, i: usize) -> NodeId {
        self.child_ids(n).nth(i).unwrap()
    }
}

impl LayoutPartialTree for Page {
    type CoreContainerStyle<'a> = S;
    type CustomIdent = String;
    fn get_core_container_style(&self, n: NodeId) -> S {
        S(self.style(at(n)))
    }
    fn set_unrounded_layout(&mut self, n: NodeId, l: &Layout) {
        self.rects[at(n)] = [l.location.x, l.location.y, l.size.width, l.size.height];
    }
    fn compute_child_layout(&mut self, n: NodeId, inputs: LayoutInput) -> LayoutOutput {
        compute_cached_layout(self, n, inputs, |t, n, inputs| match t.style(at(n)) {
            None => compute_leaf_layout(inputs, &S(None), |_, _| 0.0, |known, space| t.measure(at(n), known, space)),
            #[cfg(not(feature = "flex-only"))]
            Some(St { kind: 0, .. }) => compute_block_layout(t, n, inputs, None),
            Some(_) => compute_flexbox_layout(t, n, inputs),
        })
    }
}

impl CacheTree for Page {
    fn cache_get(&self, n: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.caches[at(n)].get(&self.spill, input)
    }
    fn cache_store(&mut self, n: NodeId, input: &LayoutInput, out: LayoutOutput) {
        self.caches[at(n)].store(&mut self.spill, input, out);
    }
    fn cache_clear(&mut self, n: NodeId) {
        self.caches[at(n)].clear(&mut self.spill);
    }
}

impl LayoutFlexboxContainer for Page {
    type FlexboxContainerStyle<'a> = S;
    type FlexboxItemStyle<'a> = S;
    fn get_flexbox_container_style(&self, n: NodeId) -> S {
        S(self.style(at(n)))
    }
    fn get_flexbox_child_style(&self, n: NodeId) -> S {
        S(self.style(at(n)))
    }
}

impl LayoutBlockContainer for Page {
    type BlockContainerStyle<'a> = S;
    type BlockItemStyle<'a> = S;
    fn get_block_container_style(&self, n: NodeId) -> S {
        S(self.style(at(n)))
    }
    fn get_block_child_style(&self, n: NodeId) -> S {
        S(self.style(at(n)))
    }
    fn may_have_floats(&self) -> bool {
        false
    }
}
