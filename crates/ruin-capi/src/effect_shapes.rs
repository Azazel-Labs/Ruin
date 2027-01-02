//! Shapes for a custom effect's paint callback. All edges use Ruin's analytic antialiasing.
//! Coordinates are page CSS pixels; include the frame's rect origin. Feather adds to the one-pixel edge ramp.

#![cfg_attr(abi, values(RuinFxCap = RUIN_FX_CAP_*))]

use crate::ffi::{Fail, RUIN_OK, RuinStatus, run, second, slice};
use ruin::fx::{Blend, Cap, Dash, Fill, Fx, Glow, Polyline, Stroke};
use ruin::style::values::Color;

/// Borrowed shape builder, valid only on the thread and inside the paint callback receiving it.
/// Never free or retain it. The first failed shape stops further shape work in this callback.
#[cfg_attr(abi, scoped)]
pub struct RuinFx {
    pub(crate) raw: *mut Fx,
    pub(crate) error: RuinStatus,
}

/// A point in page CSS pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinFxPoint {
    pub x: f32,
    pub y: f32,
}

/// Color and coverage for a fill, or a stroke's paint. Colors are straight-alpha RGBA8, red in the low byte.
/// Zero initialization gives transparent paint; set color and leave gradient false for a solid color.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinFxPaint {
    pub color: u32,
    /// Edge color for discs/pies, end color for lines/polylines; ignored when gradient is false.
    pub end_color: u32,
    pub glow_radius: f32,
    pub glow_strength: f32,
    pub feather: f32,
    pub gradient: bool,
    pub additive: bool,
}

/// Round stroke cap.
pub const RUIN_FX_CAP_ROUND: u32 = 0;
/// Flat stroke cap.
pub const RUIN_FX_CAP_BUTT: u32 = 1;
/// Square stroke cap extending half a width past the endpoint.
pub const RUIN_FX_CAP_SQUARE: u32 = 2;

/// Stroke settings. Zero dash lengths disable dashes. Rings, arcs and rectangle outlines ignore dashes
/// and gradients, as the Rust shape API does. Width, glow and feather are nonnegative CSS pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RuinFxStroke {
    pub paint: RuinFxPaint,
    pub width: f32,
    #[cfg_attr(abi, values(RuinFxCap))]
    pub cap: u32,
    pub dash_on: f32,
    pub dash_off: f32,
    pub dash_phase: f32,
}

pub(crate) fn color(c: u32) -> Color {
    Color::rgba(
        (c & 255) as f32 / 255.0,
        ((c >> 8) & 255) as f32 / 255.0,
        ((c >> 16) & 255) as f32 / 255.0,
        (c >> 24) as f32 / 255.0,
    )
}
pub(crate) fn pack(c: Color) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    b(c.r) | (b(c.g) << 8) | (b(c.b) << 16) | (b(c.a) << 24)
}
pub(crate) fn finite(v: f32) -> Result<(), Fail> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Fail::range("effect numbers must be finite"))
    }
}
pub(crate) fn positive(v: f32) -> Result<(), Fail> {
    finite(v)?;
    if v >= 0.0 {
        Ok(())
    } else {
        Err(Fail::range("effect dimensions must be nonnegative"))
    }
}
fn point(p: RuinFxPoint) -> Result<[f32; 2], Fail> {
    finite(p.x)?;
    finite(p.y)?;
    Ok([p.x, p.y])
}
impl RuinFxPaint {
    fn get(self) -> Result<Fill, Fail> {
        positive(self.glow_radius)?;
        positive(self.glow_strength)?;
        positive(self.feather)?;
        Ok(Fill {
            color: color(self.color),
            edge_color: self.gradient.then(|| color(self.end_color)),
            glow: Glow {
                radius: self.glow_radius,
                strength: self.glow_strength,
            },
            blend: if self.additive { Blend::Add } else { Blend::Over },
            feather: self.feather,
        })
    }
}
impl RuinFxStroke {
    fn get(self) -> Result<Stroke, Fail> {
        let fill = self.paint.get()?;
        positive(self.width)?;
        positive(self.dash_on)?;
        positive(self.dash_off)?;
        finite(self.dash_phase)?;
        let cap = match self.cap {
            RUIN_FX_CAP_ROUND => Cap::Round,
            RUIN_FX_CAP_BUTT => Cap::Butt,
            RUIN_FX_CAP_SQUARE => Cap::Square,
            _ => return Err(Fail::range("unknown stroke cap")),
        };
        Ok(Stroke {
            width: self.width,
            color: fill.color,
            end_color: fill.edge_color,
            cap,
            dash: Some(Dash {
                on: self.dash_on,
                off: self.dash_off,
                phase: self.dash_phase,
            }),
            glow: fill.glow,
            blend: fill.blend,
            feather: fill.feather,
        })
    }
}

