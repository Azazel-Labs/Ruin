
use super::*;

fn interval(range: Range<i16>, state: CellOccupancyState) -> OccupiedInterval {
    OccupiedInterval { range, state }
}

mod track_intervals {
    use super::*;
    use CellOccupancyState::{AutoPlaced, DefinitelyPlaced};

    #[test]
    fn paint_merges_touching_same_state_intervals() {
        let mut track = TrackIntervals::default();
        track.paint(0..2, AutoPlaced);
        track.paint(4..6, AutoPlaced);
        track.paint(2..4, AutoPlaced);
        assert_eq!(track.intervals.as_slice(), &[interval(0..6, AutoPlaced)]);
    }

    #[test]
    fn paint_does_not_merge_different_states() {
        let mut track = TrackIntervals::default();
        track.paint(0..2, AutoPlaced);
        track.paint(2..4, DefinitelyPlaced);
        assert_eq!(
            track.intervals.as_slice(),
            &[interval(0..2, AutoPlaced), interval(2..4, DefinitelyPlaced)]
        );
    }

    #[test]
    fn paint_overwrites_overlapped_cells() {
        let mut track = TrackIntervals::default();
        track.paint(0..6, AutoPlaced);
        track.paint(2..4, DefinitelyPlaced);
        assert_eq!(
            track.intervals.as_slice(),
            &[
                interval(0..2, AutoPlaced),
                interval(2..4, DefinitelyPlaced),
                interval(4..6, AutoPlaced)
            ]
        );

        // Painting over everything replaces all intervals
        track.paint(-1..7, AutoPlaced);
        assert_eq!(track.intervals.as_slice(), &[interval(-1..7, AutoPlaced)]);
    }

    #[test]
    fn paint_overwrites_multiple_intervals() {
        let mut track = TrackIntervals::default();
        track.paint(0..2, AutoPlaced);
        track.paint(3..5, DefinitelyPlaced);
        track.paint(6..8, AutoPlaced);
        track.paint(1..7, DefinitelyPlaced);
        assert_eq!(
            track.intervals.as_slice(),
            &[
                interval(0..1, AutoPlaced),
                interval(1..7, DefinitelyPlaced),
                interval(7..8, AutoPlaced)
            ]
        );
    }

    #[test]
    fn collision_extent_finds_extremal_occupied_cell() {
        let mut track = TrackIntervals::default();
        track.paint(2..4, AutoPlaced);
        track.paint(6..8, DefinitelyPlaced);
        // The last cell of the last overlapping interval
        assert_eq!(track.collision_extent(&(0..10)), Some(7));
        assert_eq!(track.collision_extent(&(0..7)), Some(7));
        assert_eq!(track.collision_extent(&(0..6)), Some(3));
        assert_eq!(track.collision_extent(&(4..6)), None);
    }

    #[test]
    fn state_at_distinguishes_occupied_intervals_and_gaps() {
        let mut track = TrackIntervals::default();
        track.paint(0..2, DefinitelyPlaced);
        track.paint(2..4, AutoPlaced);
        track.paint(6..8, AutoPlaced);
        track.paint(8..9, DefinitelyPlaced);
        assert_eq!(track.state_at(0), DefinitelyPlaced);
        assert_eq!(track.state_at(3), AutoPlaced);
        assert_eq!(track.state_at(5), CellOccupancyState::Unoccupied);
        assert_eq!(track.state_at(7), AutoPlaced);
        assert_eq!(track.state_at(8), DefinitelyPlaced);
    }

    #[test]
    fn definitely_placed_overwrite_hides_auto_placed_cells() {
        let mut track = TrackIntervals::default();
        track.paint(0..4, AutoPlaced);
        track.paint(2..4, DefinitelyPlaced);
        assert_eq!(track.state_at(1), AutoPlaced);
        assert_eq!(track.state_at(2), DefinitelyPlaced);
        assert_eq!(track.state_at(3), DefinitelyPlaced);
    }
}

mod cell_occupancy_matrix {
    use super::*;
    use crate::flow::geometry::AbsoluteAxis::{Horizontal, Vertical};
    use CellOccupancyState::AutoPlaced;

    fn line(start: i16, end: i16) -> Line<OriginZeroLine> {
        Line {
            start: OriginZeroLine(start),
            end: OriginZeroLine(end),
        }
    }

    #[test]
    fn negative_expansion_preserves_occupancy() {
        let mut matrix =
            CellOccupancyMatrix::with_track_counts(TrackCounts::from_raw(0, 2, 0), TrackCounts::from_raw(0, 2, 0));
        matrix.mark_area_as(Horizontal, line(0, 1), line(0, 1), AutoPlaced);
        // Expand by marking an area in negative tracks
        matrix.mark_area_as(Horizontal, line(-2, -1), line(-1, 0), AutoPlaced);

        assert_eq!(*matrix.track_counts(Horizontal), TrackCounts::from_raw(2, 2, 0));
        assert_eq!(*matrix.track_counts(Vertical), TrackCounts::from_raw(1, 2, 0));

        // Original cell still occupied at the same OriginZero coordinates
        assert!(!matrix.line_area_is_unoccupied(Horizontal, line(0, 1), line(0, 1)));
        assert!(!matrix.line_area_is_unoccupied(Horizontal, line(-2, -1), line(-1, 0)));
        assert!(matrix.line_area_is_unoccupied(Horizontal, line(-1, 0), line(0, 1)));

        // Matrix-index based queries account for the shifted origin
        assert!(matrix.column_is_occupied(0)); // OriginZero column -2
        assert!(!matrix.column_is_occupied(1)); // OriginZero column -1
        assert!(matrix.column_is_occupied(2)); // OriginZero column 0
        assert!(matrix.row_is_occupied(0)); // OriginZero row -1
        assert!(matrix.row_is_occupied(1)); // OriginZero row 0
        assert!(!matrix.row_is_occupied(2)); // OriginZero row 1
    }

