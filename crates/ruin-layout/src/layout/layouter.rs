//! The layouter: laying out a document, updating it, and handing back what a frame no longer needs.

use super::built::ReadOut;
use super::*;
use ruin_css::Change;
use ruin_css::sort::Sort as _;

/// A leaf's place in [`Built::leaves`], kept so that an `Option` of one is no bigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LeafAt(std::num::NonZeroU32);

impl LeafAt {
    #[inline]
    pub(crate) fn new(l: u32) -> Option<LeafAt> {
        std::num::NonZeroU32::new(!l).map(LeafAt)
    }

    #[inline]
    pub(crate) fn get(self) -> u32 {
        !self.0.get()
    }
}

/// What of the content of an element was laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Laid {
    #[default]
    All,
    /// What its clamp left of it.
    Clamped,
    /// None: it has an image in its place ([`Content::replacement`](crate::style::computed::Content::replacement)).
    Image,
}

impl Laid {
    #[inline]
    pub(crate) fn of(style: &ComputedStyle) -> Laid {
        if style.content.replacement().is_some() {
            Laid::Image
        } else if style.clamped_to().is_some() {
            Laid::Clamped
        } else {
            Laid::All
        }
    }
}

/// What the last pass made of a DOM node: there's one for each, so it's kept small.
#[derive(Clone, Debug, Default)]
pub(crate) struct NodeInfo {
    /// The element's `ruin::flow` node, if it got a box.
    pub(crate) flow: Option<crate::flow::NodeId>,
    /// Outside marker leaf: independently shaped, positioned against this box's first line.
    pub(crate) marker: Option<LeafAt>,
    pub(crate) marker_position: Option<crate::style::lists::Position>,
    /// The display it was laid out with: elements with boxes, and inline content.
    pub(crate) display: Option<Display>,
    /// Whitespace mode can create or remove previously omitted text leaves, changing tree topology.
    pub(crate) white_space: Option<WhiteSpace>,
    /// What made it a box whatever its display when it was laid out.
    pub(crate) floated: LiftedOut,
    pub(crate) laid: Laid,
    /// The text leaf holding it, for inline content.
    pub(crate) leaf: Option<LeafAt>,
    /// The leaves made while building its box: its own and its descendants'.
    pub(crate) leaves: Range<u32>,
    /// Whether its style made it a flex row that a lone text item is laid out as (see [`Place`]).
    pub(crate) flex_text: bool,
    /// Whether its `overflow` was other than `visible`: text alone in such a box is a leaf in it, not its own (see
    /// [`Builder::element`]).
    pub(crate) clips: bool,
    /// Whether what's in it was left out (see [`Skips`](crate::style::computed::Skips)).
    pub(crate) skipped: bool,
    /// Whether its `ruin::flow` style has had a length in viewport units, and it's in [`Built::viewport_boxes`].
    pub(crate) viewport: bool,
    /// Its `text-box-trim` when laid out: one gained or lost changes which leaves' lines are trimmed.
    pub(crate) text_box_trim: crate::style::computed::TextBoxTrim,
    /// Whether a leaf's lines are trimmed through it: it's between the leaf's owner and the block that asked (see
    /// [`Builder::leaf_trim`]), so its padding, border or display decides whether they are.
    pub(crate) trim_chain: bool,
}

const _: () = assert!(size_of::<NodeInfo>() == 32);

