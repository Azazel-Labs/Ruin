
use super::*;

fn run(times: u32, values: &[i32]) -> RuleRepeat<i32> {
    RuleRepeat {
        times,
        values: values.to_vec(),
    }
}

fn all(list: &RuleList<i32>, count: usize) -> Vec<i32> {
    (0..count).map(|k| *list.get(k, count)).collect()
}

#[test]
fn a_list_gives_each_gap_its_value() {
    let many = |before, auto: &[i32], after| {
        RuleList::Many(Arc::new(RuleValues {
            before,
            auto: auto.to_vec(),
            after,
        }))
    };
    assert_eq!(all(&RuleList::One(7), 3), [7, 7, 7]);
    // Without an auto repeat the list starts over.
    let list = many(vec![run(1, &[1]), run(2, &[2, 3])], &[], vec![]);
    assert_eq!(all(&list, 7), [1, 2, 3, 2, 3, 1, 2]);
    // With one, the values after it are the last gaps', and those before it come first.
    let list = many(vec![run(1, &[1])], &[2, 3], vec![run(1, &[8, 9])]);
    assert_eq!(all(&list, 7), [1, 2, 3, 2, 3, 8, 9]);
    assert_eq!(all(&list, 3), [1, 8, 9]);
    assert_eq!(all(&list, 2), [1, 8]);
    assert_eq!(all(&list, 1), [1]);
    // Counts too big to write out.
    let list = many(vec![run(u32::MAX, &[1, 2]), run(1, &[3])], &[], vec![]);
    assert_eq!(all(&list, 4), [1, 2, 1, 2]);
}
