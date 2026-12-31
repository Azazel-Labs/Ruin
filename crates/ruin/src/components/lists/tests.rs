
use super::*;

#[test]
fn keys_in_a_list() {
    assert_eq!(list_key(Key::Down, Some(0), 3), Some(1));
    assert_eq!(list_key(Key::Down, Some(2), 3), None);
    assert_eq!(list_key(Key::Up, Some(0), 3), None);
    assert_eq!(list_key(Key::Down, None, 3), Some(0));
    assert_eq!(list_key(Key::End, Some(0), 3), Some(2));
    assert_eq!(list_key(Key::Home, Some(2), 3), Some(0));
    assert_eq!(list_key(Key::Left, Some(1), 3), None);
    assert_eq!(list_key(Key::Down, None, 0), None);
}

#[test]
fn clicks_select() {
    let mut s = [false; 5];
    let mut anchor = None;
    assert!(select_click(&mut s, &mut anchor, 1, Modifiers::NONE));
    assert_eq!(s, [false, true, false, false, false]);
    assert!(select_click(&mut s, &mut anchor, 3, Modifiers::SHIFT));
    assert_eq!(s, [false, true, true, true, false]);
    assert!(
        select_click(&mut s, &mut anchor, 0, Modifiers::SHIFT),
        "the anchor stays at 1"
    );
    assert_eq!(s, [true, true, false, false, false]);
    assert!(select_click(&mut s, &mut anchor, 4, Modifiers::CTRL));
    assert_eq!(s, [true, true, false, false, true]);
    assert!(select_click(&mut s, &mut anchor, 4, Modifiers::CTRL));
    assert_eq!(s, [true, true, false, false, false]);
    assert!(!select_click(&mut s, &mut anchor, 9, Modifiers::NONE));
    assert!(select_click(&mut s, &mut anchor, 2, Modifiers::NONE));
    assert!(!select_click(&mut s, &mut anchor, 2, Modifiers::NONE));
}

#[test]
fn sorting_and_sizing_columns() {
    let s = Sort::default().clicked(1);
    assert_eq!(
        s,
        Sort {
            column: Some(1),
            descending: false
        }
    );
    assert_eq!(s.clicked(1).class(1), Some("desc"));
    assert_eq!(
        s.clicked(1).clicked(0),
        Sort {
            column: Some(0),
            descending: false
        }
    );
    assert_eq!(s.class(0), None);
    assert_eq!(s.clicked(1).order(1.cmp(&2)), Ordering::Greater);
    assert_eq!(column_width(100.0, -90.0), MIN_COLUMN);
    assert_eq!(column_width(100.0, 20.4), 120.0);
    let mut buf = String::new();
    write_column_widths(&[Column::new("a", 100.0), Column::new("b", 50.0).unsorted()], &mut buf);
    assert_eq!(buf, "--ru-c0: 100px; --ru-c1: 50px; --ru-cols: 150px");
}
