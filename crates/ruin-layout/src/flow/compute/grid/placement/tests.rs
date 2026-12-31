
use super::*;

mod test_placement_algorithm {
    use crate::flow::compute::grid::CellOccupancyMatrix;
    use crate::flow::compute::grid::NamedLineResolver;
    use crate::flow::compute::grid::OriginZeroLine;
    use crate::flow::compute::grid::implicit_grid::compute_grid_size_estimate;
    use crate::flow::compute::grid::types::TrackCounts;
    use crate::flow::compute::grid::util::test_helpers::{grid_items, resolve_named_lines};
    use crate::flow::compute::grid::util::*;
    use crate::flow::prelude::*;
    use crate::flow::style::GridAutoFlow;

    use super::super::place_grid_items;

    type ExpectedPlacement = (i16, i16, i16, i16);

    fn placement_test_runner(
        explicit_col_count: u16,
        explicit_row_count: u16,
        children: Vec<(usize, Style, ExpectedPlacement)>,
        expected_col_counts: TrackCounts,
        expected_row_counts: TrackCounts,
        flow: GridAutoFlow,
    ) {
        // Setup test
        let mut name_resolver = NamedLineResolver::new(&Style::DEFAULT, 0, 0);
        name_resolver.set_explicit_column_count(explicit_col_count);
        name_resolver.set_explicit_row_count(explicit_row_count);
        let mut items = grid_items(children.iter().map(|(index, style, _)| (*index, style)));
        let placements = resolve_named_lines(
            children.iter().map(|(_, style, _)| style),
            &name_resolver,
            explicit_col_count,
            explicit_row_count,
        );
        let estimated_sizes = compute_grid_size_estimate(explicit_col_count, explicit_row_count, &placements);
        let mut cell_occupancy_matrix = CellOccupancyMatrix::with_track_counts(estimated_sizes.0, estimated_sizes.1);

        // Run placement algorithm
        place_grid_items(&mut cell_occupancy_matrix, &mut items, &placements, flow);

        // Assert that each item has been placed in the right location (items are in the same order as children)
        assert_eq!(items.len(), children.len());
        for (idx, ((id, _style, expected_placement), item)) in children.iter().zip(items.iter()).enumerate() {
            assert_eq!(item.node, NodeId::from(*id));
            let actual_placement = (item.column.start, item.column.end, item.row.start, item.row.end);
            assert_eq!(
                actual_placement,
                (*expected_placement).into_oz(),
                "Item {idx} (0-indexed)"
            );
        }

        // Assert that the correct number of implicit rows have been generated
        let actual_row_counts = *cell_occupancy_matrix.track_counts(crate::flow::compute::grid::AbsoluteAxis::Vertical);
        assert_eq!(actual_row_counts, expected_row_counts, "row track counts");
        let actual_col_counts =
            *cell_occupancy_matrix.track_counts(crate::flow::compute::grid::AbsoluteAxis::Horizontal);
        assert_eq!(actual_col_counts, expected_col_counts, "column track counts");
    }

