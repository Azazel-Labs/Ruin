//! A page from Bevy's assets, with the files it links to.

use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy_ruin::{RuinPage, RuinPlugin, RuinReady};

#[derive(Resource, Default)]
struct Ready(Vec<RuinReady>);

#[test]
fn a_page_loads_with_its_style_sheet() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), RuinPlugin::default()));
    app.init_resource::<Ready>();
    app.add_observer(|e: On<RuinReady>, mut ready: ResMut<Ready>| ready.0.push(*e));
    let html = app.world().resource::<AssetServer>().load("hud.html");
    let page = app.world_mut().spawn(RuinPage::load(html)).id();

    let start = Instant::now();
    while app.world().resource::<Ready>().0.is_empty() {
        assert!(start.elapsed() < Duration::from_secs(20), "the page never loaded");
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(app.world().resource::<Ready>().0, [RuinReady { page, reloaded: false }]);
    let mut page = app.world_mut().get_mut::<RuinPage>(page).expect("the page");
    let doc = page.doc_mut().expect("its document");
    assert!(doc.element_by_id("hit").is_some());
    assert!(doc.wanted_stylesheets().is_empty(), "hud.css was read");
    let found = doc.diagnostics();
    assert!(found.is_empty(), "{}", doc.render_diagnostics(&found));
}

/// The page as it is in a game that ran `ruin cook` on its assets, and after the page changed since.
#[test]
fn a_cooked_page_is_read_from_that() {
    let dir = std::env::temp_dir().join(format!("bevy-ruin-cooked-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder for the assets");
    std::fs::write(dir.join("menu.css"), "p { width: 40px }").expect("written");
    let page = "<link rel=\"stylesheet\" href=\"menu.css\"><p id=\"menu\">Hi</p>";
    for name in ["menu.html", "changed.html"] {
        std::fs::write(dir.join(name), page).expect("written");
    }
    for file in ruin::cook::folder(&dir, None).expect("cooked") {
        assert!(file.problems.is_empty(), "{}", file.problems);
    }
    std::fs::write(dir.join("changed.html"), page.replace("Hi", "Changed")).expect("written");

    let mut app = App::new();
    let assets = AssetPlugin {
        file_path: dir.display().to_string(),
        ..default()
    };
    app.add_plugins((MinimalPlugins, assets, RuinPlugin::default()));
    app.init_resource::<Ready>();
    app.add_observer(|e: On<RuinReady>, mut ready: ResMut<Ready>| ready.0.push(*e));
    let pages = ["menu.html", "changed.html"].map(|name| {
        let html = app.world().resource::<AssetServer>().load(name);
        app.world_mut().spawn(RuinPage::load(html)).id()
    });
    let start = Instant::now();
    while app.world().resource::<Ready>().0.len() < 2 {
        assert!(start.elapsed() < Duration::from_secs(20), "the pages never loaded");
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
    for (page, cooked) in pages.into_iter().zip([true, false]) {
        let mut page = app.world_mut().get_mut::<RuinPage>(page).expect("the page");
        let doc = page.doc_mut().expect("its document");
        assert_eq!(doc.was_cooked(), cooked);
        assert!(doc.element_by_id("menu").is_some());
        assert!(doc.wanted_stylesheets().is_empty(), "menu.css was read");
    }
    std::fs::remove_dir_all(&dir).expect("removed");
}
