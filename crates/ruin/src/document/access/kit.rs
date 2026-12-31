//! The accessibility tree as AccessKit's tree updates, and AccessKit's action requests run on the page (feature
//! `access`). Ruin's window hands these to the platform's accessibility API; a host of your own passes them to the
//! AccessKit adapter for its window.

use accesskit as ak;

mod text;

use super::{AccessAction, AccessNode, AccessStates, AccessTree, Live, Role, TablePlace, Toggled};
use crate::document::{Document, KeyOutcome, User};
use crate::dom::NodeId;

/// The AccessKit id of a node: its [`NodeId`]'s bits, which no other live node shares.
pub fn accesskit_id(node: NodeId) -> ak::NodeId {
    ak::NodeId(node.to_bits())
}

/// The node an AccessKit id names, if it's one [`accesskit_id`] made.
pub fn from_accesskit_id(id: ak::NodeId) -> Option<NodeId> {
    NodeId::from_bits(id.0)
}

impl AccessTree {
    /// The whole tree as one AccessKit update: what an adapter wants first, and after it was turned off and on.
    ///
    /// `transform` takes the tree's bounds, CSS pixels from the page's top left, to the window's pixels: for a page
    /// drawn at the window's scale factor, `Affine::scale(scale)`, after a translate if the host scrolls the page
    /// itself. It's set on the root.
    pub fn to_accesskit(&self, transform: ak::Affine) -> ak::TreeUpdate {
        let mut info = ak::TreeInfo::new(accesskit_id(self.root().node));
        info.toolkit_name = Some("Ruin".into());
        info.toolkit_version = Some(env!("CARGO_PKG_VERSION").into());
        ak::TreeUpdate {
            nodes: self.iter().flat_map(|n| self.kit_nodes(n, transform)).collect(),
            tree: Some(info),
            tree_id: ak::TreeId::ROOT,
            focus: self.kit_focus(),
        }
    }

    /// What changed since `before`, as an AccessKit update: the nodes that are new or differ, with the parents
    /// whose children changed, and the root, which holds `transform`. Nodes that went are left out, as AccessKit
    /// asks.
    pub fn accesskit_changes(&self, before: &AccessTree, transform: ak::Affine) -> ak::TreeUpdate {
        if before.root().node != self.root().node {
            return self.to_accesskit(transform);
        }
        let changes = self.changes(before);
        let root = self.root().node;
        let nodes = std::iter::once(root)
            .chain(changes.changed.iter().copied().filter(|&n| n != root))
            .filter_map(|n| self.get(n))
            .flat_map(|n| self.kit_nodes(n, transform));
        ak::TreeUpdate {
            nodes: nodes.collect(),
            tree: None,
            tree_id: ak::TreeId::ROOT,
            focus: self.kit_focus(),
        }
    }

    fn kit_focus(&self) -> ak::NodeId {
        accesskit_id(
            self.focus()
                .filter(|&n| self.get(n).is_some())
                .unwrap_or(self.root().node),
        )
    }

    /// `n`'s node, and one for each run of its text, which AccessKit has readers read a field by.
    fn kit_nodes(&self, n: &AccessNode, transform: ak::Affine) -> impl Iterator<Item = (ak::NodeId, ak::Node)> {
        let runs = n.text.iter().flat_map(|t| text::runs(n.node, t));
        std::iter::once((accesskit_id(n.node), self.kit_node(n, transform))).chain(runs)
    }

