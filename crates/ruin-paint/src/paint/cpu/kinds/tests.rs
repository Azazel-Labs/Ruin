
use super::*;

/// Counted again where random commands changed, a list's kinds are as counted afresh.
#[test]
fn kinds_counted_where_changed_are_as_counted_afresh() {
    let mut x = 0x5be0_cd19u32;
    let mut next = move |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    let shape = RRect::new(crate::paint::Rect::new(0.0, 0.0, 10.0, 10.0), [0.0; 4]);
    let pick = |k: u32| match k {
        0 => Cmd::PushOpacity { opacity: 0.5 },
        1 => Cmd::PopOpacity,
        2 => Cmd::PushFilter(Vec::new().into()),
        3 => Cmd::PopFilter,
        4 => Cmd::PushProjection([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        5 => Cmd::PopProjection,
        6 => Cmd::MaskContent,
        _ => Cmd::Fill {
            shape,
            paint: Paint::Solid(Color::WHITE),
            joins: [false; 4],
        },
    };
    let (mut kept, mut fresh) = (Kinds::default(), Kinds::default());
    let mut flats = 0;
    for round in 0..300 {
        let mut list = DisplayList {
            cmds: (0..12).map(|_| pick(next(8) + next(4) * 8)).collect(),
            ..DisplayList::default()
        };
        kept.count(&list, None);
        for _ in 0..4 {
            let mut changed = Vec::new();
            for _ in 0..next(4) {
                let i = next(12) as usize;
                list.cmds[i] = pick(next(8) + next(4) * 8);
                changed.push(i..(i + 1 + next(2) as usize).min(12));
            }
            kept.count(&list, Some(&changed));
            fresh.count(&list, None);
            assert_eq!((&kept.of, kept.count), (&fresh.of, fresh.count), "round {round}");
            flats += usize::from(kept.flat());
        }
    }
    assert!(flats > 50, "{flats} flat lists");
}
