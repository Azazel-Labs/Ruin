
use super::resolve_static_offset;
use crate::flow::geometry::{Line, Point, Rect, Size};
use crate::flow::style::AlignmentSafety;
use crate::flow::tree::{AxisStaticAlign, AxisStaticEdge, AxisStaticPosition};

fn sp(
    area: Line<f32>,
    keyword: AxisStaticEdge,
    safety: AlignmentSafety,
    fallback: AxisStaticEdge,
) -> AxisStaticPosition {
    AxisStaticPosition {
        area,
        align: AxisStaticAlign {
            keyword,
            safety,
            fallback,
        },
    }
}

fn resolve_x(sp_x: AxisStaticPosition, width: f32, margin: Rect<f32>) -> f32 {
    let position = Point {
        x: sp_x,
        y: AxisStaticPosition::from_edge(0.0, AxisStaticEdge::Start),
    };
    resolve_static_offset(position, Size { width, height: 10.0 }, margin).x
}

const AREA: Line<f32> = Line {
    start: 10.0,
    end: 110.0,
};
const NO_MARGIN: Rect<f32> = Rect {
    left: 0.0,
    right: 0.0,
    top: 0.0,
    bottom: 0.0,
};
const MARGIN: Rect<f32> = Rect {
    left: 5.0,
    right: 15.0,
    top: 0.0,
    bottom: 0.0,
};

#[test]
fn start_alignment() {
    let sp_x = sp(
        AREA,
        AxisStaticEdge::Start,
        AlignmentSafety::Unsafe,
        AxisStaticEdge::Start,
    );
    assert_eq!(resolve_x(sp_x, 20.0, NO_MARGIN), 10.0);
    assert_eq!(resolve_x(sp_x, 20.0, MARGIN), 15.0);
}

#[test]
fn end_alignment() {
    let sp_x = sp(AREA, AxisStaticEdge::End, AlignmentSafety::Unsafe, AxisStaticEdge::End);
    assert_eq!(resolve_x(sp_x, 20.0, NO_MARGIN), 90.0);
    assert_eq!(resolve_x(sp_x, 20.0, MARGIN), 75.0);
}

#[test]
fn center_alignment() {
    let sp_x = sp(
        AREA,
        AxisStaticEdge::Center,
        AlignmentSafety::Unsafe,
        AxisStaticEdge::Center,
    );
    assert_eq!(resolve_x(sp_x, 20.0, NO_MARGIN), 50.0);
    // Center offsets by half the margin difference
    assert_eq!(resolve_x(sp_x, 20.0, MARGIN), 45.0);
}

#[test]
fn safe_alignment_falls_back_only_on_overflow() {
    let sp_x = sp(AREA, AxisStaticEdge::End, AlignmentSafety::Safe, AxisStaticEdge::Start);
    // Fits: aligned to the end
    assert_eq!(resolve_x(sp_x, 20.0, NO_MARGIN), 90.0);
    // Margin box exactly fills the area: no fallback
    assert_eq!(resolve_x(sp_x, 100.0, NO_MARGIN), 10.0);
    // Margin box overflows the area: falls back to start
    assert_eq!(resolve_x(sp_x, 120.0, NO_MARGIN), 10.0);
    assert_eq!(resolve_x(sp_x, 90.0, MARGIN), 15.0);
}

#[test]
fn unsafe_alignment_never_falls_back() {
    let sp_x = sp(
        AREA,
        AxisStaticEdge::End,
        AlignmentSafety::Unsafe,
        AxisStaticEdge::Start,
    );
    assert_eq!(resolve_x(sp_x, 120.0, NO_MARGIN), -10.0);
}

#[test]
fn degenerate_area() {
    // A zero-extent area (static positions emitted by block layout) behaves as an anchor point
    let anchor = AxisStaticPosition::from_edge(40.0, AxisStaticEdge::Start);
    assert_eq!(resolve_x(anchor, 20.0, NO_MARGIN), 40.0);
    let anchor_end = AxisStaticPosition::from_edge(40.0, AxisStaticEdge::End);
    assert_eq!(resolve_x(anchor_end, 20.0, NO_MARGIN), 20.0);
}
