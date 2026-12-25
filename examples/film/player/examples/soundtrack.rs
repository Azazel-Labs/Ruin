//! The film's sound as a file, for the recorded cut:
//!
//!   cargo run --release --example soundtrack -- film.wav
//!   cargo run --release --example soundtrack -- --list      each scene's animations as they start, to choose sounds by
//!
//! It plays the film through, as the player does, and mixes each sound in where it falls.

use ruin_film_player::film::{self, Cue, Film, SCENES};
use ruin_film_player::sound::{self, RATE, Sounds};

/// Frames a second the film is played at: a sound starts within 1/120 of a second of its moment.
const FPS: u32 = 120;

fn main() {
    let out = std::env::args().nth(1).expect("a file to write, or --list");
    let (list, rate) = (out == "--list", RATE as usize);
    let (mut film, mut sounds, mut cues) = (Film::new(), Sounds::new(), Vec::new());
    let made: Vec<Vec<f32>> = sound::SOUNDS.iter().map(|(_, make)| make()).collect();
    let mut track = vec![0.0f32; (film::length() * RATE as f64) as usize + rate];
    for frame in 0..(film::length() * f64::from(FPS)) as u32 {
        let time = f64::from(frame) / f64::from(FPS);
        cues.clear();
        film.draw(time, 0.02, &mut cues);
        if list {
            let (scene, into) = film::at(time);
            let mut names: Vec<&str> = Vec::new();
            for cue in &cues {
                if let Cue::Animation(_, _, name) = cue
                    && !names.contains(&&name[..])
                {
                    names.push(name);
                }
            }
            if !names.is_empty() {
                println!("{} {into:.2} {}", SCENES[scene].0, names.join(" "));
            }
        }
        for play in sounds.of(&cues) {
            let from = (time * f64::from(RATE)) as usize;
            let sound = &made[play.sound];
            let len = (sound.len() as f32 / play.speed) as usize;
            for (k, to) in track[from..].iter_mut().take(len).enumerate() {
                let at = k as f32 * play.speed;
                let (i, part) = (at as usize, at.fract());
                let next = sound.get(i + 1).copied().unwrap_or(0.0);
                *to += (sound[i.min(sound.len() - 1)] * (1.0 - part) + next * part) * play.volume * sound::VOLUME;
            }
        }
    }
    if list {
        return;
    }
    // A WAV file of one channel, 16 bits a sample.
    let mut wav = Vec::with_capacity(44 + track.len() * 2);
    let size = track.len() as u32 * 2;
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1u16, 1].map(u16::to_le_bytes).concat());
    wav.extend([RATE, RATE * 2].map(u32::to_le_bytes).concat());
    wav.extend([2u16, 16].map(u16::to_le_bytes).concat());
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    for s in &track {
        wav.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(&out, wav).expect("the file can be written");
    println!("wrote {out}");
}
