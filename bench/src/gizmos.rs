//! The gizmos scene: a level editor's viewport with far more handles than one shows at a time, drawn again each frame, as an
//! app draws them, while one of them is dragged.

use ruin::view3d::gizmo::{GizmoInput, Gizmos, HandleStyle, Tool, TransformGizmo};
use ruin::view3d::scene::Transform;
use ruin::view3d::{Camera, Color, Stroke};
use ruin::{Document, NodeId};

use crate::scenes::WIDTH;

pub const HEIGHT: f32 = 1000.0;
pub const HTML: &str =
    r#"<body style="margin:0"><div id="view" style="width:1600px;height:1000px;background:#20242c"></div></body>"#;

/// Handles that move a point, in rows of [`ACROSS`].
pub const POINTS: usize = 300;
const ACROSS: usize = 30;
/// Gizmos that move, rotate and scale a transform.
const GIZMOS: usize = 20;
/// Balls whose radius is dragged.
const RADII: usize = 50;
/// Lines among them, over a grid.
const LINES: usize = 1000;

pub struct Level {
    view: NodeId,
    camera: Camera,
    gizmos: Gizmos,
    points: Vec<[f32; 3]>,
    places: Vec<Transform>,
    radii: Vec<f32>,
    /// Where the dragged point is on the screen before the drag.
    start: [f32; 2],
}

impl Level {
    /// The level, drawn once with no pointer over it.
    pub fn new(doc: &mut Document) -> Level {
        // From above, so that nothing is hidden and a point's place on the screen is plain.
        let camera = Camera::orbit([0.0; 3], 0.0, 90.0, 100.0).orthographic(100.0);
        let points = (0..POINTS)
            .map(|i| [(i % ACROSS) as f32 * 4.0 - 58.0, 0.0, (i / ACROSS) as f32 * 4.0 - 45.0])
            .collect();
        let places = (0..GIZMOS)
            .map(|i| Transform::translate([(i % 10) as f32 * 14.0 - 63.0, 0.0, (i / 10) as f32 * 20.0 + 5.0]))
            .collect();
        let mut level = Level {
            view: doc.element_by_id("view").expect("the page has #view"),
            camera,
            gizmos: Gizmos::default(),
            points,
            places,
            radii: vec![1.0; RADII],
            // 10 pixels a unit, the origin in the middle.
            start: [WIDTH / 2.0 - 580.0, HEIGHT / 2.0 - 450.0],
        };
        doc.set_camera3d(level.view, camera);
        level.draw(doc, None, false);
        level
    }

    /// The pointer comes over the first point's handle, and presses it.
    pub fn press(&mut self, doc: &mut Document) {
        self.draw(doc, Some(self.start), false);
        self.draw(doc, Some(self.start), true);
        assert!(self.gizmos.busy(), "the pointer presses the first handle");
    }

    /// Frame `i` of the drag, each somewhere else.
    pub fn drag(&mut self, doc: &mut Document, i: usize) {
        let turn = i as f32 * 0.1;
        let at = [
            self.start[0] + 20.0 * turn.sin() + 1.0,
            self.start[1] + 20.0 * turn.cos(),
        ];
        let before = self.points[0];
        self.draw(doc, Some(at), true);
        assert!(self.points[0] != before, "the first point follows the pointer");
    }

    fn draw(&mut self, doc: &mut Document, at: Option<[f32; 2]>, down: bool) {
        let mut input = GizmoInput::new(self.camera, [WIDTH, HEIGHT]).down(down);
        input.at = at;
        let (gizmos, points, places, radii) = (&mut self.gizmos, &mut self.points, &mut self.places, &mut self.radii);
        let tool = TransformGizmo {
            tool: Tool::All,
            ..TransformGizmo::default()
        };
        let style = HandleStyle::default();
        doc.draw3d(self.view, |d| {
            let gray = Color::rgba(1.0, 1.0, 1.0, 0.25);
            d.stroke(Stroke::px(1.0).color(gray));
            d.grid([-80.0, 0.0, -50.0], [160.0, 0.0, 0.0], [0.0, 0.0, 100.0], [160, 100]);
            for i in 0..LINES {
                let x = (i % 100) as f32 * 1.5 - 75.0;
                let z = (i / 100) as f32 * 4.0;
                d.segment([x, 0.0, z], [x + 1.0, 1.0, z + 3.0]);
            }
            let mut g = gizmos.frame(d, &input);
            for (i, p) in points.iter_mut().enumerate() {
                _ = g.point(1 + i as u64, p, &style);
            }
            for (i, p) in places.iter_mut().enumerate() {
                _ = g.transform(1000 + i as u64, p, &tool);
            }
            for (i, r) in radii.iter_mut().enumerate() {
                let center = [(i % 25) as f32 * 5.0 - 60.0, 0.0, (i / 25) as f32 * 5.0 + 38.0];
                _ = g.radius(2000 + i as u64, center, r, &style);
            }
        });
    }
}
