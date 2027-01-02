//! A window built in immediate mode: Rust code says what's on screen each frame, as with Dear ImGui or egui.
//!
//! `cargo run -p ruin --features window,im --example hello_im`

use ruin::Document;
use ruin::im::Context;
use ruin::window::{Options, run_app};

fn main() -> Result<(), String> {
    run_app(
        "Hello",
        Document::new(),
        Options::default(),
        Box::new(|doc, _| {
            // Runs once, as the window opens. The app's state is plain Rust values.
            let mut im = Context::new(doc);
            let mut name = String::from("Ada");
            let mut age = 36.0;
            // Runs each frame: build all of the UI.
            Box::new(move |doc, _| {
                im.frame(doc, |ui| {
                    ui.window("My first app", |ui| {
                        ui.input_text("Your name", &mut name);
                        ui.slider("Age", &mut age, 0.0..=120.0);
                        if ui.button("Have a birthday").clicked() {
                            age += 1.0;
                        }
                        ui.text(format_args!("Hello {name}, age {age:.0}"));
                    });
                });
            })
        }),
    )
}
