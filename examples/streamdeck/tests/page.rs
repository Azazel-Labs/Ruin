//! The page as the keys show it, with no Stream Deck and no USB.

mod common;

use common::{FPS, Sample, Step, folder, front, steps};
use going_live::Asked;
use image::RgbImage;

#[test]
fn goes_through_the_steps() {
    let shots = folder("shots");
    let mut sample = Sample::new();
    let keys = sample.deck.keys();
    let mut down = vec![false; keys.count()];
    let mut steps = steps().into_iter().peekable();
    let mut shown = vec![RgbImage::default(); keys.count()];
    let mut most = 0;
    for frame in 0.. {
        let time = frame as f64 / FPS;
        let mut shot = None;
        let mut end = false;
        while let Some((_, step)) = steps.next_if(|(at, _)| *at <= frame) {
            match step {
                Step::Key(key, is) => {
                    down[key] = is;
                    sample.deck.press(&down);
                }
                Step::Shot(name) => shot = Some(name),
                Step::End => end = true,
            }
        }
        sample.asked.extend(sample.show.step(sample.deck.doc(), time));
        let changed = sample.deck.draw(time);
        most = most.max(changed.len());
        // A key it didn't name shows what it did.
        for (key, shown) in shown.iter_mut().enumerate() {
            let now = sample.deck.picture(key);
            assert!(
                changed.contains(&key) || now == *shown,
                "key {key} changed unsaid at {time:.2} s"
            );
            *shown = now;
        }
        if let Some(name) = shot {
            let picture = front(&keys, &down, |k| shown[k].clone());
            picture
                .save(shots.join(format!("{name}.png")))
                .expect("the picture's saved");
        }
        if end {
            break;
        }
    }
    assert_eq!(most, keys.count());
    let asked = [
        Asked::Scene("wheel"),
        Asked::Music(true),
        Asked::Start,
        Asked::Scene("kiln"),
        Asked::SaveClip,
        Asked::Microphone(false),
        Asked::Microphone(true),
        Asked::Scene("soon"),
        Asked::Camera(false),
        Asked::Stop,
        Asked::Camera(true),
        Asked::Music(false),
    ];
    assert_eq!(sample.asked, asked);
}

/// A page that nobody touches and that doesn't move sends nothing.
#[test]
fn rests() {
    use elgato_streamdeck::info::Kind;
    use going_live::{Deck, Keys};
    let still = "<body style='margin: 0; background: #234'><button style='width: 72px; height: 72px'>Hi</button>";
    let mut deck = Deck::new(Keys::of(Kind::Mk2), ruin::Document::from_html("still.html", still));
    assert_eq!(deck.draw(0.0).len(), 15);
    assert!((1..30).all(|frame| deck.draw(frame as f64 / FPS).is_empty()));
}
