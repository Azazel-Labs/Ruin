
use super::Packed;

#[test]
fn holds_up_to_n_in_place_and_more_in_a_vec() {
    let mut p: Packed<u32, 3> = Packed::default();
    assert!(p.is_empty());
    p.push(1);
    p.push(2);
    p.push(3);
    assert!(matches!(p, Packed::In(3, _)));
    assert_eq!(&*p, &[1, 2, 3]);
    p.push(4);
    assert!(matches!(&p, Packed::Many(v) if v.capacity() >= 6));
    assert_eq!(&*p, &[1, 2, 3, 4]);
    // Cleared, it keeps its memory.
    p.clear();
    p.push(5);
    assert!(matches!(&p, Packed::Many(v) if v.capacity() >= 6));
    assert_eq!(p, [5].into_iter().collect::<Packed<u32, 3>>());
    p[0] = 6;
    assert_eq!(&*p, &[6]);
    assert_eq!(format!("{p:?}"), "[6]");
}

#[test]
fn removes_and_retains_in_place() {
    let mut p: Packed<u32, 4> = [1, 2, 3, 4].into_iter().collect();
    assert!(matches!(p, Packed::In(4, _)));
    p.retain(|&x| x % 2 == 0);
    assert_eq!(&*p, &[2, 4]);
    assert_eq!(p.remove(0), 2);
    assert_eq!(&*p, &[4]);
    p.push(7);
    assert_eq!(&*p, &[4, 7]);
    assert_eq!(p.remove(1), 7);
    assert_eq!(p.remove(0), 4);
    assert!(matches!(p, Packed::Empty));
    p.push(1);
    p.retain(|_| false);
    assert!(matches!(p, Packed::Empty));

    let mut m: Packed<u32, 1> = [1, 2, 3].into_iter().collect();
    assert!(matches!(m, Packed::Many(_)));
    m.retain(|&x| x != 2);
    assert_eq!(m.remove(0), 1);
    assert_eq!(&*m, &[3]);
}

#[test]
#[should_panic(expected = "out of bounds")]
fn removing_past_the_end_panics() {
    let mut p: Packed<u32, 2> = [1].into_iter().collect();
    p.remove(1);
}
