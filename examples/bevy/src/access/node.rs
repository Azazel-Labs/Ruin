//! A page's node as the AccessKit that Bevy has takes it: what `ruin::AccessTree::to_accesskit` does for the newer one that
//! Ruin's own window has.

use accesskit as ak;
use ruin::{AccessNode, AccessStates, AccessTree, Actions, Live, NodeId, Role, TablePlace, Toggled};

/// `n` of `tree` as Bevy's AccessKit has it, but for what's in it. `transform` takes the page to the window, and `ids`
/// gives the other nodes' ids there.
pub(super) fn node(
    tree: &AccessTree,
    n: &AccessNode,
    transform: ak::Affine,
    id: impl Fn(NodeId) -> Option<ak::NodeId>,
) -> ak::Node {
    let atomic = std::iter::successors(Some(n), |n| tree.get(n.parent?))
        .find_map(|n| n.atomic)
        .unwrap_or(false);
    let mut k = ak::Node::new(role(n.role));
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
    if let Some(l) = n.live.and_then(live) {
        k.set_live(l);
    }
    if atomic {
        k.set_live_atomic();
    }
    if let Some(b) = n.bounds {
        let (x, y, w, h) = (b.x as f64, b.y as f64, b.w as f64, b.h as f64);
        k.set_bounds(ak::Rect::new(x, y, x + w, y + h));
    }
    for (has, action) in [
        (Actions::FOCUS, ak::Action::Focus),
        (Actions::CLICK, ak::Action::Click),
        (Actions::SET_VALUE, ak::Action::SetValue),
        (Actions::INCREMENT, ak::Action::Increment),
        (Actions::DECREMENT, ak::Action::Decrement),
        (Actions::SCROLL_INTO_VIEW, ak::Action::ScrollIntoView),
        (Actions::EXPAND, ak::Action::Expand),
        (Actions::COLLAPSE, ak::Action::Collapse),
        (Actions::SELECT, ak::Action::SetTextSelection),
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
    if let Some(c) = n.current.as_deref().and_then(current) {
        k.set_aria_current(c);
    }
    if let Some(p) = n.has_popup.as_deref().and_then(popup) {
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
        k.set_controls(n.controls.iter().filter_map(|&c| id(c)).collect::<Vec<_>>());
    }
    if let Some(a) = n.active_descendant.and_then(id) {
        k.set_active_descendant(a);
    }
    k
}

fn current(v: &str) -> Option<ak::AriaCurrent> {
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

fn popup(v: &str) -> Option<ak::HasPopup> {
    Some(match v {
        "listbox" => ak::HasPopup::Listbox,
        "tree" => ak::HasPopup::Tree,
        "grid" => ak::HasPopup::Grid,
        "dialog" => ak::HasPopup::Dialog,
        "false" => return None,
        _ => ak::HasPopup::Menu,
    })
}

/// The AccessKit role for a Ruin role.
fn role(role: Role) -> ak::Role {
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
        _ => K::Unknown,
    }
}

/// How AccessKit says `l`: always something, which a test checks, as Ruin may have more ways later.
fn live(l: Live) -> Option<ak::Live> {
    Some(match l {
        Live::Off => ak::Live::Off,
        Live::Polite => ak::Live::Polite,
        Live::Assertive => ak::Live::Assertive,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_live_setting_is_one_of_accesskits() {
        let missing: Vec<_> = Live::ALL.iter().filter(|&&l| live(l).is_none()).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
