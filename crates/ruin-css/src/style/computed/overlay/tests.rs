
use super::*;

/// A later one is over an earlier one and its backdrop, and Ruin's own over both, and all over any `z-index`.
#[test]
fn the_top_layer_is_in_order() {
    let order = [
        Overlay::at(1).backdrop(),
        Overlay::at(1),
        Overlay::at(2).backdrop(),
        Overlay::at(2),
        Overlay::TOP,
    ];
    assert!(order.is_sorted() && Overlay::NONE.z(Some(i32::MAX)) < order[0].z(Some(i32::MIN)));
    assert_eq!(Overlay::NONE.z(None), None);
}
