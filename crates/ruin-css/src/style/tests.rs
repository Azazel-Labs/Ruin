
use super::*;
use crate::dom::{Atoms, SourceId};

/// Every element has a computed style, and every restyle copies and compares them, so its size is what each
/// new property costs. A new property goes in an `Option<Arc<..>>` group of rare ones (as `border_image`
/// is) unless most elements set it; raise this bound only on purpose, and check the bench's restyle scenes.
#[test]
fn computed_styles_stay_small() {
    let size = size_of::<ComputedStyle>();
    assert!(
        size <= SIZE_BOUND,
        "ComputedStyle grew to {size} bytes, past {SIZE_BOUND}"
    );
}

// 1376: CSS Anchor Positioning's properties, all in one group.
// 1384: svg shapes' geometry properties, all in one group.
// 1392: the scroll snap properties, all in one group.
// 1416: inherited font features add 24 bytes: an optional shared slice and compact keyword sets.
// The initial style and ordinary text allocate no feature storage.
// 1424: seven one-byte keywords together (`writing-mode`, `text-orientation`, `text-combine-upright`,
// `image-orientation` and the three ruby properties) take one more 8-byte step.
// 1432: CSS Scroll-driven Animations' named timelines and `timeline-scope`, all in one group.
// 1440: `background-clip`, `-origin`, `-attachment` and `-blend-mode`, all in one group.
// 1448: CSS Motion Path's `offset-*` properties and `transform-box`, all in one group.
// 1456: underline placement, skip-ink, emphasis marks and `caret-color`, all in one inherited group.
// 1464: the multi-column layout and break properties, all in one group.
// 1472: `color-scheme`, `accent-color`, `print-color-adjust` and `forced-color-adjust`, all in one group.
// 1480: the text spacing, justification, wrapping style and hyphenation properties, all in one group.
// 1488: the mask longhands, all in one group.
// 1496: `display: -ruin-layout(<name>)`'s layout and the layout its parent is, in one group.
// 1504: `appearance: host(<name>)`'s look.
// 1512: corners' radii down, apart from those across, in one group.
// 1520: what the font's own units (`ex`, `ch`) are, shared by the elements in it.
// 1528: `-ruin-host-bend`, an angle and what it goes about, or none.
// 1536: the table properties that are inherited, in one group.
// 1544: the one-byte `will-change`, `scrollbar-gutter` and `field-sizing` take one more 8-byte step.
// 1552: the shape lines wrap around beside a float, in one group.
// 1560: `view-transition-name` and `view-transition-class`, in one group.
// 1568: `corner-shape`'s four corners, in one group.
// 1576: `overlay`, an element's place in the top layer, which every box is asked for as it's laid out and drawn.
// 1584: `content-visibility`, `contain-intrinsic-size` and `overflow-anchor`, all in one group.
const SIZE_BOUND: usize = 1584;

#[test]
fn user_agent_sheet_is_clean() {
    for css in [USER_AGENT_CSS, GRID_CSS] {
        let mut atoms = Atoms::default();
        let mut diags = Vec::new();
        let s = parse_sheet(css, SourceId(0), 0, Origin::UserAgent, &mut atoms, &mut diags);
        assert!(diags.is_empty(), "{diags:?}");
        assert!(s.rules.len() > 10);
    }
}

/// Every length unit `ruin spec` lists is one the parser converts.
#[test]
fn listed_length_units_are_read() {
    let lengths = values::UNITS
        .iter()
        .take_while(|u| !u.starts_with("fr "))
        .filter(|u| **u != "%");
    for unit in lengths {
        assert!(values::dimension(1.0, unit).is_some(), "{unit}");
    }
}

#[test]
fn spec_lists_everything() {
    let j = spec_json();
    assert!(j.contains("[attr=value i]"));
    assert!(j.contains("[attr=value s]"));
    assert!(j.contains("\"name\":\"grid-template-columns\""));
    assert!(j.contains("\"status\":\"planned M"));
    assert!(j.contains("\":hover\""));
    assert!(j.contains("\"name\":\"table-layout\""));
    assert!(j.contains("{\"name\":\"box-decoration-break\",\"instead\":"));
}
