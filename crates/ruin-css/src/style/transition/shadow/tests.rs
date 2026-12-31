
use super::*;

#[test]
fn lists_pad_with_transparent_matching_inset_shadows() {
    let a: Arc<[ShadowValue]> = Arc::from([]);
    let b: Arc<[ShadowValue]> = Arc::from([ShadowValue {
        x: 10.0,
        y: -4.0,
        blur: 8.0,
        spread: 2.0,
        color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        inset: true,
    }]);
    let m = mix(&a, &b, 0.5);
    assert_eq!((m[0].x, m[0].y, m[0].blur, m[0].spread), (5.0, -2.0, 4.0, 1.0));
    assert!(m[0].inset);
    assert_eq!(m[0].color, Color::rgba(1.0, 0.0, 0.0, 0.5));
    assert_eq!(scaled(&m, 2.0)[0].blur, 8.0);
    assert_eq!(mix(&a, &b, -0.5)[0].blur, 0.0);
}

#[test]
fn inset_mismatches_switch_the_whole_list() {
    let zero = ShadowValue::transparent(false);
    let a: Arc<[ShadowValue]> = Arc::from([zero, zero]);
    let b: Arc<[ShadowValue]> = Arc::from([ShadowValue { x: 20.0, ..zero }, ShadowValue { inset: true, ..zero }]);
    assert_eq!(mix(&a, &b, 0.49), a);
    assert_eq!(mix(&a, &b, 0.5), b);
}

#[test]
fn lowered_slots_match_list_interpolation_including_discrete_segments() {
    let red = ShadowValue {
        x: 8.0,
        y: -4.0,
        blur: 12.0,
        spread: 3.0,
        color: Color::rgba(1.0, 0.0, 0.0, 0.6),
        inset: false,
    };
    let inner = ShadowValue {
        inset: true,
        x: -5.0,
        color: Color::rgba(0.0, 0.0, 1.0, 0.8),
        ..red
    };
    let lists: [Arc<[ShadowValue]>; 4] = [
        Arc::from([]),
        Arc::from([red]),
        Arc::from([red, inner]),
        Arc::from([inner, red, inner]),
    ];
    for a in &lists {
        for b in &lists {
            for e in [-0.3, 0.0, 0.25, 0.5, 0.75, 1.0, 1.2] {
                let whole = mix(a, b, e);
                for i in 0..a.len().max(b.len()) {
                    let slot = Item::of(a, i, b).mix(Item::of(b, i, b), e);
                    if let Some(expected) = whole.get(i) {
                        assert_eq!(slot.value, *expected, "slot {i}, progress {e}");
                    } else {
                        assert!(slot.value.color.is_transparent(), "missing slot {i}, progress {e}");
                    }
                }
            }
        }
    }
}
