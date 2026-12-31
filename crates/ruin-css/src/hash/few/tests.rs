use super::Few;

#[test]
fn holds_one_in_place_and_more_in_a_vec() {
    let mut f = Few::default();
    assert!(f.is_empty());
    f.push(1);
    assert!(matches!(f, Few::One(1)));
    f.push(2);
    f.push(3);
    assert_eq!(&*f, &[1, 2, 3]);
    // Cleared, it keeps its memory: one item then goes in the Vec it has.
    f.clear();
    f.push(4);
    assert!(matches!(&f, Few::Many(v) if v.capacity() >= 3));
    assert_eq!(f, Few::One(4));
    f[0] = 5;
    assert_eq!(&*f, &[5]);

    let mut g = Few::default();
    g.extend_from_slice(&[7]);
    assert!(matches!(g, Few::One(7)));
    g.extend_from_slice(&[8, 9]);
    assert_eq!(&*g, &[7, 8, 9]);
    let mut h = Few::default();
    h.extend_from_slice(&[]);
    assert!(matches!(h, Few::Empty));
    h.extend_from_slice(&[1, 2]);
    assert_eq!(&*h, &[1, 2]);
    assert_eq!(format!("{h:?}"), "[1, 2]");

    let mut e = Few::default();
    e.extend([6]);
    assert!(matches!(e, Few::One(6)));
    e.extend([7, 8]);
    assert_eq!(&*e, &[6, 7, 8]);
    e.clear();
    e.extend(std::iter::empty());
    assert!(e.is_empty());

    let mut r: Few<i32> = [1].into_iter().collect();
    assert!(matches!(r, Few::One(1)));
    r.retain(|&x| x != 2);
    assert!(matches!(r, Few::One(1)));
    r.retain(|&x| x != 1);
    assert!(r.is_empty());
    let mut r: Few<i32> = [1, 2, 3].into_iter().collect();
    r.retain(|&x| x != 2);
    assert_eq!(&*r, &[1, 3]);
    assert_eq!(r.remove(0), 1);
    assert_eq!(&*r, &[3]);
    let mut o = Few::One(9);
    assert_eq!(o.remove(0), 9);
    assert!(o.is_empty());
}

#[test]
fn set_leaves_one_item() {
    let mut f = Few::default();
    f.set(1);
    assert!(matches!(f, Few::One(1)));
    f.set(2);
    assert_eq!(&*f, &[2]);
    f.push(3);
    f.set(4);
    assert_eq!(&*f, &[4]);
    assert!(matches!(f, Few::Many(_)));
}
