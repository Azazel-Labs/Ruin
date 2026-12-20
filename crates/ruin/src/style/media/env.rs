//! The environment variables `env()` reads, as the host reports them. Every value is in CSS pixels.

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
/// has no such overlay, so `env()` takes its fallback) and the virtual keyboard's rectangle (zero while none is
/// shown).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Variables {
    pub safe_area_inset: EdgeInsets,
    pub safe_area_max_inset: EdgeInsets,
    pub titlebar_area: Option<EnvRect>,
    pub keyboard: EnvRect,
}

impl Variables {
    /// The value of the variable `name` (lowercase, as CSS names it), or `None` if it isn't one Ruin defines.
    pub fn get(&self, name: &str) -> Option<f32> {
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
