//! Where popups go, and what an icon part shows: done the same way by every front end.

use crate::document::{Document, NodeId, Rect};

/// Which side of its anchor a popup opens on first: [`place_popup`] takes the other when that one has no room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupSide {
    /// Under the anchor, its left edges lined up: a menu bar's menu, a picker's list, a tooltip.
    Below,
    /// Over the anchor, its left edges lined up.
    Above,
    /// Right of the anchor, its top edges lined up: a submenu.
    Right,
    /// Left of the anchor, its top edges lined up.
    Left,
}

impl PopupSide {
    fn opposite(self) -> PopupSide {
        match self {
            PopupSide::Below => PopupSide::Above,
            PopupSide::Above => PopupSide::Below,
            PopupSide::Right => PopupSide::Left,
            PopupSide::Left => PopupSide::Right,
        }
    }

    fn vertical(self) -> bool {
        matches!(self, PopupSide::Below | PopupSide::Above)
    }
}

/// Places popup `popup` (a `position: fixed` box, a [`crate::components::POPUP`] or a [`crate::components::TOOLTIP`]) beside `anchor`, a
/// box on the page (a point is an empty one), `gap` pixels off it, on `side` or else the opposite side, as
/// menus and tooltips do at a screen's edge:
///
/// - It takes `side` if it fits there, and else the opposite side if it fits there. Where both fit, it takes the
///   one covering less of `avoid` (the boxes of other popups open now, such as the menu a submenu came from), so
///   popups open beside each other rather than over each other; `side` wins a tie. Where neither fits, it takes
///   the one with more room and is moved back into view, over the anchor.
/// - Along the anchor, it's lined up with the anchor's start (left or top edge), or with its end when that runs
///   out of the view, so a menu near the right edge opens leftward from its header and a context menu leftward
///   from the pointer; else it's moved back into view.
///
/// It's moved with a translate, so placing it restyles nothing. A popup not drawn yet has no size to place it by:
/// it's kept hidden (class `ru-placing`) until it's placed again once drawn, so it isn't seen on one side and then
/// jump to the other. Place it every frame it's open. Returns the box it's placed in, to add to the next popup's
/// `avoid`, or `None` while it's not drawn yet.
pub fn place_popup(
    doc: &mut Document,
    popup: NodeId,
    anchor: Rect,
    side: PopupSide,
    gap: f32,
    avoid: &[Rect],
) -> Option<Rect> {
    // On the page from the start: a fixed box it doesn't place holds its place in the window as the page scrolls.
    if doc.translate(popup).is_none() {
        doc.set_translate(popup, Some((0.0, 0.0)));
    }
    let drawn = doc.drawn_rect(popup);
    doc.set_class(popup, "ru-placing", drawn.is_none());
    let size = drawn.map_or((0.0, 0.0), |r| (r.w, r.h));
    // Its translate is from where it's drawn without it. A translated ancestor (a window, a menu's popup) doesn't
    // hold a fixed box, as a CSS transform would: the box isn't drawn in it, and isn't moved by it.
    let origin = match (drawn, doc.translate(popup)) {
        (Some(r), Some((tx, ty))) => (r.x - tx, r.y - ty),
        (Some(r), None) => (r.x, r.y),
        // Not drawn yet: where a fixed box with no offsets lands, the page's corner, until it's placed again.
        _ => (0.0, 0.0),
    };
    let view = doc.current().map_or((f32::INFINITY, f32::INFINITY), |f| {
        (f.viewport.width, f.viewport.height)
    });
    // In the part of the page the window shows.
    let (sx, sy) = doc.page_scroll();
    let seen = |r: Rect| Rect {
        x: r.x - sx,
        y: r.y - sy,
        ..r
    };
    let avoid: Vec<Rect> = avoid.iter().map(|&r| seen(r)).collect();
    let (x, y) = placement(view, size, seen(anchor), side, gap, &avoid);
    let (x, y) = (x + sx, y + sy);
    doc.set_translate(popup, Some(((x - origin.0).round(), (y - origin.1).round())));
    drawn.map(|_| Rect {
        x,
        y,
        w: size.0,
        h: size.1,
    })
}

/// Where a popup of `size` goes in a view of `view` ([`place_popup`]): its top-left corner.
pub(crate) fn placement(
    view: (f32, f32),
    size: (f32, f32),
    anchor: Rect,
    side: PopupSide,
    gap: f32,
    avoid: &[Rect],
) -> (f32, f32) {
    // Where it goes on side `s`, and how far past the view's edge that is across the anchor (main axis).
    let at = |s: PopupSide| {
        let main = match s {
            PopupSide::Below => anchor.y + anchor.h + gap,
            PopupSide::Above => anchor.y - gap - size.1,
            PopupSide::Right => anchor.x + anchor.w + gap,
            PopupSide::Left => anchor.x - gap - size.0,
        };
        let (room, len) = if s.vertical() {
            (view.1, size.1)
        } else {
            (view.0, size.0)
        };
        let over = (-main).max(0.0) + (main + len - room).max(0.0);
        let main = main.min(room - len).max(0.0);
        // Along the anchor: its start, else its end, else clamped.
        let (start, a_len, room, len) = if s.vertical() {
            (anchor.x, anchor.w, view.0, size.0)
        } else {
            (anchor.y, anchor.h, view.1, size.1)
        };
        let cross = if start + len <= room || start + a_len - len < 0.0 {
            start
        } else {
            start + a_len - len
        };
        let cross = cross.min(room - len).max(0.0);
        let (x, y) = if s.vertical() { (cross, main) } else { (main, cross) };
        (x, y, over)
    };
    let covered = |(x, y): (f32, f32)| -> f32 {
        avoid
            .iter()
            .map(|r| {
                let w = (x + size.0).min(r.x + r.w) - x.max(r.x);
                let h = (y + size.1).min(r.y + r.h) - y.max(r.y);
                w.max(0.0) * h.max(0.0)
            })
            .sum()
    };
    let first = at(side);
    let second = at(side.opposite());
    let pick = match (first.2 <= 0.5, second.2 <= 0.5) {
        (true, false) => first,
        (false, true) => second,
        (true, true) if covered((second.0, second.1)) < covered((first.0, first.1)) => second,
        (true, true) => first,
        (false, false) if second.2 < first.2 => second,
        (false, false) => first,
    };
    (pick.0, pick.1)
}

