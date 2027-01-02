// One command with a shared checked state, invoked from several controls.
use ruin::commands::{Command, Scope, Shortcut, State};
use ruin::widgets::Ui;
use ruin::{Document, NodeId, PadButton, User};

const USER: User = User::FIRST;

pub(crate) struct Mixer {
    status: NodeId,
    ui: Ui,
    track: NodeId,
    pinned: bool,
}

impl Mixer {
    pub(crate) fn open(doc: &mut Document) -> Self {
        doc.register_command(
            Command::new("track.pin", "Pin track")
                .shortcut(Shortcut::primary("p"))
                .gamepad(PadButton::North)
                .state(State::Disabled),
        )
        .unwrap();

        let mut ui = Ui::new(doc);
        let body = ui.root();
        doc.set_stylesheet(
            "mixer",
            r#"
            body.ru-root { background: #10151d; color: #e4edf5; font-size: 14px; }
            .mixer { padding: 18px; display: flex; flex-direction: column; gap: 12px; }
            .mixer-title { font-size: 23px; font-weight: 700; }
            #guitar { height: 64px; width: 100%; font-size: 18px; }
            #guitar.pinned { background: #244f53; border-color: #72dfce; }
            #result { color: #85ebda; }
        "#,
        );
        let root = ui.element(doc, body, r#"<div class="mixer"></div>"#);
        let title = ui.element(doc, root, r#"<div class="mixer-title"></div>"#);
        ui.static_text(doc, title, "Track commands");
        let bar = ui.menu_bar(doc, root);
        let menu = ui.menu(doc, bar, "Track");
        let tools = ui.toolbar(doc, root);
        let track = ui.button(doc, root, "Guitar", |doc| {
            doc.invoke_command(USER, "track.pin");
        });
        doc.set_attr(track, "id", Some("guitar"));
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
        let status = ui.element(doc, root, r#"<div id="result"></div>"#);
        doc.set_text(status, "Guitar is unpinned.");
        ui.label(
            doc,
            root,
            "Click the track, use the Track menu or right-click Guitar. They all run the same command.",
        );
        let query = ui.var(String::new());
        ui.field(doc, root, "Find command", &query);
        let action = ui.element(doc, root, r#"<button class="ru-button">Run Pin track</button>"#);
        doc.set_attr(action, "id", Some("run"));
        let search = query.clone();
        ui.effect(doc, move |doc| {
            let found = !doc.command_palette(USER, &search.get()).is_empty();
            doc.set_attr(action, "disabled", (!found).then_some(""));
        });
        ui.on_click(action, move |doc| {
            if let Some(row) = doc.command_palette(USER, &query.get()).first() {
                doc.invoke_command(USER, &row.command);
            }
        });
        Self {
            status,
            ui,
            track,
            pinned: false,
        }
    }

    pub(crate) fn update(&mut self, doc: &mut Document) {
        self.ui.update(doc);
        for action in doc.take_commands() {
            if &*action.command == "track.pin" && action.scope == Scope::Node(self.track) {
                self.pinned = !self.pinned;
                let state = if self.pinned { State::Checked } else { State::Unchecked };
                doc.set_command_state("track.pin", action.scope, state).unwrap();
                doc.set_class(self.track, "pinned", self.pinned);
                let verb = if self.pinned { "pinned" } else { "unpinned" };
                let source = match action.source {
                    ruin::commands::Source::Button(_) => "menu or toolbar",
                    ruin::commands::Source::Shortcut => "keyboard",
                    ruin::commands::Source::Gamepad(_) => "controller",
                    ruin::commands::Source::Programmatic => "track or palette",
                };
                doc.set_text(self.status, &format!("Guitar is {verb}   /   {source}"));
            }
        }
        doc.sync_commands(USER);
    }
}
