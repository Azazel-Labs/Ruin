use std::{cell::RefCell, rc::Rc};

use crate::bind::Var;
use crate::components::{SPIN, SpinControl, SpinSpec};
use crate::document::{Document, NodeId};

use crate::widgets::{Reply, Ui, basic::set_label};

impl Ui {
    /// A numeric field with increment/decrement arrows, bound to `value`.
    /// Shares editing and stepping behavior with immediate mode and host-authored components.
    #[track_caller]
    pub fn spin(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        label: &str,
        value: &Var<f64>,
        spec: SpinSpec,
    ) -> NodeId {
        let made = self.component(doc, parent, &SPIN);
        set_label(doc, &made, label);
        let control = Rc::new(RefCell::new(SpinControl::from_parts(
            doc,
            made.body.unwrap(),
            made.handle.unwrap(),
        )));
        let (state, model) = (control.clone(), value.clone());
        self.on(made.node, move |doc, event| {
            let before = model.peek();
            let mut value = before;
            let handled = state.borrow_mut().event(doc, event, &mut value, spec);
            if value != before {
                model.set(value);
            }
            if handled { Reply::Handled } else { Reply::Unhandled }
        });
        let (state, model) = (control.clone(), value.clone());
        self.effect(doc, move |doc| {
            let mut value = model.get();
            if state.borrow_mut().sync(doc, &mut value, spec) {
                model.set(value);
            }
        });
        let model = value.clone();
        self.tick(move |doc| {
            let mut value = model.peek();
            if control.borrow_mut().sync(doc, &mut value, spec) {
                model.set(value);
            }
        });
        made.node
    }
}
