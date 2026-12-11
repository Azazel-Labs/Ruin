//! A sample custom effect. Register application effects in `register` for each newly opened document.
use sprig::Document;
use sprig::fx::effect::{Effect, Frame, Inputs, Param};
use sprig::fx::{Fill, Fx};
use sprig::style::values::Color;

pub fn register(doc: &mut Document) {
    doc.register_effect("orbit", Orbit);
}

pub struct Orbit;

impl Effect for Orbit {
    fn params(&self) -> Vec<Param> {
        vec![
            Param::color("color", Color::from_hex(0xffd166)),
            Param::length("radius", 3.0),
            Param::number("count", 5.0),
        ]
    }
    fn reach(&self, inputs: &Inputs<'_>) -> f32 {
        inputs.number("radius").clamp(0.0, 20.0)
    }
    fn paint(&self, fx: &mut Fx, frame: &Frame<'_>) {
        let r = frame.shape.rect;
        let count = frame.inputs.number("count").clamp(0.0, 64.0) as usize;
        let radius = frame.inputs.number("radius").clamp(0.0, 20.0);
        let fill = Fill::new(frame.inputs.color("color"));
        for i in 0..count {
            let angle = frame.time as f32 * 2.0 + i as f32 / count as f32 * std::f32::consts::TAU;
            fx.disc(
                [
                    r.x + r.w * (0.5 + angle.cos() * 0.45),
                    r.y + r.h * (0.5 + angle.sin() * 0.4),
                ],
                radius,
                &fill,
            );
        }
    }
}