/// Layout that lasts between passes: the `ruin::flow` tree and text leaves of the last pass, updated in place when only
/// some styles or some text changed, so `ruin::flow` reuses what it measured of the rest.
#[derive(Default)]
pub struct Layouter {
    pub(crate) built: Option<Built>,
    /// Lays flex rows of text out as flex containers, as a reference for the tests.
    pub(crate) plain_flex: bool,
    /// Lays every grid out with `ruin::flow`, as a reference for the tests.
    pub(crate) plain_grid: bool,
    /// See [`Layouter::set_scrollbar_width`].
    pub(crate) scrollbar: f32,
    /// See [`Layouter::set_layouts`].
    pub(crate) layouts: custom::Layouts,
    /// See [`Layouter::set_opaque_rows`].
    pub(crate) opaque: Option<Arc<dyn OpaqueRows>>,
    /// A result done with, whose buffers the next pass fills (see [`Layouter::recycle`]).
    pub(crate) spare: Option<LayoutResult>,
    /// Item stacks for reading a pass out: in-flow and positioned children of the boxes being read.
    pub(crate) flow: Vec<Item>,
    pub(crate) positioned: Vec<Lift>,
    pub(crate) lifted: Vec<Lift>,
    /// How many passes it has made.
    pub(crate) pass: u64,
    /// The texts an update lays out again in place: leaf, index in the texts, and its new layout.
    pub(crate) retexts: Vec<(u32, u32, Arc<Paragraph>, crate::text::TextAlign)>,
    /// Kept for [`Built::lane`].
    pub(crate) lane: Lane,
    /// The boxes an update reads out again in place, and the outermost of them, with where the boxes holding
    /// them are (see [`Layouter::reread`]).
    pub(crate) rereads: Vec<crate::flow::NodeId>,
    pub(crate) reread_tops: Vec<Top>,
    /// The elements holding one of them.
    pub(crate) held: Vec<NodeId>,
    /// What it splits work across threads with.
    pub(crate) jobs: Pool,
    /// What a readout that only the room there is changed for goes by.
    pub(crate) steps: Steps,
    /// How many passes were read out by what the last one noted, for the tests.
    #[cfg(test)]
    pub(crate) read_again: usize,
    /// Whether [`Layouter::splice`] changed the tree's shape since the last pass, so the next update lays it out
    /// whole.
    pub(crate) spliced: bool,
    /// How many times it built the tree from scratch.
    pub(crate) builds: usize,
}

/// What changed in a document's structure since the last pass, for [`Layouter::splice`].
#[derive(Clone, Copy, Debug)]
pub struct Splice<'a> {
    /// The elements whose children were added, moved or removed.
    pub parents: &'a [NodeId],
    /// The nodes removed, every one of their subtrees', with the ids they had: their slots may hold new nodes now.
    pub removed: &'a [NodeId],
    /// Elements whose content may be left out now, or put back ([`Styles::skips`]): those it's so of are made again.
    pub turned: &'a [NodeId],
}

/// What [`Built::lane`] works in: each changed text's new paragraph (laid out here first, and swapped with the
/// old, whose buffers the next takes), and its leaf and index in the texts.
///
/// A text the lane takes is held by its layout alone from then on, so it's changed in place there with no other
/// to share it with: its leaf holds `stale` in its place, and is in `left`, with its index in the texts, until
/// [`Layouter::settle`] gives it its content back.
#[derive(Default)]
pub(crate) struct Lane {
    pub(crate) texts: Vec<LaneText>,
    pub(crate) stale: Arc<InlineText>,
    pub(crate) left: Vec<(u32, u32)>,
    /// The boxes its texts' contents were in before they were shared again, and the shared ones they were in
    /// before they were their own, to hold them the next time (see [`Held::own`]). The boxes are what's kept:
    /// each goes into a [`Held::Own`] as it is.
    #[allow(clippy::vec_box)]
    pub(crate) boxes: Vec<Box<InlineText>>,
    pub(crate) arcs: Vec<Arc<InlineText>>,
    /// Has the threads' workers leave every text to the engine, as the tests have it.
    #[cfg(test)]
    pub(crate) declined: bool,
    /// How many texts the workers left to the engine.
    #[cfg(test)]
    pub(crate) retried: usize,
    /// The texts the lane took last, in the order they came, when nothing has been done since: each one's
    /// [`LaneText::place`] holds. Taking the same again, the lane finds nothing again, and leaves the leaves and
    /// boxes as they are (as taking them left them). Anything else done empties it (see [`Layouter::settle`]).
    pub(crate) plan: Vec<NodeId>,
    /// How many texts it took with the plan.
    #[cfg(test)]
    pub(crate) planned: usize,
}

/// A changed text in [`Lane`].
#[derive(Default)]
pub(crate) struct LaneText {
    pub(crate) paragraph: Paragraph,
    pub(crate) at: Laned,
    /// Where it goes, found when it was laid out.
    pub(crate) place: Option<LanePlace>,
}

