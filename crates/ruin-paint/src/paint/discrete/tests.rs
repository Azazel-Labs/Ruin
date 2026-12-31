
use super::*;

#[test]
fn an_elements_animations_are_found_in_any_order() {
    let mut tree = Tree::new();
    let mut text = || tree.create(crate::dom::NodeKind::Text("a".into()), crate::dom::Span::default());
    let nodes: Vec<NodeId> = (0..6).map(|_| text()).collect();
    let animates = |n: usize| [1, 2, 4].contains(&n);
    let keys = [
        (nodes[1], Animatable::Color),
        (nodes[2], Animatable::Color),
        (nodes[2], Animatable::Opacity),
        (nodes[4], Animatable::Opacity),
    ];
    for first in 0..6 {
        for second in 0..6 {
            for third in 0..6 {
                let running = Running {
                    keys: keys.to_vec(),
                    ..Default::default()
                };
                for n in [first, second, third] {
                    let found = running.of_node(nodes[n]);
                    assert!(keys[found.clone()].iter().all(|k| k.0 == nodes[n]));
                    assert_eq!(found.len(), usize::from(animates(n)) + usize::from(n == 2));
                }
            }
        }
    }
}
