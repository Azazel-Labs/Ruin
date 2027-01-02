//! Exercises real registered callbacks, typed overrides, retained clocks and effect draw ordering.
use super::*;
use ruin::fx::effect::{Effect, Frame, Inputs, Param, Value};
use ruin::fx::{Fill, Fx, Polyline, Stroke};
use ruin::style::values::Color;

const HTML: &str = r#"<html><head><style>
body {margin:0;padding:12px;background:#18243b}
.box {width:110px;height:70px;margin:10px;effect:shapes;border-radius:12px;background:#385270}
#orbit {effect:orbit;--orbit-count:8;--orbit-radius:4px}
.turned {transform:rotate(13deg) scale(1.1,.8);opacity:.6}
.clip {width:90px;height:50px;overflow:hidden;border-radius:18px}
.filtered {filter:blur(1px);isolation:isolate;opacity:.7}
.glass {position:absolute;left:36px;top:30px;width:65px;height:30px;backdrop-filter:invert(1);background:#fff2}
.cover {position:absolute;left:38px;top:52px;width:30px;height:12px;background:#c75}
</style></head><body><div class='box' id='orbit'></div><div class='glass'></div><div class='cover'></div>
<div class='box turned'></div><div class='clip'><div class='box'></div></div>
<div class='box filtered'></div><div style='position:absolute;left:-50px;top:360px' class='box'></div>
</body></html>"#;

struct Shapes;
impl Effect for Shapes {
    fn params(&self) -> Vec<Param> {
        Vec::new()
    }
    fn reach(&self, _: &Inputs<'_>) -> f32 {
        4.0
    }
    fn paint(&self, fx: &mut Fx, frame: &Frame<'_>) {
        let r = frame.shape.rect;
        let at = |x, y| [r.x + x, r.y + y];
        let ink = Color::from_hex(0x77ddff);
        let stroke = Stroke::new(2.0, ink);
        fx.rect(at(2.0, 2.0), [18.0, 12.0], 4.0, &Fill::new(ink));
        fx.line(at(4.0, 25.0), at(90.0, 19.0), &stroke.dash(5.0, 3.0));
        fx.polyline(
            &[at(2.0, 44.0), at(18.0, 30.0), at(35.0, 44.0)],
            Polyline::Open,
            &stroke,
        );
        fx.ring(at(65.0, 44.0), 9.0, &stroke.glow(3.0, 0.5).add());
        fx.arc(at(90.0, 48.0), 10.0, frame.time as f32, 2.0, &stroke);
        fx.pie(at(44.0, 58.0), 9.0, 0.5, 2.5, &Fill::new(Color::from_hex(0xffaa44)));
        fx.rect_stroke(at(2.0, 2.0), [100.0, 60.0], frame.shape.radii[0], &stroke);
    }
}

pub(super) fn run(base: &impl ViewBase, slot: i32) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html("effects.html", HTML);
        crate::effects::register(&mut doc);
        doc.register_effect("shapes", Shapes);
        let orbit = doc.element_by_id("orbit").unwrap();
        let viewport = Viewport {
            width: 190.0,
            height: 460.0,
            auto_height: false,
        };
        let mut surface = Surface::new();
        for (time, count) in [
            (0.0, None),
            (0.7, None),
            (1.1, Some(0.0)),
            (1.7, Some(64.0)),
            (2.0, Some(3.0)),
        ] {
            doc.set_time(time);
            if let Some(count) = count {
                doc.set_effect_input(orbit, "orbit", "count", Some(Value::Number(count)))
                    .unwrap();
                doc.set_effect_input(orbit, "orbit", "color", Some(Value::Color(Color::from_hex(0xee88aa))))
                    .unwrap();
            }
            outcomes.push(frame(
                base,
                slot,
                &format!("effects@{scale}x-{time}"),
                &mut doc,
                &mut surface,
                viewport,
                scale,
            ));
            if !doc.diagnostics().is_empty() {
                outcomes.push(failure("effect diagnostics"));
            }
        }
        // Same final scene rebuilt in a fresh core, in addition to every frame's CPU comparison.
        let mut fresh = Surface::new();
        outcomes.push(frame(
            base,
            slot + 20,
            &format!("effects-fresh@{scale}x"),
            &mut doc,
            &mut fresh,
            viewport,
            scale,
        ));
        if base.read_pixels(slot) != base.read_pixels(slot + 20) {
            outcomes.push(failure("retained effect pixels differ from fresh core"));
        }
        base.release_slot(slot);
        base.release_slot(slot + 20);
    }
    outcomes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_effect_scene_has_visible_shapes_and_no_diagnostics() {
        let mut doc = Document::from_html("effects.html", HTML);
        crate::effects::register(&mut doc);
        doc.register_effect("shapes", Shapes);
        let mut surface = Surface::new();
        let damage = doc.update(Viewport {
            width: 190.0,
            height: 460.0,
            auto_height: false,
        });
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        surface.follow(&mut doc, damage, 1.5, (285, 690));
        let core = &surface.core;
        let mut draws = 0;
        for (p, pass) in core.passes().iter().enumerate() {
            for item in &pass.items {
                if let ruin::render::PassItem::Effect(e) = item {
                    let place = core.effect_place(p, *e).expect("visible effect");
                    assert!(!place.instances.is_empty());
                    draws += 1;
                }
            }
        }
        assert_eq!(draws, 5);
    }
}
