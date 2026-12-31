
use super::*;

#[test]
fn every_record_is_read_from_a_texture() {
    for wgsl in [crate::render::SHADER, crate::render::WORLD_SHADER] {
        for (buffer, _) in IN_PLACE {
            assert_eq!(wgsl.matches(buffer).count(), 1, "{buffer}");
        }
        let changed = in_textures(wgsl);
        assert!(!changed.contains("var<storage"));
    }
}

#[test]
fn changes_are_sent_by_the_texel_or_the_row() {
    // The time alone, four bytes in the middle of a texel.
    let piece = |at, size, bytes| Piece { at, size, bytes };
    let one = |r: Range<usize>| pieces(&mut vec![r]);
    assert_eq!(one(24..28), [piece((1, 0), (1, 1), 16..32)]);
    // Near one another, whatever their order, they go together; far apart, by themselves.
    let far = 5 * ROW + 64;
    assert_eq!(
        pieces(&mut vec![far..far + 64, 128..192, 0..64]),
        [piece((0, 0), (12, 1), 0..192), piece((4, 5), (4, 1), far..far + 64)]
    );
    // Over more than a row: all of each.
    assert_eq!(one(ROW - 64..ROW + 64), [piece((0, 0), (WIDTH, 2), 0..2 * ROW)]);
    assert_eq!(pieces(&mut Vec::new()), []);
}