/// Where a changed text in [`Lane`] goes, and what it's laid out with and in: each as [`Built::lane_place`]
/// found it.
pub(crate) struct LanePlace {
    /// Its leaf, and its index in the texts.
    pub(crate) l: u32,
    pub(crate) index: u32,
    /// Its one run, to give its new characters.
    pub(crate) run: TextRun,
    pub(crate) metrics: crate::text::LineMetrics,
    pub(crate) base_rtl: bool,
    pub(crate) wrap: bool,
    /// What it lays out within, and the width it was laid out in and its height.
    pub(crate) envelope: boxes::Envelope,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

/// What [`Built::lane_text`] made of a changed text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Laned {
    /// The lane won't do for it.
    #[default]
    No,
    /// A thread's worker couldn't lay it out: the engine lays it out itself.
    Engine,
    /// Laid out, with its leaf and index in the texts.
    At(u32, u32),
}

/// The fewest changed texts [`Built::lane`] gives a thread of their own: enough to be worth waking it. Waking
/// a pool's threads and waiting for the last costs about what laying out a thousand numbers does (measured on
/// four-core runners), so a table of them stays on the calling thread. The tests split far fewer, to run the
/// threads.
#[cfg(not(test))]
pub(crate) const LANE_RUN: usize = 2048;
#[cfg(test)]
pub(crate) const LANE_RUN: usize = 128;

pub(crate) struct Built {
    pub(crate) boxes: Boxes,
    pub(crate) doc: crate::flow::NodeId,
    pub(crate) leaves: Vec<Leaf>,
    /// Leaf contents that were replaced, oldest first, to fill again once the layouts that shared them are gone
    /// (by the next pass).
    pub(crate) spare: VecDeque<Arc<InlineText>>,
    /// By DOM node index.
    pub(crate) info: Vec<NodeInfo>,
    pub(crate) viewport: Viewport,
    pub(crate) root: Root,
    /// Whether the root element is right-to-left, and so the initial containing block (see [`root_rtl`]).
    pub(crate) rtl: bool,
    /// The root element's frame, the initial containing block's (see [`root_frame`]), and whether any element
    /// has a vertical writing mode, when the boxes' styles are put in their frames (see [`Built::frames`]).
    pub(crate) frame: Frame,
    pub(crate) vertical: bool,
    /// Whether any box lays its content out in columns: what's read out of those is moved into them, so the
    /// layout is read out whole (see [`crate::layout::columns`]).
    pub(crate) multicol: bool,
    pub(crate) plain_flex: bool,
    /// What [`Layouter::set_scrollbar_width`] set when it was built.
    pub(crate) scrollbar: f32,
    /// The names [`Built::replaced`] looked up, and how many names there were then.
    pub(crate) replaced: Option<(usize, Replaced)>,
    /// The custom layouts defined when it was built (see [`Layouter::set_layouts`]).
    pub(crate) layouts: custom::Layouts,
    pub(crate) opaque: Option<Arc<dyn OpaqueRows>>,
    /// Elements built as `display: -ruin-layout(<name>)` of a layout that isn't defined, once each, some of which may
    /// not be any more (see [`Layouter::undefined_layouts`]).
    pub(crate) undefined_layouts: Vec<NodeId>,
    /// The leaves an update takes in, kept for the next.
    pub(crate) dirty: Vec<u32>,
    /// Kept for [`Built::neutral`].
    pub(crate) replay: Replay,
    /// Whether the last update changed more than texts that move nothing.
    pub(crate) moved: bool,
    /// Whether the last update changed an element's style or the viewport, not only texts.
    pub(crate) restyled: bool,
    /// Elements whose `ruin::flow` styles have had lengths in viewport units, which are pixels there, for a resize to
    /// work out again.
    pub(crate) viewport_boxes: Vec<NodeId>,
    /// The elements given an outside marker (see [`NodeInfo::marker`]) since the last layout, with some that may have
    /// lost it since, more than once: a layout looks at these rather than at every element.
    pub(crate) marked: Vec<u32>,
    /// The inline elements split around blocks (see [`Builder::split`]), with some that may not be any more.
    pub(crate) splits: Vec<NodeId>,
    /// The buffers an update gathers leaves' new text in, kept for the next.
    pub(crate) inline: InlineBuilder,
    /// The list of leaves others may be like, empty between updates (see [`Builder::alike`]).
    pub(crate) alikes: Vec<Alike>,
    /// How many boxes and leaves [`Built::splice`] left behind: nothing reaches them, and they're let go of when
    /// the tree is built again, once they're as many as half its boxes.
    pub(crate) dead: usize,
    /// A spliced element's children, and the elements to splice, outermost first, kept for the next splice.
    pub(crate) splice_kids: Vec<crate::flow::NodeId>,
    pub(crate) splice_parents: Vec<(usize, NodeId)>,
    /// The children of the boxes a splice builds, as it builds them, kept for the next.
    pub(crate) splice_built: Vec<crate::flow::NodeId>,
    /// The content the leaves a splice let go of hold: one, shared, so letting go of a leaf allocates nothing.
    pub(crate) empty: Arc<InlineText>,
    /// How many leaves took new content without moving anything, and how many of them by their envelope.
    #[cfg(test)]
    pub(crate) kept: usize,
    #[cfg(test)]
    pub(crate) enveloped: usize,
    /// How many leaves took new text without reading their run again (see [`Builder::retexted`]).
    #[cfg(test)]
    pub(crate) retexted: usize,
    /// How many of them [`Built::lane`] took.
    #[cfg(test)]
    pub(crate) laned: usize,
}