unsafe fn draw(fx: *mut RuinFx, f: impl FnOnce(&mut Fx) -> Result<(), Fail>) -> RuinStatus {
    // SAFETY: a nonnull builder is exclusively borrowed by its current paint callback.
    let Some(fx) = (unsafe { fx.as_mut() }) else {
        return run::<()>(|| Err(Fail::null("effect builder"))).unwrap_err();
    };
    if fx.error == RUIN_OK {
        // SAFETY: the registered effect lends its live Fx for exactly this callback.
        fx.error = run(|| f(unsafe { &mut *fx.raw })).err().unwrap_or(RUIN_OK);
    }
    fx.error
}

/// Adds a stroked line.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_line(
    fx: *mut RuinFx,
    a: RuinFxPoint,
    b: RuinFxPoint,
    stroke: RuinFxStroke,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            fx.line(point(a)?, point(b)?, &stroke.get()?);
            Ok(())
        })
    }
}

/// Whether a line through points ends where it stops.
pub type RuinPolyline = u32;
/// It has two ends.
pub const RUIN_POLYLINE_OPEN: RuinPolyline = 0;
/// It goes back to its first point.
pub const RUIN_POLYLINE_CLOSED: RuinPolyline = 1;

pub(crate) fn polyline(ends: RuinPolyline) -> Result<Polyline, Fail> {
    Ok(Polyline::when(second(ends, "RuinPolyline")?))
}

/// Adds a polyline with round joins, open or closed as `ends` says. Optional widths has one
/// nonnegative width per point; null uses stroke.width. Dashes and gradients run along the whole line.
/// # Safety
/// `fx` is scoped to the callback. points is readable for count records; widths is null or count floats.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(points = count, widths = count), optional(widths))]
pub unsafe extern "C" fn ruin_fx_polyline(
    fx: *mut RuinFx,
    points: *const RuinFxPoint,
    widths: *const f32,
    count: usize,
    ends: RuinPolyline,
    stroke: RuinFxStroke,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder and readable arrays.
    unsafe {
        draw(fx, |fx| {
            let points: Vec<_> = slice(points, count)?
                .iter()
                .map(|p| point(*p))
                .collect::<Result<_, _>>()?;
            let stroke = stroke.get()?;
            let ends = polyline(ends)?;
            if widths.is_null() {
                fx.polyline(&points, ends, &stroke);
            } else {
                let widths = slice(widths, count)?;
                for &w in widths {
                    positive(w)?;
                }
                fx.polyline_widths(&points, widths, ends, &stroke);
            }
            Ok(())
        })
    }
}

/// Adds a filled disc.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_disc(
    fx: *mut RuinFx,
    center: RuinFxPoint,
    radius: f32,
    paint: RuinFxPaint,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            positive(radius)?;
            fx.disc(point(center)?, radius, &paint.get()?);
            Ok(())
        })
    }
}

/// Adds a circle outline.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_ring(
    fx: *mut RuinFx,
    center: RuinFxPoint,
    radius: f32,
    stroke: RuinFxStroke,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            positive(radius)?;
            fx.ring(point(center)?, radius, &stroke.get()?);
            Ok(())
        })
    }
}

/// Adds an arc; angles are radians, clockwise with +y down.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_arc(
    fx: *mut RuinFx,
    center: RuinFxPoint,
    radius: f32,
    start: f32,
    sweep: f32,
    stroke: RuinFxStroke,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            positive(radius)?;
            finite(start)?;
            finite(sweep)?;
            fx.arc(point(center)?, radius, start, sweep, &stroke.get()?);
            Ok(())
        })
    }
}

/// Adds a filled pie; angles are radians, clockwise with +y down.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_pie(
    fx: *mut RuinFx,
    center: RuinFxPoint,
    radius: f32,
    start: f32,
    sweep: f32,
    paint: RuinFxPaint,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            positive(radius)?;
            finite(start)?;
            finite(sweep)?;
            fx.pie(point(center)?, radius, start, sweep, &paint.get()?);
            Ok(())
        })
    }
}

/// Adds a rounded rectangle fill, from its top-left origin and nonnegative size.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_rect(
    fx: *mut RuinFx,
    origin: RuinFxPoint,
    size: RuinFxPoint,
    radius: f32,
    paint: RuinFxPaint,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            positive(size.x)?;
            positive(size.y)?;
            positive(radius)?;
            fx.rect(point(origin)?, point(size)?, radius, &paint.get()?);
            Ok(())
        })
    }
}

/// Adds a rounded rectangle outline centered on its edge.
/// # Safety
/// `fx` is null or the current paint callback's builder, exclusively used during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_fx_rect_stroke(
    fx: *mut RuinFx,
    origin: RuinFxPoint,
    size: RuinFxPoint,
    radius: f32,
    stroke: RuinFxStroke,
) -> RuinStatus {
    // SAFETY: the caller supplies the scoped builder.
    unsafe {
        draw(fx, |fx| {
            positive(size.x)?;
            positive(size.y)?;
            positive(radius)?;
            fx.rect_stroke(point(origin)?, point(size)?, radius, &stroke.get()?);
            Ok(())
        })
    }
}
