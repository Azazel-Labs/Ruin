//! Substituting `env()` and `light-dark()` in a value whose `var()`s are already substituted: the host's environment
//! variables, and the branch for the element's used color scheme. They resolve at computed-value time, as `var()`
//! does, so a host's change restyles what reads them. A system color does too, but is read by the value's parser
//! ([`crate::style::media::system_colors`]): only that knows a color from another name.

use super::resolve::push_apart;
use crate::style::media::Environment;
use crate::style::media::system_colors::{self, Palette};
use crate::style::props::{self, Decl, DeclError};
use crate::style::token::{Tok, name_eq, name_value, tokenize};
use crate::style::told;
use std::borrow::Cow;

/// What `env()`, `light-dark()` and the system colors resolve against.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Against<'a> {
    pub(crate) environment: &'a Environment,
    /// Whether the element's used color scheme is dark.
    pub(crate) dark: bool,
}

/// Whether `value` has an `env()` or `light-dark()` to substitute. A byte check for ordinary values; escaped names need
/// tokenizing.
pub(crate) fn reads_environment(value: &str) -> bool {
    if value.contains('\\') {
        return tokenize(value)
            .iter()
            .any(|t| matches!(t.tok, Tok::Function(f) if name_eq(f, "env") || name_eq(f, "light-dark")));
    }
    let b = value.as_bytes();
    b.windows(4).any(|s| s.eq_ignore_ascii_case(b"env("))
        || b.windows(11).any(|s| s.eq_ignore_ascii_case(b"light-dark("))
}

/// `value` with each `env(name, fallback)` replaced by its variable in pixels (or its fallback) and
/// each `light-dark(a, b)` by `a` or `b`. `None` when a variable isn't
/// defined and has no fallback, or a `light-dark()` doesn't have two arguments: the declaration is then invalid at
/// computed-value time.
pub(crate) fn substitute<'v>(value: &'v str, against: Against<'_>) -> Option<Cow<'v, str>> {
    if !reads_environment(value) {
        return Some(Cow::Borrowed(value));
    }
    substitute_at(value, against, 0).map(Cow::Owned)
}

fn substitute_at(value: &str, against: Against<'_>, depth: u32) -> Option<String> {
    if depth > 16 {
        return None;
    }
    let toks = tokenize(value);
    let ends = crate::style::sheet::components::ends(&toks)?;
    let mut out = String::with_capacity(value.len());
    let mut last = 0usize;
    let mut i = 0;
    while i < toks.len() {
        let Tok::Function(f) = toks[i].tok else {
            i += 1;
            continue;
        };
        let (env, scheme) = (name_eq(f, "env"), name_eq(f, "light-dark"));
        if !env && !scheme {
            i += 1;
            continue;
        }
        let close = ends[i];
        // The arguments split at their top-level commas.
        let mut parts = Vec::new();
        let mut start = i + 1;
        let mut k = i + 1;
        while k < close {
            if toks[k].tok == Tok::Comma {
                parts.push((start, k));
                start = k + 1;
            }
            k = ends[k] + 1;
        }
        parts.push((start, close));
        let text = |(a, b): (usize, usize)| -> &str {
            let from = toks
                .get(a)
                .filter(|_| a < b)
                .map_or(toks[close].span.start, |t| t.span.start);
            value[from as usize..toks[b].span.start as usize].trim()
        };
        let replacement = if env {
            // `env(<custom-ident> <integer>*, <fallback>?)`: Ruin's variables have no indices.
            let name = toks[parts[0].0..parts[0].1]
                .iter()
                .filter(|t| t.tok != Tok::Whitespace)
                .collect::<Vec<_>>();
            let defined = match name.as_slice() {
                [t] => match t.tok {
                    Tok::Ident(n) => against.environment.variables.get(&name_value(n)),
                    _ => return None,
                },
                _ => None,
            };
            match defined {
                Some(value) => value.to_string(),
                None if parts.len() > 1 => {
                    let fallback = &value[toks
                        .get(parts[0].1 + 1)
                        .map_or(toks[close].span.start, |t| t.span.start)
                        as usize..toks[close].span.start as usize];
                    substitute_at(fallback.trim(), against, depth + 1)?
                }
                None => return None,
            }
        } else {
            let [light, dark] = parts.as_slice() else { return None };
            let branch = text(if against.dark { *dark } else { *light });
            if branch.is_empty() {
                return None;
            }
            substitute_at(branch, against, depth + 1)?
        };
        push_apart(&mut out, &value[last..toks[i].span.start as usize]);
        push_apart(&mut out, &replacement);
        last = toks[close].span.end as usize;
        i = close + 1;
    }
    push_apart(&mut out, &value[last..]);
    Some(out)
}

impl<'a> Against<'a> {
    /// What `style`'s values resolve against in `environment`.
    pub(crate) fn of(style: &crate::style::ComputedStyle, environment: &'a Environment) -> Self {
        Against {
            environment,
            dark: style.color_adjust().color_scheme.dark(environment.color_scheme()),
        }
    }

