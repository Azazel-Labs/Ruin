//! Choosing a snap position along one axis: the positions a scroll container's snap areas give, and which one a
//! scroll that ends somewhere goes to.

/// A place along one axis a scroll container can snap to: its scroll offset, and whether a scroll may not pass
/// over it (`scroll-snap-stop: always`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Position {
    pub offset: f32,
    pub always: bool,
}

/// How a scroll that ends at some offset picks where it snaps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Intent {
    /// To the position nearest where it ends: a drag let go, a thumb dropped, `scroll_to`.
    Nearest,
    /// On past where it began, in the direction it went, to the position nearest where it ends: a key, a wheel's
    /// notch, a scrollbar's page, a fling. One that goes nowhere new goes to the nearest.
    Onward,
}

/// Where a scroll from `from` that ends at `end` snaps to among `positions`: `None` where there's none to go to,
/// or (`proximity`) none within `reach` of `end`, and it stays where it ends.
pub(crate) fn pick(
    positions: &[Position],
    from: f32,
    end: f32,
    intent: Intent,
    proximity: bool,
    reach: f32,
) -> Option<f32> {
    if positions.is_empty() {
        return None;
    }
    let dir = (end - from).signum();
    let beyond = |p: &Position| (p.offset - from) * dir > 0.5;
    let nearest = |it: &mut dyn Iterator<Item = &Position>| {
        it.min_by(|a, b| (a.offset - end).abs().total_cmp(&(b.offset - end).abs()))
            .map(|p| p.offset)
    };
    let onward = (intent == Intent::Onward && end != from)
        .then(|| nearest(&mut positions.iter().filter(|p| beyond(p))))
        .flatten();
    let mut to = onward.or_else(|| nearest(&mut positions.iter()))?;
    // It can't pass over a position that stops it: the first one past where it began, short of where it'd go.
    if end != from {
        let short = |p: &&Position| p.always && beyond(p) && (to - p.offset) * dir > 0.5;
        if let Some(stop) = positions
            .iter()
            .filter(short)
            .min_by(|a, b| ((a.offset - from) * dir).total_cmp(&((b.offset - from) * dir)))
        {
            to = stop.offset;
        }
    }
    (!proximity || (to - end).abs() <= reach).then_some(to)
}

/// The offset that aligns an area from `start` to `end` (in the scroll container's content, scroll margins
/// included) with its snapport, `port_start` to `port_end` in the same coordinates at offset 0: `align` is 0 for
/// `start`, 1 for `end` and 2 for `center`. Kept within `0..=range`.
pub(crate) fn align(align: u8, area: [f32; 2], port: [f32; 2], range: f32) -> f32 {
    aligned(align, area, port).clamp(0.0, range.max(0.0))
}

/// [`align`], however far that is.
pub(crate) fn aligned(align: u8, [start, end]: [f32; 2], [port_start, port_end]: [f32; 2]) -> f32 {
    match align {
        0 => start - port_start,
        1 => end - port_end,
        _ => (start + end) / 2.0 - (port_start + port_end) / 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(offsets: &[f32]) -> Vec<Position> {
        offsets
            .iter()
            .map(|&offset| Position { offset, always: false })
            .collect()
    }

    #[test]
    fn a_notch_goes_on_to_the_next_position_and_a_drag_to_the_nearest() {
        let p = at(&[0.0, 100.0, 200.0, 300.0]);
        assert_eq!(pick(&p, 0.0, 40.0, Intent::Onward, false, 0.0), Some(100.0));
        assert_eq!(pick(&p, 100.0, 60.0, Intent::Onward, false, 0.0), Some(0.0));
        assert_eq!(pick(&p, 0.0, 40.0, Intent::Nearest, false, 0.0), Some(0.0));
        assert_eq!(pick(&p, 0.0, 260.0, Intent::Onward, false, 0.0), Some(300.0));
        // Past the last, it stays at the last.
        assert_eq!(pick(&p, 300.0, 340.0, Intent::Onward, false, 0.0), Some(300.0));
    }

    #[test]
    fn a_position_that_stops_scrolls_isnt_passed_over() {
        let mut p = at(&[0.0, 100.0, 200.0, 300.0]);
        p[1].always = true;
        assert_eq!(pick(&p, 0.0, 290.0, Intent::Onward, false, 0.0), Some(100.0));
        assert_eq!(pick(&p, 0.0, 290.0, Intent::Nearest, false, 0.0), Some(100.0));
        assert_eq!(pick(&p, 100.0, 290.0, Intent::Onward, false, 0.0), Some(300.0));
    }

    #[test]
    fn proximity_snaps_only_near_a_position() {
        let p = at(&[0.0, 100.0]);
        assert_eq!(pick(&p, 0.0, 90.0, Intent::Nearest, true, 30.0), Some(100.0));
        assert_eq!(pick(&p, 0.0, 50.0, Intent::Nearest, true, 30.0), None);
        assert_eq!(pick(&[], 0.0, 50.0, Intent::Nearest, false, 30.0), None);
    }

    #[test]
    fn areas_align_with_the_snapport() {
        // A 50-wide area at 200 in a port from 10 to 110.
        assert_eq!(align(0, [200.0, 250.0], [10.0, 110.0], 1000.0), 190.0);
        assert_eq!(align(1, [200.0, 250.0], [10.0, 110.0], 1000.0), 140.0);
        assert_eq!(align(2, [200.0, 250.0], [10.0, 110.0], 1000.0), 165.0);
        assert_eq!(align(0, [200.0, 250.0], [10.0, 110.0], 100.0), 100.0);
    }
}
