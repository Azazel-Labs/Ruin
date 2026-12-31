
use super::*;

#[test]
fn hsv_round_trips() {
    for rgb in [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [0.2, 0.4, 0.6],
        [0.5, 0.5, 0.5],
        [0.0, 0.0, 0.0],
    ] {
        let back = rgb_of(hsv_of(rgb));
        for (a, b) in back.iter().zip(rgb) {
            assert!((a - b).abs() < 1e-5, "{rgb:?} came back {back:?}");
        }
    }
    assert_eq!(hsv_of([0.0, 1.0, 0.0])[0], 1.0 / 3.0);
}

#[test]
fn gray_and_black_keep_the_hue() {
    let kept = [0.6, 0.8, 0.9];
    assert_eq!(hsv_kept([0.0, 0.0, 0.0], kept), [0.6, 0.8, 0.0]);
    assert_eq!(hsv_kept([0.5, 0.5, 0.5], kept), [0.6, 0.0, 0.5]);
    assert_eq!(hsv_kept(rgb_of(kept), kept), kept);
    assert_eq!(hsv_kept([1.0, 0.0, 0.0], kept), [0.0, 1.0, 1.0]);
}

#[test]
fn hex_codes() {
    let mut buf = String::new();
    write_hex([1.0, 0.5, 0.0, 0.25], Hex::Rgba, &mut buf);
    assert_eq!(buf, "#FF800040");
    buf.clear();
    write_hex([1.0, 0.5, 0.0, 0.25], Hex::Rgb, &mut buf);
    assert_eq!(buf, "#FF8000");
    assert_eq!(parse_hex("#ff8000"), Some([1.0, 128.0 / 255.0, 0.0, 1.0]));
    assert_eq!(parse_hex(" f80 "), Some([1.0, 136.0 / 255.0, 0.0, 1.0]));
    assert_eq!(parse_hex("#0000ff80").map(|c| c[3]), Some(128.0 / 255.0));
    assert_eq!(parse_hex("#12345"), None);
    assert_eq!(parse_hex("#ggg"), None);
    assert_eq!(parse_hex("#é12"), None);
    buf.clear();
    write_css([1.0, 0.0, 0.5, 1.0], &mut buf);
    assert_eq!(buf, "rgba(255, 0, 128, 1.000)");
}
