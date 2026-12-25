use crate::components::{SpinControl, SpinSpec};

use crate::im::{Kind, Response, Ui, shown_part};

pub(crate) struct State {
    pub control: SpinControl,
    pub pending: Vec<crate::document::Event>,
}

impl Ui<'_> {
    /// A numeric field with increment/decrement arrows. Enter or blur commits; Escape cancels.
    /// Up/Down step once (Shift: ten), PageUp/PageDown ten times. Values use f64 precision.
    #[track_caller]
    pub fn spin(&mut self, label: &str, value: &mut f64, spec: SpinSpec) -> Response {
        let slot = self.widget(Kind::Spin, Some(label));
        self.set_label(slot, shown_part(label));
        let s = self.slot(slot);
        let (node, field, buttons, clicked) = (s.node, s.body.unwrap(), s.handle.unwrap(), s.input.clicks > 0);
        let before = *value;
        let state = self.cx.spin_controls.entry(node).or_insert_with(|| State {
            control: SpinControl::from_parts(self.doc, field, buttons),
            pending: Vec::new(),
        });
        for event in state.pending.drain(..) {
            state.control.event(self.doc, &event, value, spec);
        }
        state.control.sync(self.doc, value, spec);
        self.response(slot, clicked, *value != before)
    }
}
