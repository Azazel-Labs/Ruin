//! `appearance`: who draws an element. `host(<name>)` is Ruin's own: the app does, in a look it knows by name.

use super::*;

/// Values CSS defines to mean `auto`, for pages that name the control they style.
const AUTO: [&str; 13] = [
    "auto",
    "button",
    "checkbox",
    "listbox",
    "menulist",
    "menulist-button",
    "meter",
    "progress-bar",
    "push-button",
    "radio",
    "searchfield",
    "textarea",
    "textfield",
];

/// The look of `appearance`'s value: `None` for `auto`, which Ruin draws.
pub(super) fn parse(i: &mut Input<'_, '_>) -> Result<Option<Arc<str>>, Option<DeclError>> {
    if matches!(i.peek(), Some(Tok::Function(f)) if crate::style::token::name_eq(f, "host")) {
        i.pos += 1;
        let mut args = i.args().ok_or(None)?;
        let name = match args.ident() {
            Some(s) if !is_wide_keyword(s) && !crate::style::token::name_eq(s, "none") => {
                Arc::from(crate::style::token::name_value(s))
            }
            _ => {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "`host()` takes the name of a look the app draws, such as `host(brass-lever)`",
                }));
            }
        };
        return if args.at_end() && i.at_end() {
            Ok(Some(name))
        } else {
            Err(None)
        };
    }
    let word = lowercase(i.ident().ok_or(None)?);
    if !i.at_end() {
        return Err(None);
    }
    match word.as_str() {
        "none" => Err(Some(DeclError::UnsupportedValue {
            reason: "Ruin's controls are drawn from ordinary rules: set their background, border and padding, and \
                     style a checkbox's or a slider's parts, in place of taking its look away",
        })),
        w if AUTO.contains(&w) => Ok(None),
        _ => Err(None),
    }
}
