
use super::*;

/// The number of lines that greedy line breaking produces: each line collects
/// consecutive items until the next item no longer fits, and if even the first item of
/// a line doesn't fit, that line takes just the one (overflowing) item
fn greedy_line_count(sizes: &LineSizes) -> usize {
    let item_count = sizes.item_count();
    let mut line_count = 1;
    let mut index = 0;
    while index < item_count {
        let mut next = index;
        while next < item_count && sizes.line_size(index, next) <= sizes.limit {
            next += 1;
        }
        if next == index {
            next = index + 1;
        }
        index = next;
        if index < item_count {
            line_count += 1;
        }
    }
    line_count
}

/// The zero-sized-item rule, brute force: a line `start..=end` (of a division of
/// `start..` into `lines` lines) may only end before a zero-sized item if no division
/// that extends the line through the item exists — every extension either exceeds the
/// limit or leaves the remaining items without a valid division into the remaining
/// lines. (`min_errors` rows below `lines` must already be computed.)
fn zero_boundary_valid(sizes: &LineSizes, min_errors: &[f64], lines: usize, start: usize, end: usize) -> bool {
    let item_count = sizes.item_count();
    if !sizes.is_zero_item(end + 1) {
        return true;
    }
    for glued_end in end + 1..=item_count - lines {
        if sizes.line_size(start, glued_end) > sizes.limit {
            break;
        }
        if min_errors[(lines - 2) * item_count + glued_end + 1].is_finite() {
            return false;
        }
    }
    true
}

/// The naive `O(line_count * item_count²)` dynamic program from the spec, used as a
/// test oracle for the divide-and-conquer optimized implementation
fn naive_line_item_counts(
    item_sizes: &[f32],
    line_limit: f32,
    gap_between_items: f32,
    min_line_count: usize,
) -> Vec<usize> {
    let item_count = item_sizes.len();
    let gap_between_items = to_size(gap_between_items);
    let limit = line_limit as f64;

    let mut sums: Vec<(f64, bool)> = new_vec_with_capacity(item_count);
    let mut sum = 0.0;
    for size in item_sizes {
        let size = to_size(*size);
        sum += size + gap_between_items;
        sums.push((sum, size == 0.0));
    }
    let sizes = LineSizes {
        sums,
        gap_between_items,
        limit,
    };

    let line_count = greedy_line_count(&sizes).max(min_line_count.clamp(1, item_count));

    // `min_errors[(lines - 1) * item_count + start]` is the minimum total score of any
    // valid division of items `start..` into exactly `lines` lines
    let mut min_errors: Vec<f64> = new_vec_with_capacity(line_count * item_count);
    for start in 0..item_count {
        min_errors.push(sizes.line_cost(start, item_count - 1));
    }
    for lines in 2..=line_count {
        let row = (lines - 1) * item_count;
        for start in 0..item_count {
            let mut min_error = INFEASIBLE;
            let mut end = start;
            while end + lines <= item_count {
                let line_cost = sizes.line_cost(start, end);
                if line_cost == INFEASIBLE {
                    break;
                }
                if zero_boundary_valid(&sizes, &min_errors, lines, start, end) {
                    let error = line_cost + min_errors[row - item_count + end + 1];
                    if error < min_error {
                        min_error = error;
                    }
                }
                end += 1;
            }
            min_errors.push(min_error);
        }
    }

    // For each line, the *largest* end whose error plus the minimum remaining error
    // adds up to the (feasible) minimum is chosen
    assert!(min_errors[(line_count - 1) * item_count].is_finite());
    let mut item_counts: Vec<usize> = new_vec_with_capacity(line_count);
    let mut start = 0;
    for lines_after in (0..line_count).rev() {
        let target = min_errors[lines_after * item_count + start];
        let mut end = item_count - 1 - lines_after;
        loop {
            if sizes.line_cost(start, end) != INFEASIBLE
                && (lines_after == 0 || zero_boundary_valid(&sizes, &min_errors, lines_after + 1, start, end))
            {
                let remaining_error = if lines_after == 0 {
                    0.0
                } else {
                    min_errors[(lines_after - 1) * item_count + end + 1]
                };
                if sizes.line_cost(start, end) + remaining_error == target {
                    break;
                }
            }
            assert!(end > start);
            end -= 1;
        }
        item_counts.push(end - start + 1);
        start = end + 1;
    }
    assert_eq!(start, item_count);
    item_counts
}

#[test]
fn zero_sized_item_rule() {
    // The zero item joins the first line even though the gap it brings makes the score
    // worse: [70, 0] / [20] has line sizes 80 / 20 (score 6800), while [70] / [0, 20]
    // would have line sizes 70 / 30 (score 5800)
    let counts = balanced_line_item_counts([70.0, 0.0, 20.0].iter().copied(), 100.0, 10.0, 1);
    assert_eq!(counts, [2, 1]);
    // The zero item is not glued to a single overflowing item's line
    let counts = balanced_line_item_counts([150.0, 0.0, 30.0].iter().copied(), 100.0, 0.0, 1);
    assert_eq!(counts, [1, 2]);
    // Zero items are glued as far as the requested line count allows
    let counts = balanced_line_item_counts([70.0, 0.0, 0.0].iter().copied(), 100.0, 0.0, 2);
    assert_eq!(counts, [2, 1]);
}

#[test]
fn matches_naive_dp() {
    // A simple xorshift PRNG so the test is deterministic and dependency-free
    let mut state: u64 = 0x243F6A8885A308D3;
    let mut rand = move |bound: u32| -> u32 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 32) as u32) % bound
    };

    for case in 0..5000 {
        // Mostly small item counts (quantized sizes maximize ties, exercising the
        // tie-break rules), with some larger ones exercising the recursion
        let item_count = if case % 20 == 0 {
            (rand(60) + 1) as usize
        } else {
            (rand(15) + 1) as usize
        };
        let mut item_sizes: Vec<f32> = new_vec_with_capacity(item_count);
        for _ in 0..item_count {
            let size = match rand(8) {
                // Frequent zero items exercise the zero-sized-item rule
                0 | 1 => 0.0,
                2 => -10.0,
                _ => rand(8) as f32 * 25.0,
            };
            item_sizes.push(size);
        }
        let line_limit = match rand(5) {
            0 => f32::INFINITY,
            _ => rand(10) as f32 * 30.0,
        };
        let gap_between_items = rand(4) as f32 * 5.0;
        let min_line_count = rand(item_count as u32 + 2) as usize;

        let expected = naive_line_item_counts(&item_sizes, line_limit, gap_between_items, min_line_count);
        let actual = balanced_line_item_counts(
            item_sizes.iter().copied(),
            line_limit,
            gap_between_items,
            min_line_count,
        );
        assert_eq!(
            actual, expected,
            "case {case}: item_sizes={item_sizes:?} line_limit={line_limit} \
                 gap_between_items={gap_between_items} min_line_count={min_line_count}"
        );
    }
}
