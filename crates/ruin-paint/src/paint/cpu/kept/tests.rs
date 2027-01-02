use super::*;

impl Holds for usize {
    fn holds(&self) -> usize {
        *self
    }
}

#[test]
fn what_the_last_drawing_used_is_kept_and_the_rest_goes_once_its_a_lot() {
    let mut kept = Kept::<u32, usize>::default();
    kept.insert(1, MOST / 2);
    kept.trim();
    // Little enough to keep, used or not.
    kept.trim();
    assert!(kept.get(&1).is_some());
    kept.insert(2, MOST / 2);
    kept.insert(3, MOST / 2);
    kept.trim();
    // All three were used in the drawing before, whatever they take.
    assert_eq!([1, 2].map(|k| kept.get(&k).is_some()), [true; 2]);
    kept.trim();
    assert_eq!([1, 2, 3].map(|k| kept.get(&k).is_some()), [true, true, false]);
    assert!(kept.remove(&1).is_some() && kept.remove(&1).is_none());
    kept.insert(2, 0);
    assert_eq!(kept.bytes, size_of::<(u32, One<usize>)>());
}
