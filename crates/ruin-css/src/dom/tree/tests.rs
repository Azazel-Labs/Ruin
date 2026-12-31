
use super::*;

fn text(t: &mut Tree, s: &str) -> NodeId {
    t.create(NodeKind::Text(s.into()), Span::default())
}

#[test]
fn links_children_in_order() {
    let mut t = Tree::new();
    let r = t.root();
    let a = text(&mut t, "a");
    let b = text(&mut t, "b");
    let c = text(&mut t, "c");
    t.append(r, a);
    t.append(r, c);
    t.insert_before(c, b);
    let names: Vec<_> = t.children(r).map(|n| t.node(n).text().unwrap().to_string()).collect();
    assert_eq!(names, ["a", "b", "c"]);
    t.detach(b);
    assert_eq!(t.children(r).count(), 2);
    assert_eq!(t.node(c).prev_sibling(), Some(a));
}

#[test]
fn clones_a_subtree_detached_and_in_order() {
    let mut t = Tree::new();
    let r = t.root();
    let p = text(&mut t, "p");
    let a = text(&mut t, "a");
    let b = text(&mut t, "b");
    t.append(r, p);
    t.append(p, a);
    t.append(p, b);
    let copy = t.clone_subtree(p);
    assert_eq!(t.node(copy).parent(), None);
    let names: Vec<_> = t
        .descendants(copy)
        .map(|n| t.node(n).text().unwrap().to_string())
        .collect();
    assert_eq!(names, ["p", "a", "b"]);
    assert!(
        t.descendants(copy)
            .all(|n| n == copy || !t.descendants(p).any(|m| m == n))
    );
    assert_eq!(t.children(r).count(), 1);
}

#[test]
fn removed_ids_go_stale_even_when_the_slot_is_reused() {
    let mut t = Tree::new();
    let r = t.root();
    let a = text(&mut t, "a");
    t.append(r, a);
    t.remove(a);
    assert!(t.get(a).is_none());
    let b = text(&mut t, "b");
    assert_eq!(a.index(), b.index());
    assert!(t.get(a).is_none());
    assert_eq!(t.node(b).text(), Some("b"));
    assert_eq!(t.len(), 2);
    assert_ne!(a.to_bits(), b.to_bits(), "the bits tell a reused slot apart");
    assert_eq!(NodeId::from_bits(b.to_bits()), Some(b));
    assert_eq!(NodeId::from_bits(a.to_bits()), Some(a));
    assert!(t.get(NodeId::from_bits(a.to_bits()).unwrap()).is_none());
    assert_ne!(r.to_bits(), 0);
    assert_eq!(NodeId::from_bits(0), None);
    assert_eq!(NodeId::from_bits(12), None, "no generation");
}

#[test]
fn a_trees_ids_name_nothing_in_another() {
    let build = || {
        let mut t = Tree::new();
        let r = t.root();
        let a = text(&mut t, "a");
        t.append(r, a);
        (t, a)
    };
    let ((one, a), (mut two, b)) = (build(), build());
    assert_eq!(a.index(), b.index());
    assert!(one.get(b).is_none() && two.get(a).is_none());
    assert!(two.get(one.root()).is_none());
    // Though each has the same number in its own, and once its place is used again, another.
    assert_eq!(one.number(a), two.number(b));
    two.remove(b);
    let c = text(&mut two, "c");
    assert_eq!((c.index(), one.get(c).is_none()), (a.index(), true));
    assert_ne!(two.number(b), two.number(c));
    // Unless a test asks for two that compare.
    let ((one, a), (two, b)) = numbered_alike(|| (build(), build()));
    assert_eq!((a, one.root()), (b, two.root()));
    assert_ne!(build().1, a);
    // A copy of a tree has the same nodes.
    assert_eq!(one.clone().node(a).text(), Some("a"));
}

#[test]
fn generations_of_trees_are_far_apart() {
    assert_eq!(generation_of(0).get(), 1);
    for trees in [10_u32, 1000, 100_000] {
        let mut starts: Vec<u32> = (0..trees).map(|n| generation_of(n).get()).collect();
        starts.sort_unstable();
        let least = starts.windows(2).map(|w| w[1] - w[0]).min().unwrap();
        assert!(least > (1 << 31) / trees / 3, "{trees} trees, {least} apart");
    }
}

#[test]
fn the_last_generation_goes_on_at_the_first() {
    let mut t = Tree::new();
    t.first = NonZeroU32::new(LAST_GENERATION).unwrap();
    let a = text(&mut t, "a");
    assert_eq!(a.to_bits() >> 63, 0);
    t.remove(a);
    let b = text(&mut t, "b");
    assert_eq!((b.index(), b.generation.get()), (a.index(), 1));
    assert_ne!(t.number(b), t.number(a));
}

#[test]
fn descendants_in_document_order() {
    let mut t = Tree::new();
    let r = t.root();
    let ids: Vec<_> = (0..4).map(|i| text(&mut t, &i.to_string())).collect();
    t.append(r, ids[0]);
    t.append(ids[0], ids[1]);
    t.append(ids[0], ids[2]);
    t.append(r, ids[3]);
    let order: Vec<_> = t.descendants(r).skip(1).collect();
    assert_eq!(order, ids);
    assert_eq!(t.descendants(ids[0]).count(), 3);
    assert_eq!(t.ancestors(ids[2]).collect::<Vec<_>>(), [ids[0], r]);
}

#[test]
fn generated_boxes_are_rendered_but_never_children() {
    let mut t = Tree::new();
    let r = t.root();
    let [owner, child, before, inner, after] = ["o", "c", "b", "i", "a"].map(|s| text(&mut t, s));
    t.append(r, owner);
    t.append(owner, child);
    t.set_generated(owner, 0, before);
    t.append(before, inner);
    t.set_generated(owner, 1, after);
    assert_eq!(t.children(owner).collect::<Vec<_>>(), [child]);
    assert_eq!(t.rendered(owner).collect::<Vec<_>>(), [before, child, after]);
    let walked: Vec<_> = std::iter::successors(Some(before), |&n| t.next_rendered(n)).collect();
    assert_eq!(walked, [before, child, after]);
    assert_eq!(t.descendants(r).skip(1).collect::<Vec<_>>(), [owner, child]);
    assert_eq!(t.descendants(before).collect::<Vec<_>>(), [before, inner]);
    assert!(t.is_generated(before) && !t.is_generated(inner) && !t.is_generated(child));
    assert_eq!(t.outside_generated(inner), owner);
    assert_eq!(t.outside_generated(child), child);
    // Taking one away leaves the children as they were.
    t.remove(after);
    assert_eq!(t.rendered(owner).collect::<Vec<_>>(), [before, child]);
    assert_eq!(t.children(owner).collect::<Vec<_>>(), [child]);
    // Removing the element frees its generated boxes too.
    let live = t.len();
    t.remove(owner);
    assert_eq!(t.len(), live - 4);
    assert!(t.get(inner).is_none() && !t.has_generated());
}
