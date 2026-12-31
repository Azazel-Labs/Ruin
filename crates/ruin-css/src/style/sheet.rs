//! Style sheets: rules of selectors and declarations, parsed once, with a diagnostic for everything left out.

use std::sync::Arc;

mod blocks;
pub(crate) mod components;
mod functions;
mod imports;
mod inline;
mod keyframes;
mod layers;
mod nesting;
mod numbers;
mod pseudo;
mod scrollbars;
mod shared;
mod supports;
mod web;

use blocks::{at_rule_header_end, declaration_end, matching_brace, prelude_end, skip_statement};
pub use imports::layer_name;
pub use imports::{Import, MOST_IMPORTS, Place};
#[doc(hidden)]
pub use inline::with_declaration;
pub use numbers::{MOST_NUMBERS, NumberValue, ReadStyle};
pub use shared::{SharedSheet, parse_sheet_in, parse_sheet_shared};
#[doc(hidden)]
pub use shared::{SheetText, read_sheet_in};

use crate::dom::{Atoms, Diagnostic, SourceId, Span};

use crate::style::WEB;
use crate::style::animation::Keyframes;
use crate::style::props::{self, Decl, DeclError};
use crate::style::selector::{self, Selector};
use crate::style::token::{
    COMMENT_MARK, Tok, Token, lowercase, reuse_tokens, spare_tokens, tokenize, tokenize_into, tokenize_sheet,
};

/// Where a sheet comes from; author sheets win over the user-agent sheet whatever the specificity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    UserAgent,
    User,
    Author,
}

/// A declaration and where it was written.
#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    pub decl: Decl,
    pub span: Span,
    /// The declaration has the CSS !important annotation (not part of its value).
    pub important: bool,
}

/// When a rule applies to the elements it matches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Moment {
    #[default]
    Always,
    /// In `@starting-style`: only to what an element that wasn't drawn before transitions from.
    Starting,
    /// In `@-ruin-exit-style`: only to what an element that's leaving transitions to, taken out of the page or on its way to
    /// `display: none`.
    Exit,
}

