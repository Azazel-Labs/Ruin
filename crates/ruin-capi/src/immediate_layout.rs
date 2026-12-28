//! Containers, stable IDs and styling for the C immediate-mode builder.

use crate::document::RuinNode;
use crate::ffi::{Fail, RUIN_ERROR_STATE, RUIN_OK, RuinStatus, RuinStr, finite, second, string};
use crate::immediate::{RuinBuild, RuinUi, RuinUiResponse, invoke, require_build, with_ui};
use crate::immediate_widgets::{RuinSelected, chosen, value};
use crate::input_hints::{RuinInputHints, hints_of};
use ruin::im::{Response, TreeNode, Ui};
use std::cell::Cell;
use std::ffi::c_void;

/// The live node `on` names, in the page `ui` builds.
fn node_in(ui: &mut Ui<'_>, on: RuinNode) -> Result<ruin::NodeId, Fail> {
    let node = ruin::NodeId::from_bits(on).ok_or_else(|| Fail::range("invalid node"))?;
    if ui.document().tree().get(node).is_none() {
        return Err(Fail::range("the node is stale"));
    }
    Ok(node)
}

/// Configures the next widget.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_class(ui: *mut RuinUi, classes: RuinStr) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.class(string(classes)?);
            Ok(RUIN_OK)
        })
    }
}

/// Gives the next widget declarations of the page's own, as its style attribute has them
/// (`width: 40%; color: gold`): they win over the widget's own and over the style sheets'. Given twice, both are the
/// widget's. They're gone in the first frame that doesn't give them. One that can't be read is left out.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_style(ui: *mut RuinUi, css: RuinStr) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.style(string(css)?);
            Ok(RUIN_OK)
        })
    }
}

/// Configures the next widget.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_icon(ui: *mut RuinUi, icon: RuinStr) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.icon(string(icon)?);
            Ok(RUIN_OK)
        })
    }
}

/// Gives the next text field (`ruin_ui_input_text`, `ruin_ui_input_text_multiline`, `ruin_ui_search`) the
/// keyboard `hints` say: the keys Ruin's on-screen keyboard and a system keyboard show, its Enter key,
/// capitalizing and correcting. Fails when a number in `hints` isn't one this library knows.
///
/// # Safety
/// `ui` is the current callback's builder and `hints` is readable. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_input_hints(ui: *mut RuinUi, hints: *const RuinInputHints) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable hints described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            let hints = hints.as_ref().ok_or_else(|| Fail::null("hints"))?;
            ui.input_hints(hints_of(hints)?);
            Ok(RUIN_OK)
        })
    }
}

/// Configures the next widget.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_id(ui: *mut RuinUi, id: u64) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.id(id);
            Ok(RUIN_OK)
        })
    }
}

/// Configures the next widget.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_default_open(ui: *mut RuinUi) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.default_open();
            Ok(RUIN_OK)
        })
    }
}

/// Configures the next widget.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_at(ui: *mut RuinUi, x: f32, y: f32) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            finite(x)?;
            finite(y)?;
            ui.at(x, y);
            Ok(RUIN_OK)
        })
    }
}

/// A separator between toolbar groups.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_tool_separator(ui: *mut RuinUi) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.tool_separator();
            Ok(RUIN_OK)
        })
    }
}

/// Builds a row; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_row(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.row(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a group; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_group(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.group(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds an element of the page's own, with what the callback builds in it. `tag` is its name, such as `li` or
/// `section`, not markup, and is part of which widget it is: with another, it's another widget. It has no look of
/// Ruin's: give it classes with [`ruin_ui_class`], or a style with [`ruin_ui_style`].
///
/// `clicked` is for a `button`, or an `a` with an address, wherever in it the click was: make a card that's clicked
/// a `button`, which a key or a gamepad can press too. A `tag` that isn't an element's name, or that holds nothing
/// (`br`, `hr`, `img`, `input`), fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE).
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_element(
    ui: *mut RuinUi,
    tag: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinUiResponse {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, _error| {
            require_build(build)?;
            let tag = string(tag)?;
            ruin::im::element_tag(tag).map_err(Fail::range)?;
            Ok(ui.element(tag, |child| invoke(child, build, data, _error)).0.into())
        })
    }
}

