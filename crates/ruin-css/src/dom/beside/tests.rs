
use super::super::{NodeKind, Span};
use super::*;

fn text(t: &mut Tree, s: &str) -> NodeId {
    t.create(NodeKind::Text(s.into()), Span::default())
}

#[test]
fn boxes_beside_a_scroll_container_are_rendered_as_its_siblings() {
    let mut t = Tree::new();
    let r = t.root();
    let [p, before, scroller, item, after, start, end, group, marker] =
        ["p", "b", "s", "i", "a", "<", ">", "g", "m"].map(|s| text(&mut t, s));
    t.append(r, p);
    for n in [before, scroller, after] {
        t.append(p, n);
    }
    t.append(scroller, item);
    t.put_beside(scroller, 1, start);
    t.put_beside(scroller, 2, end);
    t.put_beside(scroller, 4, group);
    t.set_beside(scroller, |b| b.group_after = true);
    t.append(group, marker);
    t.set_scroll_marker(item, marker);
    assert_eq!(t.children(p).collect::<Vec<_>>(), [before, scroller, after]);
    let all = [before, scroller, start, end, group, after];
    assert_eq!(t.rendered(p).collect::<Vec<_>>(), all);
    let walked: Vec<_> = std::iter::successors(Some(before), |&n| t.next_rendered(n)).collect();
    assert_eq!(walked, all);
    assert_eq!(
        t.focus_order(r).skip(2).collect::<Vec<_>>(),
        [before, group, marker, start, end, scroller, item, after]
    );
    assert_eq!(t.inside_scroll_part(marker), Some((marker, item)));
    assert_eq!(t.marker_scroller(marker), Some(scroller));
    // Before it, the group comes first.
    t.set_beside(scroller, |b| b.group_after = false);
    assert_eq!(
        t.rendered(p).collect::<Vec<_>>(),
        [before, group, scroller, start, end, after]
    );
    // They move with it, and go with it; a marker goes with its element.
    t.append(r, scroller);
    assert_eq!(t.rendered(r).collect::<Vec<_>>(), [p, group, scroller, start, end]);
    assert_eq!(t.node(start).parent(), Some(r));
    t.remove(item);
    assert!(t.get(marker).is_none() && t.get(group).is_some());
    t.remove(scroller);
    assert!([start, end, group].iter().all(|&n| t.get(n).is_none()) && !t.has_beside());
    assert_eq!(t.scroll_parts().count(), 0);
}

#[test]
fn a_first_letter_is_rendered_right_before_what_its_text_is_in() {
    use crate::dom::{LETTER, Letter};
    let mut t = Tree::new();
    let r = t.root();
    let [p, a, scroller, z, letter, start, group, quote, end] =
        ["p", "a", "s", "z", "l", "<", "g", "q", "e"].map(|s| text(&mut t, s));
    t.append(r, p);
    for n in [a, scroller, z] {
        t.append(p, n);
    }
    t.put_beside(scroller, 1, start);
    t.put_beside(scroller, 4, group);
    let of = |before| Letter {
        owner: p,
        before,
        text: scroller,
        len: 1,
    };
    t.set_first_letter(p, letter, of(scroller));
    let all = [a, group, letter, scroller, start, z];
    assert_eq!(t.rendered(p).collect::<Vec<_>>(), all);
    let walked: Vec<_> = std::iter::successors(Some(a), |&n| t.next_rendered(n)).collect();
    assert_eq!(walked, all);
    assert_eq!(t.children_beside(p).collect::<Vec<_>>(), [a, group, scroller, start, z]);
    // Before a child with no boxes, and before the element's own generated boxes.
    t.remove(start);
    t.remove(group);
    t.set_generated(p, 0, quote);
    t.set_generated(p, 1, end);
    for (before, all) in [
        (quote, [letter, quote, a, scroller, z, end]),
        (a, [quote, letter, a, scroller, z, end]),
        (z, [quote, a, scroller, letter, z, end]),
        (end, [quote, a, scroller, z, letter, end]),
    ] {
        t.move_first_letter(p, of(before));
        assert_eq!(t.rendered(p).collect::<Vec<_>>(), all);
        let walked: Vec<_> = std::iter::successors(Some(all[0]), |&n| t.next_rendered(n)).collect();
        assert_eq!(walked, all);
    }
    // Only the text it's from starts later, and only while the letter is there.
    assert_eq!([t.letter_len(scroller), t.letter_len(a)], [1, 0]);
    assert_eq!(t.generated(p)[LETTER], Some(letter));
    t.remove(letter);
    assert_eq!(t.letter_len(scroller), 0);
    assert_eq!(t.rendered(p).collect::<Vec<_>>(), [quote, a, scroller, z, end]);
}
