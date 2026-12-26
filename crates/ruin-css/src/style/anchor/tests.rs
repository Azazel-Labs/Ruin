use super::*;
use crate::style::props::{Decl, parse};
use crate::style::token::tokenize;
use crate::style::values::{FontUnits, LengthAuto, LengthCtx, Size};

const CTX: LengthCtx = LengthCtx {
    font_size: 20.0,
    line_height: 30.0,
    root_font_size: 16.0,
    root_line_height: 24.0,
    viewport: (800.0, 600.0),
    container: (800.0, 600.0),
    units: FontUnits::DEFAULT,
    root_units: FontUnits::DEFAULT,
};

fn decl(name: &str, value: &str) -> Option<Decl> {
    parse(name, &tokenize(value)).ok()?.into_iter().next()
}

fn inset(value: &str) -> Length {
    match decl("top", value) {
        Some(Decl::Inset(0, LengthAuto::Length(l))) => l,
        d => panic!("{value}: {d:?}"),
    }
}

/// What `l` resolves to with every anchor 100px from the containing block's start edges and 40 by 20.
fn resolve(l: Length) -> f32 {
    let Length::Calc(c) = l else {
        return l.resolve(0.0, &CTX);
    };
    c.resolve_anchored(0.0, &CTX, |a| {
        Some(match a.get().what {
            AnchorWhat::At { vertical, at, from_end } => {
                let (start, size) = if vertical { (100.0, 20.0) } else { (100.0, 40.0) };
                let pos = start + at * size;
                if from_end { 500.0 - pos } else { pos }
            }
            AnchorWhat::Size(AnchorSize::Width) => 40.0,
            AnchorWhat::Size(_) => 20.0,
            AnchorWhat::Side(_) => return None,
        })
    })
}

fn settled(l: Length, prop: AnchorProp) -> Option<Length> {
    settle(l, prop, true, false)
}

#[test]
fn anchor_functions_parse_only_where_css_allows_them() {
    assert!(matches!(inset("anchor(--menu bottom)"), Length::Calc(c) if c.has_anchor()));
    assert!(matches!(inset("calc(anchor(bottom) + 4px)"), Length::Calc(c) if c.has_anchor()));
    assert!(matches!(
        decl("width", "anchor-size(width)"),
        Some(Decl::Width(Size::Length(Length::Calc(_))))
    ));
    assert!(decl("margin-left", "anchor-size(--a height, 2px)").is_some());
    assert!(decl("inset-block-start", "anchor(top)").is_some());
    // `anchor()` is for insets; neither is a padding or a gap.
    assert!(decl("width", "anchor(left)").is_none());
    assert!(decl("padding-top", "anchor-size(height)").is_none());
    assert!(decl("gap", "anchor-size(width)").is_none());
    // A side, and at most one name; `anchor-size()` sizes.
    assert!(decl("top", "anchor(--a)").is_none());
    assert!(decl("top", "anchor(--a --b top)").is_none());
    assert!(decl("top", "anchor(--a width)").is_none());
    assert!(decl("top", "anchor(--a top,)").is_none());
}

#[test]
fn names_are_interned() {
    assert!(AnchorName::new("--tip") == AnchorName::new("--tip"));
    assert!(AnchorName::new("--tip") != AnchorName::new("--top"));
    assert_eq!(AnchorName::new("--tip").as_str(), "--tip");
    assert!(matches!(decl("anchor-name", "--a, --b"), Some(Decl::AnchorName(n)) if n.len() == 2));
    assert!(matches!(
        decl("position-anchor", "--a"),
        Some(Decl::PositionAnchor(Some(_)))
    ));
    assert!(decl("anchor-name", "a").is_none());
}

#[test]
fn sides_settle_into_points_across_the_anchor() {
    // top: anchor(bottom) is the anchor's bottom edge, 100 + 20 down.
    assert_eq!(
        resolve(settled(inset("anchor(bottom)"), AnchorProp::Inset(0)).unwrap()),
        120.0
    );
    assert_eq!(
        resolve(settled(inset("anchor(center)"), AnchorProp::Inset(0)).unwrap()),
        110.0
    );
    assert_eq!(
        resolve(settled(inset("anchor(25%)"), AnchorProp::Inset(3)).unwrap()),
        110.0
    );
    // bottom: anchor(top) is measured from the containing block's bottom edge.
    assert_eq!(
        resolve(settled(inset("anchor(top)"), AnchorProp::Inset(2)).unwrap()),
        400.0
    );
    // inside and outside are the same and the far side of the inset's.
    assert_eq!(
        resolve(settled(inset("anchor(outside)"), AnchorProp::Inset(3)).unwrap()),
        140.0
    );
    assert_eq!(
        resolve(settled(inset("anchor(inside)"), AnchorProp::Inset(1)).unwrap()),
        360.0
    );
    // start is the right edge right to left.
    let rtl = settle(inset("anchor(start)"), AnchorProp::Inset(3), true, true).unwrap();
    assert_eq!(resolve(rtl), 140.0);
    assert_eq!(
        resolve(settled(inset("calc(anchor(bottom) + 4px)"), AnchorProp::Inset(0)).unwrap()),
        124.0
    );
}

