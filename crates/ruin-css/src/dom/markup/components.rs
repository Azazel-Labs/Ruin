//! Component files share the page parser, including when read from cooked markup.
use super::*;

pub(super) fn linked(element: &Element, rel: Atom) -> bool {
    element
        .attr(rel)
        .is_some_and(|a| a.value.trim().eq_ignore_ascii_case("components"))
}

impl Markup {
    /// Component definitions are static. Collect their files once in document order.
    #[doc(hidden)]
    pub fn component_links(&self, atoms: &Atoms) -> Vec<(NodeId, String)> {
        let Some(link) = atoms.get("link").filter(|&t| self.read_tag(t)) else {
            return vec![];
        };
        let (Some(rel), Some(href)) = (atoms.get("rel"), atoms.get("href")) else {
            return vec![];
        };
        let mut seen = crate::hash::FastSet::default();
        self.tree
            .descendants(self.tree.root())
            .filter_map(|n| {
                let el = self.tree.element(n)?;
                if el.tag != link || !linked(el, rel) {
                    return None;
                }
                let address = el.attr(href)?.value.trim();
                (!address.is_empty() && seen.insert(address)).then(|| (n, address.to_owned()))
            })
            .collect()
    }

    /// Only named definitions may enter the page through a component link.
    #[doc(hidden)]
    pub fn component_roots(&self, atoms: &Atoms, source: SourceId) -> Result<Vec<NodeId>, Diagnostic> {
        let mut roots = vec![];
        let invalid = |n| {
            Diagnostic::error(
                "component-file",
                source,
                self.tree.node(n).span,
                "a component file can contain only named templates",
            )
            .with_help("use `<template name=\"my-card\">…</template>` and keep styles, scripts and links on the page")
        };
        for n in self.tree.children(self.tree.root()) {
            if self.tree.node(n).text().is_some_and(|s| s.trim().is_empty()) {
                continue;
            }
            let Some(e) = self.tree.element(n) else {
                return Err(invalid(n));
            };
            if atoms.name(e.tag) != "template"
                || !atoms
                    .get("name")
                    .and_then(|name| e.attr(name))
                    .is_some_and(|a| is_custom_element_name(&a.value))
            {
                return Err(invalid(n));
            }
            for child in self.tree.descendants(n) {
                if self
                    .tree
                    .element(child)
                    .is_some_and(|c| matches!(atoms.name(c.tag), "style" | "script" | "link"))
                {
                    return Err(invalid(child));
                }
            }
            roots.push(n);
        }
        if roots.is_empty() {
            return Err(invalid(self.tree.root()));
        }
        Ok(roots)
    }
}