    #[test]
    fn auto_placed_item_only_advances_cursor_in_first_secondary_track() {
        for axis in [Horizontal, Vertical] {
            let mut matrix =
                CellOccupancyMatrix::with_track_counts(TrackCounts::from_raw(0, 4, 0), TrackCounts::from_raw(0, 4, 0));
            matrix.mark_area_as(axis, line(1, 3), line(1, 4), AutoPlaced);

            assert_eq!(
                matrix.auto_placement_cursor(axis, OriginZeroLine(1)),
                Some(OriginZeroLine(3))
            );
            assert_eq!(matrix.auto_placement_cursor(axis, OriginZeroLine(2)), None);
            assert_eq!(matrix.auto_placement_cursor(axis, OriginZeroLine(3)), None);

            assert!(!matrix.line_area_is_unoccupied(axis, line(1, 3), line(2, 4)));
        }
    }

    #[test]
    fn cursors_survive_interval_merging_and_grid_expansion() {
        for axis in [Horizontal, Vertical] {
            let mut matrix =
                CellOccupancyMatrix::with_track_counts(TrackCounts::from_raw(0, 4, 0), TrackCounts::from_raw(0, 4, 0));
            matrix.mark_area_as(axis, line(2, 4), line(1, 2), AutoPlaced);
            matrix.mark_area_as(axis, line(4, 8), line(0, 2), AutoPlaced);
            matrix.mark_area_as(axis, line(8, 10), line(1, 2), CellOccupancyState::DefinitelyPlaced);
            matrix.mark_area_as(axis, line(-3, -1), line(-2, -1), AutoPlaced);
            matrix.mark_area_as(axis, line(12, 14), line(7, 8), AutoPlaced);
            matrix.mark_area_as(axis, line(0, 1), line(1, 2), AutoPlaced);

            assert_eq!(
                matrix.auto_placement_cursor(axis, OriginZeroLine(1)),
                Some(OriginZeroLine(4))
            );
            assert_eq!(
                matrix.auto_placement_cursor(axis, OriginZeroLine(0)),
                Some(OriginZeroLine(8))
            );
            assert_eq!(
                matrix.auto_placement_cursor(axis, OriginZeroLine(-2)),
                Some(OriginZeroLine(-1))
            );
            assert_eq!(
                matrix.auto_placement_cursor(axis, OriginZeroLine(7)),
                Some(OriginZeroLine(14))
            );
            for track in [-3, -1, 2, 8] {
                assert_eq!(matrix.auto_placement_cursor(axis, OriginZeroLine(track)), None);
            }
        }
    }

    #[test]
    fn alternating_spans_merge_occupancy_and_skip_the_occupied_prefix() {
        for axis in [Horizontal, Vertical] {
            let mut matrix =
                CellOccupancyMatrix::with_track_counts(TrackCounts::from_raw(0, 0, 0), TrackCounts::from_raw(0, 0, 0));
            for i in 0..128 {
                matrix.mark_area_as(axis, line(i, i + 1), line(i % 2, 2), AutoPlaced);
            }

            let track = &matrix.track_lists(axis.other_axis())[1];
            assert_eq!(track.intervals.as_slice(), &[interval(0..128, AutoPlaced)]);
            assert!(!track.intervals.spilled());
            assert_eq!(
                matrix.line_area_collision_jump(axis, line(0, 1), line(1, 2)),
                Some(OriginZeroLine(128))
            );
        }
    }

    #[test]
    fn collision_jump_returns_next_search_position() {
        let mut matrix =
            CellOccupancyMatrix::with_track_counts(TrackCounts::from_raw(0, 4, 0), TrackCounts::from_raw(0, 4, 0));
        matrix.mark_area_as(Horizontal, line(1, 3), line(0, 1), AutoPlaced);

        // Jump past the end of the last colliding interval
        assert_eq!(
            matrix.line_area_collision_jump(Horizontal, line(0, 2), line(0, 1)),
            Some(OriginZeroLine(3))
        );
        assert_eq!(
            matrix.line_area_collision_jump(Horizontal, line(0, 4), line(0, 1)),
            Some(OriginZeroLine(3))
        );
        // No collision in a different row
        assert_eq!(
            matrix.line_area_collision_jump(Horizontal, line(0, 4), line(1, 2)),
            None
        );
    }

    #[test]
    fn occupied_track_jump_skips_non_empty_tracks() {
        let mut matrix =
            CellOccupancyMatrix::with_track_counts(TrackCounts::from_raw(0, 4, 0), TrackCounts::from_raw(0, 4, 0));
        matrix.mark_area_as(Horizontal, line(0, 1), line(1, 2), AutoPlaced);

        // Vertical (row) tracks: row 1 is occupied
        assert_eq!(
            matrix.occupied_track_jump(Vertical, line(0, 4)),
            Some(OriginZeroLine(2))
        );
        assert_eq!(matrix.occupied_track_jump(Vertical, line(2, 4)), None);
    }
}
