//! What a page's live regions say as they change: `aria-live`, and the `alert`, `status` and `log` roles.
//!
//! A platform's screen reader works this out from the tree itself, and so does a browser. An [`Announcer`] is for hosts
//! that have neither: an engine that hands text to the system's speech, a console's narrator or a game's own.

use crate::dom::NodeId;
use crate::hash::FastMap;
use ruin_css::sort::Sort as _;

use crate::document::access::name::{collapse, push_words};
use crate::document::{AccessNode, AccessStates, AccessTree, Live, Relevant, Role};

/// Something to say, as [`Announcer::update`] found it in a live region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    /// The live region it's from.
    pub node: NodeId,
    /// [`Live::Assertive`] interrupts what's being said, [`Live::Polite`] waits for it to end. Never [`Live::Off`].
    pub live: Live,
    /// What was added or changed, white space collapsed; of an `aria-atomic` region, all it says, after its label.
    pub text: String,
    /// The text went, in a region that says so (`aria-relevant="removals"` or `all`).
    pub removed: bool,
}

/// Follows a page's live regions from one [`AccessTree`] to the next, and says what they announce, by ARIA's rules:
/// `aria-live`, `aria-atomic`, `aria-relevant` and `aria-busy`.
///
/// ```
/// use ruin::{Announcer, Document, User, Viewport};
///
/// let size = Viewport { width: 400.0, height: 300.0, auto_height: false };
/// let mut doc = Document::from_html("page.html", r#"<p role="status" id="saved">Not saved</p>"#);
/// doc.update(size);
/// let mut announcer = Announcer::default();
/// // What's there to begin with isn't news.
/// assert!(announcer.update(&doc.access_tree(User::FIRST)).is_empty());
///
/// let saved = doc.element_by_id("saved").unwrap();
/// doc.set_text(saved, "Saved");
/// doc.update(size);
/// let said = announcer.update(&doc.access_tree(User::FIRST));
/// assert_eq!(said[0].text, "Saved");
/// ```
#[derive(Debug, Default)]
pub struct Announcer {
    started: bool,
    said: FastMap<NodeId, Said>,
}

/// A piece of a live region's text, as it last was.
#[derive(Clone, Debug)]
struct Said {
    text: String,
    region: NodeId,
    live: Live,
    /// Its going is announced.
    removals: bool,
}

/// What a node's place in the tree means for changes in it.
#[derive(Clone, Copy, Default)]
struct Place {
    region: Option<(NodeId, Live)>,
    /// Where `aria-atomic` was last said, and what it was.
    atomic: Option<(usize, bool)>,
    relevant: Option<Relevant>,
    busy: bool,
}

/// What one announcement gathers: the changes of a region, or those of an atomic part of one.
struct Group {
    /// The atomic part's index in the tree.
    atomic: Option<usize>,
    said: Announcement,
}

