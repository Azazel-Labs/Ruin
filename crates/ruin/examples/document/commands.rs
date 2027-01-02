//! Pin a track from the toolbar, the Track menu, its context menu, a keyboard, controller or palette.
//! Run without a window with `cargo run -p ruin --features widgets --example commands`.

use ruin::commands::{Command, Scope, Shortcut, State};
use ruin::widgets::Ui;
use ruin::{AccessAction, Document, FocusFrom, Input, KeyEvent, Modifiers, NodeId, PadButton, User, Viewport};

const USER: User = User::FIRST;

struct Mixer {
    ui: Ui,
    track: NodeId,
    pinned: bool,
}

impl Mixer {
    fn open(doc: &mut Document) -> Self {
        doc.register_command(
            Command::new("track.pin", "Pin track")
                .shortcut(Shortcut::primary("p"))
                .gamepad(PadButton::North)
                .state(State::Disabled),
        )
        .unwrap();

        let mut ui = Ui::new(doc);
        let root = ui.root();
        let bar = ui.menu_bar(doc, root);
        let menu = ui.menu(doc, bar, "Track");
        let tools = ui.toolbar(doc, root);
        let track = ui.button(doc, root, "Guitar", |_| {});
        let context = ui.context_menu(doc, root, track);
        // Menu items still close the menu and restore focus. All three activations
        // reach the single handler below through the document.
        for button in [
            ui.menu_item(doc, menu, "", "", |_| {}),
            ui.menu_item(doc, context, "", "", |_| {}),
            ui.button(doc, tools, "", |_| {}),
        ] {
            doc.bind_command_at(button, "track.pin", track).unwrap();
        }
        doc.set_command_state("track.pin", Scope::Node(track), State::Unchecked)
            .unwrap();
        doc.set_command_target(USER, Some(track)).unwrap();
        Self {
            ui,
            track,
            pinned: false,
        }
    }

    fn update(&mut self, doc: &mut Document) {
        self.ui.update(doc);
        for action in doc.take_commands() {
            if &*action.command == "track.pin" && action.scope == Scope::Node(self.track) {
                self.pinned = !self.pinned;
                let state = if self.pinned { State::Checked } else { State::Unchecked };
                doc.set_command_state("track.pin", action.scope, state).unwrap();
                println!("{:?}   Guitar pinned = {}", action.source, self.pinned);
            }
        }
        doc.sync_commands(USER);
        doc.update(Viewport {
            width: 680.,
            height: 440.,
            auto_height: false,
        });
    }

    // A popup may need one more pass to focus its first item after layout.
    fn settle(&mut self, doc: &mut Document) {
        for _ in 0..3 {
            self.update(doc);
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
