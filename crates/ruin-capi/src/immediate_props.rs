//! Property grids for C immediate-mode hosts: beyond `ruin_ui_props`, `ruin_ui_prop` and `ruin_ui_prop_group`, a grid
//! whose divider and search the host keeps, and rows with defaults, checkboxes and rows of their own.

use crate::ffi::{Fail, RUIN_ERROR_STATE, RuinStatus, RuinStr, handle};
use crate::immediate::{RuinBuild, RuinUi, RuinUiResponse, invoke, require_build, with_ui};
use crate::immediate_widgets::string;
use crate::strings::RuinString;
use ruin::im::{Prop, PropsView};
use std::ffi::c_void;

/// How a property grid is shown, for the host to keep and save. All zeroes shows every row, with the theme's divider.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinPropsView {
    /// The names' share of the grid's width, 0 to 1: the divider every row follows. 0 until it's dragged, for the
    /// theme's.
    pub split: f32,
    /// Shows only the rows changed from their default.
    pub modified_only: bool,
    /// Shows only the rows with this in their name, in any case; null for every row. ruin_ui_props_bar edits it.
    #[cfg_attr(abi, inout, optional)]
    pub filter: *mut RuinString,
}

impl RuinPropsView {
    unsafe fn read(&self) -> Result<PropsView, Fail> {
        if !self.split.is_finite() || !(0.0..=1.0).contains(&self.split) {
            return Err(Fail::range("a property grid's split must be 0 to 1"));
        }
        let mut view = PropsView {
            split: Some(self.split).filter(|&s| s > 0.0),
            modified_only: self.modified_only,
            ..PropsView::default()
        };
        if !self.filter.is_null() {
            // SAFETY: the caller promises a live string or null.
            view.filter.clone_from(&unsafe { handle(self.filter) }?.value);
        }
        Ok(view)
    }
}

/// A property grid's row: its name, and what else it shows. Zero the rest for a plain row.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinProp {
    pub name: RuinStr,
    /// Shown once the pointer has rested on the name; empty for none.
    pub tip: RuinStr,
    /// Null, or a value the row's name is a checkbox for: what edits the property takes input only while it's true.
    #[cfg_attr(abi, inout, optional)]
    pub when: *mut bool,
    /// The property has a default, and `modified` says it isn't at it: an arrow at the row's end asks to put it back.
    pub has_default: bool,
    pub modified: bool,
    /// What edits it takes no input.
    pub disabled: bool,
    /// Several objects with different values are being edited: the row says so rather than show one of them.
    pub mixed: bool,
}

impl RuinProp {
    /// # Safety
    /// The strings are readable, and `when` is null or exclusively writable, while the result is used.
    unsafe fn read<'a>(this: *const RuinProp) -> Result<Prop<'a>, Fail> {
        // SAFETY: the caller promises a readable record, strings and value.
        unsafe {
            let p = this.as_ref().ok_or_else(|| Fail::null("prop"))?;
            let mut prop = Prop::new(string(p.name)?).enabled(!p.disabled).mixed(p.mixed);
            if p.tip.len > 0 && !p.tip.ptr.is_null() {
                prop = prop.tip(string(p.tip)?);
            }
            if p.has_default {
                prop = prop.modified(p.modified);
            }
            if let Some(when) = p.when.as_mut() {
                prop = prop.when(when);
            }
            Ok(prop)
        }
    }
}

/// ruin_ui_props, shown as `view` says: the host keeps where the divider is, which is written there as it's dragged,
/// and what the rows are searched for.
///
/// # Safety
/// `ui` is the current callback's builder; `view` is exclusively writable for the call and its filter null or a live
/// string the callback doesn't use. The callback follows RuinBuild's rules. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(view))]
pub unsafe extern "C" fn ruin_ui_props_view(
    ui: *mut RuinUi,
    view: *mut RuinPropsView,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder, a writable view and a callback as described.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            require_build(build)?;
            let to = view.as_ref().ok_or_else(|| Fail::null("view"))?;
            let mut shown = to.read()?;
            ui.props_with(&mut shown, |child| invoke(child, build, data, error));
            (*view).split = shown.split.unwrap_or(0.0);
            Ok(error.get())
        })
    }
}

