//! Gap decorations in a box that continues in another column.

use super::*;

impl Gaps {
    /// Each fragment has its own caps, but takes colors, widths and styles from the
    /// unbroken list. A gap cut by a column break has no row decoration at either end.
    pub(crate) fn in_columns(&mut self, cols: &[Col], room: usize, display: crate::flow::Display) {
        let at = |y: f32| cols.partition_point(|c| c.start <= y + NEAR).saturating_sub(1);
        self.rows.retain_mut(|gap| {
            let i = at(gap.middle);
            let col = cols[i];
            if (i > 0 && gap.middle - gap.size * 0.5 <= col.start + NEAR)
                || (i + 1 < cols.len() && gap.middle + gap.size * 0.5 >= col.end - NEAR)
            {
                return false;
            }
            gap.middle += col.dy;
            for s in &mut gap.segments {
                s.start += col.dx;
                s.end += col.dx;
            }
            true
        });

        // Start at the column containing each segment, so only the parts actually
        // drawn cost work. Count each extra piece against the page's cell budget.
        for gap in std::mem::take(&mut self.columns) {
            let mut last = None;
            for s in gap.segments {
                for (i, col) in cols.iter().enumerate().skip(at(s.start)) {
                    if col.start >= s.end - NEAR {
                        break;
                    }
                    let start = s.start.max(col.start);
                    // A suppressed row gap has no joint in this fragment. A grid's column
                    // rule runs to the column edge. A flex line or lane ends at its own edge.
                    let to_edge = display == crate::flow::Display::Grid
                        && i + 1 < cols.len()
                        && s.joints[1].is_some_and(|j| s.end + self.joints[j as usize].down >= col.end - NEAR);
                    let end = if to_edge { col.end } else { s.end.min(col.end) };
                    if end <= start {
                        continue;
                    }
                    if last != Some(i) {
                        if last.is_some() {
                            self.cells += 1;
                            if self.cells > room {
                                *self = Self {
                                    left_out: true,
                                    ..Self::new(self.kind, self.cells)
                                };
                                return;
                            }
                        }
                        self.columns.push(Gap {
                            at: gap.at,
                            middle: gap.middle + col.dx,
                            size: gap.size,
                            backwards: gap.backwards,
                            segments: Vec::new(),
                        });
                        last = Some(i);
                    }
                    let mut part = GapSegment {
                        start: start + col.dy,
                        end: end + col.dy,
                        ..s
                    };
                    if i > 0 && start <= col.start + NEAR {
                        part.joints[0] = None;
                    }
                    if i + 1 < cols.len() && end >= col.end - NEAR {
                        part.joints[1] = None;
                    }
                    self.columns.last_mut().unwrap().segments.push(part);
                }
            }
        }
    }
}
