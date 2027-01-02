//! `RuinView`'s methods on the page's elements, by their `id`. A row of a list with a `data-key` has a name too: the list's `id`, a
//! space and its key. No `id` has a space in it.

use godot::classes::Curve2D;
use godot::classes::control::FocusMode;
use godot::prelude::*;
use ruin::dom::NodeKind;
use ruin::paint::vector::FillRule;
use ruin::shapes::ShapeKind;
use ruin::{Change, Diagnostic, Document, Event, EventKind, FocusFrom, KeyOutcome, NodeId, User};

use crate::page::Happened;
use crate::view::RuinView;

#[godot_api(secondary)]
impl RuinView {
    /// Whether the page has an element with this `id`.
    #[func]
    pub fn has_element(&mut self, id: GString) -> bool {
        self.element(&id, |_, _| ()).is_some()
    }

    /// Sets an element's text. In one with other elements in it, that's the first text directly in it.
    #[func]
    pub fn set_element_text(&mut self, id: GString, text: GString) -> bool {
        self.element(&id, |doc, node| set_text(doc, node, &text.to_string()))
            .is_some()
    }

    /// An element's text, with that of the elements in it. Empty when the page has no such element.
    #[func]
    pub fn get_element_text(&mut self, id: GString) -> GString {
        let text = self.element(&id, |doc, node| text_of(doc, node));
        GString::from(text.unwrap_or_default().as_str())
    }

    /// Replaces what's in an element with `html`.
    #[func]
    pub fn set_element_html(&mut self, id: GString, html: GString) -> bool {
        self.element(&id, |doc, node| {
            empty(doc, node);
            doc.insert_html(node, None, &html.to_string()).is_ok()
        })
        .unwrap_or(false)
    }

    /// Adds `html` after what's in an element.
    #[func]
    pub fn append_element_html(&mut self, id: GString, html: GString) -> bool {
        self.element(&id, |doc, node| doc.insert_html(node, None, &html.to_string()).is_ok())
            .unwrap_or(false)
    }

    /// Removes an element and what's in it from the page.
    #[func]
    pub fn remove_element(&mut self, id: GString) -> bool {
        self.element(&id, |doc, node| doc.remove(node).is_ok()).unwrap_or(false)
    }

    /// Turns a class on or off on an element.
    #[func]
    pub fn set_element_class(&mut self, id: GString, name: GString, on: bool) -> bool {
        self.element(&id, |doc, node| doc.set_class(node, &name.to_string(), on))
            .is_some()
    }

    /// Whether an element has a class.
    #[func]
    pub fn has_element_class(&mut self, id: GString, name: GString) -> bool {
        self.element(&id, |doc, node| {
            let class = name.to_string();
            attribute(doc, node, "class").is_some_and(|all| all.split_ascii_whitespace().any(|c| c == class))
        })
        .unwrap_or(false)
    }

    /// Sets an attribute of an element.
    #[func]
    pub fn set_element_attribute(&mut self, id: GString, name: GString, value: GString) -> bool {
        self.element(&id, |doc, node| {
            doc.set_attr(node, &name.to_string(), Some(&value.to_string()))
        })
        .is_some()
    }

    /// Takes an attribute away from an element.
    #[func]
    pub fn remove_element_attribute(&mut self, id: GString, name: GString) -> bool {
        self.element(&id, |doc, node| doc.set_attr(node, &name.to_string(), None))
            .is_some()
    }

    /// Whether an element has an attribute.
    #[func]
    pub fn has_element_attribute(&mut self, id: GString, name: GString) -> bool {
        self.element(&id, |doc, node| attribute(doc, node, &name.to_string()).is_some())
            .unwrap_or(false)
    }

    /// An attribute of an element. Empty when it hasn't got it.
    #[func]
    pub fn get_element_attribute(&mut self, id: GString, name: GString) -> GString {
        let value = self
            .element(&id, |doc, node| {
                attribute(doc, node, &name.to_string()).map(GString::from)
            })
            .flatten();
        value.unwrap_or_default()
    }