/// A bar to put over a ruin_ui_props_view: a box that searches its rows by name, and a button that leaves only those
/// changed from their default. `changed` is set when either did something. Fails when the view has no filter.
///
/// # Safety
/// `ui` is the current callback's builder; `view` is exclusively writable for the call and its filter a live string.
/// No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(view))]
pub unsafe extern "C" fn ruin_ui_props_bar(ui: *mut RuinUi, view: *mut RuinPropsView) -> RuinUiResponse {
    // SAFETY: the caller supplies the scoped builder and a writable view with a live string.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, _error| {
            let to = view.as_mut().ok_or_else(|| Fail::null("view"))?;
            let filter = handle(to.filter)?;
            let mut shown = to.read()?;
            let r = ui.props_bar(&mut shown);
            to.modified_only = shown.modified_only;
            if filter.value != shown.filter {
                filter.value = shown.filter;
            }
            Ok(r.into())
        })
    }
}

/// A property grid's row with what `prop` says of it; `build` builds what edits it. `reset` (which may be null) is set
/// to whether its arrow, or its menu, asked to put the property back to its default, for the host to do.
///
/// # Safety
/// `ui` is the current callback's builder; `prop` is readable, its strings readable for their lengths and its `when`
/// null or writable; `reset` is null or writable. The callback follows RuinBuild's rules. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(reset))]
pub unsafe extern "C" fn ruin_ui_prop_row(
    ui: *mut RuinUi,
    prop: *const RuinProp,
    build: RuinBuild,
    data: *mut c_void,
    reset: *mut bool,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            require_build(build)?;
            let r = ui.prop_row(RuinProp::read(prop)?, |child| invoke(child, build, data, error));
            if let Some(to) = reset.as_mut() {
                *to = r.reset;
            }
            Ok(error.get())
        })
    }
}

/// A row with rows of its own: `value` builds what's beside its name, and `rows` the rows under it, called while its
/// arrow has it open. `reset` is as ruin_ui_prop_row's. Closed at first, unless ruin_ui_default_open comes before it.
///
/// # Safety
/// As ruin_ui_prop_row; both callbacks are given `data`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(reset))]
pub unsafe extern "C" fn ruin_ui_prop_node(
    ui: *mut RuinUi,
    prop: *const RuinProp,
    value: RuinBuild,
    rows: RuinBuild,
    data: *mut c_void,
    reset: *mut bool,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable/writable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            require_build(value)?;
            require_build(rows)?;
            let (r, _) = ui.prop_node(
                RuinProp::read(prop)?,
                &mut (),
                |child, ()| invoke(child, value, data, error),
                |child, ()| invoke(child, rows, data, error),
            );
            if let Some(to) = reset.as_mut() {
                *to = r.reset;
            }
            Ok(error.get())
        })
    }
}

/// A property grid's row with no name, as wide as the grid: a row of buttons, a curve, a note.
///
/// # Safety
/// `ui` is the current callback's builder. The callback follows RuinBuild's rules. No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_prop_wide(ui: *mut RuinUi, build: RuinBuild, data: *mut c_void) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and a callback as described.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            require_build(build)?;
            ui.prop_wide(|child| invoke(child, build, data, error));
            Ok(error.get())
        })
    }
}

/// ruin_ui_prop_group, closed at first: for what's seldom changed.
///
/// # Safety
/// `ui` is the current callback's builder and `label` readable for its length. The callback follows RuinBuild's rules.
/// No pointers are retained.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_prop_group_closed(
    ui: *mut RuinUi,
    label: RuinStr,
    build: RuinBuild,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable arguments described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            require_build(build)?;
            ui.prop_group_closed(string(label)?, |child| invoke(child, build, data, error));
            Ok(error.get())
        })
    }
}
