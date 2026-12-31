
use super::Rare;

#[test]
fn reads_as_a_list_and_is_a_pointer() {
    assert_eq!(size_of::<Rare<[u64; 9]>>(), size_of::<usize>());
    let mut r = Rare::default();
    assert!(r.is_empty());
    r.push(1);
    r.push(2);
    r[0] = 3;
    assert_eq!(&*r, &[3, 2]);
    assert_eq!(r, vec![3, 2].into());
    assert_eq!(Rare::<i32>::from(Vec::new()), Rare::default());
    assert_eq!(format!("{r:?}"), "[3, 2]");
}
