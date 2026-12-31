
use super::*;
use crate::style::animation::Animation;

fn timing(duration: f32, iterations: f32) -> Timing {
    Timing {
        duration,
        iterations,
        ..Timing::default()
    }
}

/// Where a triggered animation's tracks are at `time`, as its style has it, forwards.
fn drawn(t: &Triggered, time: f64) -> f64 {
    let (timing, start, held) = t.played();
    let at = held.map_or(time - start, f64::from);
    let whole = f64::from(timing.duration) * f64::from(timing.iterations);
    if t.backwards { whole - at } else { at }
}

#[test]
fn it_turns_round_where_it_is() {
    let mut t = Triggered::new(None, timing(1.0, 1.0), 0.0);
    assert_eq!(t.state(5.0), State::Initial);
    t.act(TriggerAction::PlayForwards, 5.0);
    assert_eq!(drawn(&t, 5.4), 5.4 - 5.0);
    t.act(TriggerAction::PlayBackwards, 5.4);
    assert!((drawn(&t, 5.5) - 0.3).abs() < 1e-6);
    assert_eq!(t.state(6.0), State::Finished);
    // Done, it plays again from its start; and back from its end.
    t.act(TriggerAction::PlayForwards, 7.0);
    assert!((drawn(&t, 7.25) - 0.25).abs() < 1e-6);
    t.act(TriggerAction::PlayBackwards, 9.0);
    assert!((drawn(&t, 9.25) - 0.75).abs() < 1e-6);
}

/// How far through its keyframes `t` is at `time`, as its tracks show it.
fn shown(t: &Triggered, time: f64) -> Option<f32> {
    let (timing, start, held) = t.played();
    let animation = Animation {
        name: Arc::from("a"),
        delay: timing.delay,
        stops: Arc::from([]),
        iterations: timing.iterations,
        direction: timing.direction,
        fill: timing.fill,
        held,
        size: None,
    };
    animation.progress(held.map_or(time - start, f64::from), timing.duration)
}

#[test]
fn it_goes_back_the_way_it_came() {
    use Direction::{Alternate, AlternateReverse, Normal, Reverse};
    // An iteration's end is the next one's start.
    let near = |a: Option<f32>, b: Option<f32>| {
        let d = (a.unwrap() - b.unwrap()).abs();
        !(0.002..=0.998).contains(&d)
    };
    for direction in [Normal, Reverse, Alternate, AlternateReverse] {
        for iterations in [1.0, 2.0, 2.5, 3.0, f32::INFINITY] {
            for delay in [0.0, 0.5, -0.3] {
                for turn in [0.2, 0.7, 1.4, 2.0, 2.2, 7.0] {
                    let raw = Timing {
                        delay,
                        direction,
                        fill: Fill::Both,
                        ..timing(1.0, iterations)
                    };
                    let case = format!("{direction:?} {iterations} {delay} turned at {turn}");
                    let mut t = Triggered::new(None, raw, 0.0);
                    t.act(TriggerAction::PlayForwards, 0.0);
                    let there = t.clone();
                    t.act(TriggerAction::PlayBackwards, turn);
                    // Where it was when it turned: its end, if it got there.
                    let at = turn.min(f64::from(iterations + delay));
                    for back in [0.0, 0.1, 0.33, 0.61, 1.13, 1.9, 6.0, 9.0] {
                        let (got, want) = (shown(&t, turn + back), shown(&there, (at - back).max(0.0)));
                        assert!(near(got, want), "{case}, {back} back: {got:?}, not {want:?}");
                    }
                    // And on again from there.
                    t.act(TriggerAction::PlayForwards, turn + 0.1);
                    let (got, want) = (shown(&t, turn + 0.3), shown(&there, at + 0.1));
                    assert!(near(got, want), "{case}, and on: {got:?}, not {want:?}");
                }
            }
        }
    }
}

#[test]
fn actions_do_what_the_table_says() {
    let mut t = Triggered::new(None, timing(1.0, 1.0), 0.0);
    t.act(TriggerAction::Pause, 0.0);
    assert_eq!(t.state(0.0), State::Initial);
    t.act(TriggerAction::PlayOnce, 0.0);
    t.act(TriggerAction::Pause, 0.5);
    assert_eq!((t.state(3.0), drawn(&t, 3.0)), (State::Paused, 0.5));
    t.act(TriggerAction::Play, 3.0);
    assert_eq!(drawn(&t, 3.25), 0.75);
    assert_eq!(t.state(4.0), State::Finished);
    t.act(TriggerAction::PlayOnce, 4.0);
    assert_eq!(t.state(4.1), State::Finished);
    t.act(TriggerAction::Replay, 5.0);
    assert_eq!(drawn(&t, 5.25), 0.25);
    t.act(TriggerAction::Reset, 5.5);
    assert_eq!(t.state(5.5), State::Initial);
    // Paused by its style, a trigger doesn't start it.
    let held = Timing {
        paused: true,
        ..timing(1.0, 1.0)
    };
    let mut t = Triggered::new(Some(&t), held, 6.0);
    t.act(TriggerAction::Play, 6.0);
    assert_eq!(t.state(6.5), State::Initial);
}

#[test]
fn one_with_no_end_plays_back_to_its_start() {
    let mut t = Triggered::new(None, timing(1.0, f32::INFINITY), 0.0);
    t.act(TriggerAction::PlayBackwards, 0.0);
    assert_eq!(t.state(0.0), State::Initial, "there's no end to start from");
    t.act(TriggerAction::PlayForwards, 0.0);
    t.act(TriggerAction::PlayBackwards, 2.5);
    assert_eq!(t.laps, 4.0);
    assert_eq!(drawn(&t, 3.0), 2.0);
    assert_eq!(t.state(5.0), State::Finished);
    assert_eq!(mirrored(Direction::Alternate, 4.0), Direction::Alternate);
    assert_eq!(mirrored(Direction::Alternate, 3.0), Direction::AlternateReverse);
}
