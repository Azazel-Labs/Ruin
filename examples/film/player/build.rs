//! Packs the film: the scenes `scenes.txt` lists, in its order, every style sheet, picture and font beside them, and the
//! narrator's lines. With `FILM_STREAMED=1` the voice, the larger pictures and the other languages' fonts stay out, and
//! `beside.txt` in the build's folder lists them, for `pack.mjs` to put beside the page.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

/// Pictures smaller than this are packed either way, in bytes.
const SMALL: u64 = 16_000;

/// Where the program finds `file`: in itself, or beside the page, under a name made of what's in it.
fn source(file: &Path, beside: &mut String) -> String {
    if env::var_os("FILM_STREAMED").is_none() {
        return format!("Source::Packed(include_bytes!({file:?}))");
    }
    // FNV-1a. The names only have to differ when the files do.
    let hash = fs::read(file)
        .unwrap()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        });
    let name = format!("{hash:016x}.{}", file.extension().unwrap().to_str().unwrap());
    writeln!(beside, "{name} {}", file.display()).unwrap();
    format!("Source::Beside({name:?})")
}

fn main() {
    println!("cargo::rerun-if-env-changed=FILM_STREAMED");
    let mut beside = String::new();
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
    out.push_str("];\npub static FILES: &[(&str, Source)] = &[\n");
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
            let picture = file
                .extension()
                .is_some_and(|e| ["png", "jpg", "webp"].iter().any(|x| e == *x));
            if picture && fs::metadata(&file).unwrap().len() >= SMALL {
                writeln!(out, "    ({name:?}, {}),", source(&file, &mut beside)).unwrap();
            } else {
                writeln!(out, "    ({name:?}, Source::Packed(include_bytes!({file:?}))),").unwrap();
            }
        }
    }
    // The languages, English first, which has no words of its own. A film for English alone packs none of the others.
    let words = film.join("words");
    println!("cargo::rerun-if-changed={}", words.display());
    println!("cargo::rerun-if-env-changed=FILM_ENGLISH");
    let (mut langs, mut texts, mut fonts) = (
        String::new(),
        String::new(),
        vec!["words.css".into(), "latin.ttf".into(), "names.ttf".into()],
    );
    for line in fs::read_to_string(words.join("languages.txt")).unwrap().lines() {
        let (code, name) = line.split_once(' ').expect("a language's code, then its own name");
        let text = words.join(format!("{code}.txt"));
        let english = code == "en";
        if !english && env::var_os("FILM_ENGLISH").is_some() {
            continue;
        }
        writeln!(langs, "    ({code:?}, {name:?}),").unwrap();
        if english {
            texts.push_str("    \"\",\n");
        } else {
            println!("cargo::rerun-if-changed={}", text.display());
            writeln!(texts, "    include_str!({text:?}),").unwrap();
        }
        fonts.push(format!("{code}.ttf"));
    }
    if langs.lines().count() > 1 {
        for name in fonts {
            let file = words.join(&name);
            if file.exists() {
                println!("cargo::rerun-if-changed={}", file.display());
                // The menu of languages is there from the start, and so are its names.
                let from = if ["words.css", "names.ttf"].contains(&name.as_str()) {
                    format!("Source::Packed(include_bytes!({file:?}))")
                } else {
                    source(&file, &mut beside)
                };
                writeln!(out, "    ({:?}, {from}),", format!("words/{name}")).unwrap();
            }
        }
    }
    out.push_str("];\n");
    let into = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&into).join("film.rs"), out).unwrap();
    let langs = format!(
        "/// Each language's code and its own name for itself, English first.\npub const LANGS: &[(&str, &str)] = &[\n{langs}];\n"
    );
    let texts = format!("static WORDS: &[&str] = &[\n{texts}];\n");
    fs::write(Path::new(&into).join("words.rs"), langs + &texts).unwrap();

    let voice = film.join("voice");
    println!("cargo::rerun-if-changed={}", voice.display());
    // A line can last 6.28 seconds, which isn't a rounded 2π.
    let mut out = String::from("#[allow(clippy::approx_constant)]\nstatic LINES: &[(&str, f64, usize, Source)] = &[\n");
    for line in fs::read_to_string(voice.join("lines.txt"))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let [scene, at, file] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("a scene, when in it and a file, not {line:?}");
        };
        let at: f64 = at.parse().expect("when a line is said, in seconds");
        let file = voice.join(file);
        let size = fs::metadata(&file).unwrap().len();
        writeln!(out, "    ({scene:?}, {at:?}, {size}, {}),", source(&file, &mut beside)).unwrap();
    }
    out.push_str("];\n");
    fs::write(Path::new(&into).join("voice.rs"), out).unwrap();
    fs::write(Path::new(&into).join("beside.txt"), beside).unwrap();
}