/// Builds a app; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_app(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.app(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a pane; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_pane(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.pane(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a toolbar; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_toolbar(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.toolbar(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a status bar; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_status_bar(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.status_bar(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a menu bar; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_menu_bar(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.menu_bar(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a props; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_props(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.props(|child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a grid; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_grid(
    ui: *mut RuinUi,
    columns: u16,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.grid(columns, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a scope; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_scope(ui: *mut RuinUi, id: u64, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.scope(id, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a window; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_window(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.window(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a window over the page that nothing under it can be used past, while `open` is true; the callback is called
/// only then. The focus stays in it, and goes back to where it was as it closes. Its close button and Escape set `open`
/// to false, and so may the callback, through a pointer of its own.
///
/// # Safety
/// `ui` is the current callback's builder. Strings are readable for their lengths; `open` is aligned and writable for
/// the call, and nothing but the callback writes it meanwhile. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(open))]
pub unsafe extern "C" fn ruin_ui_modal(
    ui: *mut RuinUi,
    title: RuinStr,
    open: *mut bool,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above. The flag is only
    // borrowed as a `Cell`, which the callback may write through its own pointer.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            let open = open.cast::<Cell<bool>>().as_ref().ok_or_else(|| Fail::null("open"))?;
            ui.modal_with(string(title)?, open, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a panel; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_panel(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.panel(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a collapsing; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_collapsing(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.collapsing(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a tree node; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_tree_node(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.tree_node(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a prop; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_prop(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.prop(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a prop group; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_prop_group(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.prop_group(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a tree view; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_tree_view(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.tree_view(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Builds a menu; the callback is called only when its contents are visible.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_menu(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.menu(string(label)?, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Two panes separated by a draggable splitter; fraction is updated in place.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(fraction))]
pub unsafe extern "C" fn ruin_ui_split_h(
    ui: *mut RuinUi,
    id: RuinStr,
    fraction: *mut f32,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            let fraction = value(fraction)?;
            finite(*fraction)?;
            ui.split_h(string(id)?, fraction, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// Two panes separated by a draggable splitter; fraction is updated in place.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(fraction))]
pub unsafe extern "C" fn ruin_ui_split_v(
    ui: *mut RuinUi,
    id: RuinStr,
    fraction: *mut f32,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            let fraction = value(fraction)?;
            finite(*fraction)?;
            ui.split_v(string(id)?, fraction, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}

/// A custom combo popup.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_combo_with(
    ui: *mut RuinUi,
    label: RuinStr,
    preview: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            ui.combo_with(string(label)?, string(preview)?, |child| {
                invoke(child, build, data, _error)
            });
            Ok(_error.get())
        })
    }
}

/// Whether a row of a tree can open.
pub type RuinTreeNode = u32;
/// It has rows of its own, and an arrow that opens and closes it.
pub const RUIN_TREE_NODE_BRANCH: RuinTreeNode = 0;
/// It has none, and no arrow.
pub const RUIN_TREE_NODE_LEAF: RuinTreeNode = 1;

/// A selectable tree row; children are built only while expanded.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_tree_item(
    ui: *mut RuinUi,
    label: RuinStr,
    selected: RuinSelected,
    node: RuinTreeNode,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinUiResponse {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, _error| {
            require_build(build)?;
            let node = TreeNode::when(second(node, "RuinTreeNode")?);
            Ok(ui
                .tree_item(string(label)?, chosen(selected)?, node, |child| {
                    invoke(child, build, data, _error)
                })
                .into())
        })
    }
}

/// A tooltip of `text` for widget `on`, a response's node, shown under it once the pointer has rested on it a moment.
/// Call it right after the widget, in every frame.
///
/// # Safety
/// `ui` is the current callback's builder and `text` is readable for its length. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_tooltip(ui: *mut RuinUi, on: RuinNode, text: RuinStr) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable text.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            let on = node_in(ui, on)?;
            let of = Response::of_node(ui.document(), on);
            ui.tooltip(&of, string(text)?);
            Ok(error.get())
        })
    }
}

/// A context menu attached to a node in this document.
///
/// # Safety
/// `ui` is the current callback's builder. Strings and arrays are readable for their lengths; value
/// pointers are aligned and exclusively writable for the call. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_context_menu(
    ui: *mut RuinUi,
    on: RuinNode,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            require_build(build)?;
            let node = node_in(ui, on)?;
            ui.context_menu(node, |child| invoke(child, build, data, _error));
            Ok(_error.get())
        })
    }
}
