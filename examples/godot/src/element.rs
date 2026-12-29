//! `RuinElement`, an element of a `RuinView`'s page as an object: what `get_element` and `get_row` give a script.

use godot::builtin::VariantType;
use godot::prelude::*;

use crate::view::RuinView;

/// An element of a RuinView's page, to keep in a variable. `get_element` gives the one with an `id`, and `get_row` a row of a
/// list. It's a name that's looked up each time it's used, so it's still good when the page was opened again, and can be made before
/// the page has the element. Using it while the page has none is an error in Godot's output, and `exists` says whether it has.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct RuinElement {
    /// Its text, with that of the elements in it. Setting it, in one with other elements in it, sets the first text directly in it.
    #[var(get = get_text, set = set_text)]
    text: PhantomVar<GString>,
    /// What it holds, when it's a form control: text, a slider's number, or whether a checkbox or a radio button is checked. Null
    /// for any other element. Setting it isn't the user's change, so there's no `value_changed`.
    #[var(get = get_value, set = set_value)]
    value: PhantomVar<Variant>,
    /// Where it was drawn in the last frame, in the view's own coordinates. Empty when it wasn't.
    #[var(get = get_rect, no_set)]
    rect: PhantomVar<Rect2>,
    view: Gd<RuinView>,
    /// What every method of the view's takes for it: its `id`, or for a row the list's `id`, a space and its key.
    name: GString,
    /// How it's called in an error.
    what: String,
}

#[godot_api(secondary)]
impl RuinView {
    /// The element with this `id`, to keep in a variable: `get_element("count").text = "3"`. It's looked up when it's used.
    #[func]
    pub fn get_element(&self, id: GString) -> Gd<RuinElement> {
        let what = format!("no element with the id \"{id}\"");
        RuinElement::of(self.to_gd(), id, what)
    }

    /// The row with this key in the list whose `id` is `list`, wherever it is by now: `get_row("shop", "potion")` for
    /// `<ul id="shop"><li data-for="item in shop" data-key="item.name">`. The key is text or a number. The other methods take it as an
    /// `id` too: `"shop potion"`.
    #[func]
    pub fn get_row(&self, list: GString, key: Variant) -> Gd<RuinElement> {
        let key = key_of(&key);
        let what = format!("no row with the key \"{key}\" in \"{list}\"");
        let name = GString::from(format!("{list} {key}").as_str());
        RuinElement::of(self.to_gd(), name, what)
    }
}

/// A key as the page has it: a whole number has no `.0`, as in one that's from JSON.
fn key_of(key: &Variant) -> String {
    match key.get_type() {
        VariantType::FLOAT => key.to::<f64>().to_string(),
        _ => key.stringify().to_string(),
    }
}

#[godot_api]
impl RuinElement {
    /// Whether the page has it now.
    #[func]
    pub fn exists(&self) -> bool {
        self.view()
            .is_some_and(|mut v| v.bind_mut().has_element(self.name.clone()))
    }

    #[func]
    pub fn get_text(&self) -> GString {
        self.ask(|v, id| v.get_element_text(id), |text| !text.is_empty())
    }

    #[func]
    pub fn set_text(&self, text: GString) {
        self.act(|v, id| v.set_element_text(id, text));
    }

    #[func]
    pub fn get_value(&self) -> Variant {
        self.ask(|v, id| v.get_element_value(id), |value| !value.is_nil())
    }

    #[func]
    pub fn set_value(&self, value: Variant) {
        if !self.act(|v, id| v.set_element_value(id, value)) && self.exists() {
            godot_error!(
                "Ruin: \"{}\" isn't a form control, so it has no value to set",
                self.name
            );
        }
    }

    #[func]
    pub fn get_rect(&self) -> Rect2 {
        self.ask(|v, id| v.get_element_rect(id), |rect| *rect != Rect2::default())
    }

    /// Replaces what's in it with `html`.
    #[func]
    pub fn set_html(&self, html: GString) -> bool {
        self.act(|v, id| v.set_element_html(id, html))
    }

    /// Adds `html` after what's in it.
    #[func]
    pub fn append_html(&self, html: GString) -> bool {
        self.act(|v, id| v.append_element_html(id, html))
    }

    /// Removes it and what's in it from the page.
    #[func]
    pub fn remove(&self) -> bool {
        self.act(|v, id| v.remove_element(id))
    }

    /// Turns a class on or off.
    #[func]
    pub fn set_class(&self, name: GString, #[opt(default = true)] on: bool) -> bool {
        self.act(|v, id| v.set_element_class(id, name, on))
    }

    /// Whether it has a class.
    #[func]
    pub fn has_class(&self, name: GString) -> bool {
        self.act(|v, id| v.has_element_class(id, name))
    }