    /// Sets a CSS property in an element's `style` attribute, such as a bar's `width`. An empty value takes the
    /// property away. False too for one that Ruin doesn't take, with the reason in Godot's output.
    #[func]
    pub fn set_element_style(&mut self, id: GString, property: GString, value: GString) -> bool {
        let set = self.element(&id, |doc, node| {
            doc.set_style(node, &property.to_string(), Some(&value.to_string()))
        });
        match set {
            Some(Change::Failed(e)) => {
                godot_warn!("Ruin: {e}");
                false
            }
            set => set.is_some(),
        }
    }

    /// Sets what a form control holds, as `get_element_value` returns it. It isn't the user's change, so there's no
    /// `value_changed`.
    #[func]
    pub fn set_element_value(&mut self, id: GString, value: Variant) -> bool {
        self.element(&id, |doc, node| match doc.checked(node) {
            Some(_) => {
                doc.set_checked(node, value.booleanize());
                true
            }
            None if doc.value(node).is_some() => {
                doc.set_value(node, &value.stringify().to_string());
                true
            }
            None => false,
        })
        .unwrap_or(false)
    }

    /// What a form control holds: a text field's or a select's text, a slider's number, or whether a checkbox or a
    /// radio button is checked. Null for any other element.
    #[func]
    pub fn get_element_value(&mut self, id: GString) -> Variant {
        self.element(&id, |doc, node| value_of(doc, node)).unwrap_or_default()
    }

    /// Where an element was drawn in the last frame, in the view's own coordinates. Empty when it wasn't.
    #[func]
    pub fn get_element_rect(&mut self, id: GString) -> Rect2 {
        let scale = self.scale();
        let rect = self.element(&id, |doc, node| doc.element_rect(node)).flatten();
        rect.map_or(Rect2::default(), |r| {
            Rect2::new(Vector2::new(r.x, r.y) * scale, Vector2::new(r.w, r.h) * scale)
        })
    }

    /// What the page drew in its last frame, as shapes and not as pixels: each letter, box, border and vector path, from the
    /// first drawn to the last, as it is at this moment of a transition. Nodes of the game's can be made of them, or
    /// follow them. Each is a dictionary: `id`, its element's or the nearest one's around it that has one; `kind`,
    /// "letter", "box", "border" or "path"; `key`, the same for shapes with the same outline; `transform`, from its outline's
    /// units to the view's; `color`, its color now; and `clip`, the Rect2 it shows in when a list that scrolls, say, cuts it
    /// off, or null. Shadows, pictures, emoji, effects and what's drawn in perspective aren't among them.
    #[func]
    pub fn get_shapes(&mut self) -> Array<VarDictionary> {
        let scale = self.scale();
        let Some(page) = self.page_mut() else {
            return Array::new();
        };
        let shapes = page.doc.shapes();
        let mut out = Array::new();
        for s in &shapes {
            let mut node = Some(s.element);
            let mut id = GString::new();
            while let Some(n) = node.filter(|_| id.is_empty()) {
                id = id_of(&page.doc, n);
                node = page.doc.tree().get(n).and_then(|n| n.parent());
            }
            let kind = match s.kind {
                ShapeKind::Letter => "letter",
                ShapeKind::Box => "box",
                ShapeKind::Border => "border",
                ShapeKind::Path => "path",
            };
            let [a, b, c, d, e, f] = s.to_page.map(|v| v * scale);
            let transform = Transform2D::from_cols(Vector2::new(a, b), Vector2::new(c, d), Vector2::new(e, f));
            let clip = s.clip.map_or(Variant::nil(), |r| {
                Rect2::new(Vector2::new(r.x, r.y) * scale, Vector2::new(r.w, r.h) * scale).to_variant()
            });
            let mut shape = VarDictionary::new();
            shape.set("id", &id);
            shape.set("kind", kind);
            shape.set("key", s.key as i64);
            shape.set("transform", transform);
            shape.set("color", Color::from_rgba(s.color.r, s.color.g, s.color.b, s.color.a));
            shape.set("clip", &clip);
            out.push(&shape);
        }
        self.shapes = shapes;
        out
    }

