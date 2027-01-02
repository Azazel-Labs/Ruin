//! A lazy, explicitly refreshable view of the base cascade, shared by all inspector hosts.
use crate::document::{Document, NodeId};
use crate::outline::cascade::{self, CascadeAsk, Link};
use crate::widgets::{Ui, Var, ui};

#[derive(Clone, Debug, PartialEq)]
struct Request {
    node: Option<NodeId>,
    refresh: u64,
    ask: CascadeAsk,
}

#[derive(Debug)]
pub(crate) struct CascadeView {
    open: Var<bool>,
    ancestors: Var<bool>,
    defaults: Var<bool>,
    refresh: Var<u64>,
    selected: Var<Option<NodeId>>,
    text: Var<String>,
    property: Var<String>,
    links: Var<Vec<Link>>,
    last: Option<Request>,
}

impl CascadeView {
    pub(crate) fn mount(
        ui: &mut Ui,
        panel: &mut Document,
        root: NodeId,
        selected: Var<Option<NodeId>>,
        open: Var<bool>,
    ) -> Self {
        let ancestors = ui.var(false);
        let defaults = ui.var(false);
        let refresh = ui.var(0u64);
        let text = ui.var(String::new());
        let property = ui.var(String::new());
        let links = ui.var(Vec::<Link>::new());
        ui! { ui, panel, root; [ancestors, defaults, refresh, text, property, links, selected]
            div.rf-cascade {
                text("Base styles; animations and transitions are separate. Enter a longhand to follow its inheritance.")
                field("Property (blank for all)", property)
                div.rf-bar {
                    button("Refresh cascade") => refresh.update(|r| *r = r.wrapping_add(1))
                    button.rf-control.ru-button { text("{}", if ancestors.get() { "Hide ancestors" } else { "Show ancestors" }) }
                        => ancestors.update(|v| *v = !*v)
                    button.rf-control.ru-button { text("{}", if defaults.get() { "Hide defaults" } else { "Show defaults" }) }
                        => defaults.update(|v| *v = !*v)
                }
                div.rf-inheritance {
                    for link in links by link.node {
                        button.rf-control.ru-button { text("{}", link.get().label) }
                            => selected.set(Some(link.get().node))
                    }
                }
                pre.rf-props.rf-cascade-list { text("{}", text.get()) }
            }
        }
        Self {
            open,
            ancestors,
            defaults,
            refresh,
            selected,
            text,
            property,
            links,
            last: None,
        }
    }

    fn request(&self) -> Request {
        Request {
            node: self.selected.peek(),
            refresh: self.refresh.peek(),
            ask: CascadeAsk {
                ancestors: self.ancestors.peek(),
                defaults: self.defaults.peek(),
                property: self.property.peek(),
            },
        }
    }

    /// What to ask of a page on another device: nothing while the section's hidden.
    #[cfg(feature = "remote")]
    pub(crate) fn needs(&mut self) -> Option<CascadeAsk> {
        if !self.open.peek() {
            return None;
        }
        let request = self.request();
        if request.node.is_none() {
            self.show_text("Select an element to inspect its cascade.".to_owned(), Vec::new());
        }
        request.node.map(|_| request.ask)
    }

    /// Shows what the device says of the cascade.
    #[cfg(feature = "remote")]
    pub(crate) fn show_text(&mut self, text: String, links: Vec<Link>) {
        self.links.set(links);
        self.text.set(text);
    }

    pub(crate) fn sync(&mut self, page: &Document, changed: bool) -> bool {
        if !self.open.peek() {
            self.last = None;
            return false;
        }
        let request = self.request();
        if !changed && self.last.as_ref() == Some(&request) {
            return false;
        }
        let (text, links) = match request.node {
            None => ("Select an element to inspect its cascade.".to_owned(), Vec::new()),
            Some(node) => cascade::text(page, node, &request.ask),
        };
        self.links.set(links);
        self.text.set(text);
        self.last = Some(request);
        true
    }
}

#[cfg(test)]
mod tests;
