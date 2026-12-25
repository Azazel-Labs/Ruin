//! Multi-selection, virtualized tables and logs. Table callbacks build only visible cells.

#![cfg_attr(abi, values(RuinLogLevel = RUIN_LOG_*))]


use crate::ffi::{Fail, RUIN_ERROR_STATE, RUIN_OK, RuinStatus, RuinStr, run};
use crate::immediate::{RuinUi, RuinUiResponse, invoke_with, with_ui};
use crate::immediate_widgets::{finite, slice, string, strings, value};
use ruin::im::{Column, Level, Sort};
use std::ffi::c_void;

/// No selected row or sort column.
pub const RUIN_NO_SELECTION: usize = usize::MAX;

/// A table column. Its width is in CSS pixels and changes when its divider is dragged.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinColumn {
    pub name: RuinStr,
    pub width: f32,
    pub sortable: bool,
}

/// Sorting requested by a table header. The host orders its rows; the table only updates this request.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinSort {
    pub column: usize,
    pub descending: bool,
}

/// Builds one visible cell, with the same scoped-builder contract as RuinBuild.
#[cfg_attr(abi, called(during))]
pub type RuinCellBuild = Option<unsafe extern "C" fn(ui: *mut RuinUi, row: usize, column: usize, data: *mut c_void)>;

unsafe fn slice_mut<'a, T>(items: *mut T, count: usize) -> Result<&'a mut [T], Fail> {
    // SAFETY: caller promises readable and exclusively writable elements; slice validates null and size.
    unsafe {
        slice(items, count)?;
    }
    if count == 0 {
        return Ok(&mut []);
    }
    // SAFETY: count was validated above; caller supplies initialized aligned elements.
    Ok(unsafe { std::slice::from_raw_parts_mut(items, count) })
}

/// A multi-select list. `selected` has one writable bool for each item, updated by mouse and keyboard.
///
/// # Safety
/// `ui` is the current callback's builder. Items and strings are readable and selections exclusively writable
/// for count elements. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(selected), count(selected = count))]
pub unsafe extern "C" fn ruin_ui_list_box_multi(
    ui: *mut RuinUi,
    label: RuinStr,
    selected: *mut bool,
    items: *const RuinStr,
    count: usize,
) -> RuinUiResponse {
    // SAFETY: caller supplies a scoped builder, readable strings and writable selections.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, _| {
            let items = strings(items, count)?;
            Ok(ui
                .list_box_multi(string(label)?, slice_mut(selected, count)?, &items)
                .into())
        })
    }
}

/// A virtualized table. Give it a height with CSS. `selected` and `sort.column` use RUIN_NO_SELECTION for
/// none. Column widths, sort and selection are updated in place; data belongs to the host. Each visible
/// cell is built by `build`, which must not access the borrowed columns, sort or selected pointers.
///
/// # Safety
/// `ui` is scoped to the callback; columns are count readable/writable records with readable names; sort
/// and selected are exclusively writable. The callback follows RuinBuild's rules and retains no pointers.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(columns, sort, selected))]
pub unsafe extern "C" fn ruin_ui_table(
    ui: *mut RuinUi,
    id: RuinStr,
    columns: *mut RuinColumn,
    count: usize,
    sort: *mut RuinSort,
    rows: usize,
    selected: *mut usize,
    build: RuinCellBuild,
    data: *mut c_void,
) -> RuinUiResponse {
    // SAFETY: caller supplies valid exclusive buffers and a synchronous callback.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, error| {
            let build = build.ok_or_else(|| Fail::null("cell callback"))?;
            let columns = slice_mut(columns, count)?;
            let sort = value(sort)?;
            let selected = value(selected)?;
            if (sort.column != RUIN_NO_SELECTION && sort.column >= count)
                || (*selected != RUIN_NO_SELECTION && *selected >= rows)
            {
                return Err(Fail::range("table sort or selection is outside its rows/columns"));
            }
            let mut cols = Vec::with_capacity(count);
            for c in columns.iter() {
                finite(c.width)?;
                if c.width < 0.0 {
                    return Err(Fail::range("negative column width"));
                }
                cols.push(Column {
                    name: string(c.name)?.to_owned(),
                    width: c.width,
                    sortable: c.sortable,
                });
            }
            let mut sorting = Sort {
                column: (sort.column != RUIN_NO_SELECTION).then_some(sort.column),
                descending: sort.descending,
            };
            let mut selection = (*selected != RUIN_NO_SELECTION).then_some(*selected);
            let response = ui.table(
                string(id)?,
                &mut cols,
                &mut sorting,
                rows,
                &mut selection,
                |child, row, column| {
                    invoke_with(child, error, |bridge| build(bridge, row, column, data));
                },
            );
            for (out, col) in columns.iter_mut().zip(cols) {
                out.width = col.width;
            }
            sort.column = sorting.column.unwrap_or(RUIN_NO_SELECTION);
            sort.descending = sorting.descending;
            *selected = selection.unwrap_or(RUIN_NO_SELECTION);
            Ok(response.into())
        })
    }
}

/// Debug log level.
pub const RUIN_LOG_DEBUG: u32 = 0;
/// Informational log level.
pub const RUIN_LOG_INFO: u32 = 1;
/// Warning log level.
pub const RUIN_LOG_WARN: u32 = 2;
/// Error log level.
pub const RUIN_LOG_ERROR: u32 = 3;

/// One borrowed log line. Text and level are read and validated when the line is visible.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinLogLine {
    #[cfg_attr(abi, values(RuinLogLevel))]
    pub level: u32,
    pub text: RuinStr,
}

/// A virtualized log; only visible text is read. Give it a height with CSS. A log scrolled to its end follows
/// incoming lines. The host keeps the array and text alive for this call only.
///
/// # Safety
/// `ui` is the current callback's builder; lines has count readable records with readable string views.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_log(
    ui: *mut RuinUi,
    id: RuinStr,
    lines: *const RuinLogLine,
    count: usize,
) -> RuinStatus {
    // SAFETY: caller provides the scoped builder and readable log records and strings.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, error| {
            let lines = slice(lines, count)?;
            ui.log(string(id)?, lines, |line| {
                if error.get() != RUIN_OK {
                    return (Level::Info, "");
                }
                let result = run(|| {
                    let level = match line.level {
                        RUIN_LOG_DEBUG => Level::Debug,
                        RUIN_LOG_INFO => Level::Info,
                        RUIN_LOG_WARN => Level::Warn,
                        RUIN_LOG_ERROR => Level::Error,
                        _ => return Err(Fail::range("unknown log level")),
                    };
                    Ok((level, string(line.text)?))
                });
                match result {
                    Ok(line) => line,
                    Err(status) => {
                        error.set(status);
                        (Level::Info, "")
                    }
                }
            });
            Ok(error.get())
        })
    }
}