    /// The curves around a shape, by its place in the last `get_shapes`: `curves`, an Array of Curve2D, each a line around
    /// it or around a hole in it; `stroke`, the width of the line drawn along them, or 0 when they're filled; and `even_odd`,
    /// whether only what they wind around an odd number of times is inside. A letter's units are ems, with y up. Empty when
    /// there's no such shape. Most frames change none: keep what you make of one by its `key`.
    #[func]
    pub fn get_shape_outline(&mut self, shape: i32) -> VarDictionary {
        let mut out = VarDictionary::new();
        let Some(shape) = usize::try_from(shape).ok().and_then(|i| self.shapes.get(i)) else {
            return out;
        };
        let outline = shape.outline();
        let mut curves: Array<Gd<Curve2D>> = Array::new();
        for contour in &outline.contours {
            let at = |i: usize| contour.points.get(i).map(|p| Vector2::new(p[0], p[1]));
            let mut curve = Curve2D::new_gd();
            if shape.kind == ShapeKind::Letter {
                // Godot measures along a curve in steps of 5 units, and a letter is about one.
                curve.set_bake_interval(1.0 / 64.0);
            }
            // Every third point is on the line. What comes before and after it is where it's drawn to, from there.
            for i in (0..contour.points.len()).step_by(3) {
                let on = at(i).unwrap_or_default();
                let before = i.checked_sub(1).and_then(at).unwrap_or(on) - on;
                let after = at(i + 1).unwrap_or(on) - on;
                curve.add_point_ex(on).in_(before).out(after).done();
            }
            curves.push(&curve);
        }
        out.set("curves", &curves);
        out.set("stroke", outline.stroke);
        out.set("even_odd", outline.rule == FillRule::EvenOdd);
        out
    }

    /// The `id` of the element drawn at a place in the view, or of the nearest one around it that has an `id`. Empty
    /// for none.
    #[func]
    pub fn get_element_at(&mut self, position: Vector2) -> GString {
        let at = position / self.scale();
        let Some(page) = self.page_mut() else {
            return GString::new();
        };
        let mut node = page.doc.hit_test(at.x, at.y);
        while let Some(n) = node {
            let id = id_of(&page.doc, n);
            if !id.is_empty() {
                return id;
            }
            node = page.doc.tree().get(n).and_then(|n| n.parent());
        }
        GString::new()
    }

    /// Clicks an element, as a user would: a button's `activated` signal is emitted, a checkbox is checked. Returns
    /// whether it did anything.
    #[func]
    pub fn activate_element(&mut self, id: GString) -> bool {
        // The document logs what input does, and this isn't any.
        let happened = self.element(&id, |doc, node| match doc.activate(User::FIRST, node) {
            KeyOutcome::Activated(n) => Some((Happened::Activated(n), n, EventKind::Activated)),
            KeyOutcome::Edited(n) => Some((Happened::Changed(n), n, EventKind::Edited)),
            KeyOutcome::Submitted(n) => Some((Happened::Submitted(n), n, EventKind::Submitted)),
            _ => None,
        });
        let Some((happened, node, kind)) = happened.flatten() else {
            return false;
        };
        let user = User::FIRST;
        self.give_page_event(Event::new(user, node, kind));
        self.tell(vec![happened]);
        true
    }

    /// Moves the page's focus to an element, and Godot's to the view, so the element gets the keys. Returns whether
    /// it can have the focus.
    #[func]
    pub fn focus_element(&mut self, id: GString) -> bool {
        let focused = self.element(&id, |doc, node| {
            doc.focus(User::FIRST, Some(node), FocusFrom::Script);
            doc.focused(User::FIRST) == Some(node)
        });
        if focused != Some(true) {
            return false;
        }
        self.with_host(|host| {
            if host.is_inside_tree() && host.get_focus_mode() != FocusMode::NONE && !host.has_focus() {
                host.grab_focus();
            }
        });
        true
    }