/// What [`Built::neutral`] works in: a leaf's new answers, and the grids whose columns it has looked at, with
/// what [`shared_column`] made of them.
#[derive(Default)]
pub(crate) struct Replay {
    pub(crate) answers: Vec<crate::flow::LayoutOutput>,
    pub(crate) grids: Vec<(crate::flow::NodeId, Option<f32>)>,
}

/// Lays out a styled document from scratch.
pub fn layout(
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    engine: &mut TextEngine,
    viewport: Viewport,
) -> LayoutResult {
    profiling::scope!("ruin layout");
    Layouter::default().layout(tree, atoms, styles, engine, viewport, None)
}

pub use crate::style::computed::affects_layout;

impl Layouter {
    /// Lays out a styled document. `changed` lists what changed since the last pass: elements whose style
    /// changed in a way that [`affects_layout`], and text nodes whose text did. `None` (or a change the kept
    /// tree can't take in place, such as a different `display`) builds everything again.
    pub fn layout(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        changed: Option<&[NodeId]>,
    ) -> LayoutResult {
        crate::jobs::with_room_for(styles.deepest, || {
            self.layout_here(tree, atoms, styles, engine, viewport, changed)
        })
    }

    fn layout_here(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        changed: Option<&[NodeId]>,
    ) -> LayoutResult {
        let kept = self.settle(None)
            && match (&mut self.built, changed) {
                (Some(built), Some(changed)) => built.update(tree, atoms, styles, engine, viewport, changed),
                _ => false,
            };
        self.pass(tree, atoms, styles, engine, viewport, (kept, false), None)
    }

    /// The positioned boxes with a default anchor (`position-anchor`) as the last pass laid them out, into
    /// `out`: what paint moves as their anchors scroll and hides by their `position-visibility`.
    pub fn anchored(&self, out: &mut Vec<Anchored>) {
        match &self.built {
            Some(built) => built.boxes.anchored(out),
            None => out.clear(),
        }
    }

    /// The `position: fixed` boxes the viewport holds, as the last pass laid them out, into `out`: one in a box with a
    /// transform, or another that holds fixed boxes, isn't among them. A host that scrolls the page moves them with
    /// its view of it.
    pub fn pinned(&self, out: &mut Vec<NodeId>) {
        match &self.built {
            Some(built) => built.boxes.pinned(built.doc, out),
            None => out.clear(),
        }
    }

    /// Keeps room for classic scrollbars `width` pixels wide, as a browser does on Windows and Linux: a box with
    /// `overflow: scroll` (or `auto`, once it overflows) lays its content out that much narrower or shorter. The
    /// default, 0, is overlay scrollbars, drawn over the content as on macOS and phones. The next pass lays
    /// everything out again.
    pub fn set_scrollbar_width(&mut self, width: f32) -> Change {
        let change = Change::set(&mut self.scrollbar, width.max(0.0));
        if change.changed() {
            self.built = None;
        }
        change
    }

    pub fn scrollbar_width(&self) -> f32 {
        self.scrollbar
    }

    /// The margins element `node`'s box was last laid out with, `[top, right, bottom, left]`, percentages and `auto`
    /// worked out; before any of them collapse. `None` for an element with no box of its own.
    #[doc(hidden)]
    pub fn used_margin(&self, node: NodeId) -> Option<[f32; 4]> {
        let built = self.built.as_ref()?;
        let at = built.info.get(node.index())?.flow?;
        let m = match built.boxes.parent(at) {
            Some(holder) => built.boxes.physical(holder, at).margin,
            None => built.boxes.layout(at).margin,
        };
        Some([m.top, m.right, m.bottom, m.left])
    }

