//! Where in the app's code an immediate-mode widget was built.

use crate::ffi::{RUIN_ERROR_STATE, RUIN_OK, RuinStatus};
use crate::immediate::{RuinUi, with_ui};
use crate::site::{RuinSite, code_site};

/// Says where in the app's code the next widget of `ui` is built: `ruin_ui_site(ui, RUIN_HERE)`, or
/// `RUIN_UI_SITE(ui)`. The inspector shows it as where the widget was built.
///
/// # Safety
///
/// `ui` is the current callback's builder, and the site's strings are null or NUL-terminated and readable for
/// the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_ui_site(ui: *mut RuinUi, site: RuinSite) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable strings, as described above.
    unsafe {
        with_ui(ui, RUIN_ERROR_STATE, |ui, _error| {
            ui.site(code_site(site)?);
            Ok(RUIN_OK)
        })
    }
}
