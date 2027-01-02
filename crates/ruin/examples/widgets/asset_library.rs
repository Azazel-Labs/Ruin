//! An asset editor. Sort while typing, follow the selection, then apply several drafts as one step.
//!
//! cargo run -p ruin --example asset_library --features widgets,window-software
//! cargo test -p ruin --example asset_library --features widgets,window-software

use ruin::window::{Options, RepaintHandle, run_app};
use std::sync::mpsc;
include!("../playground/asset_library.rs");

const SIZE: (f32, f32) = (940.0, 660.0);

fn threaded(wake: RepaintHandle) -> Fetch {
    let (tx, jobs) = mpsc::channel::<(Request, bool)>();
    let (done, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for (request, descending) in jobs {
            let counts = usage_counts(&request, descending);
            if done.send((request, counts)).is_err() {
                break;
            }
            wake.request();
        }
    });
    Box::new(move |requests, descending| {
        for request in requests {
            tx.send((request, descending)).unwrap();
        }
        rx.try_iter().collect()
    })
}

fn main() -> Result<(), String> {
    let wake = RepaintHandle::new();
    let options = Options {
        size: SIZE,
        repaint: Some(wake.clone()),
        event_driven: true,
        ..Options::default()
    };
    run_app(
        "Asset library",
        Document::new(),
        options,
        Box::new(move |doc, _| {
            let mut library = Library::new(doc, threaded(wake.clone()));
            let mut size = None;
            Box::new(move |doc, frame| {
                library.frame(doc);
                // A grid measures the previous layout. Request its first measured
                // window after opening and after each resize, then sleep when idle.
                if size != Some(frame.size()) {
                    size = Some(frame.size());
                    wake.request();
                }
            })
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::{FocusFrom, Input, KeyEvent, Modifiers, Viewport};

    fn settle(app: &mut Library, doc: &mut Document) {
        for _ in 0..3 {
            app.frame(doc);
            doc.update(Viewport {
                width: SIZE.0,
                height: SIZE.1,
                auto_height: false,
            });
        }
        let diagnostics = doc.diagnostics();
        assert!(diagnostics.is_empty(), "{}", doc.render_diagnostics(&diagnostics));
    }

    fn key(doc: &mut Document, key: &str, code: &str, mods: Modifiers) {
        for event in [KeyEvent::down(key, code), KeyEvent::up(key, code)] {
            doc.input(PLAYER, Input::Key(event.with_mods(mods)));
        }
    }

    fn button(app: &mut Library, doc: &mut Document, id: &str) {
        let node = doc.element_by_id(id).unwrap();
        doc.focus(PLAYER, Some(node), FocusFrom::Keyboard).unwrap();
        key(doc, "Enter", "Enter", Modifiers::NONE);
        settle(app, doc);
    }

    fn snapshot(doc: &mut Document) {
        let Some(path) = std::env::var_os("RUIN_LIBRARY_PNG") else {
            return;
        };
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), image.width, image.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&image.pixels).unwrap();
    }

    #[test]
    fn sort_recycle_and_undo_an_edit_without_renaming_the_wrong_asset() {
        let mut doc = Document::new();
        let mut app = Library::new(&mut doc, threaded(RepaintHandle::new()));
        settle(&mut app, &mut doc);
        let primary = if cfg!(target_vendor = "apple") {
            Modifiers::META
        } else {
            Modifiers::CTRL
        };
        let id = 52_341;
        app.grid.selection.update(|s| s.select(id));
        settle(&mut app, &mut doc);
        button(&mut app, &mut doc, "locate");
        let field = doc.element_by_id("name-52341").unwrap();
        doc.focus(PLAYER, Some(field), FocusFrom::Keyboard).unwrap();
        doc.select_all(PLAYER);
        doc.input(PLAYER, Input::Text("Reading lamp"));
        settle(&mut app, &mut doc);
        button(&mut app, &mut doc, "sort");
        assert!(doc.element_by_id("name-52341").is_none());
        button(&mut app, &mut doc, "locate");
        let field = doc.element_by_id("name-52341").unwrap();
        assert_eq!(doc.value(field), Some("Reading lamp"));
        app.grid.selection.update(|s| s.toggle(id - 1));
        button(&mut app, &mut doc, "tag");
        snapshot(&mut doc);
        key(&mut doc, "s", "KeyS", primary);
        settle(&mut app, &mut doc);
        app.names.with(|names| {
            assert_eq!(names[id], "[Review] Reading lamp");
            assert!(names[id - 1].starts_with("[Review] "));
            assert_eq!(names[N - id - 1], name(N - id - 1));
        });

        // The local text step has priority over the whole application batch.
        doc.focus(PLAYER, Some(field), FocusFrom::Keyboard).unwrap();
        doc.select_all(PLAYER);
        doc.input(PLAYER, Input::Text("Mistake"));
        settle(&mut app, &mut doc);
        key(&mut doc, "z", "KeyZ", primary);
        settle(&mut app, &mut doc);
        assert_eq!(doc.value(field), Some("[Review] Reading lamp"));
        assert!(app.history.can_undo());
        if doc.command_view(PLAYER, "discard").unwrap().state.enabled() {
            button(&mut app, &mut doc, "discard");
        }
        button(&mut app, &mut doc, "undo");
        app.names.with(|names| {
            assert_eq!(names[id], name(id));
            assert_eq!(names[id - 1], name(id - 1));
        });
        assert!(!app.history.can_undo());
        key(&mut doc, "z", "KeyZ", primary.with_shift(true));
        settle(&mut app, &mut doc);
        app.names.with(|names| assert_eq!(names[id], "[Review] Reading lamp"));
    }
}
