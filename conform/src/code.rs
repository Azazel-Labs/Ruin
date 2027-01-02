//! Colors VS Code's own samples of each language with its own grammars and themes, and compares every character's
//! scopes and colors with what VS Code's tests say they are.
//!
//! `cargo run -p ruin-conform --release -- --code <checkout> [--filter <text>] [--fails] [--summary <file>]`, where the
//! checkout is of VS Code at `conform/code/revision.txt`: its `extensions` folder is all that's used, and none of it is
//! in this repository. Every sample passes, so it exits with an error when one doesn't, or when a grammar has a pattern
//! that Ruin can't read.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};

use ruin::code::json::Json;
use ruin::code::{Extensions, Highlighter, State, Theme};

/// The themes that VS Code's results have colors in: their names there, and the name VS Code shows.
const THEMES: [(&str, &str); 10] = [
    ("dark_plus", "Default Dark+"),
    ("light_plus", "Default Light+"),
    ("dark_vs", "Visual Studio Dark"),
    ("light_vs", "Visual Studio Light"),
    ("hc_black", "Default High Contrast"),
    ("hc_light", "Default High Contrast Light"),
    ("dark_modern", "Default Dark Modern"),
    ("light_modern", "Default Light Modern"),
    ("2026-dark", "Experimental Dark"),
    ("2026-light", "Experimental Light"),
];

/// How much of a sample is as VS Code has it.
#[derive(Default)]
struct Score {
    characters: usize,
    scopes: usize,
    /// The characters with the right color in every theme.
    colors: usize,
    /// The first difference, or why it couldn't be compared.
    problem: Option<String>,
}

impl Score {
    fn passes(&self) -> bool {
        self.problem.is_none() && self.characters > 0
    }
}

/// The `--code` command.
pub fn main(mut args: impl Iterator<Item = String>) -> ExitCode {
    let (mut checkout, mut filter, mut summary, mut fails) = (None, None, None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--filter" => filter = args.next(),
            "--summary" => summary = args.next().map(PathBuf::from),
            "--fails" => fails = true,
            _ if checkout.is_none() && !a.starts_with('-') => checkout = Some(PathBuf::from(a)),
            other => {
                eprintln!("unknown argument {other:?} (try --help)");
                return ExitCode::FAILURE;
            }
        }
    }
    let Some(checkout) = checkout else {
        eprintln!("error: --code needs a checkout of VS Code");
        return ExitCode::FAILURE;
    };
    match run(&checkout.join("extensions"), filter.as_deref(), fails) {
        Ok((report, passed)) => {
            print!("{report}");
            if let Some(path) = summary {
                let text = format!("## Code, colored as VS Code does\n\n```text\n{report}```\n");
                let written = std::fs::OpenOptions::new().append(true).create(true).open(&path);
                if let Err(e) = written.and_then(|mut file| std::io::Write::write_all(&mut file, text.as_bytes())) {
                    eprintln!("error: {}: {e}", path.display());
                    return ExitCode::FAILURE;
                }
            }
            if passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn files_in(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let all = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut all: Vec<PathBuf> = all.flatten().map(|entry| entry.path()).collect();
    all.sort();
    Ok(all)
}

/// What the command says, and whether all is as it should be.
fn run(folder: &Path, filter: Option<&str>, fails: bool) -> Result<(String, bool), String> {
    let mut extensions = Extensions::new();
    let mut out = String::new();
    let mut problems = BTreeSet::new();
    for extension in files_in(folder)? {
        let Ok(package) = read(&extension.join("package.json")) else {
            continue;
        };
        if let Err(all) = extensions.add(&package, |file| read(&extension.join(file)).ok()) {
            problems.extend(all.into_iter().map(|p| format!("{}: {p}", extension.display())));
        }
    }
    for language in extensions.languages() {
        if let Some(h) = extensions.highlighter(&language.id) {
            problems.extend(h.problems());
        }
    }
    for problem in &problems {
        _ = writeln!(out, "{problem}");
    }
    let themes = themes(&extensions, folder)?;
    let tests = folder.join("vscode-colorize-tests").join("test");
    let mut samples = files_in(&tests.join("colorize-fixtures"))?;
    samples.retain(|s| s.is_file() && filter.is_none_or(|f| s.to_string_lossy().contains(f)));

    let scores = score_all(&samples, |sample| {
        score(&extensions, &themes, sample, &tests.join("colorize-results")).unwrap_or_else(|problem| Score {
            problem: Some(problem),
            ..Score::default()
        })
    });
    let mut all = Score::default();
    let mut passed = 0;
    for (sample, s) in samples.iter().zip(&scores) {
        all.characters += s.characters;
        all.scopes += s.scopes;
        all.colors += s.colors;
        passed += usize::from(s.passes());
        if let Some(problem) = &s.problem {
            let name = sample.file_name().unwrap_or_default().to_string_lossy();
            let percent = |n: usize| 100.0 * n as f64 / s.characters.max(1) as f64;
            _ = writeln!(
                out,
                "{name:<32} scopes {:5.1}%  colors {:5.1}%",
                percent(s.scopes),
                percent(s.colors)
            );
            if fails {
                _ = writeln!(out, "    {problem}");
            }
        }
    }
    _ = writeln!(
        out,
        "{passed} of {} samples are as VS Code colors them, in {} themes: {} of {} characters have its scopes, and {} its \
         colors. {} languages, {} problems.",
        samples.len(),
        themes.len(),
        all.scopes,
        all.characters,
        all.colors,
        extensions.languages().len(),
        problems.len()
    );
    Ok((out, passed == samples.len() && passed > 0 && problems.is_empty()))
}

/// The themes of the results, by the names there.
fn themes(extensions: &Extensions, folder: &Path) -> Result<Vec<(&'static str, Theme)>, String> {
    let files = folder.join("theme-defaults").join("themes");
    let mut all = Vec::new();
    for (name, shown) in THEMES {
        // VS Code renames its themes now and then, so one that isn't there by name is read by its file.
        let theme = match extensions.theme(shown) {
            Some(theme) => theme.clone(),
            None => {
                let base = match name {
                    "hc_black" => ruin::code::Base::DarkContrast,
                    "hc_light" => ruin::code::Base::LightContrast,
                    _ if name.contains("light") => ruin::code::Base::Light,
                    _ => ruin::code::Base::Dark,
                };
                let text = read(&files.join(format!("{name}.json")))?;
                Theme::new(&text, base, |file| read(&files.join(file)).ok())?
            }
        };
        all.push((name, theme));
    }
    Ok(all)
}

/// Scores each sample, several at once, in order.
fn score_all(samples: &[PathBuf], score: impl Fn(&Path) -> Score + Sync) -> Vec<Score> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(16);
    let mut all: Vec<(usize, Score)> = std::thread::scope(|scope| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                match samples.get(i) {
                    Some(sample) => mine.push((i, score(sample))),
                    None => return mine,
                }
            }
        };
        let workers: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, score)| score).collect()
}

