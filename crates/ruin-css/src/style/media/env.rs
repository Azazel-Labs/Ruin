//! The environment variables `env()` reads, as the host reports them. Every value is in CSS pixels, but
//! the text scale, which is a number.

/// Distances in from a rectangle's edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// A rectangle in the viewport: its left and top, and its size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnvRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// What `env()` substitutes: the safe area's insets (zero on a rectangular screen with nothing over it), the most
/// they can grow to, the title bar area a window-controls-overlay window leaves the page (`None` when the window
/// has no such overlay, so `env()` takes its fallback), the virtual keyboard's rectangle (zero while none is
/// shown) and how large the user wants text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variables {
    pub safe_area_inset: EdgeInsets,
    pub safe_area_max_inset: EdgeInsets,
    pub titlebar_area: Option<EnvRect>,
    pub keyboard: EnvRect,
    /// The size the user asks the system for text in, over its usual size: `preferred-text-scale`. 1 unless set.
    pub text_scale: f32,
}

impl Default for Variables {
    fn default() -> Variables {
        Variables {
            safe_area_inset: EdgeInsets::default(),
            safe_area_max_inset: EdgeInsets::default(),
            titlebar_area: None,
            keyboard: EnvRect::default(),
            text_scale: 1.0,
        }
    }
}

/// What a variable holds, as CSS writes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    /// A length in CSS pixels.
    Px(f32),
    Number(f32),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let finite = |v: f32| if v.is_finite() { v } else { 0.0 };
        match *self {
            Value::Px(v) => write!(f, "{}px", finite(v)),
            Value::Number(v) => write!(f, "{}", finite(v)),
        }
    }
}

impl Variables {
    /// The value of the variable `name` (lowercase, as CSS names it), or `None` if it isn't one Ruin defines.
    pub fn get(&self, name: &str) -> Option<Value> {
        if name == "preferred-text-scale" {
            return Some(Value::Number(self.text_scale));
        }
        self.length(name).map(Value::Px)
    }

    fn length(&self, name: &str) -> Option<f32> {
        let sides = |i: &EdgeInsets, side: &str| match side {
            "top" => Some(i.top),
            "right" => Some(i.right),
            "bottom" => Some(i.bottom),
            "left" => Some(i.left),
            _ => None,
        };
        if let Some(side) = name.strip_prefix("safe-area-inset-") {
            return sides(&self.safe_area_inset, side);
        }
        if let Some(side) = name.strip_prefix("safe-area-max-inset-") {
            return sides(&self.safe_area_max_inset, side);
        }
        if let Some(part) = name.strip_prefix("titlebar-area-") {
            let r = self.titlebar_area?;
            return match part {
                "x" => Some(r.x),
                "y" => Some(r.y),
                "width" => Some(r.width),
                "height" => Some(r.height),
                _ => None,
            };
        }
        let k = &self.keyboard;
        match name.strip_prefix("keyboard-inset-")? {
            "top" => Some(k.y),
            "left" => Some(k.x),
            "right" => Some(k.x + k.width),
            "bottom" => Some(k.y + k.height),
            "width" => Some(k.width),
            "height" => Some(k.height),
            _ => None,
        }
    }
}
