
#[test]
fn a_frame_spans_its_first_start_to_its_last_end() {
    let bytes: Vec<u8> = [100u64, 150, 160, 400, 120, 300]
        .iter()
        .flat_map(|t| t.to_le_bytes())
        .collect();
    let pairs = super::stamps(&bytes);
    assert_eq!(pairs, [(100, 150), (160, 400), (120, 300)]);
    assert_eq!(super::span(pairs), 300);
    assert_eq!(super::span([]), 0);
}

#[test]
fn a_timestamp_the_driver_left_out_counts_for_nothing() {
    let bytes: Vec<u8> = [0u64, 150, 160, 400, 120, 0]
        .iter()
        .flat_map(|t| t.to_le_bytes())
        .collect();
    let pairs = super::stamps(&bytes);
    assert_eq!(pairs, [(0, 0), (160, 400), (0, 0)]);
    assert_eq!(super::span(pairs), 240);
}
