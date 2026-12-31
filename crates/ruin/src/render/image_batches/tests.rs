
use super::*;

#[test]
fn batches_preserve_boundaries_and_do_not_cross_instance_gaps() {
    let items = vec![
        PassItem::Instances(0..2),
        PassItem::Instances(2..3),
        PassItem::Instances(3..4),
        PassItem::Instances(4..5),
        PassItem::Host(0),
        PassItem::Instances(5..6),
        PassItem::Effect(1),
        PassItem::Instances(6..7),
        PassItem::Layer(2, 7),
        PassItem::Instances(8..9),
        PassItem::Masked(3, Some(4), 9),
        PassItem::Instances(10..11),
        PassItem::Backdrop(5),
        PassItem::Instances(11..12),
        PassItem::Instances(14..15),
        PassItem::Instances(12..13),
    ];
    let actual: Vec<_> = TextureBatches {
        remaining: &items,
        layers: false,
    }
    .collect();
    assert_eq!(
        actual,
        vec![
            PassItem::Instances(0..5),
            PassItem::Host(0),
            PassItem::Instances(5..6),
            PassItem::Effect(1),
            PassItem::Instances(6..7),
            PassItem::Layer(2, 7),
            PassItem::Instances(8..9),
            PassItem::Masked(3, Some(4), 9),
            PassItem::Instances(10..11),
            PassItem::Backdrop(5),
            PassItem::Instances(11..12),
            PassItem::Instances(14..15),
            PassItem::Instances(12..13),
        ]
    );
    let textured: Vec<_> = TextureBatches {
        remaining: &items,
        layers: true,
    }
    .collect();
    assert_eq!(
        textured,
        vec![
            PassItem::Instances(0..5),
            PassItem::Host(0),
            PassItem::Instances(5..6),
            PassItem::Effect(1),
            PassItem::Instances(6..9),
            PassItem::Masked(3, Some(4), 9),
            PassItem::Instances(10..11),
            PassItem::Backdrop(5),
            PassItem::Instances(11..12),
            PassItem::Instances(14..15),
            PassItem::Instances(12..13),
        ]
    );
}