impl Moment {
    /// The one that at-rule `name` (lowercase) is for.
    fn named(name: &str) -> Option<Moment> {
        match name {
            "starting-style" => Some(Moment::Starting),
            "-ruin-exit-style" => Some(Moment::Exit),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Rule {
    /// Innermost media group in this sheet, if conditional.
    pub media: Option<u32>,
    /// Innermost `@container` group in this sheet, if in one.
    pub container: Option<u32>,
    /// Innermost `@scope` in this sheet, if in one.
    pub scope: Option<u32>,
    /// Index into the sheet's layers, or its unlayered rules.
    pub layer: Option<u32>,
    /// When it applies: at all times, or as an element comes or goes.
    pub moment: Moment,
    pub selectors: Vec<Selector>,
    /// Shared with the copies of this rule other documents have of a sheet they share (see
    /// [`parse_sheet_shared`]).
    pub declarations: Arc<[Declaration]>,
    pub span: Span,
}

/// A layer declared in a sheet. Named siblings merge across sheets of the same origin.
#[derive(Clone, Debug)]
pub struct Layer {
    /// An earlier entry in the same sheet, or the origin's top level.
    pub parent: Option<u32>,
    /// None identifies a distinct anonymous layer.
    pub name: Option<Arc<str>>,
}

/// Every layer declaration in source order, including repeated names in conditional groups.
#[derive(Clone, Debug)]
pub struct LayerDeclaration {
    pub layer: u32,
    pub media: Option<u32>,
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct StyleSheet {
    /// A stylesheet-level media condition, such as an HTML style/link `media` attribute.
    pub condition: Option<crate::style::media::QueryList>,
    pub origin: Origin,
    pub source: SourceId,
    /// Its address, if it has one: a relative address in it is from there.
    pub address: Option<Arc<str>>,
    /// Its `@import`s, in order. The sheets they name are sheets of their own, which go before this one.
    pub imports: Vec<Import>,
    /// The `style` or `link` element it's of, whose parent an `@scope` without a selector is of.
    pub owner: Option<crate::dom::NodeId>,
    pub rules: Vec<Rule>,
    /// First declarations, including empty ordering statements.
    pub layers: Vec<Layer>,
    pub layer_declarations: Vec<LayerDeclaration>,
    pub media: Vec<crate::style::media::Group>,
    /// Its `@container` groups, nested ones after the groups they're in.
    pub containers: Vec<crate::style::container::Group>,
    /// Its `@scope` rules, nested ones after those they're in.
    pub scopes: Vec<crate::style::scope::Scope>,
    /// Whether it has a length in a container unit (`cqw` and so on) anywhere, so that its elements' styles
    /// follow their containers' sizes.
    pub container_units: bool,
    /// Its `@keyframes` rules, in source order; layer order precedes source order.
    pub keyframes: Vec<Keyframes>,
    /// Valid named counter definitions in source order. Each rule cascades as one unit.
    pub counter_styles: Vec<crate::style::counters::named::Rule>,
    /// Its valid `@property` registrations in source order; the last in cascade order wins.
    pub properties: Vec<crate::style::property::Rule>,
    /// Its `@position-try` rules, in source order; the last in cascade order of a name wins.
    pub position_tries: Vec<crate::style::anchor::PositionTryRule>,
    /// Its `@function` rules, in source order; the last in cascade order of a name wins.
    pub functions: Vec<crate::style::function::Function>,
    /// Its `@font-face` rules, in source order.
    pub font_faces: Vec<crate::style::font_face::FontFaceRule>,
    /// Its `@font-palette-values` and `@font-feature-values` rules.
    pub font_values: crate::style::font_rules::FontValueRules,
}

/// Parses a sheet. `base` is the byte offset of `text` in its source (for a `<style>` block inside a page).
pub fn parse_sheet(
    text: &str,
    source: SourceId,
    base: u32,
    origin: Origin,
    atoms: &mut Atoms,
    diags: &mut Vec<Diagnostic>,
) -> StyleSheet {
    parse_sheet_at(&Place::default(), text, source, base, origin, atoms, diags)
}

/// [`parse_sheet`], for a sheet in `place`.
pub(crate) fn parse_sheet_at(
    place: &Place,
    text: &str,
    source: SourceId,
    base: u32,
    origin: Origin,
    atoms: &mut Atoms,
    diags: &mut Vec<Diagnostic>,
) -> StyleSheet {
    #[cfg(test)]
    crate::cook::tests::check_parsed(place, text, base, origin);
    let mut parse = || parse_any_sheet(place, text, source, base, origin, atoms, diags);
    crate::style::address::within(place.address(), || match origin {
        Origin::UserAgent => props::user_agent(parse),
        _ => parse(),
    })
}

fn parse_any_sheet(
    place: &Place,
    text: &str,
    source: SourceId,
    base: u32,
    origin: Origin,
    atoms: &mut Atoms,
    diags: &mut Vec<Diagnostic>,
) -> StyleSheet {
    let mut toks = tokenize_sheet(text);
    if place.is_on_web() {
        toks = web::standard(toks);
    }
    let toks = nesting::flatten(toks, source, base, diags);
    let container_units = crate::style::values::has_container_units(&toks);
    // One declaration list's worth of memory, reused by every rule; each rule keeps an exact-size list.
    let mut decls = Vec::new();
    let mut block = Vec::new();
    let mut rules = Vec::new();
    let mut scrollbars = scrollbars::Scrollbars::default();
    let mut keyframes = Vec::new();
    let mut counter_styles = Vec::new();
    let mut properties = Vec::new();
    let mut position_tries = Vec::new();
    let mut font_faces = Vec::new();
    let mut font_values = crate::style::font_rules::FontValueRules::default();
    let mut functions = Vec::new();
    let mut layers = imports::Layers::default();
    let mut media_groups = Vec::new();
    let mut container_groups = Vec::new();
    // The nesting writes a scope around each run of rules it splits: one rule is one scope.
    let mut scopes = Vec::new();
    let mut scope_of = crate::hash::FastMap::default();
    // Explicit stack: adversarial nesting must not consume the Rust call stack.
    let mut stack = Vec::new();
    let (mut imports, mut layer, mut media) = imports::Imports::start(place, &mut layers, &mut media_groups);
    let mut container = None;
    let mut moment = Moment::Always;
    let mut scope = None;
    let mut limit = toks.len();
    let mut i = 0;
    let at = |span: Span| span.offset(base);
    loop {
        if i >= limit {
            let Some((next, end, parent, parent_media, parent_container, parent_moment, parent_scope)) = stack.pop()
            else {
                break;
            };
            i = next;
            limit = end;
            layer = parent;
            media = parent_media;
            container = parent_container;
            moment = parent_moment;
            scope = parent_scope;
            continue;
        }
        match toks[i].tok {
            Tok::Whitespace => i += 1,
            // In a block a `;` ends nothing; between a sheet's rules it's the start of the next one.
            Tok::Semicolon if !stack.is_empty() => i += 1,
            // What hid a page's sheet from the browsers before there were any.
            COMMENT_MARK if stack.is_empty() => i += 1,
            Tok::AtKeyword(name) => {
                let span = toks[i].span;
                // The prelude's end and its block's `}` (`limit` for a block never closed), each found once.
                let header = at_rule_header_end(&toks[..limit], i);
                let block_close = (header < limit && matches!(toks[header].tok, Tok::LBrace))
                    .then(|| matching_brace(&toks[..limit], header));
                let end = match block_close {
                    Some(close) => close + 1,
                    None if header < limit => header + 1,
                    None => header,
                }
                .min(limit);
                let lower = lowercase(name);
                if lower == "import" {
                    imports.rule(
                        text,
                        &toks[i + 1..header.min(end)],
                        (source, base, span),
                        stack.is_empty() && block_close.is_none(),
                        (layer, media),
                        &mut layers,
                        &mut media_groups,
                        atoms,
                        diags,
                    );
                    i = end;
                    continue;
                }
                // A sheet's encoding, and only at its start: it's text by the time it's here.
                if lower == "charset" && i == 0 {
                    i = end;
                    continue;
                }
                // Without its block it's no rule of the sheet, or (`@layer`) one that may be before them.
                if AT_RULES.contains(&&*lower) && block_close.is_some() {
                    imports.close();
                }
                if lower == "media" {
                    let open = header;
                    if open >= end || !matches!(toks[open].tok, Tok::LBrace) {
                        diags.push(Diagnostic::error(
                            "invalid-media",
                            source,
                            at(span),
                            "`@media` requires a query list and a block",
                        ));
                        i = end;
                        continue;
                    }
                    let query =
                        crate::style::media::QueryList::parse_reported(&toks[i + 1..open], source, at(span), diags);
                    let close = block_close.unwrap_or(limit);
                    if close == limit {
                        diags.push(Diagnostic::error(
                            "unclosed-block",
                            source,
                            at(toks[open].span),
                            "`{` is never closed",
                        ));
                    }
                    let id = media_groups.len() as u32;
                    media_groups.push(crate::style::media::Group { parent: media, query });
                    stack.push((end, limit, layer, media, container, moment, scope));
                    media = Some(id);
                    limit = close;
                    i = open + 1;
                    continue;
                }
                if lower == "container" {
                    let open = header;
                    if open >= end || !matches!(toks[open].tok, Tok::LBrace) {
                        diags.push(Diagnostic::error(
                            "invalid-container",
                            source,
                            at(span),
                            "`@container` requires a condition and a block",
                        ));
                        i = end;
                        continue;
                    }
                    let group = container_group(&toks[i + 1..open], container, source, at(span), diags);
                    let Some(group) = group else {
                        i = end;
                        continue;
                    };
                    let close = block_close.unwrap_or(limit);
                    if close == limit {
                        diags.push(Diagnostic::error(
                            "unclosed-block",
                            source,
                            at(toks[open].span),
                            "`{` is never closed",
                        ));
                    }
                    let id = container_groups.len() as u32;
                    container_groups.push(group);
                    stack.push((end, limit, layer, media, container, moment, scope));
                    container = Some(id);
                    limit = close;
                    i = open + 1;
                    continue;
                }
                if lower == "scope" {
                    let open = header;
                    if open >= end || !matches!(toks[open].tok, Tok::LBrace) {
                        diags.push(
                            Diagnostic::error("invalid-scope", source, at(span), "`@scope` needs a block")
                                .with_help("write `@scope (.card) { ... }`"),
                        );
                        i = end;
                        continue;
                    }
                    let id = match scope_of.get(&(span.start, scope)) {
                        Some(&id) => id,
                        None => {
                            let id = crate::style::scope::prelude(&toks[i + 1..open], scope, span, atoms);
                            let id = id.map(|s| {
                                scopes.push(s);
                                scopes.len() as u32 - 1
                            });
                            let id = id
                                .map_err(|e| {
                                    let mut d = Diagnostic::error(
                                        "invalid-scope",
                                        source,
                                        at(e.span),
                                        format!("{}; the `@scope`'s rules are ignored", e.message),
                                    );
                                    d.help = e.help;
                                    diags.push(d);
                                })
                                .ok();
                            scope_of.insert((span.start, scope), id);
                            id
                        }
                    };
                    let Some(id) = id else {
                        i = end;
                        continue;
                    };
                    let close = block_close.unwrap_or(limit);
                    if close == limit {
                        diags.push(unclosed_rule(source, at(toks[open].span)));
                    }
                    stack.push((end, limit, layer, media, container, moment, scope));
                    scope = Some(id);
                    limit = close;
                    i = open + 1;
                    continue;
                }
                if lower == "supports" {
                    let open = header;
                    let condition = if open < end && matches!(toks[open].tok, Tok::LBrace) {
                        supports::evaluate(text, &toks[i + 1..open], atoms, place.is_on_web())
                    } else {
                        None
                    };
                    match condition {
                        Some(true) => {
                            let close = block_close.unwrap_or(limit);
                            if close == limit {
                                diags.push(Diagnostic::error(
                                    "unclosed-block",
                                    source,
                                    at(toks[open].span),
                                    "`{` is never closed",
                                ));
                            }
                            stack.push((end, limit, layer, media, container, moment, scope));
                            limit = close;
                            i = open + 1;
                            continue;
                        }
                        Some(false) => {}
                        None => diags.push(Diagnostic::error(
                            "invalid-supports",
                            source,
                            at(span),
                            "expected a feature condition and block; combine parenthesized tests with `not`, `and` or `or`",
                        )),
                    }
                    i = end;
                    continue;
                }
                if lower == "layer" {
                    let open = (header < end && matches!(toks[header].tok, Tok::LBrace)).then_some(header);
                    let prelude_end = open.unwrap_or_else(|| {
                        if end > i && matches!(toks[end - 1].tok, Tok::Semicolon) {
                            end - 1
                        } else {
                            end
                        }
                    });
                    match layers::names(&toks[i + 1..prelude_end], open.is_some()) {
                        Some(names) => {
                            let mut nested = layer;
                            for name in names {
                                if open.is_none() && stack.is_empty() {
                                    imports.declare(&name, None);
                                }
                                nested = Some(layers.register(layer, media, name));
                            }
                            if let Some(open) = open {
                                let close = block_close.unwrap_or(limit);
                                if close == limit {
                                    diags.push(Diagnostic::error(
                                        "unclosed-block",
                                        source,
                                        at(toks[open].span),
                                        "`{` is never closed",
                                    ));
                                }
                                stack.push((end, limit, layer, media, container, moment, scope));
                                layer = nested;
                                limit = close;
                                i = open + 1;
                                continue;
                            }
                        }
                        None => diags.push(Diagnostic::error(
                            "invalid-layer",
                            source,
                            at(span),
                            "expected one layer name (or none) before a block, or comma-separated names before `;`",
                        )),
                    }
                    i = end;
                    continue;
                }
                if let Some(when) = Moment::named(&lower) {
                    let empty = toks[i + 1..header.min(end)]
                        .iter()
                        .all(|t| matches!(t.tok, Tok::Whitespace));
                    if header >= end || !matches!(toks[header].tok, Tok::LBrace) || !empty {
                        let code = match when {
                            Moment::Exit => "invalid-exit-style",
                            _ => "invalid-starting-style",
                        };
                        diags.push(
                            Diagnostic::error(
                                code,
                                source,
                                at(span),
                                format!("`@{lower}` takes a block and nothing before it; its rules are ignored"),
                            )
                            .with_help(format!(
                                "write `@{lower} {{ .toast {{ opacity: 0 }} }}`, or nest it in the rule"
                            )),
                        );
                        i = end;
                        continue;
                    }
                    let close = block_close.unwrap_or(limit);
                    if close == limit {
                        diags.push(unclosed_rule(source, at(toks[header].span)));
                    }
                    stack.push((end, limit, layer, media, container, moment, scope));
                    moment = when;
                    limit = close;
                    i = header + 1;
                    continue;
                }
                if lower == "counter-style" {
                    if let Some(mut rule) =
                        crate::style::counters::named::rule(&toks[i + 1..end], source, base, span, diags)
                    {
                        rule.layer = layer;
                        rule.media = media;
                        counter_styles.push(rule);
                    }
                    i = end;
                    continue;
                }
                if lower == "property" {
                    if let Some(mut rule) =
                        crate::style::property::rule(text, &toks[i + 1..end], source, base, span, diags)
                    {
                        rule.layer = layer;
                        rule.media = media;
                        properties.push(rule);
                    }
                    i = end;
                    continue;
                }
                if lower == "position-try" {
                    if let Some(mut rule) = parse_position_try(text, &toks[i + 1..end], source, base, span, diags) {
                        rule.layer = layer;
                        rule.media = media;
                        position_tries.push(rule);
                    }
                    i = end;
                    continue;
                }
                if lower == "function" {
                    let mut reader = functions::Reader {
                        text,
                        source,
                        base,
                        atoms,
                        media: &mut media_groups,
                        containers: &mut container_groups,
                        diags,
                    };
                    functions.extend(reader.rule(&toks[i + 1..end], span, media, layer));
                    i = end;
                    continue;
                }
                if lower == "font-face" {
                    if let Some(mut rule) =
                        crate::style::font_face::rule(text, &toks[i + 1..end], source, base, span, diags)
                    {
                        rule.layer = layer;
                        rule.media = media;
                        font_faces.push(rule);
                    }
                    i = end;
                    continue;
                }
                if lower == "font-palette-values" {
                    if let Some(mut rule) =
                        crate::style::font_rules::palette(&toks[i + 1..end], source, base, span, diags)
                    {
                        rule.layer = layer;
                        rule.media = media;
                        font_values.palettes.push(rule);
                    }
                    i = end;
                    continue;
                }
                if lower == "font-feature-values" {
                    if let Some(mut rule) =
                        crate::style::font_rules::features(&toks[i + 1..end], source, base, span, diags)
                    {
                        rule.layer = layer;
                        rule.media = media;
                        font_values.features.push(rule);
                    }
                    i = end;
                    continue;
                }
                if lower == "keyframes" {
                    if let Some(mut k) = keyframes::parse(text, &toks[i + 1..end], source, base, span, diags) {
                        k.layer = layer;
                        k.media = media;
                        if let Some(sheet) = place.address() {
                            keyframes::own_addresses(&mut k, sheet);
                        }
                        keyframes.push(k);
                    }
                    i = end;
                    continue;
                }
                let help = "use supported style rules, @import, @layer, @scope, @supports, @media, @container, @starting-style, @-ruin-exit-style, @counter-style, @property, @keyframes, @position-try, @function, @font-face, @font-palette-values or @font-feature-values";
                diags.push(
                    Diagnostic::warning(
                        "unsupported-at-rule",
                        source,
                        at(span),
                        format!("`@{name}` isn't supported; its rules are ignored"),
                    )
                    .with_help(help),
                );
                i = end;
            }
            _ => {
                let start = i;
                let open = prelude_end(&toks[..limit], i, stack.is_empty());
                // A rule starts with what isn't one's: it's ignored with it, as in every browser.
                let stray = match toks[i].tok {
                    Tok::RBrace => Some((
                        "stray-brace",
                        "`}` without a matching `{`; the rule after it is ignored",
                    )),
                    Tok::Semicolon => Some(("stray-semicolon", "`;` between two rules; the rule after it is ignored")),
                    _ => None,
                };
                if let Some((code, message)) = stray {
                    // (A `;` after the last rule takes nothing with it.)
                    if matches!(toks[i].tok, Tok::RBrace)
                        || toks[i + 1..].iter().any(|t| !matches!(t.tok, Tok::Whitespace))
                    {
                        diags.push(Diagnostic::error(code, source, at(toks[i].span), message).with_help("remove it"));
                    }
                    i = match open < limit {
                        true => matching_brace(&toks[..limit], open) + 1,
                        false => limit,
                    };
                    continue;
                }
                if open >= limit || !matches!(toks[open].tok, Tok::LBrace) {
                    diags.push(Diagnostic::error(
                        "expected-block",
                        source,
                        at(toks[i].span),
                        "selector without a `{ ... }` block",
                    ));
                    i = open + 1;
                    continue;
                }
                let close = matching_brace(&toks[..limit], open);
                let span = Span {
                    start: toks[start].span.start,
                    end: toks.get(close).map_or(text.len() as u32, |t| t.span.end),
                };
                if close >= limit {
                    diags.push(unclosed_rule(source, at(toks[open].span)));
                }
                let body = &toks[open + 1..close.min(limit)];
                let mut selector_warnings = Vec::new();
                let list = &toks[start..open];
                let parsed = if place.is_on_web() && selector::has_web_parts(list) {
                    let mut unused = Vec::new();
                    let parsed = selector::parse_web_list(list, atoms, &mut selector_warnings, &mut unused);
                    for e in unused {
                        let message = format!("{}; the selector is ignored", e.message);
                        diags.push(Diagnostic::warning("unsupported-selector", source, at(e.span), message));
                    }
                    parsed
                } else {
                    selector::parse_list_reported(list, atoms, &mut selector_warnings)
                };
                match parsed {
                    // All it's for is what Ruin has none of.
                    Ok(selectors) if selectors.is_empty() => imports.close(),
                    Ok(selectors) => {
                        imports.close();
                        parse_block_into(text, body, source, base, diags, &mut decls, &mut block);
                        // Moved into a list of their exact size; `block` keeps its memory for the next rule.
                        let rule = Rule {
                            media,
                            container,
                            scope,
                            layer,
                            moment,
                            selectors,
                            declarations: block.drain(..).collect(),
                            span: at(span),
                        };
                        pseudo::push(&mut rules, rule, text, source, base, diags);
                    }
                    Err(e) if !place.is_on_web() && scrollbars.take(list, &e, diags) => {}
                    Err(e) => {
                        let espan = if e.span == Span::default() {
                            toks[start].span
                        } else {
                            e.span
                        };
                        let mut d = Diagnostic::error(
                            "unsupported-selector",
                            source,
                            at(espan),
                            format!("{}; the rule is ignored", e.message),
                        );
                        d.help = e.help;
                        diags.push(d);
                    }
                }
                for e in selector_warnings {
                    let mut d = Diagnostic::error(
                        "discarded-selector",
                        source,
                        at(e.span),
                        format!("{}; this branch of :is() or :where() is ignored", e.message),
                    );
                    d.help = e.help;
                    diags.push(d);
                }
                i = close + 1;
            }
        }
    }
    // What `if()`s ask of the page's environment changes styles as `@media` does, so it's kept with those.
    media_groups.extend(
        crate::style::function::media_tests(&toks)
            .into_iter()
            .map(|query| crate::style::media::Group { parent: None, query }),
    );
    if origin == Origin::UserAgent {
        user_agent_values(&mut rules);
    }
    scrollbars.report(&rules, source, base, diags);
    // Kept as long as the document.
    rules.shrink_to_fit();
    StyleSheet {
        condition: None,
        origin,
        source,
        address: place.address().cloned(),
        imports: imports.list,
        owner: None,
        rules,
        keyframes,
        counter_styles,
        properties,
        position_tries,
        functions,
        font_faces,
        font_values,
        layers: layers.layers,
        layer_declarations: layers.declarations,
        media: media_groups,
        containers: container_groups,
        scopes,
        container_units,
    }
}

/// The at-rules a sheet's `@import`s have to be before.
const AT_RULES: [&str; 15] = [
    "media",
    "scope",
    "function",
    "container",
    "supports",
    "layer",
    "starting-style",
    "-ruin-exit-style",
    "counter-style",
    "property",
    "position-try",
    "font-face",
    "font-palette-values",
    "font-feature-values",
    "keyframes",
];

/// An `@container`'s name and condition, reporting what's wrong with them: `None` when its rules are ignored.
fn container_group(
    prelude: &[Token<'_>],
    parent: Option<u32>,
    source: SourceId,
    at: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<crate::style::container::Group> {
    use crate::style::container::{Group, PreludeError};
    match Group::parse(prelude, parent) {
        Ok(group) => Some(group),
        Err(PreludeError::Unknown(group)) => {
            diags.push(
                Diagnostic::warning(
                    "unsupported-container-feature",
                    source,
                    at,
                    "a container query feature is unsupported or has an invalid value; it's unknown, even under `not`",
                )
                .with_help("query width, height, inline-size, block-size, aspect-ratio or orientation, or scroll-state() with scrollable, scrolled or snapped; style() queries and scroll-state(stuck) aren't supported"),
            );
            Some(group)
        }
        Err(PreludeError::Invalid) => {
            diags.push(
                Diagnostic::error(
                    "invalid-container",
                    source,
                    at,
                    "expected an optional container name, then a condition of size features in parentheses or scroll-state(); the rules are ignored",
                )
                .with_help("for example `@container sidebar (width > 400px)`"),
            );
            None
        }
    }
}

/// The user agent's own values where they differ from a page's declaring the same: its `user-select` gives way to
/// a page's (see [`UserSelect`](crate::style::computed::UserSelect)).
fn user_agent_values(rules: &mut [Rule]) {
    for rule in rules {
        if rule
            .declarations
            .iter()
            .any(|d| matches!(d.decl, Decl::UserSelect(Some(_))))
        {
            let mut decls = rule.declarations.to_vec();
            for d in &mut decls {
                if let Decl::UserSelect(Some(v)) = &mut d.decl {
                    *v = v.user_agent();
                }
            }
            rule.declarations = decls.into();
        }
    }
}

/// A `@position-try <dashed-ident> { ... }` rule, of `toks` after the `@position-try`: its declarations of the
/// properties it can set, each other one reported.
fn parse_position_try(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<crate::style::anchor::PositionTryRule> {
    let at = |s: Span| s.offset(base);
    let mut k = 0;
    while toks.get(k).is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
        k += 1;
    }
    let name = match toks.get(k).and_then(|t| match t.tok {
        Tok::Ident(n) => crate::style::anchor::AnchorName::of(n),
        _ => None,
    }) {
        Some(name) => name,
        None => {
            diags.push(
                Diagnostic::error(
                    "expected-position-try-name",
                    source,
                    at(span),
                    "`@position-try` needs a dashed name",
                )
                .with_help("write `@position-try --name { top: anchor(bottom); }`"),
            );
            return None;
        }
    };
    let open = (k..toks.len()).find(|&j| matches!(toks[j].tok, Tok::LBrace))?;
    let close = matching_brace(toks, open);
    let mut kept = Vec::new();
    for d in parse_block(text, &toks[open + 1..close.min(toks.len())], source, base, diags) {
        let written = &text[(d.span.start - base) as usize..(d.span.end - base) as usize];
        let property = written.split(':').next().unwrap_or(written).trim();
        if d.important {
            diags.push(Diagnostic::warning(
                "important-position-try",
                source,
                d.span,
                "an !important declaration is invalid in `@position-try` and is ignored",
            ));
        } else if crate::style::calc::tree::pending(&d.decl) {
            diags.push(crate::style::calc::tree::unsupported_in(
                source,
                d.span,
                "`@position-try`",
            ));
        } else if crate::style::calc::random::pending(&d.decl) {
            diags.push(crate::style::calc::random::unsupported_in(
                source,
                d.span,
                "`@position-try`",
            ));
        } else if crate::style::function::pending(&d.decl) {
            diags.push(crate::style::function::unsupported_in(
                source,
                d.span,
                "`@position-try`",
            ));
        } else if !crate::style::anchor::tried_property(&lowercase(property)) {
            diags.push(
                Diagnostic::warning(
                    "not-in-position-try",
                    source,
                    d.span,
                    format!("`@position-try` can't set `{property}`; it's ignored"),
                )
                .with_help(
                    "it sets insets, margins, sizes, align-self, justify-self, position-anchor and position-area",
                ),
            );
        } else {
            kept.push(d.decl);
        }
    }
    Some(crate::style::anchor::PositionTryRule {
        media: None,
        layer: None,
        name,
        declarations: kept.into(),
    })
}

/// Parses a `style` attribute's declarations; `base` is the offset of the value in the page.
pub fn parse_inline(text: &str, source: SourceId, base: u32, diags: &mut Vec<Diagnostic>) -> Vec<Declaration> {
    let mut out = Vec::new();
    parse_inline_into(text, source, base, diags, &mut InlineScratch::default(), &mut out);
    out
}

/// What a `style` attribute declares, on a page of the web's or not ([`Place::on_web`]), saying nothing of what's wrong
/// with it.
#[doc(hidden)]
pub fn read_inline(text: &str, web: bool) -> Vec<Declaration> {
    let mut out = Vec::new();
    let mut scratch = InlineScratch::default();
    scratch.set_web(web);
    parse_inline_into(text, SourceId(0), 0, &mut Vec::new(), &mut scratch, &mut out);
    out
}

/// The lists [`parse_inline_into`] keeps between calls, so that parsing allocates only what the declarations
/// keep once they've grown.
#[derive(Clone, Debug, Default)]
pub struct InlineScratch {
    toks: Vec<Token<'static>>,
    decls: Vec<Decl>,
    /// Whether the attributes are a page's of the web's ([`Place::on_web`]).
    web: bool,
}

impl InlineScratch {
    pub(crate) fn set_web(&mut self, web: bool) {
        self.web = web;
    }
}

/// [`parse_inline`], appending to `out`. Returns whether the text has a length in a container unit.
pub fn parse_inline_into(
    text: &str,
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
    scratch: &mut InlineScratch,
    out: &mut Vec<Declaration>,
) -> bool {
    let mut toks = reuse_tokens(&mut scratch.toks);
    tokenize_into(text, &mut toks);
    if WEB && scratch.web {
        toks = web::standard(toks);
    }
    parse_block_into(text, &toks, source, base, diags, &mut scratch.decls, out);
    let units = crate::style::values::has_container_units(&toks);
    scratch.toks = spare_tokens(toks);
    units
}

/// The error for a style rule whose `{`, at `span`, has no `}`.
fn unclosed_rule(source: SourceId, span: Span) -> Diagnostic {
    Diagnostic::error("unclosed-block", source, span, "`{` is never closed").with_help("add `}` where the rule ends")
}

fn parse_block(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
) -> Vec<Declaration> {
    let mut out = Vec::new();
    parse_block_into(text, toks, source, base, diags, &mut Vec::new(), &mut out);
    out
}

/// [`parse_block`], appending to `out`, with `decls` for each declaration's.
fn parse_block_into(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
    decls: &mut Vec<Decl>,
    out: &mut Vec<Declaration>,
) {
    let mut i = 0;
    while i < toks.len() {
        let end = declaration_end(toks, i);
        let one = &toks[i..end];
        i = end + 1;
        // The last one can end inside a bracket, which is closed there.
        if end == toks.len()
            && let Some((whole, open)) = blocks::closed(one)
        {
            diags.push(blocks::unclosed_bracket(source, open.tok, open.span.offset(base)));
            declaration(text, &whole, source, base, diags, decls, out);
            continue;
        }
        declaration(text, one, source, base, diags, decls, out);
    }
}

fn declaration(
    text: &str,
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    diags: &mut Vec<Diagnostic>,
    decls: &mut Vec<Decl>,
    out: &mut Vec<Declaration>,
) {
    decls.clear();
    let toks = {
        let mut t = toks;
        while t.first().is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
            t = &t[1..];
        }
        while t.last().is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
            t = &t[..t.len() - 1];
        }
        t
    };
    let Some(first) = toks.first() else { return };
    let decl_span = Span {
        start: first.span.start,
        end: toks.last().unwrap().span.end,
    };
    let at = |s: Span| s.offset(base);
    let Tok::Ident(raw_name) = first.tok else {
        diags.push(
            Diagnostic::error(
                "expected-declaration",
                source,
                at(decl_span),
                "expected `property: value`",
            )
            .with_help("declarations are separated by `;`"),
        );
        return;
    };
    let name_span = first.span;
    let mut k = 1;
    while toks.get(k).is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
        k += 1;
    }
    if toks.get(k).map(|t| t.tok) != Some(Tok::Colon) {
        diags.push(
            Diagnostic::error(
                "expected-colon",
                source,
                at(decl_span),
                format!("`{raw_name}` must be followed by `:`"),
            )
            .with_help(format!("write `{raw_name}: value;`")),
        );
        return;
    }
    let mut value = &toks[k + 1..];
    while value.first().is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
        value = &value[1..];
    }
    // Priority is the last two non-whitespace tokens; comments tokenize as whitespace.
    let important = if matches!(value.last().map(|t| t.tok), Some(Tok::Ident(s)) if crate::style::token::name_eq(s, "important"))
    {
        value[..value.len() - 1]
            .iter()
            .rposition(|t| !matches!(t.tok, Tok::Whitespace))
            .filter(|&i| value[i].tok == Tok::Delim('!'))
    } else {
        None
    };
    if let Some(at) = important {
        value = &value[..at];
        while value.last().is_some_and(|t| matches!(t.tok, Tok::Whitespace)) {
            value = &value[..value.len() - 1];
        }
    }
    let important = important.is_some();
    let Some(uses_var) = components::value(value) else {
        diags.push(Diagnostic::error(
            "invalid-value",
            source,
            at(decl_span),
            "invalid declaration value: check balanced delimiters, var() arguments and !important",
        ));
        return;
    };
    let raw_value = match (value.first(), value.last()) {
        (Some(a), Some(b)) => &text[a.span.start as usize..b.span.end as usize],
        _ => "",
    };
    let custom_name = crate::style::token::name_value(raw_name);
    if custom_name.starts_with("--") {
        if custom_name.len() == 2 {
            diags.push(Diagnostic::error(
                "invalid-property",
                source,
                at(name_span),
                "a custom property needs a name after `--`",
            ));
            return;
        }
        out.push(Declaration {
            decl: match props::CssWide::parse(value) {
                Some(keyword) => Decl::CustomWide(Arc::from(custom_name), keyword),
                None => Decl::Custom(Arc::from(custom_name), Arc::from(raw_value.trim())),
            },
            span: at(decl_span),
            important,
        });
        return;
    }
    let name = lowercase(raw_name);
    if value.is_empty() {
        diags.push(Diagnostic::error(
            "empty-value",
            source,
            at(decl_span),
            format!("`{name}` has no value"),
        ));
        return;
    }
    // `content: attr(title)` stays as it is, and follows the attribute without the element's style made again.
    let uses_var = uses_var && !(name == "content" && props::parse(&name, value).is_ok());
    let result = if uses_var {
        // Whether `light-dark()`, `sibling-index()`, `sibling-count()` and `random()` make a valid value is known
        // now when there's no `var()` or `env()`: with each of `light-dark()`'s branches, and the first of one child.
        let counted = crate::style::calc::tree::replace(raw_value, || (1, 1));
        let counted = counted.as_deref().unwrap_or(raw_value);
        let drawn = crate::style::calc::random::replace(counted, &mut Default::default(), &mut false);
        let checked = drawn.as_deref().unwrap_or(counted);
        props::lookup(&name)
            .and_then(|spec| crate::style::cascade::check_light_dark(spec.name, checked).map(|()| spec))
            .map(|spec| {
                decls.push(Decl::Pending {
                    name: spec.name,
                    value: Arc::from(raw_value),
                })
            })
    } else {
        props::parse_onto(&name, value, decls)
    };
    // A transition of a property Ruin doesn't animate is kept (the others in its list still run) and reported:
    // the property changes at once.
    for d in decls.iter() {
        if let Decl::TransitionProperty(list) = d {
            for p in list.iter() {
                if let crate::style::transition::TransitionProperty::Other(n) = p {
                    let value_span = Span {
                        start: value[0].span.start,
                        end: value.last().unwrap().span.end,
                    };
                    diags.push(
                        Diagnostic::warning(
                            "not-animated",
                            source,
                            at(value_span),
                            format!("`{n}` doesn't transition in Ruin; it changes at once"),
                        )
                        .with_help(keyframes::animated_help()),
                    );
                }
            }
        }
    }
    match result {
        Ok(()) => out.extend(decls.drain(..).map(|decl| Declaration {
            decl,
            span: at(decl_span),
            important,
        })),
        Err(e) => {
            let value_span = Span {
                start: value[0].span.start,
                end: value.last().unwrap().span.end,
            };
            diags.push(decl_error(&name, raw_value, e, source, at(name_span), at(value_span)));
        }
    }
}

/// The diagnostic for a declaration Ruin can't use.
pub fn decl_error(
    name: &str,
    value: &str,
    e: DeclError,
    source: SourceId,
    name_span: Span,
    value_span: Span,
) -> Diagnostic {
    match e {
        DeclError::Unknown { .. } if props::not_yet(name) => Diagnostic::warning(
            "unsupported-property",
            source,
            name_span,
            format!("`{name}` isn't supported yet and is ignored"),
        )
        .with_help(props::INSTEAD),
        DeclError::Unknown { suggestion } => Diagnostic::error(
            "unknown-property",
            source,
            name_span,
            format!("`{name}` isn't a property Ruin knows"),
        )
        .with_help(match suggestion {
            Some(s) => format!("did you mean `{s}`?"),
            None => "`ruin spec` lists the supported properties".into(),
        }),
        DeclError::Unsupported { reason } => Diagnostic::warning(
            "unsupported-property",
            source,
            name_span,
            format!("`{name}` isn't supported and is ignored"),
        )
        .with_help(reason),
        DeclError::Planned { milestone } => Diagnostic::warning(
            "planned-property",
            source,
            name_span,
            format!("`{name}` is planned for {milestone} and ignored until then"),
        ),
        DeclError::Invalid { syntax } => Diagnostic::error(
            "invalid-value",
            source,
            value_span,
            format!("`{value}` isn't a valid value for `{name}`"),
        )
        .with_help(match keyword(value, syntax) {
            Some(k) => format!("did you mean `{k}`? `{name}` takes {syntax}"),
            None => format!("`{name}` takes {syntax}"),
        }),
        DeclError::UnsupportedValue { reason } => Diagnostic::warning(
            "unsupported-value",
            source,
            value_span,
            format!("`{name}: {value}` isn't supported and is ignored"),
        )
        .with_help(reason),
    }
}

/// Whether `text`, an `@supports` condition, holds; `None` when it isn't one.
pub(crate) fn supports(text: &str, atoms: &mut Atoms) -> Option<bool> {
    supports::evaluate(text, &tokenize(text), atoms, false)
}

/// The keyword of `syntax` that `value`, one word, is likely a typo of.
fn keyword<'a>(value: &str, syntax: &'a str) -> Option<&'a str> {
    let value = value.trim().to_ascii_lowercase();
    let letters = |s: &str| s.starts_with(|c: char| c.is_ascii_alphabetic()) && !s.contains('(');
    if value.len() < 3 || !letters(&value) || !crate::style::token::is_ident(&value) {
        return None;
    }
    // What's in angle brackets names a kind of value, and a word before a parenthesis a function.
    let words = syntax
        .split(|c: char| c.is_whitespace() || "[]|&?#*+,".contains(c))
        .filter(|w| letters(w) && w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    crate::dom::diag::suggest(&value, words).filter(|k| *k != value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::values::{ColorValue, Length};

    fn sheet(css: &str) -> (StyleSheet, Vec<Diagnostic>) {
        let mut atoms = Atoms::default();
        let mut diags = Vec::new();
        let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags);
        (s, diags)
    }

    fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
        d.iter().map(|d| d.code).collect()
    }