#[test]
fn a_function_that_means_nothing_is_its_fallback() {
    // A horizontal side in a vertical inset.
    assert_eq!(
        settled(inset("anchor(left, 7px)"), AnchorProp::Inset(0)),
        Some(Length::Px(7.0))
    );
    assert_eq!(settled(inset("anchor(left)"), AnchorProp::Inset(0)), None);
    // Any, on a box that isn't absolutely positioned.
    assert_eq!(
        settle(inset("anchor(top, 1em)"), AnchorProp::Inset(0), false, false),
        Some(Length::Em(1.0))
    );
    let nested = settle(
        inset("anchor(top, anchor(bottom, 3px))"),
        AnchorProp::Inset(0),
        false,
        false,
    );
    assert_eq!(nested, Some(Length::Px(3.0)));
    assert_eq!(settle(inset("anchor(top)"), AnchorProp::Inset(0), false, false), None);
    // An anchor that isn't there is its fallback too; NaN without one.
    let Length::Calc(c) = settled(inset("anchor(top, 9px)"), AnchorProp::Inset(0)).unwrap() else {
        panic!()
    };
    assert_eq!(c.resolve_anchored(0.0, &CTX, |_| None), 9.0);
    let Length::Calc(c) = settled(inset("anchor(top)"), AnchorProp::Inset(0)).unwrap() else {
        panic!()
    };
    assert!(c.resolve_anchored(0.0, &CTX, |_| None).is_nan());
    assert_eq!(c.to_px(&CTX), None);
}

#[test]
fn sizes_settle_along_their_axis() {
    let Some(Decl::Width(Size::Length(w))) = decl("width", "anchor-size()") else {
        panic!()
    };
    assert_eq!(resolve(settled(w, AnchorProp::Size { vertical: false }).unwrap()), 40.0);
    assert_eq!(resolve(settled(w, AnchorProp::Size { vertical: true }).unwrap()), 20.0);
    let Some(Decl::Width(Size::Length(w))) = decl("width", "calc(anchor-size(height) * 2)") else {
        panic!()
    };
    assert_eq!(resolve(settled(w, AnchorProp::Size { vertical: false }).unwrap()), 40.0);
    let Some(Decl::Width(Size::Length(w))) = decl("width", "anchor-size(block)") else {
        panic!()
    };
    assert_eq!(resolve(settled(w, AnchorProp::Margin(1)).unwrap()), 20.0);
}

/// An axis's first and last cells.
type Cells = (u8, u8);

/// `position-area: value`'s cells across and down, and whether the ones across are logical.
fn area(value: &str) -> Option<(Cells, Cells, bool)> {
    match decl("position-area", value)? {
        Decl::PositionArea(Some(a)) => Some(((a.x.first, a.x.last), (a.y.first, a.y.last), a.x.logical)),
        Decl::PositionArea(None) => Some(((9, 9), (9, 9), false)),
        d => panic!("{value}: {d:?}"),
    }
}

#[test]
fn position_area_names_cells_in_each_axis() {
    // Physical keywords, in either order; one alone spans all of the other axis.
    assert_eq!(area("top left"), Some(((0, 0), (0, 0), false)));
    assert_eq!(area("left top"), Some(((0, 0), (0, 0), false)));
    assert_eq!(area("bottom"), Some(((0, 2), (2, 2), false)));
    assert_eq!(area("span-right center"), Some(((1, 2), (1, 1), false)));
    // Logical ones flip in a right-to-left inline axis; two of either are the block axis's, then the inline's.
    assert_eq!(area("inline-start"), Some(((0, 0), (0, 2), true)));
    assert_eq!(area("span-x-end y-start"), Some(((1, 2), (0, 0), true)));
    assert_eq!(area("end span-start"), Some(((0, 1), (2, 2), true)));
    assert_eq!(area("self-block-end"), Some(((0, 2), (2, 2), false)));
    assert_eq!(area("center"), Some(((1, 1), (1, 1), false)));
    assert_eq!(area("span-all"), Some(((0, 2), (0, 2), false)));
    assert_eq!(area("none"), Some(((9, 9), (9, 9), false)));
    // Two for one axis, three, and unknown words aren't.
    assert_eq!(area("left right"), None);
    assert_eq!(area("top inline-start bottom"), None);
    assert_eq!(area("x-middle"), None);
    assert_eq!(area("diagonal-start"), None);
}

