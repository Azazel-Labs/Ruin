//! A scene with a page over it: `cargo run --example hud`.
//!
//! The page's buttons hit and spin the gem, its field names it, and a drag anywhere else moves it. Edit
//! `assets/hud.html` or `assets/hud.css` while it runs, and the page changes.

use macroquad::prelude::*;
use macroquad_ruin::{EventKind, RuinPage};

struct Gem {
    at: Vec2,
    size: f32,
    /// How big it's drawn, for a moment after a hit.
    squash: f32,
    turn: f32,
    spinning: bool,
    hits: u32,
}

fn conf() -> Conf {
    Conf {
        window_title: "Ruin in macroquad".to_owned(),
        window_width: 960,
        window_height: 600,
        // Without this, macroquad draws at a low resolution on a screen with a scale, and the page's text is blurry.
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    set_pc_assets_folder("assets");
    let mut ui = match RuinPage::load("hud.html").await {
        Ok(page) => page,
        Err(e) => {
            error!("can't read the page: {}", e);
            return;
        }
    };
    let mut gem = Gem {
        at: Vec2::ZERO,
        size: 90.0,
        squash: 1.0,
        turn: 0.0,
        spinning: true,
        hits: 0,
    };
    let mut mouse = Vec2::from(mouse_position());
    loop {
        page_events(&mut ui, &mut gem);

        // What the page didn't want is the game's.
        let moved = Vec2::from(mouse_position()) - std::mem::replace(&mut mouse, mouse_position().into());
        if is_mouse_button_down(MouseButton::Left) && !is_mouse_button_pressed(MouseButton::Left) && !ui.wants_pointer()
        {
            gem.at += moved;
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && !ui.wants_pointer() {
            gem.size = (gem.size * (1.0 + 0.1 * wheel.signum())).clamp(30.0, 240.0);
        }

        let passed = get_frame_time();
        if gem.spinning {
            gem.turn += passed * 40.0;
        }
        gem.squash += (1.0 - gem.squash) * (passed * 8.0).min(1.0);

        clear_background(Color::from_rgba(24, 30, 52, 255));
        draw_scene(&gem);
        ui.draw();
        next_frame().await;
    }
}

fn page_events(ui: &mut RuinPage, gem: &mut Gem) {
    for event in ui.update() {
        match event.activated() {
            Some("hit") => {
                gem.hits += 1;
                gem.squash = 0.8;
                show_hits(ui, gem);
            }
            Some("spin") => {
                gem.spinning = !gem.spinning;
                ui.set_class("spin", "on", gem.spinning);
            }
            _ => {}
        }
        if event.is("name") && event.kind == EventKind::Edited {
            show_name(ui);
        }
    }
    // The files changed, so the page is new: it keeps what was typed, and the rest is the game's to say again.
    if ui.reloaded() {
        if gem.hits > 0 {
            show_hits(ui, gem);
        }
        ui.set_class("spin", "on", gem.spinning);
        show_name(ui);
    }
}

fn show_hits(ui: &mut RuinPage, gem: &Gem) {
    let health = 100 - gem.hits % 11 * 10;
    let times = if gem.hits == 1 { "time" } else { "times" };
    ui.set_text("count", &format!("Hit {} {times}", gem.hits));
    ui.set_attr("health", "style", Some(&format!("width: {health}%")));
}

fn show_name(ui: &mut RuinPage) {
    let doc = ui.doc();
    let field = doc.element_by_id("name");
    let name = field.and_then(|f| doc.value(f)).unwrap_or_default().to_owned();
    ui.set_text("title", if name.is_empty() { "A gem" } else { &name });
}

fn draw_scene(gem: &Gem) {
    let center = vec2(screen_width(), screen_height()) / 2.0;
    let line = Color::from_rgba(44, 54, 90, 255);
    let step = 48.0;
    for i in 0..=(screen_width() / step) as i32 {
        let x = i as f32 * step;
        draw_line(x, 0.0, x, screen_height(), 1.0, line);
    }
    for i in 0..=(screen_height() / step) as i32 {
        let y = i as f32 * step;
        draw_line(0.0, y, screen_width(), y, 1.0, line);
    }
    let (at, size) = (center + gem.at, gem.size * gem.squash);
    draw_poly(at.x, at.y, 6, size, gem.turn, Color::from_rgba(242, 115, 51, 255));
    draw_poly(
        at.x,
        at.y,
        6,
        size * 0.62,
        gem.turn,
        Color::from_rgba(255, 160, 94, 255),
    );
    draw_poly_lines(at.x, at.y, 6, size, gem.turn, 3.0, Color::from_rgba(255, 205, 160, 255));
}