    /// Lays `display: -ruin-layout(<name>)` out with `layouts` (see [`crate::layout::custom`]) in place of those it had.
    /// The next pass lays everything out again, unless they're the same set.
    pub fn set_layouts(&mut self, layouts: custom::Layouts) -> Change {
        if custom::Layouts::same(&self.layouts, &layouts) {
            return Change::Unchanged;
        }
        self.layouts = layouts;
        self.built = None;
        Change::Changed
    }

    /// Has `rows` say where images are opaque, for a float whose `shape-outside` is one: without it, lines go around
    /// such a float's margin box.
    pub fn set_opaque_rows(&mut self, rows: Arc<dyn OpaqueRows>) -> Change {
        self.opaque = Some(rows);
        Change::Changed
    }

    /// Has the next update read the page out whole, if what's in a box may be drawn apart from it: the host moves one now
    /// ([`crate::dom::Node::placed`]), which what's in it goes with.
    #[doc(hidden)]
    pub fn read_anew(&mut self) {
        self.spliced |= (self.built.as_ref()).is_some_and(|b| b.boxes.has_floats() || b.boxes.has_pulls());
    }

    /// Whether [`Layouter::read_anew`] asks for an update.
    #[doc(hidden)]
    pub fn reads_anew(&self) -> bool {
        self.spliced
    }

    /// The custom layouts it lays out with.
    pub fn layouts(&self) -> &custom::Layouts {
        &self.layouts
    }

    /// The elements of the last pass whose `display: -ruin-layout(<name>)` named a layout that isn't defined, some
    /// more than once, and some that may have been restyled since: they're laid out as `flow-root`.
    #[doc(hidden)]
    pub fn undefined_layouts(&self) -> &[NodeId] {
        self.built.as_ref().map_or(&[], |b| &b.undefined_layouts)
    }

    /// The shared scheduler used for eligible text batches.
    pub fn jobs(&self) -> &Pool {
        &self.jobs
    }

    /// Splits eligible large text batches across `jobs`; small ones stay on the caller.
    pub fn set_jobs(&mut self, jobs: Pool) -> Change {
        self.jobs = jobs;
        Change::Changed
    }

    /// Gives the leaves the lane left without their content (see [`Lane`]) theirs back from `last`, before
    /// anything reads them, and forgets the lane's [`Lane::plan`]: what's done next may change what it found.
    /// False when `last` isn't the layout they're in, so the tree must be built again.
    pub(crate) fn settle(&mut self, last: Option<&mut LayoutResult>) -> bool {
        let lane = &mut self.lane;
        lane.plan.clear();
        if lane.left.is_empty() {
            return true;
        }
        let pass = self.pass;
        let (Some(b), Some(last)) = (&mut self.built, last.filter(|l| l.pass == pass)) else {
            // What held their contents goes with the layout that had them.
            lane.left.clear();
            lane.arcs.clear();
            return false;
        };
        for (l, index) in lane.left.drain(..) {
            let leaf = &mut b.leaves[l as usize];
            leaf.content = last.texts[index as usize]
                .content
                .share(&mut lane.boxes, &mut lane.arcs);
            leaf.stale = false;
        }
        true
    }

