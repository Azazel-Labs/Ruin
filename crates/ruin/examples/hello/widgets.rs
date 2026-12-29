//! A window of retained widgets: the tree is built once, and what it shows follows values as they change.
//!
//! `cargo run -p ruin --features window,widgets --example hello_widgets`

use ruin::Document;
use ruin::widgets::{Ui, ui};
use ruin::window::{Options, run_app};

fn main() -> Result<(), String> {
    run_app(
        "Hello",
        Document::new(),
        Options::default(),
        Box::new(|doc, _| {
            // Runs once, as the window opens: make the values, and the widgets that show them.
            let mut ui = Ui::new(doc);
            let app = ui.root();
            let name = ui.var(String::from("Ada"));
            let age = ui.var(36.0);
            ui! { &mut ui, doc, app; [name, age]
                window("My first app") {
                    field("Your name", name)
                    slider("Age", age, 0.0..=120.0)
                    button("Have a birthday") => age.set(age.get() + 1.0)
                    text("Hello {}, age {:.0}", name.get(), age.get())
                }
            }
            // Runs each frame: handle what the user did, and update what read a value that changed.
            Box::new(move |doc, _| {
                ui.update(doc);
            })
        }),
    )
}
