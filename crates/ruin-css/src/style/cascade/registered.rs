//! Registered custom properties in the cascade: initial values where nothing sets them, no inheritance for
//! those that don't inherit, and declared values computed against their syntax (invalid ones reported).

use super::rollback::ScopedDecl;
use super::*;
use crate::style::media::system_colors;
use crate::style::property::{Invalid, Registration, Registry, Sample};
use crate::style::told;

/// What registered properties leave for the end of an element's cascade: values with relative lengths (computed
/// once its font size and line height are), and its values before samples, if it has any.
#[derive(Default)]
pub(crate) struct Late {
    relative: Vec<(Arc<Registration>, Arc<str>)>,
    base: Option<Vec<(Arc<str>, Arc<str>)>>,
}

/// Sets `name` in `custom` to `value` (or unsets it), keeping its place when it's already that.
fn set(custom: &mut Vec<(Arc<str>, Arc<str>)>, name: &Arc<str>, value: Option<Arc<str>>) {
    let at = custom.iter().rposition(|(n, _)| n == name);
    match (at, value) {
        (Some(k), Some(v)) if custom[k].1 == v => {}
        (_, value) => {
            custom.retain(|(n, _)| n != name);
            if let Some(v) = value {
                custom.push((name.clone(), v));
            }
        }
    }
}

/// What an invalid value of `r` computes to: the parent's, for one that inherits, else its initial value.
fn fallback(r: &Registration, parent: &ComputedStyle) -> Option<Arc<str>> {
    let inherited = r
        .inherits
        .then(|| {
            parent
                .custom
                .iter()
                .rev()
                .find(|(n, _)| *n == r.name)
                .map(|(_, v)| v.clone())
        })
        .flatten();
    inherited.or_else(|| r.initial_text.clone())
}