    #[test]
    fn parses_rules_and_declarations() {
        let (s, d) = sheet(":root { --accent: #f00 } .a, b > i { color: red; padding: 1px 2px; color: var(--accent) }");
        assert!(d.is_empty(), "{d:?}");
        assert_eq!(s.rules.len(), 2);
        let r = &s.rules[1];
        assert_eq!(r.selectors.len(), 2);
        assert_eq!(r.declarations.len(), 6);
        assert!(matches!(&r.declarations[0].decl, Decl::Color(ColorValue::Color(_))));
        assert!(matches!(&r.declarations[5].decl, Decl::Pending { name: "color", .. }));
        assert!(matches!(&s.rules[0].declarations[0].decl, Decl::Custom(n, v) if &**n == "--accent" && &**v == "#f00"));
    }

    #[test]
    fn keeps_going_past_mistakes() {
        let css = "@media (x) { a { color: red } }\na { colr: red; width: banana; box-decoration-break: clone; color: blue !important }\np || q { color: red }\nb { margin: 0 }";
        let (s, d) = sheet(css);
        assert_eq!(
            codes(&d),
            [
                "unsupported-media-feature",
                "unknown-property",
                "invalid-value",
                "unsupported-property",
                "unsupported-selector"
            ]
        );
        assert_eq!(s.rules.len(), 3);
        assert!(s.rules[0].media.is_some());
        assert_eq!(s.rules[1].declarations.len(), 1);
        assert_eq!(s.rules[2].declarations.len(), 4);
        // The invalid value's span covers the value.
        let inv = &d[2];
        assert_eq!(&css[inv.span.start as usize..inv.span.end as usize], "banana");
    }