    fn kit_node(&self, n: &AccessNode, transform: ak::Affine) -> ak::Node {
        let mut k = ak::Node::new(kit_role(n.role));
        // Only nodes in the tree are named: a stale id makes some adapters drop the whole update.
        let ids = |v: &[NodeId]| -> Vec<ak::NodeId> {
            v.iter()
                .filter(|&&c| self.get(c).is_some())
                .map(|&c| accesskit_id(c))
                .collect()
        };
        k.set_children(ids(&n.children));
        if let Some(t) = &n.text {
            text::describe(&mut k, n.node, t);
        }
        if n.parent.is_none() {
            k.set_transform(transform);
        }
        if !n.name.is_empty() {
            // AccessKit reads a label's text, and a run of text's, from its value.
            if n.role == Role::StaticText || n.role == Role::Label {
                k.set_value(n.name.as_str());
            } else {
                k.set_label(n.name.as_str());
            }
        }
        if !n.description.is_empty() {
            k.set_description(n.description.as_str());
        }
        if let Some(v) = &n.value {
            k.set_value(v.as_str());
        }
        if let Some(p) = &n.placeholder {
            k.set_placeholder(p.as_str());
        }
        if let Some(r) = &n.range {
            k.set_numeric_value(r.value);
            if let Some(v) = r.min {
                k.set_min_numeric_value(v);
            }
            if let Some(v) = r.max {
                k.set_max_numeric_value(v);
            }
            if let Some(v) = r.step {
                k.set_numeric_value_step(v);
            }
        }
        if let Some(l) = n.level {
            k.set_level(l as usize);
        }
        if let Some(t) = n.checked.or(n.pressed) {
            k.set_toggled(match t {
                Toggled::False => ak::Toggled::False,
                Toggled::True => ak::Toggled::True,
                Toggled::Mixed => ak::Toggled::Mixed,
            });
        }
        if let Some(e) = n.expanded {
            k.set_expanded(e);
        }
        if let Some(s) = n.selected {
            k.set_selected(s);
        }
        let s = n.states;
        if s.contains(AccessStates::DISABLED) {
            k.set_disabled();
        }
        if s.contains(AccessStates::REQUIRED) {
            k.set_required();
        }
        if s.contains(AccessStates::INVALID) {
            k.set_invalid(ak::Invalid::True);
        }
        if s.contains(AccessStates::READ_ONLY) {
            k.set_read_only();
        }
        if s.contains(AccessStates::MULTISELECTABLE) {
            k.set_multiselectable();
        }
        if s.contains(AccessStates::MODAL) {
            k.set_modal();
        }
        if s.contains(AccessStates::BUSY) {
            k.set_busy();
        }
        if let Some(l) = n.live {
            k.set_live(match l {
                Live::Off => ak::Live::Off,
                Live::Polite => ak::Live::Polite,
                Live::Assertive => ak::Live::Assertive,
            });
        }
        if self.is_atomic(n) {
            k.set_live_atomic();
        }
        if let Some(b) = n.bounds {
            let (x, y, w, h) = (b.x as f64, b.y as f64, b.w as f64, b.h as f64);
            k.set_bounds(ak::Rect::new(x, y, x + w, y + h));
        }
        for (has, action) in [
            (super::Actions::FOCUS, ak::Action::Focus),
            (super::Actions::CLICK, ak::Action::Click),
            (super::Actions::SET_VALUE, ak::Action::SetValue),
            (super::Actions::INCREMENT, ak::Action::Increment),
            (super::Actions::DECREMENT, ak::Action::Decrement),
            (super::Actions::SCROLL_INTO_VIEW, ak::Action::ScrollIntoView),
            (super::Actions::EXPAND, ak::Action::Expand),
            (super::Actions::COLLAPSE, ak::Action::Collapse),
            (super::Actions::SELECT, ak::Action::SetTextSelection),
        ] {
            if n.actions.contains(has) {
                k.add_action(action);
            }
        }
        if let Some(l) = &n.language {
            k.set_language(l.as_ref());
        }
        if let Some(d) = &n.role_description {
            k.set_role_description(d.as_str());
        }
        if let Some(d) = &n.key_shortcuts {
            k.set_keyboard_shortcut(d.as_str());
        }
        if let Some(c) = n.current.as_deref().and_then(kit_current) {
            k.set_aria_current(c);
        }
        if let Some(p) = n.has_popup.as_deref().and_then(kit_popup) {
            k.set_has_popup(p);
        }
        match n.orientation.as_deref() {
            Some("horizontal") => k.set_orientation(ak::Orientation::Horizontal),
            Some("vertical") => k.set_orientation(ak::Orientation::Vertical),
            _ => {}
        }
        if let Some((at, of)) = n.position {
            k.set_position_in_set(at as usize);
            k.set_size_of_set(of as usize);
        }
        match n.table {
            // AccessKit counts from 0.
            Some(TablePlace::Table { rows, columns }) => {
                if let Some(r) = rows {
                    k.set_row_count(r as usize);
                }
                if let Some(c) = columns {
                    k.set_column_count(c as usize);
                }
            }
            Some(TablePlace::Row { row }) => k.set_row_index(row.saturating_sub(1) as usize),
            Some(TablePlace::Cell {
                row,
                column,
                rows,
                columns,
            }) => {
                k.set_row_index(row.saturating_sub(1) as usize);
                k.set_column_index(column.saturating_sub(1) as usize);
                k.set_row_span(rows as usize);
                k.set_column_span(columns as usize);
            }
            None => {}
        }
        if !n.controls.is_empty() {
            k.set_controls(ids(&n.controls));
        }
        if let Some(a) = n.active_descendant.filter(|&a| self.get(a).is_some()) {
            k.set_active_descendant(accesskit_id(a));
        }
        k
    }
}

