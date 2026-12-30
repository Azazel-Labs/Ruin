//! The page's elements that the game draws in its world (`appearance: host(name)`): what `URuinControlComponent` asks of
//! the view.

use ruin::document::{AccessAction, ControlTrack, KeyOutcome, User};
use ruin::dom::ElementState;
use ruin::{Document, NodeId};

use crate::named;

/// The elements the game draws, by their ids, and how many components draw each.
#[derive(Default)]
pub(crate) struct Controls(Vec<(String, u32)>);

impl Controls {
    pub(crate) fn draw(&mut self, id: &str, on: bool) {
        match self.0.iter_mut().find(|(i, _)| i == id) {
            Some((_, count)) if on => *count += 1,
            Some((_, count)) => *count = count.saturating_sub(1),
            None if on => self.0.push((id.to_owned(), 1)),
            None => {}
        }
    }

    /// Claims the looks its elements ask for, and gives back those whose components are gone. Returns whether that
    /// changed what the page paints.
    pub(crate) fn claim(&mut self, doc: &mut Document) -> bool {
        if self.0.is_empty() {
            return false;
        }
        let look = |doc: &Document, id: &str| Some(doc.look_of(named(doc, id)?)?.to_owned());
        let mut changed = false;
        for (id, _) in self.0.iter().filter(|(_, count)| *count == 0) {
            let Some(name) = look(doc, id) else { continue };
            let wanted = |(other, count): &(String, u32)| *count > 0 && look(doc, other).as_ref() == Some(&name);
            if !self.0.iter().any(wanted) {
                changed |= doc.release_look(&name);
            }
        }
        self.0.retain(|(_, count)| *count > 0);
        for (id, _) in &self.0 {
            if let Some(name) = look(doc, id).filter(|n| !doc.look_claimed(n)) {
                changed |= doc.claim_look(&name);
            }
        }
        changed
    }
}

/// See `URuinView::control_state`.
pub(crate) fn state(doc: &Document, id: &str) -> Option<[f32; 2]> {
    let node = named(doc, id)?;
    let control = doc.host_control(node)?;
    let on = |state, bit: u8| if control.state.contains(state) { bit } else { 0 };
    let bits = on(ElementState::HOVER, 1)
        | on(ElementState::ACTIVE, 2)
        | on(ElementState::FOCUS, 4)
        | on(ElementState::FOCUS_VISIBLE, 8)
        | on(ElementState::CHECKED, 16)
        | if control.disabled { 32 } else { 0 }
        | if slides(doc, node) { 64 } else { 0 };
    Some([control.value.unwrap_or(-1.0), f32::from(bits)])
}

/// Whether a press holds the element and drags its value, as a slider's does.
fn slides(doc: &Document, node: NodeId) -> bool {
    doc.attr(node, "type").is_some_and(|t| t.eq_ignore_ascii_case("range")) || doc.attr(node, "role") == Some("slider")
}

/// See `URuinView::slide_control`.
pub(crate) fn slide(doc: &mut Document, id: &str, share: f32) -> Option<KeyOutcome> {
    let node = named(doc, id)?;
    let (min, max, ..) = doc.range(node)?;
    let to = min + (max - min) * f64::from(share.clamp(0.0, 1.0));
    // As a screen reader moves it: fitted to its step, with the events of a user's change, and the focus left alone.
    Some(doc.access_action(User::FIRST, node, AccessAction::SetValue(&to.to_string())))
}

/// See `URuinView::custom_value`.
pub(crate) fn custom(doc: &Document, id: &str, name: &str) -> Vec<f32> {
    let Some(node) = named(doc, id) else {
        return Vec::new();
    };
    if let Some(number) = doc.custom_number(node, name) {
        return vec![number];
    }
    doc.custom_color(node, name)
        .map_or_else(Vec::new, |c| vec![c.r, c.g, c.b, c.a])
}

