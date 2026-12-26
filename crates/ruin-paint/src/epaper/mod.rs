//! Pages on electronic paper: its few colors, its slow refreshes, and the ghosts that quick ones leave.
//!
//! An e-paper panel shows black and white, a few grays, or a few inks, and keeps its picture without power. Showing
//! another takes seconds and flashes, unless the panel can refresh a part of itself, which is quick but leaves a faint
//! ghost of what was there. So a page goes to one in three steps:
//!
//! - [`Sheet::draw`] turns the page's picture into the panel's [`Inks`]. Flat colors become patterns of dots, letters
//!   and thin lines the nearest ink. Each dot depends only on its own place and the pixels beside it, so a change on the
//!   page changes nothing elsewhere on the panel.
//! - [`Planner::next`] compares what the panel shows with what it should, and says how to refresh it: a part, all of
//!   it, later, or not at all. It counts the quick refreshes that each part has had, so that a full one comes when it's
//!   due.
//! - Your driver for the panel does it, with [`Sheet::rows`].
//!
//! Tell the page about its screen, so it can style itself with `@media (monochrome)` and `@media (update: slow)`. A
//! page for such a screen needs no animations, and one that has a transition anyway shows only its end if the clock jumps
//! past it: `doc.set_time(doc.time() + 60.0)` before the picture is made.
//!
//! ```ignore
//! use ruin::epaper::{Inks, Panel, Planner, Refresh, Sheet};
//! use ruin::{Document, MediaScreen, UpdateRate, Viewport};
//!
//! let mut doc = Document::from_html("page.html", "<body style='font: 40px Inter'><p id=now>8:05</p></body>");
//! doc.set_media_screen(MediaScreen { update: UpdateRate::Slow, monochrome: 1, ..MediaScreen::default() });
//! let view = Viewport { width: 800.0, height: 480.0, auto_height: false };
//! let inks = Inks::BLACK_AND_WHITE;
//! let mut planner = Planner::new(Panel { partials: 8, rest: 180, longest: 24 * 60 * 60 });
//!
//! // What the panel shows: nothing we know, the first time.
//! let mut shown = Sheet::new(800, 480, inks);
//! let mut picture = |doc: &mut Document| {
//!     let frame = doc.frame(view);
//!     let image = doc.render(&frame, 1.0);
//!     let mut sheet = Sheet::new(800, 480, inks);
//!     sheet.draw(&image.pixels, inks, sheet.area());
//!     sheet
//! };
//! let first = picture(&mut doc);
//! assert_eq!(planner.next(0, &shown, &first), Refresh::Full);
//! shown = first;
//!
//! // Five minutes later only the time has changed, and only its part of the panel is refreshed.
//! let text = doc.element_by_id("now").and_then(|n| doc.tree().node(n).first_child()).unwrap();
//! doc.set_text(text, "8:10");
//! let next = picture(&mut doc);
//! let Refresh::Part(area) = planner.next(300, &shown, &next) else { panic!() };
//! assert!(area.width < 200 && area.height < 60);
//! for row in next.rows(area) {
//!     // Send it to the panel.
//! }
//! ```

// Written with nothing but `core` and `Vec`, because examples/small uses this file on chips that have no more.
mod inks;
mod plan;
mod sheet;

pub use inks::{Inks, Mix, is_lit};
pub use plan::{Panel, Planner, Refresh};
pub use sheet::{Area, Sheet};

#[cfg(test)]
mod tests;