impl Document {
    /// Runs an action a screen reader or other assistive tool asked for, as [`Document::access_action`] does.
    /// Requests for nodes that aren't on the page any more, and actions Ruin's tree doesn't offer, are
    /// [`KeyOutcome::Ignored`].
    pub fn accesskit_action(&mut self, user: User, request: &ak::ActionRequest) -> KeyOutcome {
        let Some(node) = from_accesskit_id(request.target_node).filter(|&n| self.tree.get(n).is_some()) else {
            return KeyOutcome::Ignored;
        };
        if let (ak::Action::SetTextSelection, Some(ak::ActionData::SetTextSelection(to))) =
            (request.action, &request.data)
        {
            let to = self.access_text(node, user).and_then(|t| text::place(node, &t, to));
            return to.map_or(KeyOutcome::Ignored, |to| {
                self.access_action(user, node, AccessAction::Select(to))
            });
        }
        let number;
        let action = match (request.action, &request.data) {
            (ak::Action::Focus, _) => AccessAction::Focus,
            (ak::Action::Click, _) => AccessAction::Click,
            (ak::Action::SetValue, Some(ak::ActionData::Value(v))) => AccessAction::SetValue(v),
            (ak::Action::SetValue, Some(ak::ActionData::NumericValue(v))) => {
                number = v.to_string();
                AccessAction::SetValue(&number)
            }
            (ak::Action::Increment, _) => AccessAction::Increment,
            (ak::Action::Decrement, _) => AccessAction::Decrement,
            (ak::Action::ScrollIntoView, _) => AccessAction::ScrollIntoView,
            (ak::Action::Expand, _) => AccessAction::Expand,
            (ak::Action::Collapse, _) => AccessAction::Collapse,
            _ => return KeyOutcome::Ignored,
        };
        self.access_action(user, node, action)
    }
}

fn kit_current(v: &str) -> Option<ak::AriaCurrent> {
    Some(match v {
        "page" => ak::AriaCurrent::Page,
        "step" => ak::AriaCurrent::Step,
        "location" => ak::AriaCurrent::Location,
        "date" => ak::AriaCurrent::Date,
        "time" => ak::AriaCurrent::Time,
        "false" => return None,
        _ => ak::AriaCurrent::True,
    })
}

fn kit_popup(v: &str) -> Option<ak::HasPopup> {
    Some(match v {
        "listbox" => ak::HasPopup::Listbox,
        "tree" => ak::HasPopup::Tree,
        "grid" => ak::HasPopup::Grid,
        "dialog" => ak::HasPopup::Dialog,
        "false" => return None,
        _ => ak::HasPopup::Menu,
    })
}

