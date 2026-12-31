//! Cascading declarations into a computed style, and substituting var().

use super::functions::Against;
use super::rollback::{ScopedDecl, prioritize, rollback};
use super::*;
use crate::style::computed::FontSizeAdjust;
use crate::style::told;
use calls::Around;

/// Cascades the matched declarations (each with its source, and whether it lives in a style sheet: inline
/// declarations don't outlive the element, so their `var()`s aren't kept) into `style`.
pub(crate) fn cascade_into<'d>(
    style: &mut ComputedStyle,
    parent: &ComputedStyle,
    matched: impl Iterator<Item = Declared<'d>>,
    root: Root,
    viewport: (f32, f32),
    work: &mut Work<'_, '_, '_>,
) {
    let mut list = emptied(std::mem::take(work.declared));
    list.extend(matched);
    cascade(style, parent, &list, root, viewport, work);
    *work.declared = emptied(list);
}

/// The room `list` has, for declarations of another cascade.
fn emptied<'b>(mut list: Vec<Declared<'_>>) -> Vec<Declared<'b>> {
    list.clear();
    list.into_iter().map(|_| unreachable!("it was cleared")).collect()
}

/// [`cascade_into`] of declarations that are in a list, so that this is compiled once and not for each way they're found.
fn cascade(
    style: &mut ComputedStyle,
    parent: &ComputedStyle,
    matched: &[Declared<'_>],
    root: Root,
    viewport: (f32, f32),
    work: &mut Work<'_, '_, '_>,
) {
    // Custom properties first: everything after may refer to them. Registered ones are fixed up where the
    // inherited set needs it (a missing initial value, one that doesn't inherit), and running transitions and
    // animations of them sampled in.
    let registry = work.registry;
    let environment = work.environment;
    let around = Around {
        parent,
        registry,
        functions: work.functions,
        containers: work.containers,
        environment,
        against: Against::of(style, environment),
        root,
        viewport,
    };
    let samples = work.samples.take();
    let declares = matched
        .iter()
        .any(|(_, d, _, _)| matches!(d.decl, Decl::Custom(..) | Decl::CustomWide(..)));
    let fix = !registry.is_empty() && {
        match &work.fixing {
            Some((set, fix)) if Arc::ptr_eq(set, &style.custom) => *fix,
            _ => {
                let fix = registry.needs_fixing(&style.custom);
                *work.fixing = Some((style.custom.clone(), fix));
                fix
            }
        }
    };
    let mut late = registered::Late::default();
    let custom_samples = samples.is_some_and(|s| s.iter().any(|s| s.name.starts_with("--")));
    if declares || fix || custom_samples {
        let custom = &mut *work.custom;
        custom.clear();
        // Inherited custom properties are computed on the parent. A child's --base must not
        // change a parent's --size:var(--base), including when --size is reverted here.
        for (name, value) in style.custom.iter() {
            if contains_var(value) {
                if let Some(value) = substitute(value, parent, 0) {
                    custom.push((name.clone(), told::settled(value).into()));
                }
            } else {
                custom.push((name.clone(), value.clone()));
            }
        }
        let declarations = &mut *work.resolved;
        declarations.clear();
        declarations.extend(
            matched
                .iter()
                .filter(|(_, d, _, _)| matches!(d.decl, Decl::Custom(..) | Decl::CustomWide(..)))
                .map(|&(_, d, _, scope)| ScopedDecl {
                    #[cfg(feature = "inspect")]
                    trace: work.trace.as_mut().map(|t| t.record(d, &d.decl, scope)),
                    decl: d.decl.clone(),
                    scope,
                    important: d.important,
                }),
        );
        prioritize(declarations);
        #[cfg(feature = "inspect")]
        if let Some(trace) = work.trace.as_mut() {
            trace.ordered(declarations);
        }
        rollback(declarations);
        #[cfg(feature = "inspect")]
        if let Some(trace) = work.trace.as_mut() {
            trace.selected(declarations);
        }
        for d in declarations.iter() {
            match &d.decl {
                Decl::Custom(name, value) => {
                    custom.retain(|(n, _)| n != name);
                    custom.push((name.clone(), value.clone()));
                }
                Decl::CustomWide(name, keyword) => {
                    custom.retain(|(n, _)| n != name);
                    if registered::inherits(registry, name, *keyword)
                        && let Some((_, inherited)) = parent.custom.iter().find(|(n, _)| n == name)
                    {
                        // A parent's variable references resolve there, before this element can override them.
                        if !contains_var(inherited) {
                            custom.push((name.clone(), inherited.clone()));
                        } else if let Some(value) = substitute(inherited, parent, 0) {
                            custom.push((name.clone(), told::settled(value).into()));
                        }
                    }
                }
                _ => {}
            }
        }
        calls::customs(custom, declarations, around, matched, work.ctx);
        if !registry.is_empty() {
            registered::fix(custom, parent, registry, declarations, matched, work.ctx, &mut late);
        }
        if let Some(samples) = samples {
            registered::sample(custom, samples, declarations, &mut late);
        }
        style.custom = registered::intern(work.customs, custom);
        custom.clear();
    }
    let ctx = &mut *work.ctx;
    // The element's color scheme next: `light-dark()` in everything else chooses by it.
    if matched.iter().any(|(_, d, _, _)| sets_color_scheme(&d.decl)) {
        let resolved = &mut *work.resolved;
        resolved.clear();
        let against = Against {
            variables: &environment.variables,
            dark: false,
            accent: environment.accent,
        };
        for &(src, d, _, scope) in matched.iter().filter(|(_, d, _, _)| sets_color_scheme(&d.decl)) {
            let decls = match &d.decl {
                Decl::Pending { name, value } => {
                    resolve_var(name, value, style, Around { against, ..around }, src, d, ctx)
                }
                other => vec![other.clone()],
            };
            resolved.extend(decls.into_iter().map(|decl| ScopedDecl {
                #[cfg(feature = "inspect")]
                trace: None,
                decl,
                scope,
                important: d.important,
            }));
        }
        prioritize(resolved);
        rollback(resolved);
        for d in resolved.iter() {
            props::apply(style, &d.decl, parent, root, viewport);
        }
    }
    let against = Against::of(style, environment);
    // Substitute `var()`s, `env()`s and `light-dark()`s, keeping cascade order.
    let resolved = &mut *work.resolved;
    resolved.clear();
    for &(src, d, kept, scope) in matched {
        match &d.decl {
            Decl::Pending { name, value } => {
                let key = (
                    name.as_ptr() as usize,
                    Arc::as_ptr(value).cast::<()>() as usize,
                    Arc::as_ptr(&style.custom).cast::<()>() as usize,
                    against.dark,
                );
                if kept && let Some(r) = work.vars.get(&key) {
                    ctx.reads_environment |= r.reads_environment;
                    resolved.extend(r.decls.iter().cloned().map(|decl| ScopedDecl {
                        #[cfg(feature = "inspect")]
                        trace: work.trace.as_mut().map(|t| t.record(d, &decl, scope)),
                        decl,
                        scope,
                        important: d.important,
                    }));
                    continue;
                }
                let reads_environment = ctx.reads_environment;
                ctx.reads_environment = false;
                (ctx.siblings.asked, ctx.own, ctx.called, ctx.media) = (false, false, false, false);
                let decls = resolve_var(name, value, style, Around { against, ..around }, src, d, ctx);
                if ctx.media && !kept {
                    ctx.asks_inline();
                }
                let reads = ctx.reads_environment;
                ctx.reads_environment |= reads_environment;
                // What's of the element's place among its siblings is the element's alone.
                let kept = kept && !ctx.siblings.asked && !ctx.own;
                *work.called |= kept && ctx.called;
                resolved.extend(decls.iter().cloned().map(|decl| ScopedDecl {
                    #[cfg(feature = "inspect")]
                    trace: work.trace.as_mut().map(|t| t.record(d, &decl, scope)),
                    decl,
                    scope,
                    important: d.important,
                }));
                if kept {
                    work.vars.insert(
                        key,
                        Resolved {
                            _value: value.clone(),
                            _custom: style.custom.clone(),
                            decls,
                            reads_environment: reads,
                        },
                    );
                }
            }
            Decl::Custom(..) | Decl::CustomWide(..) => {}
            other => resolved.push(ScopedDecl {
                #[cfg(feature = "inspect")]
                trace: work.trace.as_mut().map(|t| t.record(d, other, scope)),
                decl: other.clone(),
                scope,
                important: d.important,
            }),
        }
    }
    prioritize(resolved);
    #[cfg(feature = "inspect")]
    if let Some(trace) = work.trace.as_mut() {
        trace.ordered(resolved);
    }
    // Important declarations outrank animations even when an important revert exposes a normal
    // lower-origin value. Transitions still outrank importance and do not consult this mask.
    style.important = crate::style::animation::Important::default();
    for d in resolved.iter().filter(|d| d.important) {
        style.important.mark(&d.decl);
    }
    // Keyframes belong to the author origin for revert. Keep only the declarations they
    // can expose, and only when an animation name might survive the cascade.
    let mut animation_origin = if work.animation_reverts
        && resolved
            .iter()
            .any(|d| matches!(d.decl, Decl::AnimationName(_) | Decl::Wide("animation-name", _)))
    {
        resolved
            .iter()
            .filter(|d| d.scope.origin < Origin::Author)
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    rollback(&mut animation_origin);
    rollback(resolved);
    #[cfg(feature = "inspect")]
    if let Some(trace) = work.trace.as_mut() {
        trace.selected(resolved);
    }
    // Font size next: other lengths' em and line-height depend on the winning value.
    if resolved
        .iter()
        .chain(&animation_origin)
        .any(|d| props::uses_viewport(&d.decl))
    {
        ctx.viewport_dependent = true;
    }
    if resolved
        .iter()
        .chain(&animation_origin)
        .any(|d| props::uses_density(&d.decl))
    {
        ctx.reads_environment = true;
    }
    for d in resolved.iter().filter(|d| props::is_early(&d.decl)) {
        props::apply(style, &d.decl, parent, root, viewport);
    }
    // A running transition or animation of the font size puts its size of the time in place of the element's
    // own, before anything measured in `em` is resolved; an animation doesn't override `!important`.
    if let Some(s) = samples.and_then(|s| s.iter().find(|s| &*s.name == "font-size"))
        && (s.transition
            || !resolved
                .iter()
                .any(|d| d.important && matches!(d.decl, Decl::FontSize(_) | Decl::Wide("font-size", _))))
        && let Some(px) = s.value.strip_suffix("px").and_then(|v| v.parse::<f32>().ok())
        && px.is_finite()
    {
        let own = Some(style.font_size).filter(|&own| own != px.max(0.0));
        style.set_own(|o| o.font_size = own);
        style.font_size = px.max(0.0);
    }
    if environment.screen.grid {
        // All text is in cells here, half an em wide: what `ch` is with no font measured.
        crate::style::cells::snap_font(style);
    } else if let Some(measure) = work.fonts.as_mut()
        && (style.measured.is_none()
            || style.font_weight != parent.font_weight
            || style.font_style != parent.font_style
            || style.font_family != parent.font_family
            || style.font_details != parent.font_details
            // `ch` and `ic` are measured along the line.
            || style.writing_mode != parent.writing_mode
            || style.text_orientation != parent.text_orientation)
    {
        let units = measure(style);
        if style.measured.as_deref() != Some(&units) {
            style.measured = Some(Arc::new(units));
        }
        if let Some(adjust) = style.font_details().size_adjust.filter(|a| a.value.is_none()) {
            // Its widths are across the page, whichever way the element's lines run.
            let units = if style.writing_mode.is_vertical() {
                let mode = std::mem::take(&mut style.writing_mode);
                let across = measure(style);
                style.writing_mode = mode;
                across
            } else {
                units
            };
            let value = Some(adjust.metric.of(&units));
            style.set_font_details(|d| d.size_adjust = Some(FontSizeAdjust { value, ..adjust }));
        }
    }
    for d in resolved.iter().filter(|d| !props::is_early(&d.decl)) {
        props::apply(style, &d.decl, parent, root, viewport);
    }
    style.leave_out_of_tables();
    if environment.screen.grid {
        crate::style::cells::snap(style, root, viewport);
    }
    style.animation_origin = (style.animations.is_some() && !animation_origin.is_empty())
        .then(|| animation_origin.into_iter().map(|d| d.decl).collect());
    if let Some(samples) = samples {
        style.sample_shown(samples);
    }
    // Registered values in relative lengths are the element's: its children inherit them in pixels.
    registered::finish(style, parent, late, root, viewport, matched, work);
}

/// A declaration using `var()`, `env()`, `light-dark()`, `sibling-index()` or `sibling-count()`, substituted and
/// parsed. Invalid computed values are reported and become `unset`; they must not reveal a losing declaration.
pub(crate) fn resolve_var(
    name: &'static str,
    value: &str,
    style: &ComputedStyle,
    around: Around<'_>,
    src: SourceId,
    d: &Declaration,
    ctx: &mut Ctx<'_>,
) -> Vec<Decl> {
    let against = around.against;
    ctx.siblings.start(name);
    let mut failure = None;
    let substituted = if crate::style::function::calls(value) {
        calls::value(value, style, around, ctx, &mut failure)
    } else {
        match substitute(value, style, 0) {
            // An attribute told some of it: whether that's a URL is seen as each `var()` is put in place.
            Some(text) if told::by(&text).is_some() => calls::value(value, style, around, ctx, &mut failure),
            text => text,
        }
    };
    let substituted = substituted.map(|text| {
        let text = told::bare(&text);
        ctx.siblings.replace(&text).unwrap_or_else(|| text.into_owned())
    });
    if substituted.as_deref().is_some_and(functions::reads_environment) {
        ctx.reads_environment = true;
    }
    match substituted.map(|text| {
        functions::substitute(&text, against)
            .map(|t| t.into_owned())
            .ok_or(text)
    }) {
        Some(Err(text)) => {
            ctx.report(
                Diagnostic::error(
                    "undefined-environment-variable",
                    src,
                    d.span,
                    format!("`{text}` uses an environment variable Ruin doesn't define here, or a light-dark() without two values"),
                )
                .with_help(
                    "Ruin defines safe-area-inset-*, safe-area-max-inset-*, keyboard-inset-*, preferred-text-scale and (in a window-controls-overlay window) titlebar-area-*; give env() a fallback",
                ),
            );
            props::parse(name, &tokenize("unset")).expect("a recognized property")
        }
        Some(Ok(text)) => {
            let toks = tokenize(&text);
            // An address is from the sheet that uses it, whichever one the variable it's in is from.
            let named = |t: &crate::style::token::Token<'_>| match t.tok {
                Tok::Url(_) => true,
                Tok::Function(f) => crate::style::token::name_eq(f, "url"),
                _ => false,
            };
            let sheet = match toks.iter().any(named) {
                true => ctx.sheets.iter().find(|s| s.source == src),
                false => None,
            };
            let address = sheet.and_then(|s| s.address.as_ref());
            match crate::style::address::within(address, || props::parse(name, &toks)) {
                Ok(decls) => decls,
                Err(e) => {
                    let mut error = decl_error(name, said(value, &text), e, src, d.span, d.span);
                    if let Some(instead) = unit_apart(value, &text) {
                        error = error.with_help(instead);
                    }
                    ctx.report(error);
                    props::parse(name, &tokenize("unset")).expect("a recognized property")
                }
            }
        }
        None => {
            let undefined = || {
                Diagnostic::error(
                    "undefined-variable",
                    src,
                    d.span,
                    format!("`{value}` refers to a custom property that isn't defined here"),
                )
                .with_help(
                    "define it on this element or an ancestor (`:root { --name: value }`), or give var() a fallback",
                )
            };
            ctx.report(match &failure {
                Some(f) => f.diagnostic(name, around.functions, src, d.span),
                None if too_long(value, style) => {
                    calls::Failure::TooLong.diagnostic(name, around.functions, src, d.span)
                }
                None => undefined(),
            });
            props::parse(name, &tokenize("unset")).expect("a recognized property")
        }
    }
}

/// What an error about `value` quotes: `text`, what it became, unless that has what was put in place kept apart from
/// what's beside it ([`push_apart`]), which the page never wrote.
fn said<'a>(value: &'a str, text: &'a str) -> &'a str {
    match text.matches("/**/").count() > value.matches("/**/").count() {
        true => value,
        false => text,
    }
}

/// What to write for a number from a `var()` with its unit after it, such as `var(--n)px`: they stay two tokens.
fn unit_apart(value: &str, text: &str) -> Option<String> {
    let toks = tokenize(value);
    let (end, unit) = toks.windows(2).enumerate().find_map(|(i, pair)| {
        let ends_at = |t: &crate::style::token::Token<'_>| pair[0].span.end == t.span.start;
        match (pair[0].tok, pair[1].tok) {
            (Tok::RParen, Tok::Ident(unit)) if ends_at(&pair[1]) => Some((i, unit)),
            (Tok::RParen, Tok::Delim('%')) if ends_at(&pair[1]) => Some((i, "%")),
            _ => None,
        }
    })?;
    let whole = format!("1{unit}");
    let one = tokenize(&whole);
    if !matches!(one[0].tok, Tok::Dimension(..) | Tok::Percentage(_)) || !text.contains(&format!("/**/{unit}")) {
        return None;
    }
    let mut depth = 0;
    let start = toks[..=end].iter().rposition(|t| {
        match t.tok {
            Tok::RParen => depth += 1,
            Tok::Function(_) | Tok::LParen => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    let var = matches!(toks[start].tok, Tok::Function(f) if crate::style::token::name_eq(f, "var"));
    let written = &value[toks[start].span.start as usize..toks[end].span.end as usize];
    var.then(|| {
        format!("a number and a unit put together stay apart, as in browsers: write `calc({written} * 1{unit})`")
    })
}

/// `value` with every `var(--name, fallback)` replaced; `None` if one is undefined and has no fallback.
pub(crate) fn substitute(value: &str, style: &ComputedStyle, depth: u32) -> Option<String> {
    substitute_in(value, &style.custom, depth)
}

/// Whether `value`, which came to nothing, did for taking more than [`SUBSTITUTED`].
fn too_long(value: &str, style: &ComputedStyle) -> bool {
    let mut left = SUBSTITUTED;
    substitute_within(value, &style.custom, 0, &mut left).is_none() && left == 0
}

/// How many bytes of text one value's `var()`s may take reading: ten in each of ten properties are 10 billion together.
const SUBSTITUTED: usize = 16 << 20;

/// [`substitute`], with the custom properties `custom` (the last of a name wins).
pub(crate) fn substitute_in(value: &str, custom: &[(Arc<str>, Arc<str>)], depth: u32) -> Option<String> {
    substitute_within(value, custom, depth, &mut SUBSTITUTED.clone())
}

fn substitute_within(value: &str, custom: &[(Arc<str>, Arc<str>)], depth: u32, left: &mut usize) -> Option<String> {
    if depth > 16 {
        return None;
    }
    // One with nothing in it takes a while too.
    *left = left.saturating_sub(value.len() + 64);
    if *left == 0 {
        return None;
    }
    let toks = tokenize(value);
    let mut out = String::with_capacity(value.len());
    let mut last = 0usize;
    let mut i = 0;
    while i < toks.len() {
        if let Tok::Function(f) = toks[i].tok
            && crate::style::token::name_eq(f, "var")
        {
            // Find the matching `)`.
            let mut depth_p = 0;
            let mut close = None;
            for (k, t) in toks.iter().enumerate().skip(i + 1) {
                match t.tok {
                    Tok::Function(_) | Tok::LParen => depth_p += 1,
                    Tok::RParen if depth_p == 0 => {
                        close = Some(k);
                        break;
                    }
                    Tok::RParen => depth_p -= 1,
                    _ => {}
                }
            }
            let close = close?;
            let inner = &toks[i + 1..close];
            let name = inner.iter().find_map(|t| match t.tok {
                Tok::Ident(n) => {
                    let name = crate::style::token::name_value(n);
                    name.starts_with("--").then_some(name)
                }
                _ => None,
            })?;
            let fallback = inner.iter().position(|t| t.tok == Tok::Comma).map(|c| {
                let from = inner.get(c + 1).map_or(toks[close].span.start, |t| t.span.start) as usize;
                value[from..toks[close].span.start as usize].trim().to_string()
            });
            let replacement = match custom.iter().rev().find(|(n, _)| **n == *name) {
                Some((_, v)) => substitute_within(v, custom, depth + 1, left)?,
                None => substitute_within(&fallback?, custom, depth + 1, left)?,
            };
            push_apart(&mut out, &value[last..toks[i].span.start as usize]);
            push_apart(&mut out, &replacement);
            last = toks[close].span.end as usize;
            i = close + 1;
            continue;
        }
        i += 1;
    }
    push_apart(&mut out, &value[last..]);
    Some(out)
}

/// Appends `text`'s tokens to `out`'s, with a comment between where the two would read as one token: what's
/// substituted is whole tokens, so `var(--a)px` with an `--a` of 20 is a number and a word, not a length.
pub(crate) fn push_apart(out: &mut String, text: &str) {
    let word = |c: char| c.is_alphanumeric() || !c.is_ascii() || matches!(c, '-' | '_' | '\\' | '%' | '.');
    let joins = match (out.chars().next_back(), text.chars().next()) {
        (Some(a), Some(b)) => {
            (word(a) || matches!(a, '#' | '@' | '+')) && (word(b) || b == '(') || a == '/' && b == '*'
        }
        _ => false,
    };
    if joins {
        out.push_str("/**/");
    }
    out.push_str(text);
}

/// Ordinary custom values keep the fast byte check; escaped function names need tokenization.
pub(crate) fn contains_var(value: &str) -> bool {
    if value.contains('\\') {
        tokenize(value)
            .iter()
            .any(|t| matches!(t.tok, Tok::Function(f) if crate::style::token::name_eq(f, "var")))
    } else {
        value.as_bytes().windows(4).any(|s| s.eq_ignore_ascii_case(b"var("))
    }
}

/// Whether `d` sets `color-scheme`, which the rest of an element's declarations may read.
fn sets_color_scheme(d: &Decl) -> bool {
    match d {
        Decl::ColorAdjust(props::ColorAdjustDecl::ColorScheme(_)) => true,
        Decl::Wide(name, _) | Decl::Pending { name, .. } => *name == "color-scheme",
        _ => false,
    }
}
