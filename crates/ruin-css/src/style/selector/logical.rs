//! Logical pseudo-classes and their bounded complex-selector argument lists.

use super::*;

#[cfg(test)]
mod complex_tests;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Logical {
    Not(Vec<Selector>),
    Is(Vec<Selector>),
    Where(Vec<Selector>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SubjectKey {
    Id(Atom),
    Class(Atom),
    Tag(Atom),
    /// An attribute it has, whatever its value.
    Attr(Atom),
}

impl Logical {
    pub fn arguments(&self) -> &[Selector] {
        match self {
            Self::Not(v) | Self::Is(v) | Self::Where(v) => v,
        }
    }

    pub(super) fn matches(&self, tree: &Tree, node: NodeId, ma: &MatchAtoms, key: Option<[u32; 3]>) -> bool {
        let any = self.arguments().iter().any(|s| match_from(s, 0, tree, node, ma, key));
        if matches!(self, Self::Not(_)) { !any } else { any }
    }
}

impl Compound {
    /// A union of buckets that contains every possible match; false means a universal bucket is needed.
    pub(crate) fn candidate_keys(&self, out: &mut Vec<SubjectKey>) -> bool {
        if self.impossible {
            return true;
        }
        let key = self
            .id
            .map(SubjectKey::Id)
            .or_else(|| self.classes.first().copied().map(SubjectKey::Class))
            .or_else(|| self.tag.map(SubjectKey::Tag))
            .or_else(|| self.attrs.first().map(|a| SubjectKey::Attr(a.name)));
        if let Some(key) = key {
            if !out.contains(&key) {
                out.push(key);
            }
            return true;
        }
        for logic in &self.logical {
            if matches!(logic, Logical::Not(_)) {
                continue;
            }
            let start = out.len();
            if logic.arguments().iter().all(|s| s.subject().candidate_keys(out)) {
                return true;
            }
            out.truncate(start);
        }
        for nth in &self.filtered_nth {
            let start = out.len();
            if nth.of.iter().all(|s| s.subject().candidate_keys(out)) {
                return true;
            }
            out.truncate(start);
        }
        false
    }

    /// Whether it matches no element but a scope's root (`:scope`, or `:where(:scope)`).
    pub(crate) fn is_scope_root(&self) -> bool {
        self.pseudos.contains(&Pseudo::ScopeRoot)
            || self.logical.iter().any(|l| {
                !matches!(l, Logical::Not(_))
                    && !l.arguments().is_empty()
                    && l.arguments().iter().all(|s| s.subject().is_scope_root())
            })
    }

    /// Visits this compound and every compound in its logical, position-filter and `:has()` arguments.
    pub fn visit(&self, f: &mut impl FnMut(&Compound)) {
        f(self);
        for selectors in self
            .logical
            .iter()
            .map(Logical::arguments)
            .chain(self.filtered_nth.iter().map(|n| n.of.as_slice()))
            .chain(self.has.iter().map(Has::arguments))
        {
            for s in selectors {
                for (c, _) in &s.parts {
                    c.visit(f);
                }
            }
        }
    }
}

/// Split only at commas outside functions and attribute tests.
pub(super) fn items<'t, 'a>(toks: &'t [Token<'a>]) -> impl Iterator<Item = &'t [Token<'a>]> {
    let mut remaining = Some(toks);
    std::iter::from_fn(move || {
        let toks = remaining.take()?;
        let mut depth = 0u32;
        for (i, t) in toks.iter().enumerate() {
            match t.tok {
                Tok::Function(_) | Tok::LParen | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => depth = depth.saturating_sub(1),
                Tok::Comma if depth == 0 => {
                    remaining = Some(&toks[i + 1..]);
                    return Some(&toks[..i]);
                }
                _ => {}
            }
        }
        Some(toks)
    })
}

pub(super) fn close(toks: &[Token<'_>], open: usize) -> Result<usize, SelectorError> {
    let mut depth = 0u32;
    for (i, t) in toks.iter().enumerate().skip(open) {
        match t.tok {
            Tok::Function(_) | Tok::LParen => depth += 1,
            Tok::RParen => {
                depth -= 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
            _ => {}
        }
    }
    Err(err(
        toks[open].span,
        "selector function is never closed",
        Some("add its closing `)`"),
    ))
}

pub(super) fn parse(
    name: &str,
    toks: &[Token<'_>],
    span: Span,
    atoms: &mut Atoms,
    depth: u32,
    warnings: &mut Vec<SelectorError>,
) -> Result<(Logical, u32), SelectorError> {
    if depth >= 32 {
        return Err(err(
            span,
            "logical selector nesting exceeds 32 levels",
            Some("flatten the selector's nested functions"),
        ));
    }
    let mut args = Vec::new();
    let mut specificity = 0;
    if trim_ws(toks).is_empty() && name != "not" {
        return Ok((
            if name == "is" {
                Logical::Is(args)
            } else {
                Logical::Where(args)
            },
            0,
        ));
    }
    for part in items(toks) {
        let parsed = parse_one(part, atoms, depth + 1, warnings).and_then(|s| {
            if s.element != PseudoElement::None {
                Err(err(
                    part.first().map_or(span, |t| t.span),
                    format!("`:{name}()` takes selectors without pseudo-elements"),
                    Some("put the pseudo-element after the function"),
                ))
            } else {
                Ok(s)
            }
        });
        match parsed {
            Ok(selector) => {
                specificity = specificity.max(selector.specificity);
                args.push(selector);
            }
            Err(mut e) if name != "not" => {
                if e.span == Span::default() {
                    e.span = span;
                }
                warnings.push(e);
            }
            Err(e) => return Err(e),
        }
    }
    Ok(match name {
        "not" => (Logical::Not(args), specificity),
        "is" => (Logical::Is(args), specificity),
        _ => (Logical::Where(args), 0),
    })
}
