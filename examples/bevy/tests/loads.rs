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
