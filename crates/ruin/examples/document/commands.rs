//! Pin a track from the toolbar, the Track menu, its context menu, a keyboard, controller or palette.
//! Run without a window with `cargo run -p ruin --features widgets --example commands`.

include!("../playground/commands.rs");

use ruin::{AccessAction, FocusFrom, Input, KeyEvent, Modifiers, Viewport};

impl Mixer {
    fn draw(&mut self, doc: &mut Document) {
        self.update(doc);
        doc.update(Viewport {
            width: 680.,
            height: 440.,
            auto_height: false,
        });
    }

    // A popup may need one more pass to focus its first item after layout.
    fn settle(&mut self, doc: &mut Document) {
        for _ in 0..3 {
            self.draw(doc);
        }
    }

    fn key(&mut self, doc: &mut Document, name: &str, mods: Modifiers) {
        for key in [KeyEvent::down(name, ""), KeyEvent::up(name, "")] {
            doc.input(USER, Input::Key(key.with_mods(mods)));
        }
        self.settle(doc);
    }
}

fn main() {
    let mut doc = Document::new();
    let mut mixer = Mixer::open(&mut doc);
    mixer.settle(&mut doc);
    let find = |doc: &Document, label: &str| doc.access_tree(USER).find(ruin::Role::Button, label).unwrap().node;

    let tool = find(&doc, "Pin track");
    doc.access_action(USER, tool, AccessAction::Click);
    mixer.settle(&mut doc);
    assert!(mixer.pinned);

    let track_menu = find(&doc, "Track");
    doc.focus(USER, Some(track_menu), FocusFrom::Keyboard).unwrap();
    mixer.key(&mut doc, "ArrowDown", Modifiers::NONE);
    mixer.key(&mut doc, "Enter", Modifiers::NONE);
    assert!(!mixer.pinned);

    doc.focus(USER, Some(mixer.track), FocusFrom::Keyboard).unwrap();
    mixer.key(&mut doc, "ContextMenu", Modifiers::NONE);
    mixer.key(&mut doc, "Enter", Modifiers::NONE);
    assert!(mixer.pinned);
    assert_eq!(doc.focused(USER), Some(mixer.track));

    mixer.key(&mut doc, "p", Modifiers::CTRL);
    assert!(!mixer.pinned);
    doc.input(
        USER,
        Input::Pad {
            button: PadButton::North,
            down: true,
        },
    );
    mixer.update(&mut doc);
    assert!(mixer.pinned);
    let row = doc.command_palette(USER, "track pin").pop().unwrap();
    assert_eq!(row.state.checked(), Some(true));
    assert!(doc.invoke_command(USER, &row.command));
    mixer.update(&mut doc);
    assert!(!mixer.pinned);
}