    /// Sets an attribute.
    #[func]
    pub fn set_attribute(&self, name: GString, value: GString) -> bool {
        self.act(|v, id| v.set_element_attribute(id, name, value))
    }

    /// Takes an attribute away.
    #[func]
    pub fn remove_attribute(&self, name: GString) -> bool {
        self.act(|v, id| v.remove_element_attribute(id, name))
    }

    /// Whether it has an attribute.
    #[func]
    pub fn has_attribute(&self, name: GString) -> bool {
        self.act(|v, id| v.has_element_attribute(id, name))
    }

    /// An attribute. Empty when it hasn't got it.
    #[func]
    pub fn get_attribute(&self, name: GString) -> GString {
        self.ask(|v, id| v.get_element_attribute(id, name), |value| !value.is_empty())
    }

    /// Sets a CSS property of its own, such as a bar's `width`, or takes it away when `value` is empty. False for one that Ruin doesn't
    /// take, with the reason in Godot's output.
    #[func]
    pub fn set_style(&self, property: GString, value: GString) -> bool {
        self.act(|v, id| v.set_element_style(id, property, value))
    }

    /// Clicks it, as a user would. Returns whether that did anything.
    #[func]
    pub fn activate(&self) -> bool {
        self.act(|v, id| v.activate_element(id))
    }

    /// Gives it the keyboard. Returns whether it can have it.
    #[func]
    pub fn focus(&self) -> bool {
        self.act(|v, id| v.focus_element(id))
    }

    /// Scrolls what it's in as little as shows it.
    #[func]
    pub fn scroll_into_view(&self) -> bool {
        self.act(|v, id| v.scroll_to_element(id))
    }

    /// Shows a 3D scene in it, or none when `markup` is empty: see RuinView's `set_element_scene`.
    #[func]
    pub fn set_scene(&self, markup: GString) -> bool {
        self.act(|v, id| v.set_element_scene(id, markup))
    }

    /// Looks at its scene from `eye` toward `target`, `fov` degrees of it from top to bottom.
    #[func]
    pub fn set_camera(&self, eye: Vector3, target: Vector3, #[opt(default = 45.0)] fov: f32) -> bool {
        self.act(|v, id| v.set_element_camera(id, eye, target, fov))
    }

    /// Sets a property of a node of its scene. False when the scene has no such node, or it no such value.
    #[func]
    pub fn set_scene_property(&self, node: GString, property: GString, value: GString) -> bool {
        self.act(|v, id| v.set_scene_property(id, node, property, value))
    }

    /// Places a node of its scene in its group. False when the scene has no such node.
    #[func]
    pub fn set_scene_transform(&self, node: GString, transform: Transform3D) -> bool {
        self.act(|v, id| v.set_scene_transform(id, node, transform))
    }

    /// The name of its scene's node drawn at a place in the view, or empty.
    #[func]
    pub fn get_scene_node_at(&self, position: Vector2) -> GString {
        self.ask(|v, id| v.get_scene_node_at(id, position), |name| !name.is_empty())
    }
}

impl RuinElement {
    fn of(view: Gd<RuinView>, name: GString, what: String) -> Gd<Self> {
        Gd::from_object(Self {
            text: PhantomVar::default(),
            value: PhantomVar::default(),
            rect: PhantomVar::default(),
            view,
            name,
            what,
        })
    }

    /// The view, unless the game freed it.
    fn view(&self) -> Option<Gd<RuinView>> {
        self.view.is_instance_valid().then(|| self.view.clone())
    }

    /// Does what returns whether it did anything.
    fn act(&self, f: impl FnOnce(&mut RuinView, GString) -> bool) -> bool {
        self.ask(f, |did| *did)
    }

    /// What `f` returns, and an error when that's because the element isn't there. An answer that's `something` found it: only one
    /// that isn't has to be looked into.
    fn ask<R: Default>(&self, f: impl FnOnce(&mut RuinView, GString) -> R, something: impl FnOnce(&R) -> bool) -> R {
        let Some(mut view) = self.view() else {
            godot_error!("Ruin: the view of \"{}\" was freed", self.name);
            return R::default();
        };
        let answer = f(&mut view.bind_mut(), self.name.clone());
        // A handler that `activate` ran may have freed the view, or removed the element, but then it did something.
        if !something(&answer) && view.is_instance_valid() {
            let mut view = view.bind_mut();
            if !view.is_page_loaded() {
                godot_error!("Ruin: no page is open to look for \"{}\" in", self.name);
            } else if !view.has_element(self.name.clone()) {
                godot_error!("Ruin: the page has {}", self.what);
            }
        }
        answer
    }
}
