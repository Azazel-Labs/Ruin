
/// Sorted alike however far from their places the items are.
#[test]
fn what_is_near_its_place_is_sorted_as_the_rest_is() {
    let near = |n: u32| (0..n).map(|i| i ^ 3).collect::<Vec<_>>();
    let far = |n: u32| (0..n).map(|i| i.wrapping_mul(2_654_435_761) >> 7).collect::<Vec<_>>();
    let back = |n: u32| (0..n).rev().collect::<Vec<_>>();
    for n in [0, 1, 2, 7, 500] {
        for mut items in [near(n), far(n), back(n)] {
            let mut sorted = items.clone();
            sorted.sort_unstable();
            super::sort_near(&mut items);
            assert_eq!(items, sorted);
        }
    }
}