#[test]
fn anchor_scope_and_anchor_center_read() {
    assert!(matches!(
        decl("anchor-scope", "all"),
        Some(Decl::AnchorScope(AnchorScope::All))
    ));
    assert!(matches!(decl("anchor-scope", "--a, --b"), Some(Decl::AnchorScope(AnchorScope::Names(n))) if n.len() == 2));
    assert!(decl("anchor-scope", "a").is_none());
    assert!(matches!(
        decl("justify-self", "anchor-center"),
        Some(Decl::JustifySelf(Some(a))) if a.keyword == crate::style::computed::ItemAlign::AnchorCenter
    ));
    assert!(decl("justify-items", "anchor-center").is_none());
    assert!(decl("align-self", "safe anchor-center").is_none());
}

#[test]
fn position_try_fallbacks_read() {
    let Some(Decl::PositionTryFallbacks(f)) =
        decl("position-try-fallbacks", "flip-block, --a flip-x flip-start, top left")
    else {
        panic!("fallbacks")
    };
    assert_eq!(f.len(), 3);
    assert_eq!(&*f[0].tactics, [Tactic::Block]);
    assert_eq!(f[1].rule, Some(AnchorName::new("--a")));
    assert_eq!(&*f[1].tactics, [Tactic::X, Tactic::Start]);
    assert!(f[2].area.is_some() && f[2].rule.is_none());
    assert!(matches!(decl("position-try-fallbacks", "none"), Some(Decl::PositionTryFallbacks(f)) if f.is_empty()));
    // A tactic twice, `none` in a list, an area with a tactic.
    for bad in ["flip-x flip-x", "none, flip-x", "top flip-x", "a", ""] {
        assert!(decl("position-try-fallbacks", bad).is_none(), "{bad}");
    }
    assert!(matches!(
        decl("position-try-order", "most-inline-size"),
        Some(Decl::PositionTryOrder(TryOrder::MostInlineSize))
    ));
    assert_eq!(TryOrder::MostBlockSize.across(), Some(false));
    assert_eq!(TryOrder::Normal.across(), None);
    let all = parse("position-try", &tokenize("most-width --a, flip-y")).unwrap();
    assert!(matches!(all[0], Decl::PositionTryOrder(TryOrder::MostWidth)));
    assert!(matches!(&all[1], Decl::PositionTryFallbacks(f) if f.len() == 2));
    let all = parse("position-try", &tokenize("flip-y")).unwrap();
    assert!(matches!(all[0], Decl::PositionTryOrder(TryOrder::Normal)));
}

#[test]
fn position_visibility_reads() {
    use super::PositionVisibility as V;
    let read = |v: &str| match decl("position-visibility", v) {
        Some(Decl::PositionVisibility(v)) => Some(v),
        _ => None,
    };
    assert_eq!(read("always"), Some(V::ALWAYS));
    let v = read("no-overflow anchors-valid").unwrap();
    assert!(v.has(V::NO_OVERFLOW) && v.has(V::ANCHORS_VALID) && !v.has(V::ANCHORS_VISIBLE));
    // Anchors-visible is CSS's initial value.
    assert!(V::default().has(V::ANCHORS_VISIBLE));
    for bad in ["always no-overflow", "no-overflow no-overflow", "anchors", ""] {
        assert!(read(bad).is_none(), "{bad}");
    }
}

#[test]
fn escaped_anchor_names_are_the_names_they_spell() {
    let name = |v: &str| match decl("anchor-name", v) {
        Some(Decl::AnchorName(n)) => n[0],
        d => panic!("{v}: {d:?}"),
    };
    assert_eq!(name(r"\2d -menu"), AnchorName::new("--menu"));
    assert_eq!(name(r"--\6d enu"), AnchorName::new("--menu"));
    assert!(decl("anchor-name", r"\2d menu").is_none());
}
