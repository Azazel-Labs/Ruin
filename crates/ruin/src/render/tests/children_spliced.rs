use super::*;

/// A page with a scroller, and under it a feed of lines in a flex column, a list in a card, a faded box and an
/// empty label, all of which get children and lose them. (The scroller is above them: one that moves has its clip
/// move, which a renderer can't patch, so it's built again.)
fn page() -> String {
    let rows: String = (0..40).map(|i| format!("<div class='row'>Row {i}</div>")).collect();
    format!(
        "<html><head><style>body {{ margin: 0; font-size: 14px }} \
         .feed {{ display: flex; flex-direction: column; align-items: flex-end; gap: 3px }} \
         .line {{ padding: 2px 6px; border: 1px solid #888; border-radius: 4px; background: #fff }} \
         .card {{ margin: 4px; padding: 4px; background: #eee; position: relative }} \
         .tag {{ position: absolute; right: 0; top: 0; z-index: 2; background: #c44 }} \
         .fade {{ opacity: 0.7 }} .label {{ border: 1px solid #888; min-height: 8px }} \
         .list {{ height: 80px; overflow-y: scroll }} .row {{ border-bottom: 1px solid #ccc }}\
         </style></head><body><div class='list' id='l'>{rows}</div><div class='feed' id='feed'></div>\
         <div class='card' id='card'><div class='line'>One</div><div class='tag'>!</div></div>\
         <div class='card fade' id='fade'><div class='line'>Faded</div></div>\
         <div class='label' id='label'></div></body></html>"
    )
}

#[test]
fn children_added_and_taken_out_splice_into_a_core_as_fresh_cores_draw() {
    let doc = Document::from_html("children.html", &page());
    let (spliced, built) = splice_steps(doc, 1..=30usize, |doc, &k| {
        let id = ["feed", "card", "fade", "label"][k % 4];
        let p = doc.element_by_id(id).unwrap();
        let kids: Vec<_> = doc.tree().children(p).collect();
        if id == "label" {
            // Text that shows up in an empty element, and goes again.
            match kids.first() {
                Some(&text) => doc.remove(text).unwrap(),
                None => _ = doc.create_text(p, None, &format!("Label {k}")).unwrap(),
            }
        } else if kids.len() > 3 || ((k / 4) % 3 == 2 && !kids.is_empty()) {
            // The oldest, the middle one or the newest out.
            let at = [kids.len() - 1, kids.len() / 2, 0][k % 3];
            doc.remove(kids[at]).unwrap();
        } else {
            let first = kids.first().copied();
            doc.insert_html(p, first, &format!("<div class='line'><b>Kaela</b> {k}</div>"))
                .unwrap();
        }
    });
    assert!(spliced >= 20, "{spliced} spliced, {built} built");
}
