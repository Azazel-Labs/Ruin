
use super::super::{MAX_OZ_LINE, MIN_OZ_LINE};
use super::*;
use crate::flow::GridTemplateAreas;
use crate::flow::Style;
use crate::flow::style::GenericGridPlacement;
use crate::flow::sys::DefaultCheapStr;
use crate::flow::{GridTemplateArea, NonNamedGridPlacement};

fn resolver(explicit_track_count: u16) -> NamedLineResolver<DefaultCheapStr> {
    let mut resolver = NamedLineResolver::new(&Style::DEFAULT, 0, 0);
    resolver.set_explicit_column_count(explicit_track_count);
    resolver
}

fn resolved_start_line(
    resolver: &NamedLineResolver<DefaultCheapStr>,
    placement: GridPlacement<DefaultCheapStr>,
) -> i16 {
    let resolved = resolver.resolve_column_names(&Line {
        start: placement,
        end: GridPlacement::Auto,
    });
    match resolved.start {
        GenericGridPlacement::Line(line) => line.as_i16(),
        _ => panic!("expected a resolved line"),
    }
}

#[test]
fn extreme_missing_named_line_indices_do_not_overflow() {
    // Lines are clamped to the limits of the grid, in the same way as `GridLine::into_origin_zero_line`
    let resolver = resolver(10_000);
    assert_eq!(
        resolved_start_line(
            &resolver,
            GridPlacement::NamedLine(DefaultCheapStr::from("missing"), i16::MAX)
        ),
        OriginZeroLine(MAX_OZ_LINE).into_grid_line(10_000).as_i16()
    );
    assert_eq!(
        resolved_start_line(
            &resolver,
            GridPlacement::NamedLine(DefaultCheapStr::from("missing"), i16::MIN)
        ),
        OriginZeroLine(MIN_OZ_LINE).into_grid_line(10_000).as_i16()
    );
}

#[test]
fn large_named_span_does_not_wrap_negative() {
    let resolver = resolver(10_000);
    let resolved = resolver.resolve_column_names(&Line {
        start: GridPlacement::Line(GridLine::from(1)),
        end: GridPlacement::NamedSpan(DefaultCheapStr::from("missing"), u16::MAX),
    });
    match resolved.end {
        GenericGridPlacement::Line(line) => assert_eq!(line, OriginZeroLine(MAX_OZ_LINE).into_grid_line(10_000)),
        _ => panic!("expected a resolved line"),
    }
}

#[test]
fn area_lines_saturate_when_converted_to_grid_lines() {
    let style = Style {
        grid_template_areas: Some(GridTemplateAreas {
            areas: vec![GridTemplateArea {
                name: DefaultCheapStr::from("area"),
                row_start: 1,
                row_end: 2,
                column_start: u16::MAX,
                column_end: u16::MAX,
            }],
            row_count: 1,
            column_count: u16::MAX,
        }),
        ..Style::DEFAULT
    };
    let resolver = NamedLineResolver::new(&style, 0, 0);
    assert_eq!(
        resolved_start_line(
            &resolver,
            GridPlacement::NamedLine(DefaultCheapStr::from("area-start"), 1)
        ),
        OriginZeroLine(MAX_OZ_LINE).into_grid_line(0).as_i16()
    );
    assert_eq!(
        resolved_start_line(&resolver, GridPlacement::NamedLine(DefaultCheapStr::from("area"), 0)),
        OriginZeroLine(MAX_OZ_LINE).into_grid_line(0).as_i16()
    );
}

/// A resolver for a grid with 4 explicit columns, the passed names for each of the 5 column lines, and a
/// single grid area named "area" which spans columns 2 and 3 (lines 2 to 4)
fn area_resolver(column_line_names: [&[&str]; 5]) -> NamedLineResolver<DefaultCheapStr> {
    let style = Style {
        grid_template_column_names: column_line_names
            .iter()
            .map(|names| names.iter().map(|name| DefaultCheapStr::from(*name)).collect())
            .collect(),
        grid_template_areas: Some(GridTemplateAreas {
            areas: vec![GridTemplateArea {
                name: DefaultCheapStr::from("area"),
                row_start: 1,
                row_end: 2,
                column_start: 2,
                column_end: 4,
            }],
            row_count: 1,
            column_count: 4,
        }),
        ..Style::DEFAULT
    };
    let mut resolver = NamedLineResolver::new(&style, 0, 0);
    resolver.set_explicit_column_count(4);
    resolver.set_explicit_row_count(1);
    resolver
}

fn named_line(name: &str, index: i16) -> GridPlacement<DefaultCheapStr> {
    GridPlacement::NamedLine(DefaultCheapStr::from(name), index)
}