    /// [`Layouter::layout`] for changes since `last`, the result of its last pass, in place where it can: when
    /// the only changes are texts, it lays them out again in `last`, with the boxes they move (on a page of a set
    /// height), and puts the boxes that moved in `moved` and the indices of the texts that changed in `texts`.
    /// Otherwise it returns a new result.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        changed: &[NodeId],
        last: &mut LayoutResult,
        moved: &mut Vec<NodeId>,
        texts: &mut Vec<usize>,
    ) -> Option<LayoutResult> {
        profiling::scope!("ruin update layout");
        crate::jobs::with_room_for(styles.deepest, || {
            self.update_here(tree, atoms, styles, engine, viewport, changed, last, moved, texts)
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn update_here(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        changed: &[NodeId],
        last: &mut LayoutResult,
        moved: &mut Vec<NodeId>,
        texts: &mut Vec<usize>,
    ) -> Option<LayoutResult> {
        let spliced = std::mem::take(&mut self.spliced);
        // Texts laid out again where they are don't place the boxes anchored to theirs (see docs/anchor.md).
        let anchored = self.built.as_ref().is_some_and(|b| b.boxes.has_anchors());
        if !spliced
            && !anchored
            && last.pass == self.pass
            && let Some(built) = &mut self.built
            && built.lane(
                tree,
                styles,
                engine,
                viewport,
                changed,
                last,
                texts,
                &mut self.lane,
                &*self.jobs,
            )
        {
            return None;
        }
        let kept = self.settle(Some(&mut *last))
            && match &mut self.built {
                Some(built) => built.update(tree, atoms, styles, engine, viewport, changed),
                None => false,
            };
        if kept
            && !spliced
            && last.pass == self.pass
            && ((!anchored && self.retext(engine, last, texts)) || self.reread(styles, engine, last, moved, texts))
        {
            return None;
        }
        let same = kept && !spliced && changed.is_empty();
        Some(self.pass(tree, atoms, styles, engine, viewport, (kept, same), Some(last)))
    }

    /// Takes in what changed in the document's structure since `last`, the result of its last pass, before
    /// [`Layouter::update`] takes in the styles and texts that changed: the removed nodes' boxes and leaves are let
    /// go of, and each parent's children are made again, from the boxes kept for those it had and new boxes for
    /// the rest, so `ruin::flow` reuses what it measured of everything else. The next update lays the tree out
    /// whole. Returns false when it can't (inline content added or removed, say), and the next update builds the
    /// tree again.
    #[allow(clippy::too_many_arguments)]
    pub fn splice(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        splice: Splice<'_>,
        last: &mut LayoutResult,
    ) -> bool {
        profiling::scope!("ruin splice layout");
        self.spliced = true;
        let ok = self.settle(Some(last))
            && last.pass == self.pass
            && self.built.as_mut().is_some_and(|b| {
                crate::jobs::with_room_for(styles.deepest, || {
                    b.splice(tree, atoms, styles, engine, viewport, splice)
                })
            });
        if !ok && let Some(b) = &mut self.built {
            // Built again by the next update.
            b.info.clear();
        }
        ok
    }

    /// Lays the kept tree out after an update that changed only texts, and reads out again in `last` only the
    /// boxes that moved or changed size and the texts that changed, with what's under them: every other box and
    /// text is where it was, and the tree has the shape it had, so each has the index it had. Returns false, with
    /// `last` as it was, when that won't do: a text is styled by other nodes than it was (see [`same_nodes`]), or
    /// the page's height is automatic and what's read out again may have been its bottom.
    pub(crate) fn reread(
        &mut self,
        styles: &Styles,
        engine: &mut TextEngine,
        last: &mut LayoutResult,
        moved: &mut Vec<NodeId>,
        texts: &mut Vec<usize>,
    ) -> bool {
        // Boxes in vertical writing modes are placed from the far side of the box holding them, which a part
        // read again doesn't know; and what's in columns is moved into them as the layout is read out whole.
        let Some(b) = self
            .built
            .as_mut()
            .filter(|b| !b.restyled && !b.vertical && !b.multicol)
        else {
            return false;
        };
        b.boxes.track_changes(true);
        b.lay_out_boxes(engine);
        b.boxes.track_changes(false);
        let mut roots = std::mem::take(&mut self.rereads);
        roots.clear();
        roots.extend_from_slice(b.boxes.changed());
        roots.extend(b.dirty.iter().map(|&l| b.leaves[l as usize].node));
        // An inline box laid out again may be another size in its line: the text holding it is read out again
        // too, as its glyphs after the box move with it.
        let hosts = roots.len();
        for i in 0..hosts {
            let n = roots[i];
            if let Some(host) = b.boxes.parent(n).filter(|&p| {
                !b.boxes.out_of_flow(n)
                    && matches!(b.boxes.kind(p), Kind::Text(_) | Kind::TextBox(..))
                    && b.boxes.kids_of(p).contains(&n)
            }) {
                roots.push(host);
            }
        }
        roots.order_by_key(|&n| u64::from(n));
        roots.dedup();
        // Only the outermost: what's under one is read with it. Where the box holding each is doesn't change, as
        // it's under none of them.
        let mut tops = std::mem::take(&mut self.reread_tops);
        tops.clear();
        let mut ok = true;
        // Up the tree the items make (see [`Walk::collect`]): an out-of-flow box is under its containing block.
        for &n in &roots {
            let mut up = b.boxes.holder(n);
            let mut under = false;
            while let Some(p) = up {
                if roots.binary_search_by_key(&u64::from(p), |&n| u64::from(n)).is_ok() {
                    under = true;
                    break;
                }
                up = b.boxes.holder(p);
            }
            if under {
                continue;
            }
            let origin = b.boxes.holder(n).and_then(|p| match b.boxes.kind(p) {
                Kind::Document => Some((0.0, 0.0)),
                Kind::Element(dom) | Kind::TextBox(dom, _) => last.box_of(dom).map(|r| (r.rect.x, r.rect.y)),
                Kind::Text(_) | Kind::Anon => None,
            });
            match origin {
                Some(origin) => {
                    // How deep it is, and whether a box it's in clips it, as [`Walk::collect`] finds them.
                    let mut held = std::mem::take(&mut self.held);
                    held.clear();
                    let mut fixed = b.boxes.style(n).position == crate::flow::Position::Fixed;
                    let mut up = b.boxes.holder(n);
                    while let Some(p) = up {
                        if let Kind::Element(dom) | Kind::TextBox(dom, _) = b.boxes.kind(p) {
                            held.push(dom);
                        }
                        fixed |= b.boxes.style(p).position == crate::flow::Position::Fixed;
                        up = b.boxes.holder(p);
                    }
                    let depth = held.len() as u32;
                    // Outermost first, at depth 0.
                    let clipped = fixed
                        || held
                            .iter()
                            .rev()
                            .enumerate()
                            .any(|(d, &dom)| clips_page(styles, dom, d as u32));
                    self.held = held;
                    tops.push(Top {
                        node: n,
                        origin,
                        depth,
                        clipped,
                    });
                }
                None => ok = false,
            }
        }
        let page = last.size.1;
        let read_out = last.texts.len();
        let mut walk = Walk {
            boxes: &b.boxes,
            info: &b.info,
            leaves: &mut b.leaves,
            engine,
            styles,
            out: last,
            flow: &mut self.flow,
            positioned: &mut self.positioned,
            lifted: &mut self.lifted,
            hoisted: [false; 2],
            bottom: 0.0,
            was: 0.0,
            depth: 0,
            clipped: false,
            carried: false,
            cols: None,
            claims: Claims::default(),
            body: None,
            grown: 0,
            texts: read_out,
            last: &mut [],
            from: again::FROM_PAGE,
            steps: None,
            plain: b.boxes.read_plainly(),
            tree: None,
            phased: None,
            climbs: false,
        };
        ok = ok
            && tops.iter().all(|top| {
                (walk.depth, walk.clipped, walk.carried) = (top.depth, top.clipped, false);
                walk.reread(top.node, top.origin, true, moved, texts)
            });
        // An automatic page height is the lowest bottom of all (see [`Built::compute`]). It stays what it was,
        // or grows to a new bottom lower than the rest, when no bottom read out again was the lowest: none of
        // them was lower than the document's own box, which kept its height as it isn't in `roots`, or they
        // all rounded up to less than the page. A bottom margin that changed isn't known as it was.
        if ok && b.viewport.auto_height {
            let doc = b.boxes.filled_height(b.doc);
            ok = !b.boxes.margin_moved() && (walk.was <= doc || walk.was.ceil() < page);
        }
        if ok {
            for top in &tops {
                (walk.depth, walk.clipped, walk.carried) = (top.depth, top.clipped, false);
                walk.reread(top.node, top.origin, false, moved, texts);
            }
            if b.viewport.auto_height {
                walk.out.size.1 = page.max(walk.bottom.ceil());
            }
            b.boxes.read_overs(&mut last.overs);
        }
        self.rereads = roots;
        self.reread_tops = tops;
        ok
    }

    /// Lays out the tree if it's `kept`, or a new one; with `same`, nothing but the viewport changed since the last pass.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pass(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        (kept, same): (bool, bool),
        last: Option<&mut LayoutResult>,
    ) -> LayoutResult {
        // The texts that stay the same are taken from the layout the last pass made, the leaves' texts read out
        // where they say.
        let last = last.filter(|l| l.pass == self.pass);
        let mut first = false;
        if !kept {
            self.builds += 1;
            let old = self.built.take();
            first = old.is_none();
            self.built = Some(Built::new(
                tree,
                atoms,
                styles,
                engine,
                viewport,
                (self.plain_flex, self.scrollbar, &self.layouts, &self.opaque),
                old,
            ));
        }
        if let Some(built) = &mut self.built {
            built.boxes.plain_grid = self.plain_grid;
        }
        let mut out = self.spare.take().unwrap_or_default();
        self.pass += 1;
        out.pass = self.pass;
        let stacks = (&mut self.flow, &mut self.positioned, &mut self.lifted);
        let same = same && last.is_some();
        let again = same && self.steps.hold(self.pass - 1);
        #[cfg(test)]
        {
            self.read_again += usize::from(again);
        }
        // Noted from the first resize on: a page that has none doesn't keep it.
        let read = if again {
            ReadOut::Again(&self.steps)
        } else if same {
            ReadOut::Noted(&mut self.steps)
        } else {
            ReadOut::Whole
        };
        let out = self
            .built
            .as_mut()
            .expect("built")
            .compute(tree, atoms, styles, engine, viewport, out, stacks, last, read);
        if first {
            engine.fit();
        }
        if same {
            self.steps.pass = self.pass;
        }
        out
    }

    /// Lays the texts of the last update out again in `last`, when they're all that changed and every box stays
    /// where it was: each text where the pass put it, as tall as it was. Returns false, with `last` as it was,
    /// when that won't do.
    pub(crate) fn retext(&mut self, engine: &mut TextEngine, last: &mut LayoutResult, texts: &mut Vec<usize>) -> bool {
        // Vertical text is laid out across its frame and turned, and text in columns moved into them: it's laid
        // out again in a pass.
        let Some(b) = self.built.as_mut().filter(|b| !b.moved && !b.vertical && !b.multicol) else {
            return false;
        };
        let mut redo = std::mem::take(&mut self.retexts);
        redo.clear();
        let fits = b.dirty.iter().all(|&l| {
            let leaf = &mut b.leaves[l as usize];
            let Some((index, rect)) = leaf.walked.get() else {
                return false;
            };
            let Some(old) = last.texts.get(index as usize).filter(|t| t.owner == leaf.owner) else {
                return false;
            };
            let (paragraph, align) = leaf.paragraph(engine, rect);
            let fits = paragraph.height == old.paragraph.height;
            redo.push((l, index, paragraph, align));
            fits
        });
        if fits {
            for (l, index, paragraph, align) in redo.drain(..) {
                let t = &mut last.texts[index as usize];
                let leaf = &b.leaves[l as usize];
                t.content = leaf.content.clone().into();
                t.upright = leaf.uprights(t.rect.w);
                t.paragraph = paragraph.into();
                t.align = align;
                texts.push(index as usize);
            }
        }
        redo.clear();
        self.retexts = redo;
        fits
    }

    /// How many times it built the layout tree from scratch, rather than updating the one it kept: for tests of
    /// what's updated in place.
    pub fn builds(&self) -> usize {
        self.builds
    }

    /// Hands back a result that's no longer needed, so the next pass reuses its memory instead of allocating.
    pub fn recycle(&mut self, mut old: LayoutResult) {
        // Let go of the text now: the layout tree fills what nothing else holds again.
        old.texts.clear();
        self.spare = Some(old);
    }
}

pub(crate) fn doc_style(viewport: Viewport, rtl: bool) -> crate::flow::Style {
    crate::flow::Style {
        display: crate::flow::Display::Block,
        // The root element's, as a browser's initial containing block's is.
        direction: if rtl {
            crate::flow::Direction::Rtl
        } else {
            crate::flow::Direction::Ltr
        },
        size: crate::flow::Size {
            width: crate::flow::Dimension::length(viewport.width),
            // The viewport's height even when the page grows to fit: percentage heights at the root and positioned
            // boxes resolve against it, as against a browser's initial containing block, and the page's height is
            // what fills it (see [`Boxes::filled_height`]).
            height: crate::flow::Dimension::length(viewport.height),
        },
        ..Default::default()
    }
}

/// The frame of the root element of `tree`'s writing mode.
pub(crate) fn root_frame(tree: &Tree, styles: &Styles) -> Frame {
    tree.children(tree.root())
        .find_map(|c| styles.get(c))
        .map_or(Frame::Page, |s| Frame::of(s.writing_mode))
}

/// Whether the root element of `tree` is right-to-left.
pub(crate) fn root_rtl(tree: &Tree, styles: &Styles) -> bool {
    tree.children(tree.root())
        .find_map(|c| styles.get(c))
        .is_some_and(|s| s.direction == TextDirection::Rtl)
}