    /// CSS that's right but that Ruin doesn't support yet is a warning, never called unknown or taken for a typo.
    #[test]
    fn css_ruin_doesnt_support_yet_isnt_unknown() {
        let (s, d) = sheet("a { zoom: 2; shape-rendering: auto; font-language-override: 'SRB'; color: red }");
        assert_eq!(codes(&d), ["unsupported-property"; 3]);
        assert!(d.iter().all(|d| d.severity == crate::dom::Severity::Warning), "{d:?}");
        assert!(
            !d.iter().any(|d| d.help.as_deref().unwrap().contains("did you mean")),
            "{d:?}"
        );
        assert_eq!(s.rules[0].declarations.len(), 1);
        let (_, d) = sheet("a { font-langage-override: normal }");
        assert_eq!(codes(&d), ["unknown-property"]);
        assert!(props::NOT_YET.is_sorted());
    }

    /// A misspelled keyword is an error naming the one it's close to, and real `display` values Ruin leaves out
    /// say what to use.
    #[test]
    fn misspelled_keywords_get_a_suggestion() {
        for (css, fix) in [
            ("a { display: flexx }", "did you mean `flex`?"),
            ("a { position: absolut }", "did you mean `absolute`?"),
        ] {
            let (_, d) = sheet(css);
            assert_eq!(codes(&d), ["invalid-value"], "{css}");
            assert!(d[0].help.as_deref().unwrap().starts_with(fix), "{css}: {d:?}");
        }
        let (_, d) = sheet("a { width: banana } b { width: 3 } c { display: block none }");
        assert!(
            !d.iter().any(|d| d.help.as_deref().unwrap().contains("did you mean")),
            "{d:?}"
        );
        let (_, d) = sheet("a { display: block ruby } b { display: run-in } c { display: -moz-box }");
        assert_eq!(codes(&d), ["unsupported-value"; 3]);
        assert_eq!(
            d[0].help.as_deref(),
            Some("this display combination is not implemented")
        );
    }

    #[test]
    fn inline_style_spans_point_into_the_page() {
        let mut diags = Vec::new();
        let decls = parse_inline("width: 10px; heigth: 2px", SourceId(0), 100, &mut diags);
        assert_eq!(
            decls[0].decl,
            Decl::Width(crate::style::values::Size::Length(Length::Px(10.0)))
        );
        assert_eq!(diags[0].span, Span::new(113, 119));
    }

    #[test]
    fn position_try_rules_keep_what_they_can_set() {
        let (s, d) = sheet(
            "@position-try --below { top: anchor(bottom); color: red; width: 10px !important; position-area: bottom } \
             @position-try { top: 0 }",
        );
        assert_eq!(
            codes(&d),
            [
                "not-in-position-try",
                "important-position-try",
                "expected-position-try-name"
            ]
        );
        assert_eq!(s.position_tries.len(), 1);
        let r = &s.position_tries[0];
        assert_eq!(r.name, crate::style::anchor::AnchorName::new("--below"));
        assert_eq!(r.declarations.len(), 2);
    }
}
