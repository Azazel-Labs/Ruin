//! Resolve cascade winners and extends edges once per rule-index rebuild.
use super::*;
use crate::hash::SlimMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Registry {
    /// Only those CSS comes with, which are made as they're asked for.
    Predefined,
    /// Those and a page's own.
    Page(Styles),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Styles {
    names: SlimMap<Arc<str>, usize>,
    definitions: Vec<Definition>,
    fallbacks: Vec<Target>,
    walk_limits: Vec<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Named(usize),
    Builtin(Style),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    registry: Arc<Registry>,
    id: usize,
    name: Arc<str>,
    rtl: bool,
}
impl Resolved {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn format(&self, value: i32) -> String {
        self.registry.format_id(self.id, value, self.rtl)
    }
    pub fn prefix(&self) -> &str {
        &self.registry.definition(self.id).prefix
    }
    pub fn suffix(&self) -> &str {
        &self.registry.definition(self.id).suffix
    }
}
impl Registry {
    fn place(&self, name: &str) -> Option<usize> {
        match self {
            Registry::Predefined => predefined::place(name),
            Registry::Page(own) => own.names.get(name).copied(),
        }
    }
    fn definition(&self, id: usize) -> &Definition {
        match self {
            Registry::Predefined => predefined::definition(id),
            Registry::Page(own) => &own.definitions[id],
        }
    }
    /// What stands in for a value that a style has no text for.
    fn fallback(&self, id: usize) -> Target {
        match self {
            Registry::Predefined => {
                let named = predefined::place(&predefined::definition(id).fallback);
                named.map_or(Target::Builtin(Style::Decimal), Target::Named)
            }
            Registry::Page(own) => own.fallbacks[id].clone(),
        }
    }
    /// How many styles there are to try from one on, itself among them.
    fn walk_limit(&self, id: usize) -> usize {
        match self {
            // None of them leads back to itself.
            Registry::Predefined => predefined::COUNT,
            Registry::Page(own) => own.walk_limits[id],
        }
    }
    fn format_id(&self, id: usize, value: i32, rtl: bool) -> String {
        let mut at = id;
        // Visit each reachable node at most once, even in a small cycle in a large registry.
        for _ in 0..self.walk_limit(id) {
            if let Some(text) = self.definition(at).representation(value, rtl) {
                return text;
            }
            match self.fallback(at) {
                Target::Named(next) => at = next,
                Target::Builtin(style) => return style.format(value),
            }
        }
        value.to_string()
    }
    pub(super) fn format(&self, name: &str, value: i32) -> String {
        self.place(name)
            .map_or_else(|| value.to_string(), |id| self.format_id(id, value, false))
    }
    pub(crate) fn for_sheets(
        sheets: &[crate::style::StyleSheet],
        media: &crate::style::media::Matches,
        layers: &crate::style::layers::LayerOrder,
    ) -> Arc<Self> {
        if sheets.iter().all(|s| s.counter_styles.is_empty()) {
            predefined::registry().clone()
        } else {
            Arc::new(Self::new(sheets, media, layers))
        }
    }
    pub(crate) fn new(
        sheets: &[crate::style::StyleSheet],
        media: &crate::style::media::Matches,
        layers: &crate::style::layers::LayerOrder,
    ) -> Self {
        let mut winners = SlimMap::default();
        let mut names = SlimMap::default();
        let mut descriptors = Vec::new();
        for (name, definition) in predefined::descriptors() {
            names.insert(name.clone(), descriptors.len());
            descriptors.push(definition);
        }
        for (si, sheet) in sheets.iter().enumerate() {
            for rule in &sheet.counter_styles {
                if !media.active(si, rule.media) {
                    continue;
                }
                let priority = (sheet.origin, layers.placement(si, rule.layer));
                if winners.get(&rule.name).is_none_or(|old| priority >= *old) {
                    winners.insert(rule.name.clone(), priority);
                    let next = descriptors.len();
                    let id = *names.entry(rule.name.clone()).or_insert(next);
                    if id == next {
                        descriptors.push(&rule.descriptors);
                    } else {
                        descriptors[id] = &rule.descriptors;
                    }
                }
            }
        }
        let target = |name: &Arc<str>| {
            names.get(name).map_or_else(
                || Target::Builtin(predefined::style(name, false).unwrap_or(Style::Decimal)),
                |&id| Target::Named(id),
            )
        };
        let mut ready: Vec<Option<Definition>> = vec![None; descriptors.len()];
        let mut positions = vec![usize::MAX; descriptors.len()];
        for root in 0..descriptors.len() {
            if ready[root].is_some() {
                continue;
            }
            let mut path = Vec::new();
            let mut at = root;
            loop {
                if ready[at].is_some() {
                    break;
                }
                if positions[at] != usize::MAX {
                    // Every cycle member independently extends decimal, retaining its own descriptors.
                    for &id in &path[positions[at]..] {
                        let mut d = Definition::decimal();
                        d.apply(descriptors[id]);
                        ready[id] = Some(d);
                    }
                    break;
                }
                positions[at] = path.len();
                path.push(at);
                match &descriptors[at].system {
                    System::Extends(name) => match names.get(name) {
                        Some(&next) => at = next,
                        None => {
                            let mut d = predefined::place(name)
                                .map_or_else(Definition::decimal, |i| predefined::definition(i).clone());
                            d.apply(descriptors[at]);
                            ready[at] = Some(d);
                            break;
                        }
                    },
                    _ => {
                        ready[at] = Some(Definition::initial(descriptors[at]));
                        break;
                    }
                }
            }
            for id in path.into_iter().rev() {
                positions[id] = usize::MAX;
                if ready[id].is_some() {
                    continue;
                }
                let System::Extends(name) = &descriptors[id].system else {
                    unreachable!()
                };
                let parent = names[name];
                let mut d = ready[parent].as_ref().unwrap().clone();
                d.apply(descriptors[id]);
                ready[id] = Some(d);
            }
        }
        let definitions: Vec<_> = ready.into_iter().map(Option::unwrap).collect();
        let fallbacks: Vec<_> = definitions.iter().map(|d| target(&d.fallback)).collect();
        let walk_limits = walk_limits(&fallbacks);
        Self::Page(Styles {
            names,
            definitions,
            fallbacks,
            walk_limits,
        })
    }
    pub(super) fn style(self: &Arc<Self>, name: &str, rtl: bool) -> Option<Style> {
        self.place(name)
            .map(|id| self.style_at(id, name, rtl))
            .or_else(|| predefined::style(name, rtl))
    }
    pub(super) fn style_at(self: &Arc<Self>, id: usize, name: &str, rtl: bool) -> Style {
        Style::Custom(Arc::new(Resolved {
            registry: self.clone(),
            id,
            name: name.into(),
            rtl,
        }))
    }
    pub(super) fn suffix(&self, name: &str) -> &str {
        self.place(name).map_or(". ", |id| self.definition(id).suffix.as_ref())
    }
    fn resolve(self: &Arc<Self>, style: &mut Style, rtl: bool) {
        let custom = matches!(style, Style::Custom(_));
        let name = match &*style {
            Style::Named(name) => name.as_ref(),
            Style::Custom(resolved) => {
                if Arc::ptr_eq(self, &resolved.registry) && rtl == resolved.rtl {
                    return;
                }
                &resolved.name
            }
            Style::Symbols(_) | Style::None => return,
            _ => style.name().unwrap(),
        };
        let resolved = if Arc::ptr_eq(self, predefined::registry()) {
            predefined::style(name, rtl)
        } else {
            self.style(name, rtl)
        };
        if let Some(resolved) = resolved {
            *style = resolved;
        } else if custom {
            *style = Style::Named(name.into());
        }
    }
    fn needs_resolution(self: &Arc<Self>, style: &Style, rtl: bool) -> bool {
        match style {
            Style::Custom(resolved) => {
                rtl != resolved.rtl
                    || (!Arc::ptr_eq(self, &resolved.registry)
                        && (!Arc::ptr_eq(&resolved.registry, predefined::registry())
                            || self.place(&resolved.name).is_some()))
            }
            _ => style.name().is_some_and(|name| {
                self.place(name).is_some() || matches!(**self, Registry::Page(_)) && predefined::contains(name)
            }),
        }
    }
    pub(crate) fn compute(self: &Arc<Self>, style: &mut crate::style::ComputedStyle) {
        let rtl = style.direction == crate::style::computed::TextDirection::Rtl;
        if let crate::style::lists::Type::Counter(counter) = &mut style.list_style_type {
            self.resolve(counter, rtl);
        }
        if let crate::style::computed::Content::Parts(parts) = &mut style.content {
            if !parts
                .iter()
                .any(|p| matches!(p, crate::style::computed::ContentPart::Counter(r) if self.needs_resolution(&r.style, rtl)))
            {
                return;
            }
            for part in Arc::make_mut(parts) {
                if let crate::style::computed::ContentPart::Counter(reference) = part {
                    self.resolve(&mut reference.style, rtl);
                }
            }
        }
    }
}

/// A functional graph's tail plus cycle length, computed in linear work without recursion.
fn walk_limits(edges: &[Target]) -> Vec<usize> {
    let mut limits = vec![0; edges.len()];
    let mut positions = vec![usize::MAX; edges.len()];
    for root in 0..edges.len() {
        if limits[root] != 0 {
            continue;
        }
        let mut path = Vec::new();
        let mut at = root;
        loop {
            if limits[at] != 0 {
                break;
            }
            if positions[at] != usize::MAX {
                let cycle = path.len() - positions[at];
                for &id in &path[positions[at]..] {
                    limits[id] = cycle;
                }
                break;
            }
            positions[at] = path.len();
            path.push(at);
            match edges[at] {
                Target::Named(next) => at = next,
                Target::Builtin(_) => {
                    limits[at] = 1;
                    break;
                }
            }
        }
        for id in path.into_iter().rev() {
            positions[id] = usize::MAX;
            if limits[id] == 0 {
                let Target::Named(next) = edges[id] else { unreachable!() };
                limits[id] = limits[next] + 1;
            }
        }
    }
    limits
}

#[test]
fn fallback_walks_stop_after_their_own_component_not_the_whole_registry() {
    use Target::{Builtin as B, Named as N};
    assert_eq!(
        walk_limits(&[N(1), N(2), N(1), N(2), B(Style::Decimal), N(4), N(6)]),
        [3, 2, 2, 3, 1, 2, 1]
    );
}

/// The cascade makes these from a sheet's rules: a sheet has none.
impl crate::cook::wire::Wire for Resolved {
    fn write(&self, w: &mut crate::cook::wire::Writer<'_>) {
        w.refuse("a resolved counter style");
    }
    fn read(_: &mut crate::cook::wire::Reader<'_>) -> Option<Self> {
        None
    }
}