    /// The `id` of the element with the page's focus. Empty when there's none, or it has no `id`.
    #[func]
    pub fn get_focused_element(&mut self) -> GString {
        let Some(page) = self.page_mut() else {
            return GString::new();
        };
        page.doc
            .focused(User::FIRST)
            .map_or_else(GString::new, |node| id_of(&page.doc, node))
    }

    /// Scrolls what an element is in as little as shows it.
    #[func]
    pub fn scroll_to_element(&mut self, id: GString) -> bool {
        self.element(&id, |doc, node| doc.scroll_into_view(node).is_some())
            .unwrap_or(false)
    }

    /// Adds a style sheet to the page, or replaces the one of this name. Opening another page drops it.
    #[func]
    pub fn set_stylesheet(&mut self, name: GString, css: GString) -> bool {
        let Some(page) = self.page_mut() else { return false };
        page.doc.set_stylesheet(&name.to_string(), &css.to_string());
        true
    }

    /// Which text is drawn from its letters' distance fields rather than from masks: from `from` device pixels to the em (48
    /// to begin with, 0 for all of it), or `zoomed_from` where it's scaled or turned (20 to begin with), with `em` texels of a
    /// field to an em (64 to begin with, from 16 to 256). A field serves every size and place, also turned and zoomed, but
    /// takes more memory and longer to make than one size's mask.
    /// False when there can't be such fields. Opening another page puts them back.
    #[func]
    pub fn set_text_fields(
        &mut self,
        from: f32,
        #[opt(default = 20.0)] zoomed_from: f32,
        #[opt(default = 64.0)] em: f32,
    ) -> bool {
        let Some(page) = self.page_mut() else { return false };
        let fields = ruin::text::TextFields { from, zoomed_from, em };
        !page.doc.set_text_fields(fields).failed()
    }

    /// The problems Ruin found in the page's HTML and CSS, as text. Empty when there are none.
    #[func]
    pub fn get_diagnostics(&mut self) -> GString {
        let Some(page) = self.page_mut() else {
            return GString::new();
        };
        let mut all = page.doc.diagnostics();
        if let Some(frame) = page.doc.current() {
            all.extend(frame.diagnostics.iter().cloned());
        }
        GString::from(problems(&page.doc, &all).as_str())
    }
}

/// The problems `all` as text, leaving out the last ones when there are too many: each quotes its line, and a generated page can be
/// one long line, with more problems than a Godot string has room for.
fn problems(doc: &Document, all: &[Diagnostic]) -> String {
    const ENOUGH: usize = 64 * 1024;
    let mut text = String::new();
    for (i, one) in all.iter().enumerate() {
        if text.len() > ENOUGH {
            text.push_str(&format!("and {} more\n", all.len() - i));
            break;
        }
        text.push_str(&doc.render_diagnostics(std::slice::from_ref(one)));
    }
    text
}

impl RuinView {
    /// Runs `f` on the element with this `id`, or the row with this name; none when there's no page, or no such element.
    pub(crate) fn element<R>(&mut self, id: &GString, f: impl FnOnce(&mut Document, NodeId) -> R) -> Option<R> {
        let doc = &mut self.page_mut()?.doc;
        let node = named(doc, &id.to_string())?;
        Some(f(doc, node))
    }
}

/// The element with an `id`, or the row of a list by the list's `id`, a space and its key.
fn named(doc: &Document, name: &str) -> Option<NodeId> {
    doc.element_by_id(name).or_else(|| {
        let (list, key) = name.split_once(' ')?;
        doc.row_by_key(list, key)
    })
}

/// An attribute's value.
pub(crate) fn attribute<'d>(doc: &'d Document, node: NodeId, name: &str) -> Option<&'d str> {
    let name = doc.atoms().get(&name.to_ascii_lowercase())?;
    let element = doc.tree().get(node)?.element()?;
    element.attr(name).map(|a| a.value.as_str())
}