    /// The system colors.
    pub(crate) fn palette(&self) -> Palette {
        self.environment.palette(self.dark)
    }
}

/// `value` with its `var()`s substituted from `style`'s custom properties, then its `env()`s and
/// `light-dark()`s for `style` in `environment`.
pub(crate) fn substitute_all(
    value: &str,
    style: &crate::style::ComputedStyle,
    environment: &Environment,
) -> Option<String> {
    let text = crate::style::cascade::substitute(value, style, 0)?;
    // What an attribute told gives and chooses no URL.
    if told::by(&text).is_some() && told::has_url(&text) {
        return None;
    }
    let text = told::bare(&text);
    substitute(&text, Against::of(style, environment)).map(Cow::into_owned)
}

/// The declarations `name: value` is on `style`'s element in `environment`, and whether it named a system color: `None`
/// when what's substituted in it doesn't resolve, or doesn't make a value.
pub(crate) fn declarations(
    name: &str,
    value: &str,
    style: &crate::style::ComputedStyle,
    environment: &Environment,
) -> Option<(Vec<Decl>, bool)> {
    let text = substitute_all(value, style, environment)?;
    let palette = Against::of(style, environment).palette();
    let (decls, system) = system_colors::within(palette, || props::parse(name, &tokenize(&text)));
    Some((decls.ok()?, system))
}

/// What `parse` makes of `value`, `name`'s. One that names a system color is kept as it's written: which color that is
/// follows from the element.
pub(crate) fn kept(
    name: &str,
    value: &str,
    parse: impl FnOnce() -> Result<Vec<Decl>, DeclError>,
) -> Result<Vec<Decl>, DeclError> {
    let (decls, system) = system_colors::asked(parse);
    match system && decls.is_ok() {
        true => props::lookup(name).map(|spec| {
            vec![Decl::Pending {
                name: spec.name,
                value: value.into(),
            }]
        }),
        false => decls,
    }
}

/// A declaration of `name` with no `var()` or `env()` is checked as it's parsed, as browsers do:
/// its value has to parse with either branch.
pub(crate) fn check_light_dark(name: &str, value: &str) -> Result<(), DeclError> {
    if crate::style::function::calls(value) || crate::style::cascade::contains_var(value) || {
        let b = value.as_bytes();
        b.windows(4).any(|s| s.eq_ignore_ascii_case(b"env("))
    } {
        return Ok(());
    }
    let environment = Environment::default();
    for dark in [false, true] {
        let text = substitute(
            value,
            Against {
                environment: &environment,
                dark,
            },
        )
        .ok_or(DeclError::Invalid {
            syntax: "light-dark(<light value>, <dark value>)",
        })?;
        props::parse(name, &tokenize(&text))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::media::{EdgeInsets, EnvRect, Variables};

    fn variables() -> Variables {
        Variables {
            safe_area_inset: EdgeInsets {
                top: 44.0,
                right: 0.0,
                bottom: 34.0,
                left: 0.5,
            },
            keyboard: EnvRect {
                x: 0.0,
                y: 500.0,
                width: 400.0,
                height: 300.0,
            },
            ..Variables::default()
        }
    }

    #[test]
    fn env_substitutes_variables_and_fallbacks() {
        let environment = Environment {
            variables: variables(),
            ..Environment::default()
        };
        let a = Against {
            environment: &environment,
            dark: false,
        };
        let s = |t| substitute(t, a).map(|c| c.into_owned());
        assert_eq!(s("env(safe-area-inset-top)").as_deref(), Some("44px"));
        assert_eq!(
            s("calc(1px + ENV(safe-area-inset-left, 9px))").as_deref(),
            Some("calc(1px + 0.5px)")
        );
        assert_eq!(s("env(keyboard-inset-bottom)").as_deref(), Some("800px"));
        assert_eq!(s("env(titlebar-area-height, 2px 3px)").as_deref(), Some("2px 3px"));
        assert_eq!(
            s("env(unknown-thing, env(safe-area-inset-bottom))").as_deref(),
            Some("34px")
        );
        assert_eq!(
            s("env(titlebar-area-x)"),
            None,
            "an undefined variable without a fallback"
        );
        assert_eq!(
            s("env(safe-area-inset-top 0)"),
            None,
            "Ruin's variables take no indices"
        );
        assert_eq!(s("1px solid red").as_deref(), Some("1px solid red"));
    }

    #[test]
    fn light_dark_picks_the_used_scheme() {
        let environment = Environment::default();
        let light = Against {
            environment: &environment,
            dark: false,
        };
        let dark = Against { dark: true, ..light };
        let text = "0 0 2px light-dark(rgb(1, 2, 3), light-dark(blue, #000))";
        assert_eq!(substitute(text, light).as_deref(), Some("0 0 2px rgb(1, 2, 3)"));
        assert_eq!(substitute(text, dark).as_deref(), Some("0 0 2px #000"));
        assert_eq!(substitute("light-dark(red)", light), None);
        assert_eq!(substitute("light-dark(red, blue, green)", light), None);
    }
}
