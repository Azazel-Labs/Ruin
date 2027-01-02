//! The page for screen readers, through Godot's own support for them (4.5 and newer): an accessibility element under the
//! control's for each thing on the page. Godot hands them to the platform's screen reader through AccessKit.
//!
//! Godot takes changes only while it asks a node for them (`NOTIFICATION_ACCESSIBILITY_UPDATE`), and lets go of elements
//! only while it doesn't. So [`Access::follow`], each frame, finds what changed and frees what's gone, and
//! [`Access::update`] writes the rest when Godot asks. This crate is built against 4.4's API, which has none of it: it's
//! called by name.

use std::collections::{HashMap, HashSet};

use godot::classes::DisplayServer;
use godot::prelude::*;
use ruin::{AccessAction, AccessNode, AccessRevision, AccessStates, AccessTree, Actions, Document, Live, NodeId, Role};
use ruin::{TablePlace, Toggled, User};

/// `Node.NOTIFICATION_ACCESSIBILITY_UPDATE`.
pub const UPDATE: i32 = 3000;
/// `Node.NOTIFICATION_ACCESSIBILITY_INVALIDATE`: the elements have gone.
pub const INVALIDATE: i32 = 3001;

/// `DisplayServer.AccessibilityAction`'s numbers for the actions a page takes, and what each of them does.
const ACTIONS: [(Actions, i64); 8] = [
    (Actions::CLICK, 0),
    (Actions::FOCUS, 1),
    (Actions::COLLAPSE, 3),
    (Actions::EXPAND, 4),
    (Actions::DECREMENT, 5),
    (Actions::INCREMENT, 6),
    (Actions::SCROLL_INTO_VIEW, 17),
    (Actions::SET_VALUE, 20),
];

#[derive(Default)]
pub struct Access {
    /// The page's tree as of the last frame that changed it.
    seen: Option<(AccessTree, AccessRevision)>,
    elements: HashMap<NodeId, Rid>,
    /// The nodes whose element isn't as the tree says: new or changed since Godot last asked.
    stale: HashSet<NodeId>,
}

impl Access {
    /// Finds what changed on the page. Returns whether Godot is to ask for it (`queue_accessibility_update`).
    pub fn follow(&mut self, doc: &Document) -> bool {
        let revision = doc.access_revision();
        if self.seen.as_ref().is_some_and(|(_, at)| *at == revision) {
            return false;
        }
        let tree = doc.access_tree(User::FIRST);
        let before = match self.seen.take() {
            Some((before, at)) if at.same_document(revision) => before,
            // Another page's nodes have the same ids, and are none of the same things.
            _ => {
                self.clear();
                self.stale.extend(tree.iter().map(|n| n.node));
                self.seen = Some((tree, revision));
                return true;
            }
        };
        let changes = tree.changes(&before);
        for &node in &changes.changed {
            self.stale.insert(node);
            // Elements stay in the order they're made in: where the order changed, they're made again.
            if let (Some(was), Some(is)) = (before.get(node), tree.get(node))
                && was.children != is.children
            {
                for &child in &was.children {
                    self.free(&before, child);
                }
            }
        }
        for &node in &changes.removed {
            self.free(&before, node);
            self.stale.remove(&node);
        }
        self.seen = Some((tree, revision));
        !changes.is_empty()
    }

    /// Writes what changed into Godot's elements, under the control's own, `root`, when Godot asks for it.
    /// `host` is the element of the control with the keyboard, and `scale` the control's units per CSS pixel. An action
    /// calls `act` with Godot's value for it, the node and the action's number.
    pub fn update(&mut self, root: Rid, host: Rid, scale: f32, act: &Callable) {
        let Some((tree, _)) = &self.seen else { return };
        let mut server = DisplayServer::singleton();
        let mut set = |what: &str, args: &[Variant]| server.call(&format!("accessibility_{what}"), args);
        for n in tree.iter() {
            let role = role(n.role);
            let is_root = n.parent.is_none();
            let element = match self.elements.get(&n.node) {
                Some(&element) => element,
                // The page is the control: only what's in it has elements of its own.
                None if is_root => root,
                None => {
                    let Some(&up) = n.parent.and_then(|p| self.elements.get(&p)) else {
                        continue;
                    };
                    let made = set(
                        "create_sub_element",
                        &[up.to_variant(), role.to_variant(), (-1).to_variant()],
                    );
                    self.stale.insert(n.node);
                    made.to()
                }
            };
            self.elements.insert(n.node, element);
            // Godot starts an element that changes from nothing, so it's all written again.
            if is_root {
                if !n.name.is_empty() {
                    set("update_set_name", &[element.to_variant(), n.name.to_variant()]);
                }
            } else if self.stale.contains(&n.node) {
                write(&mut set, element, n, role, scale, act);
            }
        }
        self.stale.clear();
        // Godot has the focus on the control: the page's is on what's active in it, and an open list's on an option.
        let active = |n| tree.get(n).and_then(|n| n.active_descendant);
        let focus = tree
            .focus()
            .map(|f| active(f).filter(|a| tree.get(*a).is_some()).unwrap_or(f));
        if let Some(&element) = focus.and_then(|n| self.elements.get(&n))
            && element != host
        {
            set(
                "update_set_active_descendant",
                &[host.to_variant(), element.to_variant()],
            );
        }
    }

