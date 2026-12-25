//! The plugin's parameters, by name, and their changes on their way to the host.

use std::sync::Arc;

use nice_plug_core::context::gui::GuiContext;
use nice_plug_core::params::Param;

/// A parameter of any kind. Values are from 0 to 1.
pub(crate) trait Control: Send + Sync {
    fn name(&self) -> &str;
    fn value(&self) -> f32;
    fn default_value(&self) -> f32;
    /// The value as text, with its unit.
    fn text(&self) -> String;
    /// The value `text` says, if it says one.
    fn parse(&self, text: &str) -> Option<f32>;
    /// The value one step up or down from `value`.
    fn step(&self, value: f32, up: bool, fine: bool) -> f32;
    /// The user takes hold of it: a host that's recording automation starts there.
    fn begin(&self);
    fn set(&self, value: f32);
    fn end(&self);
}

/// A parameter of `P`, the way to it, and the host that hears of its changes.
pub(crate) struct Bound<P, F> {
    pub name: &'static str,
    pub params: Arc<P>,
    pub host: GuiContext,
    pub get: F,
}

impl<P: Send + Sync, T: Param + 'static, F: Fn(&P) -> &T + Send + Sync> Control for Bound<P, F> {
    fn name(&self) -> &str {
        self.name
    }

    fn value(&self) -> f32 {
        (self.get)(&self.params).unmodulated_normalized_value()
    }

    fn default_value(&self) -> f32 {
        (self.get)(&self.params).default_normalized_value()
    }

    fn text(&self) -> String {
        let param = (self.get)(&self.params);
        param.normalized_value_to_string(param.unmodulated_normalized_value(), true)
    }

    fn parse(&self, text: &str) -> Option<f32> {
        (self.get)(&self.params).string_to_normalized_value(text)
    }

    fn step(&self, value: f32, up: bool, fine: bool) -> f32 {
        let param = (self.get)(&self.params);
        if up {
            param.next_normalized_step(value, fine)
        } else {
            param.previous_normalized_step(value, fine)
        }
    }

    fn begin(&self) {
        self.host.param_setter().begin_set_parameter((self.get)(&self.params));
    }

    fn set(&self, value: f32) {
        self.host
            .param_setter()
            .set_parameter_normalized((self.get)(&self.params), value);
    }

    fn end(&self) {
        self.host.param_setter().end_set_parameter((self.get)(&self.params));
    }
}

/// Every parameter the page can name.
pub(crate) struct Controls(Vec<Box<dyn Control>>);

impl Controls {
    pub fn new(all: Vec<Box<dyn Control>>) -> Controls {
        Controls(all)
    }

    /// Which one `name` is.
    pub fn find(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|c| c.name() == name)
    }

    pub fn get(&self, which: usize) -> &dyn Control {
        &*self.0[which]
    }

    pub fn begin(&self, which: usize) {
        self.0[which].begin();
    }

    pub fn set(&self, which: usize, value: f32) {
        let control = &self.0[which];
        let value = value.clamp(0.0, 1.0);
        if value != control.value() {
            control.set(value);
        }
    }

    pub fn end(&self, which: usize) {
        self.0[which].end();
    }

    /// Changes it at once, as one gesture.
    pub fn set_once(&self, which: usize, value: f32) {
        self.begin(which);
        self.set(which, value);
        self.end(which);
    }
}