    #[test]
    fn test_only_fixed_placement() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            vec![
                // node, style (grid coords), expected_placement (oz coords)
                (1, (line(1), auto(), line(1), auto()).into_grid_child(), (0, 1, 0, 1)),
                (2, (line(-4), auto(), line(-3), auto()).into_grid_child(), (-1, 0, 0, 1)),
                (3, (line(-3), auto(), line(-4), auto()).into_grid_child(), (0, 1, -1, 0)),
                (4, (line(3), span(2), line(5), auto()).into_grid_child(), (2, 4, 4, 5)),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 1,
            explicit: 2,
            positive_implicit: 2,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 1,
            explicit: 2,
            positive_implicit: 3,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_placement_spanning_origin() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            vec![
                // node, style (grid coords), expected_placement (oz coords)
                (
                    1,
                    (line(-1), line(-1), line(-1), line(-1)).into_grid_child(),
                    (2, 3, 2, 3),
                ),
                (
                    2,
                    (line(-1), span(2), line(-1), span(2)).into_grid_child(),
                    (2, 4, 2, 4),
                ),
                (
                    3,
                    (line(-4), line(-4), line(-4), line(-4)).into_grid_child(),
                    (-1, 0, -1, 0),
                ),
                (
                    4,
                    (line(-4), span(2), line(-4), span(2)).into_grid_child(),
                    (-1, 1, -1, 1),
                ),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 1,
            explicit: 2,
            positive_implicit: 2,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 1,
            explicit: 2,
            positive_implicit: 2,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_only_auto_placement_row_flow() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            let auto_child = (auto(), auto(), auto(), auto()).into_grid_child();
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, auto_child.clone(), (0, 1, 0, 1)),
                (2, auto_child.clone(), (1, 2, 0, 1)),
                (3, auto_child.clone(), (0, 1, 1, 2)),
                (4, auto_child.clone(), (1, 2, 1, 2)),
                (5, auto_child.clone(), (0, 1, 2, 3)),
                (6, auto_child.clone(), (1, 2, 2, 3)),
                (7, auto_child.clone(), (0, 1, 3, 4)),
                (8, auto_child.clone(), (1, 2, 3, 4)),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 0,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 2,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_only_auto_placement_column_flow() {
        let flow = GridAutoFlow::Column;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            let auto_child = (auto(), auto(), auto(), auto()).into_grid_child();
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, auto_child.clone(), (0, 1, 0, 1)),
                (2, auto_child.clone(), (0, 1, 1, 2)),
                (3, auto_child.clone(), (1, 2, 0, 1)),
                (4, auto_child.clone(), (1, 2, 1, 2)),
                (5, auto_child.clone(), (2, 3, 0, 1)),
                (6, auto_child.clone(), (2, 3, 1, 2)),
                (7, auto_child.clone(), (3, 4, 0, 1)),
                (8, auto_child.clone(), (3, 4, 1, 2)),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 2,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 0,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_oversized_item() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, (span(5), auto(), auto(), auto()).into_grid_child(), (0, 5, 0, 1)),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 3,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 0,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_fixed_in_secondary_axis() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, (span(2), auto(), line(1), auto()).into_grid_child(), (0, 2, 0, 1)),
                (2, (auto(), auto(), line(2), auto()).into_grid_child(), (0, 1, 1, 2)),
                (3, (auto(), auto(), line(1), auto()).into_grid_child(), (2, 3, 0, 1)),
                (4, (auto(), auto(), line(4), auto()).into_grid_child(), (0, 1, 3, 4)),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 1,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 2,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_definite_in_secondary_axis_with_fully_definite_negative() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (2, (auto(), auto(), line(2), auto()).into_grid_child(), (0, 1, 1, 2)),
                (1, (line(-4), auto(), line(2), auto()).into_grid_child(), (-1, 0, 1, 2)),
                (3, (auto(), auto(), line(1), auto()).into_grid_child(), (-1, 0, 0, 1)),
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 1,
            explicit: 2,
            positive_implicit: 0,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 0,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_dense_packing_algorithm() {
        let flow = GridAutoFlow::RowDense;
        let explicit_col_count = 4;
        let explicit_row_count = 4;
        let children = {
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, (line(2), auto(), line(1), auto()).into_grid_child(), (1, 2, 0, 1)), // Definitely positioned in column 2
                (2, (span(2), auto(), auto(), auto()).into_grid_child(), (2, 4, 0, 1)), // Spans 2 columns, so positioned after item 1
                (3, (auto(), auto(), auto(), auto()).into_grid_child(), (0, 1, 0, 1)), // Spans 1 column, so should be positioned before item 1
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 0,
            explicit: 4,
            positive_implicit: 0,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 4,
            positive_implicit: 0,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_sparse_packing_algorithm() {
        let flow = GridAutoFlow::Row;
        let explicit_col_count = 4;
        let explicit_row_count = 4;
        let children = {
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, (auto(), span(3), auto(), auto()).into_grid_child(), (0, 3, 0, 1)), // Width 3
                (2, (auto(), span(3), auto(), auto()).into_grid_child(), (0, 3, 1, 2)), // Width 3 (wraps to next row)
                (3, (auto(), span(1), auto(), auto()).into_grid_child(), (3, 4, 1, 2)), // Width 1 (uses second row as we're already on it)
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 0,
            explicit: 4,
            positive_implicit: 0,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 4,
            positive_implicit: 0,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_auto_placement_in_negative_tracks() {
        let flow = GridAutoFlow::RowDense;
        let explicit_col_count = 2;
        let explicit_row_count = 2;
        let children = {
            vec![
                // output order, node, style (grid coords), expected_placement (oz coords)
                (1, (line(-5), auto(), line(1), auto()).into_grid_child(), (-2, -1, 0, 1)), // Row 1. Definitely positioned in column -2
                (2, (auto(), auto(), line(2), auto()).into_grid_child(), (-2, -1, 1, 2)), // Row 2. Auto positioned in column -2
                (3, (auto(), auto(), auto(), auto()).into_grid_child(), (-1, 0, 0, 1)), // Row 1. Auto positioned in column -1
            ]
        };
        let expected_cols = TrackCounts {
            negative_implicit: 2,
            explicit: 2,
            positive_implicit: 0,
        };
        let expected_rows = TrackCounts {
            negative_implicit: 0,
            explicit: 2,
            positive_implicit: 0,
        };
        placement_test_runner(
            explicit_col_count,
            explicit_row_count,
            children,
            expected_cols,
            expected_rows,
            flow,
        );
    }

    #[test]
    fn test_overlarge_placement_is_clamped() {
        let explicit_col_count = 9_000;
        let explicit_row_count = 0;
        let style = (line(-19_005), auto(), auto(), auto()).into_grid_child();
        let children = [(0usize, style)];
        let mut name_resolver = NamedLineResolver::new(&Style::DEFAULT, 0, 0);
        name_resolver.set_explicit_column_count(explicit_col_count);
        name_resolver.set_explicit_row_count(explicit_row_count);
        let mut items = grid_items(children.iter().map(|(index, style)| (*index, style)));
        let placements = resolve_named_lines(
            children.iter().map(|(_, style)| style),
            &name_resolver,
            explicit_col_count,
            explicit_row_count,
        );
        let estimated_sizes = compute_grid_size_estimate(explicit_col_count, explicit_row_count, &placements);
        let mut cell_occupancy_matrix = CellOccupancyMatrix::with_track_counts(estimated_sizes.0, estimated_sizes.1);
        place_grid_items(&mut cell_occupancy_matrix, &mut items, &placements, GridAutoFlow::Row);
        assert_eq!(
            items[0].column,
            Line {
                start: OriginZeroLine(-10_000),
                end: OriginZeroLine(-9_999)
            }
        );
    }
}

#[test]
fn auto_placement_cursor_saturates_at_integer_bounds() {
    assert_eq!(advance_position(OriginZeroLine(i16::MAX)), OriginZeroLine(i16::MAX));
}

#[test]
fn indefinite_spans_saturate_at_integer_bounds() {
    assert_eq!(
        resolve_indefinite_grid_span(OriginZeroLine(i16::MAX), 1),
        Line {
            start: OriginZeroLine(i16::MAX),
            end: OriginZeroLine(i16::MAX)
        }
    );
}