    /// Lets go of Godot's elements: the page is made again from nothing when Godot next asks.
    pub fn clear(&mut self) {
        if let Some((tree, _)) = self.seen.take() {
            for &child in &tree.root().children {
                self.free(&tree, child);
            }
        }
        self.forget();
    }

    /// Godot has let go of the elements itself.
    pub fn forget(&mut self) {
        *self = Access::default();
    }

    /// Frees `node`'s element, and with it those in it, as `tree` had them.
    fn free(&mut self, tree: &AccessTree, node: NodeId) {
        let Some(element) = self.elements.remove(&node) else {
            return;
        };
        DisplayServer::singleton().call("accessibility_free_element", &[element.to_variant()]);
        let mut gone: Vec<NodeId> = tree.get(node).map_or_else(Vec::new, |n| n.children.clone());
        while let Some(node) = gone.pop() {
            self.elements.remove(&node);
            gone.extend(tree.get(node).into_iter().flat_map(|n| &n.children));
        }
    }
}

/// What Godot's action `number` asks for, with the value it gives.
pub fn action(number: i64, value: &str) -> Option<AccessAction<'_>> {
    let (which, _) = ACTIONS.into_iter().find(|&(_, n)| n == number)?;
    Some(match which {
        Actions::CLICK => AccessAction::Click,
        Actions::FOCUS => AccessAction::Focus,
        Actions::COLLAPSE => AccessAction::Collapse,
        Actions::EXPAND => AccessAction::Expand,
        Actions::DECREMENT => AccessAction::Decrement,
        Actions::INCREMENT => AccessAction::Increment,
        Actions::SCROLL_INTO_VIEW => AccessAction::ScrollIntoView,
        _ => AccessAction::SetValue(value),
    })
}

/// Writes all that Godot takes of `n` into its element.
fn write(
    set: &mut impl FnMut(&str, &[Variant]) -> Variant,
    element: Rid,
    n: &AccessNode,
    role: i64,
    scale: f32,
    act: &Callable,
) {
    let mut put = |what: &str, value: Variant| {
        set(&format!("update_{what}"), &[element.to_variant(), value]);
    };
    put("set_role", role.to_variant());
    if matches!(n.role, Role::StaticText | Role::Label) {
        // As Godot's own Label: AccessKit has a text's words as its value.
        put("set_value", n.name.to_variant());
    } else {
        put("set_name", n.name.to_variant());
        put("set_value", n.value.as_deref().unwrap_or("").to_variant());
    }
    if n.role == Role::ComboBox {
        // `DisplayServer.POPUP_LIST`. A button's value isn't read: what's chosen is said after its name.
        put("set_popup_type", 1.to_variant());
        put("set_extra_info", n.value.as_deref().unwrap_or("").to_variant());
    }
    // What Godot has no role for is said in words. Not on Linux: there AccessKit gives such a thing no role at all, and
    // its answer to what it's called in words is under a name (`GetLocalizedRoleName`) that readers don't ask by.
    let said = n.role_description.clone().or_else(|| match (n.role, n.level) {
        _ if cfg!(target_os = "linux") => None,
        (Role::Heading, Some(level)) => Some(format!("heading {level}")),
        (r, _) if role == PANEL && r != Role::Group && r != Role::Generic => Some(r.name().to_string()),
        _ => None,
    });
    for (what, text) in [
        ("set_description", Some(&n.description).filter(|d| !d.is_empty())),
        ("set_role_description", said.as_ref()),
        ("set_placeholder", n.placeholder.as_ref()),
        ("set_shortcut", n.key_shortcuts.as_ref()),
    ] {
        if let Some(text) = text {
            put(what, text.to_variant());
        }
    }
    if let Some(language) = &n.language {
        put("set_language", (&**language).to_variant());
    }
    if let Some(b) = n.bounds {
        put(
            "set_bounds",
            Rect2::new(Vector2::new(b.x, b.y) * scale, Vector2::new(b.w, b.h) * scale).to_variant(),
        );
    }
    if let Some(on) = n.checked.or(n.pressed) {
        // Godot has no value between the two.
        put("set_checked", (on == Toggled::True).to_variant());
    }
    if let Some(on) = n.selected {
        put("set_list_item_selected", on.to_variant());
    }
    if let Some(on) = n.expanded {
        put("set_list_item_expanded", on.to_variant());
    }
    if let Some(mode) = n.live.and_then(live) {
        put("set_live", mode.to_variant());
    }
    // Godot counts from 0.
    let from_0 = |n: u32| i64::from(n) - 1;
    match n.table {
        Some(TablePlace::Table { rows, columns }) => {
            for (what, count) in [("row", rows), ("column", columns)] {
                if let Some(count) = count {
                    set(
                        &format!("update_set_table_{what}_count"),
                        &[element.to_variant(), i64::from(count).to_variant()],
                    );
                }
            }
        }
        Some(TablePlace::Row { row }) => {
            set(
                "update_set_table_row_index",
                &[element.to_variant(), from_0(row).to_variant()],
            );
        }
        Some(TablePlace::Cell {
            row,
            column,
            rows,
            columns,
        }) => {
            for (what, r, c) in [
                ("position", from_0(row), from_0(column)),
                ("span", rows.into(), columns.into()),
            ] {
                set(
                    &format!("update_set_table_cell_{what}"),
                    &[element.to_variant(), r.to_variant(), c.to_variant()],
                );
            }
        }
        None => {}
    }
    // `DisplayServer.AccessibilityFlags`.
    for (state, flag) in [
        (AccessStates::MULTISELECTABLE, 1),
        (AccessStates::REQUIRED, 2),
        (AccessStates::BUSY, 4),
        (AccessStates::MODAL, 5),
        (AccessStates::READ_ONLY, 7),
        (AccessStates::DISABLED, 8),
    ] {
        if n.states.contains(state) {
            set(
                "update_set_flag",
                &[element.to_variant(), flag.to_variant(), true.to_variant()],
            );
        }
    }
    if let Some(r) = &n.range {
        set("update_set_num_value", &[element.to_variant(), r.value.to_variant()]);
        if let (Some(min), Some(max)) = (r.min, r.max) {
            set(
                "update_set_num_range",
                &[element.to_variant(), min.to_variant(), max.to_variant()],
            );
        }
        if let Some(step) = r.step {
            set("update_set_num_step", &[element.to_variant(), step.to_variant()]);
        }
    }
    for (can, number) in ACTIONS {
        if n.actions.contains(can) {
            let act = act.bind(&[(n.node.to_bits() as i64).to_variant(), number.to_variant()]);
            set(
                "update_add_action",
                &[element.to_variant(), number.to_variant(), act.to_variant()],
            );
        }
    }
}

