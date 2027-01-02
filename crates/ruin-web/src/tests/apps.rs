//! Interactive samples should work through the same page loop as the playground.
use super::*;

fn sample(name: &str) -> Page {
    let (_, html) = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap();
    assert!(samples::has_app(name));
    assert_eq!(samples::group(name), "Built from Rust");
    assert!(
        samples::sources(name)
            .iter()
            .any(|(file, source)| file.ends_with(".rs") && !source.is_empty())
    );
    let mut page = Page::new(name, html);
    for (w, h) in [(320., 480.), (800., 600.)] {
        for i in 0..5 {
            page.update(w, h, (if w == 320. { 0. } else { 0.1 }) + i as f64 * 0.01);
        }
        let diagnostics = page.doc.diagnostics();
        assert!(
            diagnostics.is_empty(),
            "{name}: {}",
            page.doc.render_diagnostics(&diagnostics)
        );
    }
    settled(&mut page);
    page
}

fn click(page: &mut Page, id: &str, time: f64) {
    let node = page.doc.element_by_id(id).unwrap_or_else(|| panic!("missing {id}"));
    click_node(page, node, time);
    for i in 1..=4 {
        page.update(800., 600., time + 0.03 + i as f64 * 0.01);
    }
}

fn name(page: &Page, id: &str) -> Option<String> {
    page.doc
        .element_by_id(id)
        .and_then(|n| page.doc.value(n))
        .map(str::to_string)
}

#[test]
fn tree_renames_survive_collapsing_and_undo_is_shared_across_folders() {
    let mut page = sample("asset-tree.rs");
    click(&mut page, "name-0", 0.2);
    page.doc.select_all(User::FIRST);
    page.input(1, Input::Text("Player"));
    page.update(800., 600., 0.29);
    click(&mut page, "characters", 0.3);
    assert_eq!(name(&page, "name-0"), None);
    click(&mut page, "levels", 0.4);
    click(&mut page, "folder-8", 0.5);
    click(&mut page, "name-2048", 0.6);
    page.doc.select_all(User::FIRST);
    page.input(1, Input::Text("Harbor"));
    page.update(800., 600., 0.69);
    click(&mut page, "save", 0.7);
    assert_eq!(name(&page, "name-2048").as_deref(), Some("Harbor"));
    click(&mut page, "characters", 0.8);
    assert_eq!(name(&page, "name-0").as_deref(), Some("Player"));
    click(&mut page, "undo", 0.9);
    assert_eq!(name(&page, "name-0").as_deref(), Some("Asset 0"));
    click(&mut page, "characters", 1.0);
    assert_eq!(name(&page, "name-2048").as_deref(), Some("Asset 2048"));
    click(&mut page, "redo", 1.1);
    assert_eq!(name(&page, "name-2048").as_deref(), Some("Harbor"));
    settled(&mut page);
}

#[test]
fn deep_tree_mounts_the_tip_and_preserves_edits_across_the_jump() {
    let mut page = sample("asset-tree.rs");
    click(&mut page, "name-0", 0.2);
    page.doc.select_all(User::FIRST);
    page.input(1, Input::Text("Scout"));
    page.update(800., 600., 0.29);
    click(&mut page, "depth", 0.3);
    assert!(page.doc.element_by_id("level-1").is_none());
    assert!(page.doc.element_by_id("level-10000").is_some());
    assert_eq!(name(&page, "name-0").as_deref(), Some("Scout"));
    click(&mut page, "level-10000", 0.4);
    assert_eq!(name(&page, "name-0"), None);
    click(&mut page, "depth", 0.5);
    assert_eq!(name(&page, "name-0").as_deref(), Some("Scout"));
    settled(&mut page);
}

#[test]
fn a_file_jump_loads_the_right_chunk_and_preserves_the_selected_path() {
    let mut page = sample("grouped-files.rs");
    let file = page
        .doc
        .tree()
        .descendants(page.doc.tree().root())
        .find(|&n| page.doc.attr(n, "class") == Some("file") && text_in(&page.doc, n).contains("frame-000000.png"))
        .unwrap();
    click_node(&mut page, file, 0.2);
    page.update(800., 600., 0.25);
    click(&mut page, "deep", 0.3);
    let text = settled(&mut page);
    assert!(text.contains("frame-100015.png"), "{text}");
    assert!(text.contains("/project/1/frame-000000.png"), "{text}");
    click(&mut page, "locate", 0.4);
    assert!(!settled(&mut page).contains("frame-100015.png"));
    click(&mut page, "last", 0.5);
    assert!(settled(&mut page).contains("Folder 16383"));
}

#[test]
fn command_palette_and_track_share_the_action() {
    let mut page = sample("commands.rs");
    click(&mut page, "guitar", 0.2);
    assert!(settled(&mut page).contains("Guitar is pinned"));
    click(&mut page, "run", 0.3);
    assert!(settled(&mut page).contains("Guitar is unpinned"));
}

#[test]
fn library_commits_and_undoes_tagged_rows() {
    let mut page = sample("asset-library.rs");
    click(&mut page, "name-0", 0.2);
    click(&mut page, "tag", 0.3);
    assert!(name(&page, "name-0").unwrap().starts_with("[Review]"));
    click(&mut page, "apply", 0.4);
    click(&mut page, "undo", 0.5);
    assert!(!name(&page, "name-0").unwrap().starts_with("[Review]"));
    click(&mut page, "redo", 0.6);
    assert!(name(&page, "name-0").unwrap().starts_with("[Review]"));
    settled(&mut page);
}

#[test]
fn tiles_close_under_their_heading_and_are_grouped_another_way() {
    let mut page = sample("asset-tiles.rs");
    assert!(settled(&mut page).contains("Harbor, "));
    // With Harbor closed, the next pack's tiles are in view.
    click(&mut page, "group-0", 0.2);
    assert!(!settled(&mut page).contains("Harbor, "));
    click(&mut page, "group-0", 0.3);
    assert!(settled(&mut page).contains("Harbor, "));
    click(&mut page, "group", 0.4);
    assert!(settled(&mut page).contains("By kind, then pack"));
}
