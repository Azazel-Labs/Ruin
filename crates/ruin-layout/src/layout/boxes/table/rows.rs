//! How tall a table's rows are: what their cells need, what a cell over several asks of them, and how a height is
//! shared out among them, in the order browsers share it.

/// A row as it's sized.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Track {
    pub(super) height: f32,
    /// How far its cells' shared baseline is below its top, once a cell is aligned by it, and how far they reach below
    /// that.
    pub(super) baseline: Option<f32>,
    pub(super) below: f32,
    /// Whether it or a cell in it has a height in pixels, and the share of the table it's to be, if one gives it.
    pub(super) fixed: bool,
    pub(super) percent: Option<f32>,
    /// Whether a cell over several rows starts in it.
    pub(super) starts_span: bool,
    /// `visibility: collapse`: it takes no room.
    pub(super) gone: bool,
}

/// Grows `rows` by `extra` in all, for a cell over them (`span`) or for a table or row group taller than they come
/// to, whose percentages are of `whole`.
pub(super) fn grow(rows: &mut [Track], mut extra: f32, whole: Option<f32>, span: bool) {
    if extra <= 0.0 || rows.is_empty() {
        return;
    }
    // Those with a percentage grow to it first.
    if let Some(whole) = whole {
        let wants: Vec<f32> = rows
            .iter()
            .map(|r| r.percent.map_or(0.0, |p| (p * whole - r.height).max(0.0)))
            .collect();
        let sum: f32 = wants.iter().sum();
        if sum > 0.0 {
            let scale = (extra / sum).min(1.0);
            for (r, want) in rows.iter_mut().zip(&wants) {
                r.height += want * scale;
            }
            extra -= sum * scale;
            if extra <= 1e-4 {
                return;
            }
        }
    }
    let evenly = |rows: &mut [Track], which: &dyn Fn(usize, &Track) -> bool| {
        let count = rows.iter().enumerate().filter(|(i, r)| which(*i, r)).count();
        for (i, r) in rows.iter_mut().enumerate() {
            if which(i, r) {
                r.height += extra / count as f32;
            }
        }
    };
    let by_height = |rows: &mut [Track], which: &dyn Fn(&Track) -> bool| {
        let sum: f32 = rows.iter().filter(|r| which(r)).map(|r| r.height).sum();
        for r in rows.iter_mut().filter(|r| which(r)) {
            r.height += extra * r.height / sum;
        }
    };
    let loose = |r: &Track| r.height > 0.0 && !r.fixed && r.percent.is_none();
    if span && rows.iter().skip(1).any(|r| r.starts_span) {
        // For a cell over them, those after the first where others that span start.
        evenly(rows, &|i, r| i > 0 && r.starts_span);
    } else if rows.iter().any(loose) {
        by_height(rows, &loose);
    } else if rows.iter().any(|r| r.height <= 0.0) && (span || rows.iter().all(|r| r.height <= 0.0 || r.fixed)) {
        // Empty ones take it before those with a height of their own do: for a cell over them, the last alone.
        if span {
            let last = rows.iter().rposition(|r| r.height <= 0.0);
            evenly(rows, &|i, _| Some(i) == last);
        } else if rows.iter().any(|r| r.height <= 0.0 && !r.fixed && r.percent.is_none()) {
            evenly(rows, &|_, r| r.height <= 0.0 && !r.fixed && r.percent.is_none());
        } else {
            evenly(rows, &|_, r| r.height <= 0.0);
        }
    } else {
        by_height(rows, &|r| r.height > 0.0);
    }
}
