//! Your first page: `cargo run --example first_page --features bevy/file_watcher`, which has it change as you save it.
//!
//! It's `assets/first_page.html`, and shows what's in `Shop` and calls its methods, by their names.

use bevy::prelude::*;
use bevy_ruin::bind::{Bind, calls};
use bevy_ruin::{RuinPage, RuinPageOf, RuinPlugin};

#[derive(Component, Bind)]
struct Shop {
    gold: i32,
    bag: Vec<String>,
}

#[calls]
impl Shop {
    fn buy(&mut self) {
        self.gold -= 12;
        self.bag.push("Lamp".into());
    }
}

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, RuinPlugin::default(), RuinPageOf::<Shop>::new()))
        .add_systems(Startup, open)
        .run();
}

fn open(mut commands: Commands, assets: Res<AssetServer>) {
    // Your game has a camera already: the page is drawn over what it sees.
    commands.spawn(Camera2d);
    let shop = Shop {
        gold: 40,
        bag: Vec::new(),
    };
    commands.spawn((RuinPage::load(assets.load("first_page.html")), shop));
}