/// The AccessKit role for a Ruin role. The names are mostly the same; the rest are the role AccessKit gives the
/// same ARIA role.
pub fn kit_role(role: Role) -> ak::Role {
    use ak::Role as K;
    match role {
        Role::Document => K::Document,
        Role::Generic => K::GenericContainer,
        Role::StaticText | Role::Label => K::Label,
        Role::Paragraph => K::Paragraph,
        Role::Heading => K::Heading,
        Role::Link => K::Link,
        Role::Button => K::Button,
        Role::CheckBox => K::CheckBox,
        Role::Switch => K::Switch,
        Role::RadioButton => K::RadioButton,
        Role::RadioGroup => K::RadioGroup,
        Role::Slider => K::Slider,
        Role::SpinButton => K::SpinButton,
        Role::TextInput => K::TextInput,
        Role::MultilineTextInput => K::MultilineTextInput,
        Role::SearchInput => K::SearchInput,
        Role::PasswordInput => K::PasswordInput,
        Role::EmailInput => K::EmailInput,
        Role::UrlInput => K::UrlInput,
        Role::PhoneNumberInput => K::PhoneNumberInput,
        Role::ComboBox => K::ComboBox,
        Role::ListBox => K::ListBox,
        Role::ListBoxOption => K::ListBoxOption,
        Role::Image => K::Image,
        Role::List => K::List,
        Role::ListItem => K::ListItem,
        Role::Table => K::Table,
        Role::Row => K::Row,
        Role::Cell => K::Cell,
        Role::ColumnHeader => K::ColumnHeader,
        Role::RowHeader => K::RowHeader,
        Role::Grid => K::Grid,
        Role::GridCell => K::GridCell,
        Role::Dialog => K::Dialog,
        Role::AlertDialog => K::AlertDialog,
        Role::Alert => K::Alert,
        Role::Status => K::Status,
        Role::Log => K::Log,
        Role::Marquee => K::Marquee,
        Role::Timer => K::Timer,
        Role::Tooltip => K::Tooltip,
        Role::Navigation => K::Navigation,
        Role::Main => K::Main,
        Role::Banner => K::Banner,
        Role::ContentInfo => K::ContentInfo,
        Role::Complementary => K::Complementary,
        Role::Region => K::Region,
        Role::Form => K::Form,
        Role::Search => K::Search,
        Role::Article => K::Article,
        Role::Group => K::Group,
        // ARIA's separator is Chromium's, and AccessKit's, splitter.
        Role::Separator => K::Splitter,
        Role::ProgressBar => K::ProgressIndicator,
        Role::Meter => K::Meter,
        Role::Scrollbar => K::ScrollBar,
        Role::Tab => K::Tab,
        Role::TabList => K::TabList,
        Role::TabPanel => K::TabPanel,
        Role::Menu => K::Menu,
        Role::MenuBar => K::MenuBar,
        Role::MenuItem => K::MenuItem,
        Role::MenuItemCheckBox => K::MenuItemCheckBox,
        Role::MenuItemRadio => K::MenuItemRadio,
        Role::Toolbar => K::Toolbar,
        Role::Tree => K::Tree,
        Role::TreeItem => K::TreeItem,
        Role::TreeGrid => K::TreeGrid,
        Role::Figure => K::Figure,
        Role::Canvas => K::Canvas,
        Role::Code => K::Code,
        Role::Blockquote => K::Blockquote,
        Role::Emphasis => K::Emphasis,
        Role::Strong => K::Strong,
        Role::Note => K::Note,
        Role::Term => K::Term,
        Role::Definition => K::Definition,
        Role::Feed => K::Feed,
        Role::Math => K::Math,
        Role::Application => K::Application,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Viewport;

    fn doc(html: &str) -> Document {
        let mut d = Document::from_html("t.html", html);
        d.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        d
    }

    #[test]
    fn the_tree_becomes_accesskit_nodes() {
        let d = doc(r#"<title>Settings</title><body><h2>Sound</h2>
            <label for="v">Volume</label><input type="range" id="v" min="0" max="10" value="4">
            <input type="checkbox" id="m" aria-label="Mute" checked><button>Save</button></body>"#);
        let tree = d.access_tree(User::FIRST);
        let update = tree.to_accesskit(ak::Affine::scale(2.0));
        assert_eq!(update.tree.as_ref().unwrap().root, accesskit_id(tree.root().node));
        assert_eq!(update.nodes.len(), tree.len());
        let node = |role: ak::Role| update.nodes.iter().map(|(_, n)| n).find(|n| n.role() == role).unwrap();
        assert_eq!(node(ak::Role::Document).label(), Some("Settings"));
        assert_eq!(node(ak::Role::Document).transform(), Some(&ak::Affine::scale(2.0)));
        assert_eq!(node(ak::Role::Heading).level(), Some(2));
        let slider = node(ak::Role::Slider);
        assert_eq!(
            (slider.label(), slider.numeric_value(), slider.max_numeric_value()),
            (Some("Volume"), Some(4.0), Some(10.0))
        );
        assert!(slider.supports_action(ak::Action::Increment));
        assert_eq!(node(ak::Role::CheckBox).toggled(), Some(ak::Toggled::True));
        let button = node(ak::Role::Button);
        assert!(button.supports_action(ak::Action::Click) && button.bounds().is_some());
        // Every child named is a node in the update.
        let ids: Vec<_> = update.nodes.iter().map(|(id, _)| *id).collect();
        assert!(
            update
                .nodes
                .iter()
                .all(|(_, n)| n.children().iter().all(|c| ids.contains(c)))
        );
    }

    #[test]
    fn changes_and_actions_go_both_ways() {
        let mut d = doc(r#"<body><input type="checkbox" id="m" aria-label="Mute"><button>Save</button></body>"#);
        let before = d.access_tree(User::FIRST);
        let m = d.element_by_id("m").unwrap();
        let click = ak::ActionRequest {
            action: ak::Action::Click,
            target_tree: ak::TreeId::ROOT,
            target_node: accesskit_id(m),
            data: None,
        };
        assert_ne!(d.accesskit_action(User::FIRST, &click), KeyOutcome::Ignored);
        d.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        let after = d.access_tree(User::FIRST);
        let update = after.accesskit_changes(&before, ak::Affine::IDENTITY);
        assert!(update.tree.is_none());
        let (_, n) = update
            .nodes
            .iter()
            .find(|(id, _)| *id == accesskit_id(m))
            .expect("the checkbox changed");
        assert_eq!(n.toggled(), Some(ak::Toggled::True));
        // A node that's gone is ignored, not a panic.
        let gone = ak::ActionRequest {
            target_node: ak::NodeId(u64::MAX),
            ..click
        };
        assert_eq!(d.accesskit_action(User::FIRST, &gone), KeyOutcome::Ignored);
    }

    #[test]
    fn a_fields_text_is_runs_with_the_caret_in_them() {
        let long = "word ".repeat(60);
        let mut d = doc(&format!(
            "<style>input {{ font-size: 16px }}</style><body><input id=a value='Hi you'><input id=b value='{long}'></body>"
        ));
        let u = User::FIRST;
        let (a, b) = (d.element_by_id("a").unwrap(), d.element_by_id("b").unwrap());
        let field = |d: &Document, id| {
            let nodes = d.access_tree(u).to_accesskit(ak::Affine::IDENTITY).nodes;
            let of = |id: ak::NodeId| nodes.iter().find(|(n, _)| *n == id).unwrap().1.clone();
            let field = of(accesskit_id(id));
            let runs: Vec<_> = field.children().iter().map(|&r| (r, of(r))).collect();
            (field, runs)
        };
        let (kit, runs) = field(&d, a);
        assert!(kit.supports_action(ak::Action::SetTextSelection));
        assert_eq!(kit.text_selection(), None);
        let [(first, run)] = &runs[..] else {
            panic!("a line is a run")
        };
        assert_eq!((run.role(), run.value()), (ak::Role::TextRun, Some("Hi you")));
        assert_eq!(
            (run.character_lengths(), run.word_starts()),
            (&[1_u8; 6][..], &[0_u8, 3][..])
        );
        assert_eq!(run.character_positions().unwrap().len(), 6);
        assert!(run.bounds().unwrap().x1 > run.bounds().unwrap().x0);

        // A long line's runs are linked, and a place in the second counts from its start.
        let (_, runs) = field(&d, b);
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].1.next_on_line(), Some(runs[1].0));
        assert_eq!(runs[1].1.previous_on_line(), Some(runs[0].0));
        assert_ne!(runs[0].0, *first);
        let place = |node, character_index| ak::TextPosition { node, character_index };
        let to = ak::TextSelection {
            anchor: place(runs[0].0, 5),
            focus: place(runs[1].0, 10),
        };
        let request = ak::ActionRequest {
            action: ak::Action::SetTextSelection,
            target_tree: ak::TreeId::ROOT,
            target_node: accesskit_id(b),
            data: Some(ak::ActionData::SetTextSelection(to)),
        };
        assert_eq!(d.accesskit_action(u, &request), KeyOutcome::Caret(b));
        assert_eq!(field(&d, b).0.text_selection(), Some(&to));
        assert_eq!(d.selected_text(u).map(|s| s.len()), Some(205));

        // A place in another field's text isn't in this one's.
        let request = ak::ActionRequest {
            target_node: accesskit_id(a),
            ..request
        };
        assert_eq!(d.accesskit_action(u, &request), KeyOutcome::Ignored);
    }
}