/// See `URuinView::track_at`. `track` is its kind (1 a line, 2 an arc, 3 a pad), three points or directions, and degrees.
pub(crate) fn track_at(track: &[f32], ray: &[f32]) -> Option<[f32; 2]> {
    let three = |of: &[f32], at: usize| -> Option<[f64; 3]> {
        Some([
            f64::from(*of.get(at)?),
            f64::from(*of.get(at + 1)?),
            f64::from(*of.get(at + 2)?),
        ])
    };
    let (a, b, c) = (three(track, 1)?, three(track, 4)?, three(track, 7)?);
    let track = match *track.first()? as i32 {
        1 => ControlTrack::Line { from: a, to: b },
        2 => ControlTrack::Arc {
            pivot: a,
            axis: b,
            start: c,
            degrees: f64::from(*track.get(10)?),
        },
        3 => ControlTrack::Pad {
            corner: a,
            across: b,
            down: c,
        },
        _ => return None,
    };
    let now = (*ray.get(6)?, *ray.get(7)?);
    let (across, down) = track.at(three(ray, 0)?, three(ray, 3)?, now);
    Some([across, down])
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::Viewport;

    #[test]
    fn a_page_gives_up_the_controls_the_game_draws_and_gets_them_back() {
        let page = Viewport {
            width: 300.0,
            height: 200.0,
            auto_height: false,
        };
        let mut doc = Document::from_html(
            "kiosk",
            r#"<input id="lever" type="range" min="0" max="10" value="5" style="appearance: host(brass-lever)">
               <button id="go" style="--lit: 0.5; --hue: #ff000080; appearance: host(big-button)">Go</button>"#,
        );
        doc.update(page);
        let mut controls = Controls::default();
        assert!(!controls.claim(&mut doc));
        controls.draw("lever", true);
        controls.draw("lever", true);
        controls.draw("go", true);
        controls.draw("not-there", true);
        assert!(controls.claim(&mut doc) && !controls.claim(&mut doc));
        doc.update(page);
        assert_eq!(state(&doc, "lever"), Some([0.5, 64.0]));
        assert_eq!(state(&doc, "go"), Some([-1.0, 0.0]));
        assert_eq!(custom(&doc, "go", "--lit"), [0.5]);
        assert_eq!(custom(&doc, "go", "--hue")[..3], [1.0, 0.0, 0.0]);
        assert!(custom(&doc, "go", "--none").is_empty());

        // Two components had the lever: it's the page's again once both are gone.
        controls.draw("lever", false);
        assert!(!controls.claim(&mut doc));
        controls.draw("lever", false);
        assert!(controls.claim(&mut doc));
        doc.update(page);
        assert_eq!(state(&doc, "lever"), None);
        assert!(state(&doc, "go").is_some());
    }

    #[test]
    fn the_game_moves_a_slider_by_an_input_of_its_own() {
        let page = Viewport {
            width: 300.0,
            height: 200.0,
            auto_height: false,
        };
        let mut doc = Document::from_html(
            "kiosk",
            r#"<input id="lever" type="range" min="20" max="30" step="1" value="25"><button id="go">Go</button>
               <input id="off" type="range" disabled>"#,
        );
        doc.update(page);
        let [lever, off] = ["lever", "off"].map(|i| doc.element_by_id(i).unwrap());
        assert_eq!(slide(&mut doc, "lever", 0.72), Some(KeyOutcome::Edited(lever)));
        assert_eq!(doc.value(lever), Some("27"));
        assert_eq!(slide(&mut doc, "lever", 0.74), Some(KeyOutcome::Pressed));
        slide(&mut doc, "lever", 9.0);
        assert_eq!((doc.value(lever), doc.focused(User::FIRST)), (Some("30"), None));
        slide(&mut doc, "off", 1.0);
        assert_eq!(doc.value(off), Some("50"));
        assert_eq!((slide(&mut doc, "go", 1.0), slide(&mut doc, "gone", 1.0)), (None, None));
    }

    #[test]
    fn tracks_cross_as_numbers() {
        let fader = [1.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let at = track_at(&fader, &[2.5, 0.0, 50.0, 0.0, 0.0, -1.0, 0.0, 0.5]).unwrap();
        assert!((at[0] - 0.25).abs() < 0.001);
        assert_eq!(track_at(&fader[..5], &[0.0; 8]), None);
        assert_eq!(track_at(&[0.0; 11], &[0.0; 8]), None);
    }

    #[test]
    fn a_row_has_a_name() {
        let doc = Document::from_html(
            "t",
            "<body><ul id=shop><li id=lamp data-key=lamp>1<li data-key='lamp oil'>2</ul>",
        );
        let text = |name| crate::named(&doc, name).map(|n| doc.text_content(n));
        assert_eq!(text("shop lamp").as_deref(), Some("1"));
        assert_eq!(text("shop lamp oil").as_deref(), Some("2"));
        assert_eq!(text("lamp").as_deref(), Some("1"));
        assert_eq!((text("shop rope"), text("lamp oil"), text("shop ")), (None, None, None));
    }
}