impl Announcer {
    /// Takes in the page as it is now, and gives what its live regions have to say since the last time, in the page's
    /// order. The first time there's nothing, as a page isn't read out by its live regions when it opens; a region
    /// that comes later is announced with what's in it.
    ///
    /// A region that's `aria-busy="true"` says nothing until it's done, and then what changed since it started.
    pub fn update(&mut self, tree: &AccessTree) -> Vec<Announcement> {
        let first = !std::mem::replace(&mut self.started, true);
        let mut before = std::mem::take(&mut self.said);
        let mut groups: Vec<Group> = Vec::new();
        let mut busy_regions: Vec<NodeId> = Vec::new();
        let mut places: Vec<Place> = Vec::with_capacity(tree.nodes.len());
        for (i, n) in tree.nodes.iter().enumerate() {
            // A parent comes before what's in it.
            let up = n.parent.and_then(|p| tree.index.get(&p)).map(|&p| places[p as usize]);
            let mut at = up.unwrap_or_default();
            match n.live {
                Some(Live::Off) => at.region = None,
                Some(live) => at.region = Some((n.node, live)),
                None => {}
            }
            if let Some(atomic) = n.atomic {
                at.atomic = Some((i, atomic));
            }
            at.relevant = n.relevant.or(at.relevant);
            at.busy |= n.states.contains(AccessStates::BUSY);
            places.push(at);
            let Some((region, live)) = at.region else { continue };
            if at.busy && !busy_regions.contains(&region) {
                busy_regions.push(region);
            }
            let text = own_text(n);
            let was = before.remove(&n.node);
            if at.busy {
                // As it was before: what's different once it's done is news then.
                if let Some(was) = was {
                    self.said.insert(n.node, was);
                }
                continue;
            }
            if text.is_empty() {
                // Emptied: gone, as far as what it says.
                if let Some(was) = was {
                    before.insert(n.node, was);
                }
                continue;
            }
            let relevant = at.relevant.unwrap_or(DEFAULT);
            let news = match &was {
                None => relevant.contains(Relevant::ADDITIONS),
                Some(was) => was.text != text && relevant.contains(Relevant::TEXT),
            };
            if news && !first {
                let atomic = at.atomic.filter(|&(_, on)| on).map(|(at, _)| at);
                match groups.iter_mut().find(|g| g.said.node == region && g.atomic == atomic) {
                    // An atomic part is said once, whole.
                    Some(_) if atomic.is_some() => {}
                    Some(g) => push_words(&mut g.said.text, &text),
                    None => groups.push(Group {
                        atomic,
                        said: Announcement {
                            node: region,
                            live,
                            text: atomic.map_or_else(|| text.clone(), |a| whole_text(tree, a)),
                            removed: false,
                        },
                    }),
                }
            }
            self.said.insert(
                n.node,
                Said {
                    text,
                    region,
                    live,
                    removals: relevant.contains(Relevant::REMOVALS),
                },
            );
        }
        let mut out: Vec<Announcement> = groups.into_iter().map(|g| g.said).collect();
        self.note_removed(before, tree, &busy_regions, &mut out);
        out
    }

    /// Adds what went from regions that announce it, and keeps for later what went from ones that are busy.
    fn note_removed(
        &mut self,
        gone: FastMap<NodeId, Said>,
        tree: &AccessTree,
        busy: &[NodeId],
        out: &mut Vec<Announcement>,
    ) {
        // A map has no order: the oldest nodes first, the same each time.
        let mut gone: Vec<_> = gone.into_iter().collect();
        gone.order_by_key(|(n, _)| n.to_bits());
        let kept = out.len();
        for (node, was) in gone {
            if busy.contains(&was.region) {
                self.said.insert(node, was);
                continue;
            }
            // A region that went itself says nothing of it.
            if !was.removals || tree.get(was.region).is_none() {
                continue;
            }
            match out[kept..].iter_mut().find(|a| a.node == was.region) {
                Some(a) => push_words(&mut a.text, &was.text),
                None => out.push(Announcement {
                    node: was.region,
                    live: was.live,
                    text: was.text,
                    removed: true,
                }),
            }
        }
    }
}

/// What `aria-relevant` is when the page doesn't say: `additions text`.
const DEFAULT: Relevant = Relevant::ADDITIONS.or(Relevant::TEXT);

/// What `n` says that nothing in it does: a run of text, or an element with nothing in it, by its name and value.
fn own_text(n: &AccessNode) -> String {
    if !n.children.is_empty() {
        return String::new();
    }
    let mut out = collapse(&n.name);
    if n.role != Role::StaticText
        && let Some(v) = &n.value
        && *v != out
    {
        push_words(&mut out, v);
    }
    out
}

/// All that the node at `at` says, after its label.
fn whole_text(tree: &AccessTree, at: usize) -> String {
    text_of(tree, &tree.nodes[at])
}

/// All that `n` says, after its label.
pub(super) fn text_of(tree: &AccessTree, n: &AccessNode) -> String {
    if n.children.is_empty() {
        return own_text(n);
    }
    let mut out = String::new();
    if !n.role.named_by_content() {
        push_words(&mut out, &n.name);
    }
    add_text(tree, n, &mut out);
    out
}

fn add_text(tree: &AccessTree, n: &AccessNode, out: &mut String) {
    push_words(out, &own_text(n));
    for c in n.children.iter().filter_map(|&c| tree.get(c)) {
        add_text(tree, c, out);
    }
}

impl AccessTree {
    /// Whether a change in `n` is announced with the rest of what `aria-atomic` was said on.
    #[cfg(feature = "access")]
    pub(super) fn is_atomic(&self, n: &AccessNode) -> bool {
        std::iter::successors(Some(n), |n| n.parent.and_then(|p| self.get(p)))
            .find_map(|n| n.atomic)
            .unwrap_or(false)
    }
}
