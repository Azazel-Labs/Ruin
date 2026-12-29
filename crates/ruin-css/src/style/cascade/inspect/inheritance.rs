//! Property defaulting paths. These explain declaration origins, not computed-value dependencies.
use super::*;
use crate::style::props::CssWide;
use crate::style::values::ColorValue;

/// An authored element, or one of the pseudo-elements owned by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CascadeTarget {
    pub node: NodeId,
    pub pseudo: PseudoElement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertySource {
    /// A surviving declaration supplies the value (possibly using variables or relative units).
    Declared,
    /// Default inheritance, inherit/unset, or color:currentColor follows the parent.
    Inherited,
    /// An initial/reset value, or an unspecified non-inherited property.
    Initial,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyStep {
    pub target: CascadeTarget,
    /// Index into the owning report's declarations; None for implicit defaulting.
    pub declaration: Option<usize>,
    pub source: PropertySource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyTrace {
    pub name: String,
    /// Selection to source, stopping at a declaration/reset or the document root.
    pub steps: Vec<PropertyStep>,
    /// The path ends at an initial value, including inheritance past the root element.
    pub initial: bool,
}

impl CascadeReport {
    /// Follow one supported longhand (or case-sensitive custom property) through the base cascade.
    /// Aliases and ASCII case are normalized for ordinary properties. Shorthands with multiple
    /// longhands, unknown and unsupported properties return None. No live document is required.
    ///
    /// This is a declaration-origin path, not a graph of var(), currentColor on other properties,
    /// relative-unit dependencies or post-cascade adjustments (including marker restrictions).
    pub fn property(&self, name: &str) -> Option<PropertyTrace> {
        let name = name.trim();
        let name = if name.starts_with("--") && name.len() > 2 {
            name.to_owned()
        } else {
            props::inspect_longhand(&name.to_ascii_lowercase())?.to_owned()
        };
        let selected: FastMap<_, _> = self
            .declarations
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                (d.status == CascadeStatus::Selected && d.resolved.longhand_name() == name).then_some((
                    CascadeTarget {
                        node: d.node,
                        pseudo: d.pseudo,
                    },
                    i,
                ))
            })
            .collect();
        let mut steps = Vec::new();
        let mut initial = true;
        for &target in self.ancestry.iter().rev() {
            let declaration = selected.get(&target).copied();
            let keyword = match declaration.map(|i| &self.declarations[i].resolved) {
                Some(Decl::Wide(_, keyword) | Decl::CustomWide(_, keyword)) => Some(*keyword),
                Some(Decl::Color(ColorValue::CurrentColor)) => Some(CssWide::Inherit),
                None => Some(CssWide::Unset),
                _ => None,
            };
            let source = match keyword {
                Some(keyword) if props::inherits(&name, keyword) => PropertySource::Inherited,
                Some(_) => PropertySource::Initial,
                None => PropertySource::Declared,
            };
            steps.push(PropertyStep {
                target,
                declaration,
                source,
            });
            if source != PropertySource::Inherited {
                initial = source == PropertySource::Initial;
                break;
            }
        }
        Some(PropertyTrace { name, steps, initial })
    }
}