/// Reports `r`'s declared value `text` that doesn't compute against its syntax.
fn report(r: &Registration, text: Option<&str>, matched: &[Declared<'_>], ctx: &mut Ctx<'_>) {
    let declared = matched
        .iter()
        .rfind(|(_, d, _, _)| matches!(&d.decl, Decl::Custom(n, _) if *n == r.name));
    let Some(&(src, d, _, _)) = declared else { return };
    let to = if r.inherits { "inherited" } else { "initial" };
    let message = match text.map(told::bare) {
        Some(text) => format!(
            "`{}: {text}` doesn't match its registered syntax `{}`; it computes to its {to} value",
            r.name, r.syntax
        ),
        None => format!(
            "`{}` refers to a custom property that isn't defined here; it computes to its {to} value",
            r.name
        ),
    };
    ctx.report(
        Diagnostic::warning("invalid-registered-value", src, d.span, message).with_help(format!(
            "give `{}` a value of its @property syntax `{}`",
            r.name, r.syntax
        )),
    );
}

/// Fixes up an element's custom properties `custom` (inherited, then its declarations `declared` applied) for
/// the registered ones in `registry`.
pub(crate) fn fix(
    custom: &mut Vec<(Arc<str>, Arc<str>)>,
    parent: &ComputedStyle,
    registry: &Registry,
    declared: &[ScopedDecl],
    matched: &[Declared<'_>],
    ctx: &mut Ctx<'_>,
    late: &mut Late,
) {
    for r in registry.iter() {
        let decl = declared
            .iter()
            .rev()
            .find(|d| matches!(&d.decl, Decl::Custom(n, _) | Decl::CustomWide(n, _) if *n == r.name));
        match decl.map(|d| &d.decl) {
            Some(Decl::Custom(_, written)) => {
                let text = if crate::style::function::calls(written) {
                    // Worked out already, unless it's invalid.
                    let found = custom.iter().rev().find(|(n, _)| *n == r.name);
                    found.map(|(_, v)| v.to_string())
                } else if contains_var(written) {
                    substitute_in(written, custom, 0)
                } else {
                    Some(written.to_string())
                };
                // A registered value is computed on the element, so `sibling-index()` and `random()` in it
                // are the element's.
                ctx.siblings.start(&r.name);
                let text = text.map(|t| ctx.siblings.replace(&t).unwrap_or(t));
                let value = match text.as_deref().map(|t| r.syntax.compute(t, None)) {
                    Some(Ok(v)) => Some(Arc::from(told::kept(text.as_deref().unwrap_or_default(), v.to_css()))),
                    Some(Err(Invalid::Dependent)) => {
                        // Written as is for now: the element's own declarations read it the same.
                        let text: Arc<str> = Arc::from(told::settled(text.expect("a substituted value")));
                        late.relative.push((r.clone(), text.clone()));
                        Some(text)
                    }
                    _ => {
                        report(r, text.as_deref(), matched, ctx);
                        fallback(r, parent)
                    }
                };
                set(custom, &r.name, value);
            }
            // `inherit`, `initial`, `unset` and the reverts: taken from the parent already where they inherit.
            Some(_) => {
                if !custom.iter().any(|(n, _)| *n == r.name) {
                    set(custom, &r.name, r.initial_text.clone());
                }
            }
            None => {
                if !r.inherits || !custom.iter().any(|(n, _)| *n == r.name) {
                    set(custom, &r.name, r.initial_text.clone());
                }
            }
        }
    }
}

/// Whether a `CustomWide` keyword takes the parent's value of `name`, registered or not.
pub(crate) fn inherits(registry: &Registry, name: &str, keyword: props::CssWide) -> bool {
    match registry.get(name) {
        Some(r) => {
            keyword == props::CssWide::Inherit
                || r.inherits
                    && matches!(
                        keyword,
                        props::CssWide::Unset
                            | props::CssWide::Revert
                            | props::CssWide::RevertLayer
                            | props::CssWide::RevertRule
                    )
        }
        None => props::inherits(name, keyword),
    }
}

/// Gives `custom` the element's `samples` (but an animation's of a property declared `!important`), keeping what
/// it had before in `late`.
pub(crate) fn sample(
    custom: &mut Vec<(Arc<str>, Arc<str>)>,
    samples: &[Sample],
    declared: &[ScopedDecl],
    late: &mut Late,
) {
    let base = custom.clone();
    for s in samples.iter().filter(|s| s.name.starts_with("--")) {
        let important = || {
            declared
                .iter()
                .any(|d| d.important && matches!(&d.decl, Decl::Custom(n, _) | Decl::CustomWide(n, _) if *n == s.name))
        };
        if s.transition || !important() {
            set(custom, &s.name, Some(s.value.clone()));
        }
    }
    if base != *custom {
        late.base = Some(base);
    }
}

/// Finishes the element's registered properties once its other values are computed: relative lengths in
/// pixels, and what it had before samples kept.
pub(crate) fn finish(
    style: &mut ComputedStyle,
    parent: &ComputedStyle,
    late: Late,
    root: Root,
    viewport: (f32, f32),
    matched: &[Declared<'_>],
    work: &mut Work<'_, '_, '_>,
) {
    let Late { relative, base } = late;
    let mut base = base;
    if !relative.is_empty() {
        let lengths = style.length_ctx(root, viewport);
        // The same element in another viewport: whether its values move with it.
        let elsewhere = crate::style::values::LengthCtx {
            viewport: (viewport.0 + 97.0, viewport.1 + 89.0),
            container: (lengths.container.0 + 97.0, lengths.container.1 + 89.0),
            ..lengths
        };
        let custom = &mut *work.custom;
        custom.clear();
        custom.extend(style.custom.iter().cloned());
        let palette = functions::Against::of(style, work.environment).palette();
        for (r, text) in &relative {
            let (value, system) = system_colors::within(palette, || r.syntax.compute(text, Some(&lengths)));
            work.ctx.reads_environment |= system;
            let value = match value {
                // By name, so that what uses it is seen to have the player's colors.
                Ok(_) if system && work.environment.forced().is_some() => Some(text.clone()),
                Ok(v) => {
                    let (moved, _) = system_colors::within(palette, || r.syntax.compute(text, Some(&elsewhere)));
                    if moved.ok().as_ref() != Some(&v) {
                        work.ctx.viewport_dependent = true;
                    }
                    Some(Arc::from(told::kept(text, v.to_css())))
                }
                Err(_) => {
                    report(r, Some(text), matched, work.ctx);
                    fallback(r, parent)
                }
            };
            // A sample stands in for the element's own value.
            let sampled =
                base.is_some() && custom.iter().rev().find(|(n, _)| *n == r.name).map(|(_, v)| v) != Some(text);
            if let Some(base) = &mut base {
                set(base, &r.name, value.clone());
            }
            if !sampled {
                set(custom, &r.name, value);
            }
        }
        style.custom = intern(work.customs, custom);
        custom.clear();
    }
    style.custom_base = base.map(|b| intern(work.customs, &b)).filter(|b| *b != style.custom);
}

/// `custom` as one of the sets elements share.
pub(crate) fn intern(customs: &mut FastSet<CustomProperties>, custom: &[(Arc<str>, Arc<str>)]) -> CustomProperties {
    match customs.get(custom) {
        Some(c) => c.clone(),
        None => {
            let c: CustomProperties = custom.into();
            customs.insert(c.clone());
            c
        }
    }
}