/// The `id` attribute of an element, empty when it has none.
pub fn id_of(doc: &Document, node: NodeId) -> GString {
    let id = doc
        .tree()
        .get(node)
        .and_then(|n| n.element())
        .and_then(|e| e.id)
        .map(|a| doc.atoms().name(a));
    GString::from(id.unwrap_or(""))
}

/// What a form control holds: see `get_element_value`.
pub fn value_of(doc: &Document, node: NodeId) -> Variant {
    if let Some(checked) = doc.checked(node) {
        return checked.to_variant();
    }
    let Some(text) = doc.value(node) else {
        return Variant::nil();
    };
    let slider = attribute(doc, node, "type").is_some_and(|t| t.eq_ignore_ascii_case("range"));
    match text.parse::<f64>() {
        Ok(number) if slider => number.to_variant(),
        _ => text.to_variant(),
    }
}

fn text_of(doc: &Document, node: NodeId) -> String {
    let tree = doc.tree();
    let texts = tree.descendants(node).filter_map(|n| match &tree.get(n)?.kind {
        NodeKind::Text(text) => Some(text.as_str()),
        _ => None,
    });
    texts.collect()
}

fn set_text(doc: &mut Document, node: NodeId, text: &str) {
    let tree = doc.tree();
    let has_text = tree
        .children(node)
        .any(|n| tree.get(n).is_some_and(|n| matches!(n.kind, NodeKind::Text(_))));
    if has_text {
        doc.set_text(node, text);
    } else if !text.is_empty() {
        let escaped = text.replace('&', "&amp;").replace('<', "&lt;");
        // The element is on the page, and text always parses.
        let _ = doc.insert_html(node, None, &escaped);
    }
}

fn empty(doc: &mut Document, node: NodeId) {
    let children: Vec<NodeId> = doc.tree().children(node).collect();
    for child in children {
        let _ = doc.remove(child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_goes_into_an_element_that_had_none() {
        let mut doc = Document::from_html("t", "<body><p id=a>old <b>bold</b></p><p id=b></p></body>");
        let (a, b) = (doc.element_by_id("a").unwrap(), doc.element_by_id("b").unwrap());
        set_text(&mut doc, a, "new ");
        assert_eq!(text_of(&doc, a), "new bold");
        set_text(&mut doc, b, "1 < 2 &amp; 3");
        assert_eq!(text_of(&doc, b), "1 < 2 &amp; 3");
        set_text(&mut doc, b, "");
        assert_eq!(text_of(&doc, b), "");
        set_text(&mut doc, b, "again");
        assert_eq!(text_of(&doc, b), "again");
    }

    #[test]
    fn a_row_has_a_name() {
        let doc = Document::from_html(
            "t",
            "<body><ul id=shop><li id=lamp data-key=lamp>1<li data-key='lamp oil'>2</ul>",
        );
        let text = |name| named(&doc, name).map(|n| text_of(&doc, n));
        assert_eq!(text("shop lamp").as_deref(), Some("1"));
        assert_eq!(text("shop lamp oil").as_deref(), Some("2"));
        assert_eq!(text("lamp").as_deref(), Some("1"));
        assert_eq!((text("shop rope"), text("lamp oil"), text("shop ")), (None, None, None));
    }

    #[test]
    fn a_long_line_of_problems_is_cut_short() {
        let mut doc = Document::from_html("t", &format!("<body>{}</body>", "<nope></nope>".repeat(2000)));
        doc.frame(ruin::Viewport {
            width: 100.0,
            height: 100.0,
            auto_height: false,
        });
        let all = doc.diagnostics();
        assert!(all.len() >= 2000, "{}", all.len());
        let text = problems(&doc, &all);
        assert!(text.len() < 200_000, "{}", text.len());
        assert!(text.trim_end().ends_with("more"), "{}", &text[text.len() - 100..]);
        assert_eq!(problems(&doc, &all[..1]), doc.render_diagnostics(&all[..1]));
    }
}