/// Shows `icon` in icon part `part` (a tool's, a tree row's): a short text, a glyph of the page's font, or the
/// markup of an inline `<svg>` (one of [`crate::components::icons`], or the app's own), which the theme sizes to the icon and
/// draws in the text's color. Writes nothing when it already shows `icon`, so it can be called every frame.
pub fn set_icon(doc: &mut Document, part: NodeId, icon: &str) {
    let markup = icon.starts_with('<');
    let shown = attr(doc, part, "data-icon");
    if markup {
        if shown == Some(icon) {
            return;
        }
        clear(doc, part);
        _ = doc.insert_html(part, None, icon);
        doc.set_attr(part, "data-icon", Some(icon));
        return;
    }
    if shown.is_some() {
        clear(doc, part);
        doc.set_attr(part, "data-icon", None);
    }
    match doc.tree().node(part).first_child() {
        Some(text) if doc.tree().get(text).and_then(|n| n.text()).is_some() => {
            doc.set_text(text, icon);
        }
        _ => {
            clear(doc, part);
            _ = doc.create_text(part, None, icon);
        }
    }
}

/// Element `node`'s attribute `name`.
fn attr<'d>(doc: &'d Document, node: NodeId, name: &str) -> Option<&'d str> {
    let name = doc.atoms().get(name)?;
    Some(&*doc.tree().element(node)?.attr(name)?.value)
}

fn clear(doc: &mut Document, node: NodeId) {
    while let Some(c) = doc.tree().node(node).first_child() {
        if doc.remove(c).is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PopupSide, placement};
    use crate::document::Rect;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    const VIEW: (f32, f32) = (800.0, 600.0);

    #[test]
    fn a_popup_opens_on_its_side_when_it_fits() {
        let at = placement(
            VIEW,
            (100.0, 50.0),
            rect(10.0, 10.0, 40.0, 20.0),
            PopupSide::Below,
            4.0,
            &[],
        );
        assert_eq!(at, (10.0, 34.0));
    }

    #[test]
    fn a_popup_flips_to_the_other_side_at_an_edge() {
        // A tooltip under a button at the bottom goes over it.
        let at = placement(
            VIEW,
            (100.0, 50.0),
            rect(10.0, 570.0, 40.0, 20.0),
            PopupSide::Below,
            4.0,
            &[],
        );
        assert_eq!(at, (10.0, 516.0));
        // A submenu at the right edge opens to the left of its item.
        let at = placement(
            VIEW,
            (150.0, 80.0),
            rect(600.0, 100.0, 180.0, 24.0),
            PopupSide::Right,
            0.0,
            &[],
        );
        assert_eq!(at, (450.0, 100.0));
    }

    #[test]
    fn along_its_anchor_a_popup_lines_up_with_the_end_at_an_edge() {
        // A menu bar's last menu lines its right edge up with its header's.
        let at = placement(
            VIEW,
            (200.0, 100.0),
            rect(700.0, 0.0, 60.0, 24.0),
            PopupSide::Below,
            0.0,
            &[],
        );
        assert_eq!(at, (560.0, 24.0));
        // A context menu near the right edge opens leftward from the pointer.
        let at = placement(
            VIEW,
            (200.0, 100.0),
            rect(750.0, 300.0, 0.0, 0.0),
            PopupSide::Below,
            0.0,
            &[],
        );
        assert_eq!(at, (550.0, 300.0));
        // A submenu near the bottom lines its bottom up with its item's.
        let at = placement(
            VIEW,
            (150.0, 200.0),
            rect(100.0, 500.0, 180.0, 24.0),
            PopupSide::Right,
            0.0,
            &[],
        );
        assert_eq!(at, (280.0, 324.0));
    }

    #[test]
    fn a_popup_with_no_room_either_side_takes_the_roomier_and_stays_in_view() {
        let at = placement(
            VIEW,
            (100.0, 400.0),
            rect(10.0, 250.0, 40.0, 20.0),
            PopupSide::Below,
            0.0,
            &[],
        );
        // Below has 330px, above 250px: below, moved up into view.
        assert_eq!(at, (10.0, 200.0));
        // Bigger than the view: its top-left stays in view.
        let at = placement(
            VIEW,
            (900.0, 700.0),
            rect(10.0, 10.0, 0.0, 0.0),
            PopupSide::Below,
            0.0,
            &[],
        );
        assert_eq!(at, (0.0, 0.0));
    }

    #[test]
    fn a_popup_opens_away_from_other_open_popups() {
        // Room below and above; an open popup below: it opens above.
        let open = [rect(0.0, 330.0, 300.0, 200.0)];
        let anchor = rect(10.0, 300.0, 40.0, 20.0);
        let at = placement(VIEW, (100.0, 50.0), anchor, PopupSide::Below, 4.0, &open);
        assert_eq!(at, (10.0, 246.0));
        // Nothing in the way: below, as asked.
        let at = placement(VIEW, (100.0, 50.0), anchor, PopupSide::Below, 4.0, &[]);
        assert_eq!(at, (10.0, 324.0));
    }
}