fn score(extensions: &Extensions, themes: &[(&str, Theme)], sample: &Path, results: &Path) -> Result<Score, String> {
    let name = sample.file_name().unwrap_or_default().to_string_lossy();
    let want = Json::read(&read(&results.join(name.replacen('.', "_", 1) + ".json"))?)?;
    let language = extensions.of_file(&name).ok_or("no language has such files")?;
    let mut highlighter = extensions
        .highlighter(&language.id)
        .ok_or("its language has no grammar")?;
    let text = read(sample)?;
    let mine = color(&mut highlighter, text.trim_start_matches('\u{feff}'));
    let mut mine = mine.iter();
    let mut s = Score::default();
    for piece in want.list() {
        let scopes = piece.text_of("t").unwrap_or_default();
        for c in piece.text_of("c").unwrap_or_default().chars() {
            let &(mc, of, line) = mine.next().ok_or("the sample ends before its result does")?;
            if mc != c {
                return Err(format!("line {line}: the sample has {mc:?} where its result has {c:?}"));
            }
            s.characters += 1;
            let got = highlighter.scopes(of).join(" ");
            let same = got == scopes;
            s.scopes += usize::from(same);
            let wrong = themes.iter().find(|(name, theme)| {
                let want = piece
                    .get("r")
                    .and_then(|r| r.text_of(name))
                    .and_then(|t| t.rsplit_once('#'));
                want.is_none_or(|(_, want)| !want.eq_ignore_ascii_case(&hex(theme.look(&highlighter, of).color)))
            });
            s.colors += usize::from(wrong.is_none());
            if s.problem.is_none() && (!same || wrong.is_some()) {
                s.problem = Some(match wrong.filter(|_| same) {
                    Some((theme, _)) => format!("line {line}: {c:?} has another color in {theme}: {scopes}"),
                    None => format!("line {line}: {c:?} is\n        {got}\n    and VS Code has\n        {scopes}"),
                });
            }
        }
    }
    match mine.next() {
        Some((_, _, line)) => Err(format!("line {line}: its result ends before the sample does")),
        None => Ok(s),
    }
}

/// Each character of `text` but the line ends, with what it's in and its line.
fn color(highlighter: &mut Highlighter, text: &str) -> Vec<(char, ruin::code::Scopes, usize)> {
    let mut state: Option<State> = None;
    let mut all = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let (tokens, next) = highlighter.line(line, state.as_ref());
        let mut start = 0;
        for token in tokens {
            all.extend(line[start..token.end].chars().map(|c| (c, token.scopes, i + 1)));
            start = token.end;
        }
        state = Some(next);
    }
    all
}

/// `RRGGBB`, with how solid it is after that when it isn't wholly.
fn hex([r, g, b, a]: [u8; 4]) -> String {
    match a {
        255 => format!("{r:02x}{g:02x}{b:02x}"),
        _ => format!("{r:02x}{g:02x}{b:02x}{a:02x}"),
    }
}
