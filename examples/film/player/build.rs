//! Packs the film: the scenes `scenes.txt` lists, in its order, every style sheet, picture and font beside them, and the
//! narrator's lines.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

fn main() {
    let film = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let list = film.join("scenes.txt");
    println!("cargo::rerun-if-changed={}", list.display());
    println!("cargo::rerun-if-changed={}", film.display());
    let mut out = String::from("pub static SCENES: &[(&str, f64, &str)] = &[\n");
    for line in fs::read_to_string(&list).unwrap().lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (name, seconds) = line.split_once(' ').expect("a scene's name, then its seconds");
        let seconds: f64 = seconds.trim().parse().expect("a scene's length in seconds");
        let page = film.join(format!("{name}.html"));
        println!("cargo::rerun-if-changed={}", page.display());
        writeln!(out, "    ({name:?}, {seconds:?}, include_str!({page:?})),").unwrap();
    }
    out.push_str("];\npub static FILES: &[(&str, &[u8])] = &[\n");
    let mut files: Vec<_> = fs::read_dir(&film).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    for file in files {
        if file.extension().is_some_and(|e| {
            ["css", "png", "jpg", "webp", "svg", "json", "ttf"]
                .iter()
                .any(|x| e == *x)
        }) {
            println!("cargo::rerun-if-changed={}", file.display());
            let name = file.file_name().unwrap().to_str().unwrap();
            writeln!(out, "    ({name:?}, include_bytes!({file:?})),").unwrap();
        }
    }
    out.push_str("];\n");
    let into = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&into).join("film.rs"), out).unwrap();

    let voice = film.join("voice");
    println!("cargo::rerun-if-changed={}", voice.display());
    let mut out = String::from("static LINES: &[(&str, f64, &[u8])] = &[\n");
    for line in fs::read_to_string(voice.join("lines.txt"))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let [scene, at, file] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("a scene, when in it and a file, not {line:?}");
        };
        let at: f64 = at.parse().expect("when a line is said, in seconds");
        writeln!(out, "    ({scene:?}, {at:?}, include_bytes!({:?})),", voice.join(file)).unwrap();
    }
    out.push_str("];\n");
    fs::write(Path::new(&into).join("voice.rs"), out).unwrap();
}
