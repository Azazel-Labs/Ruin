use super::*;

fn styled(css: &[(&str, &str)]) -> ComputedStyle {
    let parent = ComputedStyle::initial();
    let mut s = ComputedStyle::inherit(&parent);
    for (name, value) in css {
        for d in parse_str(name, value).unwrap_or_else(|e| panic!("{name}: {value}: {e:?}")) {
            apply(&mut s, &d, &parent, Root::default(), (800.0, 600.0));
        }
    }
    s
}

fn refused(names: &[&str], values: &[&str]) {
    for name in names {
        for value in values {
            assert!(
                matches!(parse_str(name, value), Err(DeclError::Invalid { .. })),
                "{name}: {value}"
            );
        }
    }
}

const RED: ColorValue = ColorValue::Color(Color::rgba(1.0, 0.0, 0.0, 1.0));

#[test]
fn a_rule_takes_a_width_style_and_color_in_any_order() {
    let s = styled(&[("column-rule", "red dotted 2px"), ("row-rule", "solid")]);
    let r = s.gap_rules();
    assert_eq!(r.column.width, RuleList::One(Length::Px(2.0)));
    assert_eq!(r.column.style, RuleList::One(BorderStyle::Dotted));
    assert_eq!(r.column.color, RuleList::One(RED));
    assert_eq!(r.row.width, RuleList::One(Length::Px(3.0)));
    assert_eq!(r.row.style, RuleList::One(BorderStyle::Solid));
    assert_eq!(r.row.color, RuleList::One(ColorValue::CurrentColor));
    let s = styled(&[("rule", "thick hidden red")]);
    assert_eq!(s.gap_rules().column, s.gap_rules().row);
    assert_eq!(s.gap_rules().row.style, RuleList::One(BorderStyle::None));
    refused(
        &["column-rule", "row-rule", "rule"],
        &[
            "auto",
            "",
            "solid dashed",
            "red 5px solid red",
            "repeat(auto, red 5px green ridge)",
            "repeat(auto, 5px solid red), 5px, repeat(auto, 5px)",
            "repeat(0, 5px red)",
            "repeat(-1, thin red)",
            "repeat(1.5, thin red)",
            "repeat(auto, )",
            "repeat(auto, red,)",
            "repeat()",
            "repeat(2)",
            "repeat(2, red) blue",
            "red,",
            "red,,blue",
        ],
    );
}

#[test]
fn lists_repeat_their_values() {
    let s = styled(&[
        ("column-rule-width", "1px, repeat(2, 2px, 3px), 4px, 5px"),
        ("rule-style", "solid, repeat(auto, dashed, dotted), double"),
        ("row-rule", "1px solid red, 2px"),
    ]);
    let widths: Vec<_> = (0..8).map(|k| *s.gap_rules().column.width.get(k, 8)).collect();
    assert_eq!(widths, [1.0, 2.0, 3.0, 2.0, 3.0, 4.0, 5.0, 1.0].map(Length::Px));
    let styles: Vec<_> = (0..4).map(|k| *s.gap_rules().column.style.get(k, 4)).collect();
    use BorderStyle::{Dashed, Dotted, Double, None, Solid};
    assert_eq!(styles, [Solid, Dashed, Dotted, Double]);
    let row = &s.gap_rules().row;
    assert_eq!([row.style.get(0, 2), row.style.get(1, 2)], [&Solid, &None]);
    refused(
        &["column-rule-width", "row-rule-width", "rule-width"],
        &["-1px", "10%", "1px 2px", "repeat(auto, 1px 2px)", "red"],
    );
    refused(
        &["column-rule-color", "row-rule-color", "rule-color"],
        &["red blue", "repeat(auto, red), red, repeat(auto, blue)"],
    );
}

