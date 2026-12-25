//! Shared numeric spin boxes for C immediate-mode hosts.

use crate::ffi::{Fail, RuinStr};
use crate::immediate::{RuinUi, RuinUiResponse, with_ui};
use crate::immediate_widgets::{string, value};
use ruin::im::SpinSpec;

/// A positive finite increment, inclusive bounds (infinity for unbounded), and zero to nine decimals.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinSpinSpec {
    pub step: f64,
    pub min: f64,
    pub max: f64,
    pub decimals: u32,
}

/// Default spin settings: increment one, unbounded, three decimal places.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never))]
pub extern "C" fn ruin_ui_spin_defaults() -> RuinSpinSpec {
    let spec = SpinSpec::default();
    RuinSpinSpec {
        step: spec.step(),
        min: spec.min(),
        max: spec.max(),
        decimals: u32::from(spec.decimals()),
    }
}

/// Numeric input with arrow buttons. Enter or blur commits; Escape cancels. Up/Down step once
/// (Shift: ten), PageUp/PageDown ten times. Home/End retain normal caret behavior.
/// Invalid settings or a nonfinite value fail without changing the value or building a widget.
///
/// # Safety
/// `ui` is the current callback's builder; `label` is readable UTF-8; `number` is null or aligned and
/// exclusively writable for this call. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, inout(number))]
pub unsafe extern "C" fn ruin_ui_spin(
    ui: *mut RuinUi,
    label: RuinStr,
    number: *mut f64,
    spec: RuinSpinSpec,
) -> RuinUiResponse {
    // SAFETY: the caller promises the scoped builder and readable/writable arguments above.
    unsafe {
        with_ui(ui, RuinUiResponse::default(), |ui, _error| {
            let decimals = u8::try_from(spec.decimals).map_err(|_| Fail::range("spin decimals must be 0 to 9"))?;
            let spec = SpinSpec::new(spec.step, spec.min, spec.max, decimals)
                .ok_or_else(|| Fail::range("invalid spin step, bounds, or decimal places"))?;
            let number = value(number)?;
            if !number.is_finite() {
                return Err(Fail::range("a spin value must be finite"));
            }
            Ok(ui.spin(string(label)?, number, spec).into())
        })
    }
}
