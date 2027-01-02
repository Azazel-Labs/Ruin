//! A component link brings definitions into the same binding scope as the
//! link. Each definition keeps the file and span the author wrote it in.
use super::*;
#[cfg(feature = "bind")]
use ruin_css::sort::Sort as _;
#[cfg(feature = "bind")]
use std::collections::HashSet;

impl Document {
    /// A region updates independently. Leave other regions' warnings alone.
    #[cfg(feature = "bind")]
    pub(crate) fn update_missing_fields(
        &mut self,
        previous: &HashSet<(NodeId, String)>,
        missing: &HashSet<(NodeId, String)>,
    ) {
        for field in previous.difference(missing) {
            self.missing_fields.remove(field);
        }
        self.missing_fields.extend(missing.difference(previous).cloned());
    }

    #[cfg(feature = "bind")]
    pub(super) fn field_warnings(&self) -> Vec<Diagnostic> {
        let mut warnings = vec![];
        for (host, path) in &self.missing_fields {
            let Some(node) = self.tree.get(*host) else { continue };
            let Some(source) = node.source else { continue };
            let tag = self.tag_name(*host).unwrap_or_default();
            let message = format!("missing required field `{path}` on `<{tag}>`");
            warnings.push(
                Diagnostic::warning("missing-component-field", source, node.span, message)
                    .with_help(format!("supply `{path}` or use `??` for an optional field")),
            );
        }
        warnings.order_by(|a, b| (a.source.0, a.span.start, &a.message).cmp(&(b.source.0, b.span.start, &b.message)));
        // Several rows can come from the same call in the markup.
        warnings.dedup();
        warnings
    }

    #[cfg(feature = "bind")]
    pub(crate) fn warn_missing_input(&mut self, host: NodeId, name: &str, message: &str) {
        let Some(node) = self.tree.get(host) else { return };
        let Some(source) = node.source else { return };
        self.parse_diagnostics.push(
            Diagnostic::warning("missing-component-input", source, node.span, message.to_owned()).with_help(format!(
                "pass `{name}=\"{{{{{name}}}}}\"` or give the template an inline default with `??`"
            )),
        );
    }

    pub(crate) fn pending_components(&self) -> impl Iterator<Item = (NodeId, &str)> {
        self.imports
            .components
            .iter()
            .filter_map(|(node, href)| self.tree.get(*node).map(|_| (*node, href.as_str())))
    }

    /// The component files still wanted by `<link rel="components">`, in document order.
    /// Supply each with [`Document::load_components`] or [`Document::components_failed`] before binding.
    pub fn wanted_components(&self) -> Vec<String> {
        self.pending_components().map(|(_, href)| href.to_owned()).collect()
    }

    /// Loads named templates for a pending component link. Other addresses change nothing.
    /// The document's diagnostics include anything wrong with the file.
    pub fn load_components(&mut self, href: &str, html: &str) {
        self.component_file(href, Ok((href.to_owned(), html.to_owned())));
    }

    /// Reports that a component file can't be read, at its link.
    pub fn components_failed(&mut self, href: &str, why: &str) {
        self.component_file(href, Err(why.into()));
    }

    pub(super) fn component_file(&mut self, href: &str, file: Result<(String, String), String>) {
        let Some(i) = self.imports.components.iter().position(|(_, address)| address == href) else {
            return;
        };
        let (link, address) = self.imports.components.remove(i);
        if let Some(node) = self.tree.get(link)
            && let Some(parent) = node.parent()
        {
            match file {
                Ok((name, html)) => self.insert_components(parent, link, address, name, html),
                Err(why) => self.parse_diagnostics.push(
                    Diagnostic::error(
                        "missing-components",
                        self.page,
                        node.span,
                        format!("can't read component file `{href}`: {why}"),
                    )
                    .with_help("check the href relative to the page and supply the file before binding"),
                ),
            }
        }
        self.done_reading();
    }

    fn insert_components(&mut self, parent: NodeId, link: NodeId, href: String, name: String, html: String) {
        profiling::scope!("ruin load components");
        let source = self.sources.add(name, html);
        self.imports.component_sources.push((href, source));
        let text = &self.sources.get(source).text;
        let markup = self
            .imports
            .cooked()
            .and_then(|c| c.markup(source, text, &mut self.atoms))
            .unwrap_or_else(|| crate::dom::parse(source, text, &mut self.atoms));
        let roots = markup.component_roots(&self.atoms, source);
        if roots.is_ok() {
            self.component_styles(&markup, source);
        }
        self.parse_diagnostics.extend(markup.diagnostics);
        match roots {
            Err(error) => self.parse_diagnostics.push(error),
            Ok(nodes) => {
                for n in nodes {
                    let copy = self.tree.graft(&markup.tree, n);
                    self.tree.insert_before(link, copy);
                    self.find_fields(copy, false);
                    self.added(parent, copy, false);
                }
            }
        }
    }
}