fn resolved_end_line(resolver: &NamedLineResolver<DefaultCheapStr>, placement: GridPlacement<DefaultCheapStr>) -> i16 {
    let resolved = resolver.resolve_column_names(&Line {
        start: GridPlacement::Auto,
        end: placement,
    });
    match resolved.end {
        GenericGridPlacement::Line(line) => line.as_i16(),
        _ => panic!("expected a resolved line"),
    }
}

#[test]
fn bare_ident_resolves_to_area_edge() {
    let resolver = area_resolver([&[], &[], &[], &[], &[]]);
    assert_eq!(resolved_start_line(&resolver, named_line("area", 0)), 2);
    assert_eq!(resolved_end_line(&resolver, named_line("area", 0)), 4);

    let rows = resolver.resolve_row_names(&Line {
        start: named_line("area", 0),
        end: named_line("area", 0),
    });
    assert_eq!(rows.start, NonNamedGridPlacement::Line(GridLine::from(1)));
    assert_eq!(rows.end, NonNamedGridPlacement::Line(GridLine::from(2)));
}

#[test]
fn bare_ident_resolves_to_edge_of_implicitly_named_area() {
    let resolver = area_resolver([&[], &["foo-start"], &["foo-start"], &["foo-end"], &["foo-end"]]);
    assert_eq!(resolved_start_line(&resolver, named_line("foo", 0)), 2);
    assert_eq!(resolved_end_line(&resolver, named_line("foo", 0)), 4);
}

#[test]
fn area_edges_are_lines_named_with_start_and_end_suffixes() {
    let resolver = area_resolver([&[], &[], &[], &[], &[]]);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 0)), 2);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 1)), 2);
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", 1)), 4);
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", -1)), 4);
    // There is only one such line, so the second is the first implicit line after the grid
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 2)), 6);
}

#[test]
fn area_edges_are_merged_with_explicitly_named_lines() {
    // The area's start edge is line 2 and its end edge is line 4
    let resolver = area_resolver([&["area-start"], &[], &["area-start"], &["area-end"], &["area-end"]]);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 1)), 1);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 2)), 2);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 3)), 3);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", -1)), 3);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 4)), 6);
    // The area's end edge has the same line number as an explicitly named line
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", 1)), 4);
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", 2)), 5);
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", 3)), 6);
    // A bare ident matches the first line of the edge
    assert_eq!(resolved_start_line(&resolver, named_line("area", 0)), 1);
    assert_eq!(resolved_end_line(&resolver, named_line("area", 0)), 4);

    let span = resolver.resolve_column_names(&Line {
        start: GridPlacement::Line(GridLine::from(1)),
        end: GridPlacement::NamedSpan(DefaultCheapStr::from("area-start"), 2),
    });
    assert_eq!(span.end, NonNamedGridPlacement::Line(GridLine::from(3)));
}

#[test]
fn area_edges_are_only_matched_by_bare_idents() {
    let resolver = area_resolver([&[], &[], &[], &[], &[]]);
    // There are no lines named "area", so these resolve to implicit lines after the grid
    assert_eq!(resolved_start_line(&resolver, named_line("area", 1)), 6);
    assert_eq!(resolved_start_line(&resolver, named_line("area", 2)), 7);

    let span = resolver.resolve_column_names(&Line {
        start: GridPlacement::Line(GridLine::from(1)),
        end: GridPlacement::NamedSpan(DefaultCheapStr::from("area"), 0),
    });
    assert_eq!(span.end, NonNamedGridPlacement::Line(GridLine::from(6)));
}

#[test]
fn area_edge_is_the_first_line_with_the_edge_name() {
    // Explicit lines named after the area's edges which come after the area's generated lines (lines 2 and
    // 4) don't replace them
    let resolver = area_resolver([&[], &[], &["area-start"], &[], &["area-end"]]);
    assert_eq!(resolved_start_line(&resolver, named_line("area", 0)), 2);
    assert_eq!(resolved_end_line(&resolver, named_line("area", 0)), 4);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 1)), 2);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 2)), 3);
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", 2)), 5);

    // An explicit line with the same number as the generated line is the same line
    let resolver = area_resolver([&[], &["area-start"], &[], &["area-end"], &[]]);
    assert_eq!(resolved_start_line(&resolver, named_line("area", 0)), 2);
    assert_eq!(resolved_end_line(&resolver, named_line("area", 0)), 4);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 1)), 2);
    assert_eq!(resolved_start_line(&resolver, named_line("area-start", 2)), 6);
    assert_eq!(resolved_start_line(&resolver, named_line("area-end", 2)), 6);
}
