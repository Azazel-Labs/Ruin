//! Your first page: `cargo run --example first_page`.
//!
//! It's `assets/first_page.html`, and shows what's in `Shop` and calls its methods, by their names.

use macroquad::prelude::*;
use macroquad_ruin::RuinPage;
use macroquad_ruin::bind::{Bind, PageOf, calls};

#[derive(Bind)]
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

fn conf() -> Conf {
    Conf {
        window_title: "First page".to_owned(),
        // Without this, everything is blurry on a screen with a scale.
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    set_pc_assets_folder("assets");
    let mut ui = RuinPage::load("first_page.html").await.expect("the page");
    let mut shop = Shop {
        gold: 40,
        bag: Vec::new(),
    };
    let mut bound = PageOf::new(ui.doc_mut(), &shop);
    loop {
        ui.update();
        if ui.reloaded() {
            // You saved the file.
            bound = PageOf::new(ui.doc_mut(), &shop);
        }
        bound.take_events(ui.doc(), &mut shop);
        clear_background(DARKGRAY);
        // Draw your game here.
        bound.flush(ui.doc_mut(), &shop);
        for problem in bound.take_problems() {
            error!("{}", problem);
        }
        ui.draw();
        next_frame().await
    }
}
