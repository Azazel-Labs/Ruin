//! Styles that belong to one component of a front end: see [`Document::set_component_stylesheet`].

use crate::Change;
use crate::SetError;
use crate::dom::Atom;
use crate::hash::Packed;
use crate::style::component::Component;
use crate::style::{SheetText, read_sheet_in};

use super::stylesheet::before_page;
use super::*;

impl Document {
    /// Gives `component`, one of a front end's own, styles that reach its elements alone: those it names it for, with
    /// [`Element::styled_by`](crate::reconcile::Element::styled_by) or [`Document::set_styled_by`]. So its rules can be
    /// short, `button` or `.name`, whatever the rest of the page has.
    ///
    /// What's wrong with them is reported in `file`, the author's, at the line and column it has in `css`: put spaces and
    /// newlines for what's around it in the file. Given again, they take the place of those it had, and an empty `css`
    /// takes those away.
    ///
    /// A component's rule wins over one of the page's that's as specific. `@keyframes`, `@font-face` and `@property` name
    /// things for the whole page, and a rule for `:root`, `html` or `body` is a warning, as it reaches nothing. Addresses in
    /// it are from the page, as those of [`Document::set_stylesheet`].
    ///
    /// ```
    /// use ruin::Document;
    /// use ruin::reconcile::{Element, Reconciler};
    ///
    /// let mut doc = Document::from_html("app.html", "<body><p>The page's own</p></body>");
    /// doc.set_component_stylesheet("Boat", "harbour.my", "p { width: 40px }");
    ///
    /// let mut ui = Reconciler::new(doc.body().unwrap());
    /// ui.begin(&mut doc).unwrap();
    /// let boat = ui.open(&mut doc, &Element::new("p").styled_by(&["Boat"])).unwrap();
    /// ui.end(&mut doc);
    ///
    /// doc.update(ruin::document::Viewport { width: 200.0, height: 100.0, auto_height: false });
    /// assert_eq!(doc.element_rect(boat).unwrap().w, 40.0);
    /// ```
    pub fn set_component_stylesheet(&mut self, component: &str, file: &str, css: &str) -> Change {
        if component.is_empty() {
            return Change::Failed(SetError::Invalid);
        }
        let of = Component::Named(self.atoms.intern(component));
        let had = self
            .sheets
            .iter()
            .zip(&self.sheet_info)
            .find(|(sheet, info)| sheet.component == Some(of) && info.import.is_none())
            .map(|(sheet, info)| (info.id, sheet.source));
        let Some((id, was)) = had else {
            if css.trim().is_empty() {
                return Change::Unchanged;
            }
            let id = self.add_component_stylesheet(of, component, file, css);
            self.component_problems(id, of);
            return Change::Changed;
        };
        let was = self.sources.get(was);
        if was.name == file && *was.text == *css {
            return Change::Unchanged;
        }
        let source = self.sources.add(file, css);
        self.replace_sheet(id, source, Origin::Author);
        if css.trim().is_empty() {
            // What it imported has gone by now.
            let at = self.sheet_at(id).expect("it was replaced in its place");
            self.sheets.remove(at);
            self.sheet_info.remove(at);
            self.index = None;
        } else {
            self.component_problems(id, of);
        }
        Change::Changed
    }

    /// Puts a component's first sheet where components' are. Returns its id.
    fn add_component_stylesheet(&mut self, of: Component, name: &str, file: &str, css: &str) -> u32 {
        let source = self.sources.add(file, css);
        let mut diagnostics = Vec::new();
        let place = Place::default().on_web(self.imports.web);
        let (mut sheet, shared) = read_sheet_in(
            self.imports.cooked(),
            &place,
            &SheetText::whole(&self.sources.get(source).text),
            source,
            0,
            Origin::Author,
            &mut self.atoms,
            &mut diagnostics,
        );
        sheet.component = Some(of);
        let id = self.imports.id();
        let info = SheetInfo {
            place: Arc::new(place),
            ..SheetInfo::new(id, &format!("{name}#style"), diagnostics, shared)
        };
        let at = before_page(&self.sheets);
        self.sheets.insert(at, sheet);
        self.sheet_info.insert(at, info);
        self.index = None;
        self.follow_imports(id, &SlimMap::default());
        id
    }

    /// Reports what sheet `id` of component `of` says that a component can't.
    fn component_problems(&mut self, id: u32, of: Component) {
        if let Some(at) = self.sheet_at(id) {
            let found = of.problems(&self.sheets[at], &self.atoms);
            self.sheet_info[at].diagnostics.extend(found);
        }
    }

    /// Says which of a front end's components have their own styles reach element `node`
    /// ([`Document::set_component_stylesheet`]), in place of those it had: the component it's written in first, and then,
    /// for the element a component is made of, the one that uses it. Of two whose rules are as specific, the later wins, so
    /// whoever uses a component can style it. Copies keep their original's.
    ///
    /// Fails when `node` isn't an element of the page. An [`Element`](crate::reconcile::Element) says it itself.
    pub fn set_styled_by(&mut self, node: NodeId, components: &[&str]) -> Change {
        let change = self.name_styled_by(node, components);
        if change.changed() {
            // A scope may start at it now.
            self.queue_restyle(node, true);
        }
        change
    }

    /// The same for an element that no update has seen, which is styled anyway.
    pub(crate) fn name_styled_by(&mut self, node: NodeId, components: &[&str]) -> Change {
        let names: Packed<Atom, 4> = components.iter().map(|name| self.atoms.intern(name)).collect();
        self.tree.set_styled_by(node, &names)
    }

    /// The components whose own styles reach element `node` ([`Document::set_styled_by`]).
    pub fn styled_by(&self, node: NodeId) -> impl Iterator<Item = &str> + '_ {
        self.tree.styled_by(node).iter().map(|&name| self.atoms.name(name))
    }
}
