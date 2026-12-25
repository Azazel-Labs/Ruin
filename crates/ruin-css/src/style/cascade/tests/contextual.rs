use super::*;

/// The elements in counters and quotes, sorted.
fn owners(styles: &Styles) -> Vec<NodeId> {
    let mut owners: Vec<NodeId> = styles.context_owners().collect();
    owners.sort();
    owners
}

#[test]
fn elements_join_and_leave_counters_as_restyles_change_them() {
    // More elements than one word of slots, so the bits past the first are used too.
    let html: String = (0..150).map(|i| format!(r#"<div id="d{i}">x</div>"#)).collect();
    let css = ".c { counter-reset: n } .q::before { content: open-quote } .l { display: list-item }";
    let mut d = doc(&html, css);
    assert!(owners(&d.styles).is_empty());
    for step in 0..8usize {
        let mut roots = Vec::new();
        for i in (step % 3..150).step_by(step + 2) {
            let node = d.node(&format!("d{i}"));
            let class = d.atoms.intern(["c", "q", "l"][(i + step) % 3]);
            let classes = &mut d.tree.element_mut(node).unwrap().classes;
            if classes.is_empty() {
                classes.push(class);
            } else {
                classes.clear();
            }
            roots.push(RestyleRoot { node, deep: false });
        }
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &roots,
            &mut d.diags,
        );
        let fresh = compute(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.diags,
        );
        assert_eq!(owners(&d.styles), owners(&fresh), "step {step}");
        assert!(!owners(&fresh).is_empty(), "step {step}");
    }
}