#[test]
fn insets_are_of_the_caps_and_then_of_the_junctions() {
    let px = |v| RuleInset::Length(Length::Px(v));
    let of = |name: &str, value: &str| {
        let s = styled(&[(name, value)]);
        s.gap_rules().column.inset
    };
    assert_eq!(of("rule-inset", "1px"), [px(1.0); 4]);
    assert_eq!(of("rule-inset", "1px 2px"), [px(1.0), px(2.0), px(1.0), px(2.0)]);
    assert_eq!(
        of("column-rule-inset", "1px / 3px"),
        [px(1.0), px(1.0), px(3.0), px(3.0)]
    );
    assert_eq!(
        of("column-rule-inset", "1px 2px / overlap-join -4px"),
        [px(1.0), px(2.0), RuleInset::OverlapJoin, px(-4.0)]
    );
    assert_eq!(of("rule-inset-cap", "1px 2px"), [px(1.0), px(2.0), px(0.0), px(0.0)]);
    assert_eq!(
        of("column-rule-inset-junction", "5px"),
        [px(0.0), px(0.0), px(5.0), px(5.0)]
    );
    assert_eq!(of("column-rule-inset-junction", "5px 6px")[3], px(6.0));
    assert_eq!(of("rule-inset-start", "7px"), [px(7.0), px(0.0), px(7.0), px(0.0)]);
    assert_eq!(of("rule-inset-end", "7px"), [px(0.0), px(7.0), px(0.0), px(7.0)]);
    assert_eq!(
        of("column-rule-inset-junction-end", "7px"),
        [px(0.0), px(0.0), px(0.0), px(7.0)]
    );
    assert_eq!(of("row-rule-inset", "7px"), [px(0.0); 4]);
    refused(
        &["column-rule-inset", "row-rule-inset", "rule-inset"],
        &[
            "auto",
            "10",
            "10px 20px 10px 20px 20px",
            "10px / 20px / 10px",
            "/ 10px 20px",
            "10px 10px 20px",
            "10% / 10px 10px 20px",
            "10px /",
            "overlap-join garbage",
        ],
    );
    refused(
        &["rule-inset-start", "column-rule-inset-cap-start"],
        &["1px 2px", "1px / 2px"],
    );
    refused(&["rule-inset-cap"], &["1px / 2px", "1px 2px 3px"]);
    // Not a property: only each axis has the four by name.
    assert!(matches!(
        parse_str("rule-inset-cap-start", "1px"),
        Err(DeclError::Unknown { .. })
    ));
}

#[test]
fn breaks_visibility_and_overlap_take_their_keywords() {
    let s = styled(&[
        ("rule-break", "intersection"),
        ("row-rule-break", "none"),
        ("rule-visibility-items", "between"),
        ("column-rule-visibility-items", "around"),
        ("rule-overlap", "column-over-row"),
    ]);
    let r = s.gap_rules();
    assert_eq!(
        (r.column.breaks, r.row.breaks),
        (RuleBreak::Intersection, RuleBreak::None)
    );
    assert_eq!((r.column.items, r.row.items), (RuleItems::Around, RuleItems::Between));
    assert!(r.column_over_row);
    refused(&["rule-break"], &["auto", "none none"]);
    refused(&["rule-visibility-items"], &["none"]);
    refused(&["rule-overlap"], &["normal"]);
}

#[test]
fn the_rules_are_kept_only_while_one_is_set_and_are_not_inherited() {
    let s = styled(&[
        ("rule", "2px solid red"),
        ("rule-inset", "1px / 2px"),
        ("rule-break", "none"),
    ]);
    assert!(s.has_gap_rules());
    assert!(ComputedStyle::inherit(&s).multicol.is_none());
    let cleared = styled(&[
        ("rule", "2px solid red"),
        ("rule-inset", "1px"),
        ("rule-overlap", "column-over-row"),
        ("rule", "initial"),
        ("rule-inset", "unset"),
        ("rule-overlap", "revert"),
    ]);
    assert!(cleared.multicol.is_none());
    assert!(!styled(&[("rule-width", "4px")]).has_gap_rules());
}

#[test]
fn only_whether_there_are_lines_changes_the_layout() {
    use crate::style::computed::affects_layout;
    let none = styled(&[]);
    let red = styled(&[("rule", "2px solid red")]);
    let blue = styled(&[("rule", "4px dashed blue"), ("rule-inset", "3px")]);
    assert!(affects_layout(&none, &red));
    assert!(!affects_layout(&red, &blue));
    assert!(affects_layout(
        &red,
        &styled(&[("rule", "2px solid red"), ("columns", "2")])
    ));
    assert!(!affects_layout(&none, &styled(&[("rule-width", "4px")])));
}

#[test]
fn an_inherited_rule_keeps_its_parents_ems() {
    let mut parent = styled(&[("row-rule", "1em solid red"), ("row-rule-inset-cap", "2em 50%")]);
    parent.font_size = 10.0;
    let mut s = ComputedStyle::inherit(&parent);
    s.font_size = 40.0;
    for name in ["row-rule", "row-rule-inset"] {
        for d in parse_str(name, "inherit").unwrap() {
            apply(&mut s, &d, &parent, Root::default(), (800.0, 600.0));
        }
    }
    let row = &s.gap_rules().row;
    assert_eq!(row.width, RuleList::One(Length::Px(10.0)));
    assert_eq!(row.color, RuleList::One(RED));
    assert_eq!(row.inset[0], RuleInset::Length(Length::Px(20.0)));
    assert_eq!(row.inset[1], RuleInset::Length(Length::Percent(50.0)));
}
