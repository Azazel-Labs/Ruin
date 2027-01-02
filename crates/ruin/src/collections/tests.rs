use super::*;

#[test]
fn ranges_follow_keys_and_the_current_display_order() {
    let mut s = Selection::default();
    s.select(5);
    s.toggle(3);
    assert!(s.contains(&3) && s.contains(&5));
    assert!(s.extend(&[7, 4, 3, 2, 5], 7));
    assert!(s.contains(&7) && s.contains(&4) && s.contains(&3) && !s.contains(&5));
    assert_eq!((s.anchor(), s.current()), (Some(&3), Some(&7)));
    s.extend(&[3, 5, 4, 7], 5);
    assert!(s.contains(&3) && s.contains(&5) && s.iter().len() == 2);
    assert!(!s.extend(&[3], 6));
    assert_eq!(s.current(), Some(&5));
    let axis = Axis::new([(7, 10.0), (8, 20.0)]).unwrap();
    assert!(s.extend_in(&axis, 8));
    assert_eq!(s.iter().copied().collect::<Vec<_>>(), [8]);
    s.toggle(7);
    s.retain(|key| *key == 8);
    assert_eq!((s.anchor(), s.current()), (None, None));
    assert!(s.contains(&8));
}

#[test]
fn committing_a_batch_is_all_or_nothing() {
    let mut edits = Edits::default();
    let model = [1, 2, 3];
    assert_eq!(edits.update(&1, 10), Err(EditError::NoDraft));
    for (key, value) in model.iter().enumerate() {
        edits.begin(key, *value);
        edits.update(&key, *value + 1).unwrap();
    }
    assert_eq!(edits.begin(1, 77).before, 2);
    assert_eq!(edits.commit(&1, None), Err(EditError::Missing));
    assert_eq!(edits.commit_all(|&k| model[..2].get(k)), Err((2, EditError::Missing)));
    let newer = [1, 10, 3];
    assert_eq!(edits.commit_all(|&k| newer.get(k)), Err((1, EditError::Conflict)));
    assert_eq!(edits.iter().len(), 3);
    assert_eq!(edits.cancel(&2), Some(Edit { before: 3, after: 4 }));
    edits.rebase(&1, 10).unwrap();
    let batch = edits.commit_all(|&k| newer.get(k)).unwrap();
    assert_eq!(batch[&1], Edit { before: 10, after: 3 });
    assert_eq!(batch[&0], Edit { before: 1, after: 2 });
    assert_eq!(edits.iter().len(), 0);
}

#[test]
fn variable_axis_matches_an_independent_linear_walk_after_resizes() {
    let mut sizes = vec![10.0_f32; 173];
    let mut axis = Axis::new(sizes.iter().copied().enumerate()).unwrap();
    for i in 0..800 {
        let at = (i * 37) % sizes.len();
        sizes[at] = 1.0 + (i % 41) as f32 * 0.25;
        axis.resize(&at, sizes[at]).unwrap();
        let start = (i * 23 % 1800) as f32 - 30.0;
        let length = (i % 51) as f32 * 1.5;
        let mut x = 0.0;
        let mut want = Vec::new();
        for (j, &w) in sizes.iter().enumerate() {
            assert_eq!(axis.offset(j), x);
            if length > 0.0 && x + w > start && x < start + length {
                want.push(j);
            }
            x += w;
        }
        assert_eq!(axis.total(), x);
        assert_eq!(axis.window(start, length).collect::<Vec<_>>(), want);
    }
}

#[test]
fn bad_sizes_and_duplicate_keys_never_make_an_ambiguous_axis() {
    assert_eq!(Axis::new([(1, 1.0), (1, 2.0)]), Err(AxisError::Duplicate(1)));
    let mut rows = Axis::new([(1, 30.0), (2, 11.0)]).unwrap();
    for bad in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
        assert_eq!(rows.resize(&1, bad), Err(AxisError::InvalidSize(1)));
        assert!(rows.window(0.0, bad).is_empty());
    }
    assert_eq!(rows.resize(&3, 5.0), Err(AxisError::Missing(3)));
    assert_eq!(rows.window(30.0, 11.0), 1..2);
    assert_eq!(rows.total(), 41.0);
    assert!(Axis::<u8>::new([]).unwrap().window(0.0, 111.0).is_empty());
}

#[test]
fn collapsed_children_are_lazy_and_deep_or_cyclic_data_is_safe() {
    let mut tree = Tree::default();
    assert!(tree.toggle(1));
    assert!(tree.toggle(3));
    let rows = |tree: &Tree<i32>| {
        tree.rows([1, 2], |k| match *k {
            1 => vec![3, 4],
            3 => vec![5, 6],
            _ => panic!("closed branches are never read"),
        })
        .unwrap()
        .into_iter()
        .map(|r| (r.key, r.depth))
        .collect::<Vec<_>>()
    };
    assert_eq!(rows(&tree), [(1, 0), (3, 1), (5, 2), (6, 2), (4, 1), (2, 0)]);
    assert!(!tree.toggle(1));
    assert_eq!(rows(&tree), [(1, 0), (2, 0)]);
    tree.toggle(1);
    assert_eq!(rows(&tree).len(), 6);
    assert_eq!(tree.rows([1], |_| [1]), Err(1));
    let mut deep = Tree::default();
    for key in 0..100_000 {
        deep.toggle(key);
    }
    assert_eq!(deep.rows([0], |&k| [k + 1]).unwrap().last().unwrap().depth, 100_000);
    let index = deep.index([0], |&k| [k + 1]).unwrap();
    for i in (0..=100_000).rev().step_by(333) {
        let row = index.window(i..i + 512).first().unwrap();
        assert_eq!(row.depth, i);
        assert_eq!(index.position(&row.key), Some(i));
    }
    assert_eq!(index.window(99_999..usize::MAX).len(), 2);
    assert!(index.window(100_010..100_500).is_empty());
}

#[test]
fn a_tree_window_stops_before_the_next_child_or_sibling() {
    let mut tree = Tree::default();
    tree.toggle(0);
    tree.toggle(12);
    let mut visits = 0;
    let rows = tree
        .window([0], 10..13, |&k| {
            assert_eq!(k, 0, "no loading below the window");
            (1..).inspect(|&n| assert!(n <= 12))
        })
        .unwrap();
    assert_eq!(rows.iter().map(|r| r.key).collect::<Vec<_>>(), [10, 11, 12]);
    let rows = tree.window((5..).inspect(|_| visits += 1), 100..132, |_| None).unwrap();
    assert_eq!(rows.len(), 32);
    assert_eq!(visits, 132);
    let empty = tree.window((0..).inspect(|_| panic!()), 90..90, |_| None).unwrap();
    assert!(empty.is_empty());
}
