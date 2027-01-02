use super::History;

#[test]
fn undo_and_redo_visit_transaction_in_opposite_orders() {
    let mut h = History::new(2);
    h.begin("Paste");
    h.record("Add", 'a');
    h.begin("Link");
    h.record("Connect", 'b');
    h.record("Connect", 'c');
    assert!(h.commit());
    assert!(!h.can_undo() && !h.can_redo() && !h.is_saved());
    assert!(!h.mark_saved());
    assert!(h.commit());
    assert_eq!(h.undo_label(), Some("Paste"));
    let mut log = String::new();
    assert!(h.undo(|&edit| log.push(edit)));
    assert!(h.is_saved());
    assert_eq!(log, "cba");
    assert_eq!(h.redo_label(), Some("Paste"));
    assert!(h.redo(|&edit| log.push(edit)));
    assert_eq!(log, "cbaabc");
    assert!(!h.commit());
    assert!(!h.rollback(|_| unreachable!()));
}

#[test]
fn canceling_outer_and_inner_edits_preserves_redo() {
    let mut h = History::default();
    let mut count = 1;
    h.record("Add", 1);
    h.mark_saved();
    h.undo(|n| count -= n);
    h.begin("Tentative");
    h.record("Add", 2);
    count += 2;
    h.begin("Inner");
    h.record("Add", 3);
    count += 3;
    assert!(!h.undo(|_| unreachable!()));
    assert!(!h.redo(|_| unreachable!()));
    assert!(h.rollback(|n| count -= n));
    assert_eq!(count, 2);
    assert!(h.rollback(|n| count -= n));
    assert_eq!(count, 0);
    h.begin("Empty");
    assert!(h.commit());
    assert!(!h.is_saved());
    assert!(h.redo(|n| count += n));
    assert_eq!(count, 1);
    assert!(h.is_saved());
}

#[test]
fn branches_and_eviction_do_not_reuse_a_lost_save_point() {
    let mut h = History::new(2);
    h.record("A", 1);
    h.mark_saved();
    h.record("B", 2);
    h.record("C", 3);
    h.undo(|_| {});
    h.undo(|_| {});
    assert!(h.is_saved());
    assert!(!h.can_undo());
    h.redo(|_| {});
    h.mark_saved();
    h.undo(|_| {});
    h.record("D", 4);
    assert!(!h.is_saved());
    assert!(!h.can_redo());
    h.mark_saved();
    for n in 5..=7 {
        h.record("Another", n);
    }
    h.undo(|_| {});
    h.undo(|_| {});
    assert!(!h.is_saved());
    assert!(!h.can_undo());
    h.clear();
    assert!(h.is_saved() && !h.can_redo());
}

#[test]
fn compress_drag_events_between_save_points() {
    // (gesture, origin, destination)
    let mut h = History::new(10);
    let motion = |old: &(u8, i32, i32), new: &(u8, i32, i32)| (old.0 == new.0).then_some((old.0, old.1, new.2));
    h.record("Drag", (1, 0, 1));
    h.record_or_merge("Move", (1, 1, 7), motion);
    assert_eq!(h.undo_label(), Some("Drag"));
    h.mark_saved();
    h.record_or_merge("Move", (1, 7, 8), motion);
    h.record_or_merge("Move", (2, 8, 9), motion);
    h.undo(|e| assert_eq!(*e, (2, 8, 9)));
    h.record_or_merge("Other", (1, 8, 20), motion);
    h.undo(|e| assert_eq!(*e, (1, 8, 20)));
    h.undo(|e| assert_eq!(*e, (1, 7, 8)));
    assert!(h.is_saved());
    h.undo(|e| assert_eq!(*e, (1, 0, 7)));
    assert!(!h.can_undo());
}

#[test]
fn a_zero_limit_still_tracks_dirty_state_and_allows_rollback() {
    let mut h = History::new(0);
    h.record("Add", 1);
    assert!(!h.can_undo() && !h.is_saved());
    h.mark_saved();
    h.begin("Try");
    h.record("Add", 2);
    h.rollback(|&n| assert_eq!(n, 2));
    assert!(h.is_saved());
}
