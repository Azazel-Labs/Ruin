use super::*;

fn column(name: &str, value: &str) -> Vec<ColumnDecl> {
    parse_str(name, value)
        .unwrap_or_else(|e| panic!("{name}: {value}: {e:?}"))
        .into_iter()
        .map(|d| match d {
            Decl::Column(c) => c,
            d => panic!("{name}: {value}: {d:?}"),
        })
        .collect()
}

fn invalid(name: &str, value: &str) -> bool {
    matches!(parse_str(name, value), Err(DeclError::Invalid { .. }))
}

#[test]
fn columns_takes_a_width_and_a_count_in_either_order() {
    use ColumnDecl::{Count, Width};
    let px = |v| Some(Length::Px(v));
    assert_eq!(column("columns", "3"), [Width(None), Count(Some(3))]);
    assert_eq!(column("columns", "10em"), [Width(Some(Length::Em(10.0))), Count(None)]);
    assert_eq!(column("columns", "2 100px"), [Width(px(100.0)), Count(Some(2))]);
    assert_eq!(column("columns", "100px 2"), [Width(px(100.0)), Count(Some(2))]);
    assert_eq!(column("columns", "auto 2"), [Width(None), Count(Some(2))]);
    assert_eq!(column("columns", "auto auto"), [Width(None), Count(None)]);
    assert_eq!(column("column-count", "auto"), [Count(None)]);
    assert_eq!(column("column-width", "0"), [Width(px(0.0))]);
    for v in ["-1", "2.5", "1 2", "10px 20px", "auto auto auto", "auto 2 10px", "50%"] {
        assert!(invalid("columns", v), "{v}");
    }
    for v in ["0", "-2", "1.5", "10px"] {
        assert!(invalid("column-count", v), "{v}");
    }
    for v in ["-1px", "10%", "2"] {
        assert!(invalid("column-width", v), "{v}");
    }
}

#[test]
fn column_rule_takes_a_width_style_and_color_in_any_order() {
    use ColumnDecl::{RuleColor, RuleStyle, RuleWidth};
    let red = ColorValue::Color(Color::rgba(1.0, 0.0, 0.0, 1.0));
    assert_eq!(
        column("column-rule", "red dotted 2px"),
        [
            RuleWidth(Length::Px(2.0)),
            RuleStyle(BorderStyle::Dotted),
            RuleColor(red)
        ]
    );
    assert_eq!(
        column("column-rule", "solid"),
        [
            RuleWidth(Length::Px(3.0)),
            RuleStyle(BorderStyle::Solid),
            RuleColor(ColorValue::CurrentColor)
        ]
    );
    assert_eq!(column("column-rule-width", "thick"), [RuleWidth(Length::Px(5.0))]);
    assert_eq!(column("column-rule-width", "thin"), [RuleWidth(Length::Px(1.0))]);
    assert!(invalid("column-rule", "solid dashed"));
    assert!(invalid("column-rule-width", "10%"));
}

#[test]
fn fill_span_and_breaks_take_their_keywords() {
    use ColumnDecl as C;
    assert_eq!(column("column-fill", "auto"), [C::Fill(ColumnFill::Auto)]);
    assert_eq!(column("column-fill", "balance-all"), [C::Fill(ColumnFill::BalanceAll)]);
    assert_eq!(column("column-span", "all"), [C::Span(true)]);
    assert!(invalid("column-span", "2"));
    for (v, want) in [
        ("auto", Break::Auto),
        ("avoid", Break::Avoid),
        ("avoid-column", Break::Avoid),
        ("column", Break::Column),
        ("always", Break::Column),
        ("all", Break::Column),
        ("page", Break::Page),
        ("avoid-page", Break::Page),
        ("recto", Break::Page),
    ] {
        assert_eq!(column("break-before", v), [C::BreakBefore(want)], "{v}");
        assert_eq!(column("break-after", v), [C::BreakAfter(want)], "{v}");
    }
    // The legacy page breaks break pages, not columns.
    assert_eq!(column("page-break-before", "always"), [C::BreakBefore(Break::Page)]);
    assert_eq!(column("page-break-after", "avoid"), [C::BreakAfter(Break::Avoid)]);
    assert!(invalid("page-break-after", "column"));
    assert_eq!(
        column("break-inside", "avoid-column"),
        [C::BreakInside(BreakInside::Avoid)]
    );
    assert_eq!(
        column("page-break-inside", "avoid"),
        [C::BreakInside(BreakInside::Avoid)]
    );
    assert!(invalid("page-break-inside", "avoid-column"));
    assert_eq!(column("orphans", "3"), [C::Orphans(3)]);
    assert_eq!(column("widows", "1"), [C::Widows(1)]);
    assert!(invalid("widows", "0"));
}

#[test]
fn column_gap_takes_normal() {
    assert_eq!(parse_str("column-gap", "normal").unwrap(), [Decl::ColumnGap(None)]);
    assert_eq!(
        parse_str("gap", "normal 4px").unwrap(),
        [Decl::RowGap(Length::Px(0.0)), Decl::ColumnGap(Some(Length::Px(4.0)))]
    );
    assert_eq!(parse_str("row-gap", "normal").unwrap(), [Decl::RowGap(Length::Px(0.0))]);
}

#[test]
fn the_group_is_kept_only_while_something_is_set() {
    let parent = ComputedStyle::initial();
    let mut s = ComputedStyle::inherit(&parent);
    let root = Root::default();
    for d in parse_str("columns", "3 10em").unwrap() {
        apply(&mut s, &d, &parent, root, (800.0, 600.0));
    }
    assert!(s.is_multicol());
    assert_eq!(s.columns().count, Some(3));
    for d in parse_str("columns", "auto").unwrap() {
        apply(&mut s, &d, &parent, root, (800.0, 600.0));
    }
    assert!(s.multicol.is_none());
    // `orphans` and `widows` are inherited, the rest not.
    for name in ["orphans", "column-count", "column-span"] {
        let value = if name == "column-span" { "all" } else { "4" };
        for d in parse_str(name, value).unwrap() {
            apply(&mut s, &d, &parent, root, (800.0, 600.0));
        }
    }
    let child = ComputedStyle::inherit(&s);
    assert_eq!(child.columns().orphans, 4);
    assert_eq!(child.columns().count, None);
    assert!(!child.columns().span);
    let grandchild = ComputedStyle::inherit(&child);
    assert!(Arc::ptr_eq(
        grandchild.multicol.as_ref().unwrap(),
        child.multicol.as_ref().unwrap()
    ));
}
