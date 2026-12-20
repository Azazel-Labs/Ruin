//! Document-wide layer order, built with the rule index, never per element.
use crate::hash::FastMap;
use crate::style::StyleSheet;
use std::sync::Arc;

/// Declaration placement inside an origin. Inline styles win at either importance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Placement {
    Presentation,
    Layer(u32),
    Inline,
}

impl Placement {
    pub(crate) fn priority(self, important: bool) -> (u8, u32) {
        match self {
            Self::Presentation => (0, 0),
            Self::Layer(rank) => (1, if important { u32::MAX - rank } else { rank }),
            Self::Inline => (2, 0),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LayerOrder {
    ranks: Vec<Vec<u32>>,
    keyframes: FastMap<Arc<str>, (usize, usize)>,
    position_tries: FastMap<crate::style::anchor::AnchorName, (usize, usize)>,
}

impl LayerOrder {
    pub(crate) fn new(sheets: &[StyleSheet], media: &crate::style::media::Matches) -> Self {
        // One root per origin; anonymous nodes have no entry in the named lookup.
        let mut children = vec![Vec::new(); 3];
        let mut named = FastMap::default();
        let mut local = Vec::new();
        for (si, sheet) in sheets.iter().enumerate() {
            let mut ids = vec![None; sheet.layers.len()];
            for declaration in &sheet.layer_declarations {
                if !media.active(si, declaration.media) || ids[declaration.layer as usize].is_some() {
                    continue;
                }
                let layer = &sheet.layers[declaration.layer as usize];
                let parent = layer
                    .parent
                    .map_or(sheet.origin as usize, |p| ids[p as usize].expect("active layer parent"));
                let key = layer.name.as_ref().map(|name| (parent, name.clone()));
                let id = key.as_ref().and_then(|key| named.get(key)).copied().unwrap_or_else(|| {
                    let id = children.len();
                    children.push(Vec::new());
                    children[parent].push(id);
                    if let Some(key) = key {
                        named.insert(key, id);
                    }
                    id
                });
                ids[declaration.layer as usize] = Some(id);
            }
            local.push(ids);
        }
        // Postorder places the parent's implicit unlayered tail after all its sublayers.
        let mut ranks = vec![0; children.len()];
        let mut next = 0;
        for origin in 0..3 {
            let mut stack = vec![(origin, false)];
            while let Some((id, visited)) = stack.pop() {
                if visited {
                    ranks[id] = next;
                    next += 1;
                } else {
                    stack.push((id, true));
                    stack.extend(children[id].iter().rev().map(|&id| (id, false)));
                }
            }
        }
        let mut result = Self {
            ranks: local
                .iter()
                .map(|ids| ids.iter().map(|id| id.map_or(0, |id| ranks[id])).collect())
                .collect(),
            keyframes: FastMap::default(),
            position_tries: FastMap::default(),
        };
        // Unlayered rules have the greatest rank, regardless of how many layers exist.
        let mut winners = FastMap::default();
        for (si, sheet) in sheets.iter().enumerate() {
            for (ki, frames) in sheet.keyframes.iter().enumerate() {
                if !media.active(si, frames.media) {
                    continue;
                }
                let priority = (sheet.origin, result.placement(si, frames.layer));
                if winners.get(&frames.name).is_none_or(|old| priority >= *old) {
                    winners.insert(frames.name.clone(), priority);
                    result.keyframes.insert(frames.name.clone(), (si, ki));
                }
            }
        }
        let mut winners = FastMap::default();
        for (si, sheet) in sheets.iter().enumerate() {
            for (ri, rule) in sheet.position_tries.iter().enumerate() {
                if !media.active(si, rule.media) {
                    continue;
                }
                let priority = (sheet.origin, result.placement(si, rule.layer));
                if winners.get(&rule.name).is_none_or(|old| priority >= *old) {
                    winners.insert(rule.name, priority);
                    result.position_tries.insert(rule.name, (si, ri));
                }
            }
        }
        result
    }

    /// The winning `@position-try` rule named `name`.
    pub(crate) fn position_try<'a>(
        &self,
        sheets: &'a [StyleSheet],
        name: crate::style::anchor::AnchorName,
    ) -> Option<&'a crate::style::anchor::PositionTryRule> {
        let &(s, r) = self.position_tries.get(&name)?;
        Some(&sheets[s].position_tries[r])
    }

    pub(crate) fn placement(&self, sheet: usize, layer: Option<u32>) -> Placement {
        Placement::Layer(layer.map_or(u32::MAX, |id| self.ranks[sheet][id as usize]))
    }

    pub(crate) fn keyframes<'a>(
        &self,
        sheets: &'a [StyleSheet],
        name: &str,
    ) -> Option<&'a crate::style::animation::Keyframes> {
        let &(s, k) = self.keyframes.get(name)?;
        Some(&sheets[s].keyframes[k])
    }
}
