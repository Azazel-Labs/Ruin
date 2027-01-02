//! What's wrong with an element's name and its attributes, wherever they were written: the parser asks for a page's,
//! and a document for those that code gives it.

use super::*;

/// A warning about a name or a value, wherever it is.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub code: &'static str,
    pub message: String,
    pub help: String,
    /// Whether it's the attribute's value that's wrong, not its name.
    pub in_value: bool,
}

/// What's wrong with an element named `name`, which [`ELEMENTS`] has as `spec`.
pub(super) fn element_problem_of(name: &str, spec: Option<&ElementSpec>) -> Option<Problem> {
    let (code, message, help) = match spec {
        None if is_custom_element_name(name) => return None,
        None => {
            let typo = (!NOT_TYPOS.contains(&name))
                .then(|| suggest(name, ELEMENTS.iter().map(|e| e.name)))
                .flatten();
            let help = typo.map_or_else(
                || "it renders as an inline text run; `ruin spec` lists the elements Ruin knows".to_string(),
                |s| format!("did you mean `<{s}>`?"),
            );
            (
                "unknown-element",
                format!("`<{name}>` isn't an element Ruin knows"),
                help,
            )
        }
        Some(ElementSpec {
            status: Status::Planned(m),
            ..
        }) => (
            "planned-element",
            format!("`<{name}>` is planned for {m}"),
            "it's kept in the tree but renders nothing yet".into(),
        ),
        Some(_) => return None,
    };
    Some(Problem {
        code,
        message,
        help,
        in_value: false,
    })
}

/// What's wrong with an element named `name` (lowercase).
#[doc(hidden)]
pub fn element_problem(name: &str) -> Option<Problem> {
    element_problem_of(name, element_spec(name))
}

/// Whether the attribute name `name` is one Ruin knows (or a `data-` or `on` one).
#[doc(hidden)]
pub fn is_known_attribute(name: &str) -> bool {
    ATTRIBUTES.iter().any(|(n, _)| *n == name)
        || PLANNED_ARIA.contains(&name)
        || name.starts_with("data-")
        || name.starts_with("class:")
        || name.starts_with("style:")
        || name.starts_with("on")
}

/// Whether `name` is one Ruin knows on a `<tag>`.
#[doc(hidden)]
pub fn is_known_on(name: &str, tag: &str) -> bool {
    is_known_attribute(name) || (name == "state" && tag == "template")
}

/// The warning for an attribute named `name`, which isn't one Ruin knows, on a `<tag>`.
#[doc(hidden)]
pub fn unknown_attribute(name: &str, tag: &str) -> Problem {
    Problem {
        code: "unknown-attribute",
        message: format!("`{name}` isn't an attribute Ruin knows on `<{tag}>`"),
        help: attributes::instead(name).map_or_else(
            || {
                suggest(name, ATTRIBUTES.iter().map(|(n, _)| *n)).map_or_else(
                    || "use a `data-` attribute for your own data".to_string(),
                    |s| format!("did you mean `{s}`?"),
                )
            },
            str::to_string,
        ),
        in_value: false,
    }
}

/// The warning for an attribute named `name` that its element has already.
#[doc(hidden)]
pub fn duplicate_attribute(name: &str) -> Problem {
    Problem {
        code: "duplicate-attribute",
        message: format!("`{name}` is given twice"),
        help: "the first one counts".into(),
        in_value: false,
    }
}

/// Gives `report` what's wrong with an attribute Ruin knows, `name`, with the value `value`, on a `<tag>`.
#[doc(hidden)]
pub fn attribute_problems(name: &str, value: &str, tag: &str, mut report: impl FnMut(Problem)) {
    if tag == "pattern" || matches!(name, "patternunits" | "patterncontentunits" | "patterntransform") {
        pattern_attribute(name, value, tag, &mut report);
    }
    if name == "disabled" && tag == "fieldset" {
        report(Problem {
            code: "unsupported-attribute",
            message: "`disabled` on a `<fieldset>` doesn't disable what's in it".into(),
            help: "put `disabled` on each control".into(),
            in_value: false,
        });
    }
    if matches!(name, "method" | "formmethod") && !value.trim().eq_ignore_ascii_case("dialog") {
        report(Problem {
            code: "unsupported-attribute",
            message: format!("`{name}` does nothing in Ruin unless it's `dialog`"),
            help: attributes::SENDS_NO_FORMS.into(),
            in_value: true,
        });
    }
    if PLANNED_ARIA.contains(&name) {
        report(Problem {
            code: "planned-attribute",
            message: format!("`{name}` isn't in Ruin's accessibility tree yet"),
            help: "assistive technology reads the element without it for now".into(),
            in_value: false,
        });
    }
    if name == "role" {
        for token in value.split_ascii_whitespace() {
            if !ARIA_ROLES.iter().any(|r| r.eq_ignore_ascii_case(token)) {
                report(Problem {
                    code: "unknown-role",
                    message: format!("`{token}` isn't a role Ruin knows"),
                    help: suggest(token, ARIA_ROLES.iter().copied()).map_or_else(
                        || "use one of ARIA's roles".to_string(),
                        |s| format!("did you mean `{s}`?"),
                    ),
                    in_value: true,
                });
            }
        }
    }
    if name == "dir" && value.eq_ignore_ascii_case("auto") {
        report(Problem {
            code: "planned-attribute-value",
            message: "automatic paragraph direction (`dir=\"auto\"`) is not implemented".into(),
            help: "set `dir=\"ltr\"` or `dir=\"rtl\"` explicitly".into(),
            in_value: true,
        });
    }
}

/// A pattern's own attributes. Check lengths as the renderer reads them, including overflow and user units.
fn pattern_attribute(name: &str, value: &str, tag: &str, report: &mut impl FnMut(Problem)) {
    use crate::style::path::{svg_length, svg_transform};

    let advice = match name {
        _ if tag != "pattern" => "put this attribute on the <pattern> used by the fill",
        "href" | "xlink:href" => {
            "put the tile and its drawing in this pattern. Ruin doesn't inherit patterns by reference"
        }
        "patternunits" | "patterncontentunits" if !matches!(value.trim(), "userSpaceOnUse" | "objectBoundingBox") => {
            "use userSpaceOnUse or objectBoundingBox"
        }
        "patterntransform" if svg_transform(value).is_none() => {
            "use an SVG transform list with finite coordinates, for example translate(4 2)"
        }
        "width" | "height" if svg_length(value, 1.0).is_none_or(|v| v < 0.0) => {
            "use a nonnegative number, absolute length or percentage. Zero disables the fill"
        }
        "x" | "y" if svg_length(value, 1.0).is_none() => "use a number, absolute length or percentage",
        _ => return,
    };
    let in_value = tag == "pattern" && !matches!(name, "href" | "xlink:href");
    report(Problem {
        code: if in_value {
            "unsupported-attribute-value"
        } else {
            "unsupported-attribute"
        },
        message: if in_value {
            format!("`{value}` isn't a supported value of `{name}` on an SVG pattern")
        } else {
            format!("`{name}` isn't supported on `<{tag}>`")
        },
        help: advice.into(),
        in_value,
    });
}
