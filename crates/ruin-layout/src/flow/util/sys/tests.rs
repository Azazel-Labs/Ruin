
#[test]
fn floor_without_an_operating_system_is_floor() {
    // Every 997th f32 there is, infinities, NaNs and all, and what's around the whole numbers.
    let all = (0..=u32::MAX).step_by(997).map(f32::from_bits);
    let near = (-70_000..70_000)
        .map(|n| n as f32)
        .flat_map(|n| [n.next_down(), n, n.next_up(), n + 0.5]);
    for v in all.chain(near) {
        let (ours, rust) = (super::std::floor_by_hand(v), v.floor());
        assert!(
            ours == rust || ours.is_nan() && rust.is_nan(),
            "{v}: {ours}, not {rust}"
        );
    }
}