/// `DisplayServer.ROLE_PANEL`, for what Godot has no role for.
const PANEL: i64 = 6;

/// The `DisplayServer.AccessibilityRole` nearest a role.
fn role(role: Role) -> i64 {
    match role {
        Role::StaticText | Role::Label => 4,
        // Left out of what's read, but for what's in it.
        Role::Paragraph | Role::Strong | Role::Emphasis | Role::Code | Role::Generic => 5,
        // Godot's own OptionButton is a button that opens a list.
        Role::Button | Role::ComboBox => 7,
        Role::Link => 8,
        Role::CheckBox => 9,
        Role::RadioButton => 10,
        Role::Switch => 11,
        Role::Scrollbar => 12,
        Role::Slider => 15,
        Role::SpinButton => 16,
        Role::ProgressBar | Role::Meter => 17,
        Role::MultilineTextInput => 19,
        r if r.is_text_input() => 18,
        Role::Table | Role::Grid | Role::TreeGrid => 21,
        Role::Cell | Role::GridCell => 22,
        Role::Row => 23,
        Role::RowHeader => 25,
        Role::ColumnHeader => 26,
        Role::Tree => 27,
        Role::TreeItem => 28,
        Role::List => 29,
        Role::ListItem => 30,
        Role::ListBox => 31,
        Role::ListBoxOption => 32,
        Role::TabList => 33,
        Role::Tab => 34,
        Role::TabPanel => 35,
        Role::MenuBar => 36,
        Role::Menu => 37,
        Role::MenuItem => 38,
        Role::MenuItemCheckBox => 39,
        Role::MenuItemRadio => 40,
        Role::Image | Role::Canvas => 41,
        Role::Dialog | Role::AlertDialog => 44,
        Role::Tooltip => 45,
        _ => PANEL,
    }
}

/// Godot's `AccessibilityLiveMode` for `l`: always one, which a test checks, as Ruin may have more ways later.
fn live(l: Live) -> Option<i64> {
    Some(match l {
        Live::Off => 0,
        Live::Polite => 1,
        Live::Assertive => 2,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_live_setting_is_one_of_godots() {
        let missing: Vec<_> = Live::ALL.iter().filter(|&&l| live(l).is_none()).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn godots_actions_are_the_pages() {
        assert_eq!(action(0, ""), Some(AccessAction::Click));
        assert_eq!(action(6, ""), Some(AccessAction::Increment));
        assert_eq!(action(20, "Ann"), Some(AccessAction::SetValue("Ann")));
        // `ACTION_BLUR`, which a page has nothing for.
        assert_eq!(action(2, ""), None);
    }

    #[test]
    fn what_godot_has_no_role_for_is_a_panel() {
        assert_eq!(role(Role::EmailInput), role(Role::TextInput));
        assert_eq!(role(Role::Heading), PANEL);
    }
}
