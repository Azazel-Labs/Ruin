//! Puts Ruin's plugin for an engine into a game, from the bundle this is in: it checks that Rust is new enough, builds
//! what the engine loads, with Ruin from crates.io, and copies the plugin to where the engine looks for it. Run again, with
//! the bundle of a newer Ruin, it updates what's there.
//!
//! setup.bat and setup.sh run it, once they've found Cargo or installed it. The bundles are made by scripts/plugins.py.

mod files;
mod game;

use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// What's asked for on the command line.
#[derive(Default)]
struct Options {
    /// The game's folder, or the engine's.
    game: Option<PathBuf>,
    /// With Ruin's inspector or without, when one is said.
    inspector: Option<bool>,
    /// Without Google's emoji font.
    no_emoji: bool,
    /// A build without optimizations: quick to make, slow to run.
    debug: bool,
    /// Take yes for the answer to every question.
    yes: bool,
    help: bool,
    /// Which plugin, and from where, in place of what the bundle says: for Ruin's own repository.
    plugin: Option<String>,
    from: Option<PathBuf>,
}

/// The bundle, by its plugin.txt.
struct Bundle {
    /// `unreal`, `unity` and so on.
    plugin: String,
    /// The Ruin it's of.
    version: String,
    /// The oldest Rust that builds it.
    rust: String,
    /// The folder with the plugin in it.
    from: PathBuf,
}

fn main() {
    if let Err(why) = run() {
        eprintln!("\nerror: {why}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let options = options(std::env::args().skip(1))?;
    let bundle = bundle(&options)?;
    let kind = game::kind(&bundle.plugin)?;
    if options.help {
        println!("{}", usage(kind));
        return Ok(());
    }
    println!("Ruin {} for {}", bundle.version, kind.engine);
    check_rust(&bundle.rust, options.yes)?;
    let given = match &options.game {
        Some(folder) => folder.clone(),
        None => ask_for_folder(kind)?,
    };
    // Without the `\\?\` that canonicalize brings on Windows, which other programs trip over.
    let folder = std::env::current_dir().map_err(|e| e.to_string())?.join(given);
    if !folder.exists() {
        return Err(format!("there's no {}", folder.display()));
    }
    (kind.install)(&bundle, &options, &folder)
}

fn options(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut out = Options::default();
    let mut args = args;
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value after it"));
        match arg.as_str() {
            "--inspector" => out.inspector = Some(true),
            "--no-inspector" => out.inspector = Some(false),
            "--no-emoji" => out.no_emoji = true,
            "--debug" => out.debug = true,
            "--yes" | "-y" => out.yes = true,
            "--help" | "-h" | "/?" => out.help = true,
            "--plugin" => out.plugin = Some(value()?),
            "--from" => out.from = Some(value()?.into()),
            _ if arg.starts_with('-') => return Err(format!("there's no option {arg}: --help lists them")),
            _ if out.game.is_some() => {
                return Err(format!(
                    "one folder at a time, not {arg} too (a path with spaces needs quotes)"
                ));
            }
            _ => out.game = Some(tidy(&arg)),
        }
    }
    Ok(out)
}

/// A path as it's typed or dropped into a console, which may put quotes around it, and in a shell on a Mac backslashes
/// before its spaces.
fn tidy(path: &str) -> PathBuf {
    let path = path.trim().trim_matches(|c| c == '"' || c == '\'');
    if cfg!(windows) {
        path.into()
    } else {
        path.replace("\\ ", " ").into()
    }
}

fn usage(kind: &game::Kind) -> String {
    format!(
        "Puts Ruin's plugin for {} into {}.\n\n\
         setup.bat [FOLDER] [OPTIONS]     (setup.sh on a Mac or Linux)\n\n\
         FOLDER is {}. Without it, this asks for it.\n\n\
         {}\n  \
         --yes            Say yes to every question\n  \
         --help           Show this",
        kind.engine, kind.into, kind.folder, kind.options
    )
}

/// What the bundle's plugin.txt says: the plugin, Ruin's version and the oldest Rust for it, on one line.
fn bundle(options: &Options) -> Result<Bundle, String> {
    if let Some(plugin) = &options.plugin {
        return Ok(Bundle {
            plugin: plugin.clone(),
            version: "from this checkout".into(),
            rust: "0".into(),
            from: options.from.clone().ok_or("--plugin needs --from")?,
        });
    }
    // This crate is the bundle's folder `setup`.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = folder.parent().ok_or("this isn't in a bundle")?;
    let file = folder.join("plugin.txt");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    match text.split_whitespace().collect::<Vec<_>>()[..] {
        [plugin, version, rust] => Ok(Bundle {
            plugin: plugin.into(),
            version: version.into(),
            rust: rust.into(),
            from: folder.to_owned(),
        }),
        _ => Err(format!(
            "{} should have a plugin, a version and a Rust version",
            file.display()
        )),
    }
}

/// `1.97.1` in numbers, which compare as versions do.
fn numbers(version: &str) -> Vec<u32> {
    let end = version.find(|c: char| !c.is_ascii_digit() && c != '.');
    version[..end.unwrap_or(version.len())]
        .split('.')
        .map(|n| n.parse().unwrap_or(0))
        .collect()
}

fn rust_version() -> Result<String, String> {
    let said = Command::new("rustc").arg("--version").output();
    let said = said.map_err(|e| format!("rustc doesn't run: {e}"))?;
    let text = String::from_utf8_lossy(&said.stdout).into_owned();
    let version = text.split_whitespace().nth(1);
    version.map(str::to_owned).ok_or(format!(
        "rustc doesn't say its version: {}",
        String::from_utf8_lossy(&said.stderr)
    ))
}

/// Fails when the Rust here is older than `needed`, unless rustup is there to update it and that's fine.
fn check_rust(needed: &str, yes: bool) -> Result<(), String> {
    let have = rust_version()?;
    if numbers(&have) >= numbers(needed) {
        return Ok(());
    }
    println!("This needs Rust {needed}, and here is {have}.");
    let rustup = Command::new("rustup").arg("--version").output().is_ok();
    if !rustup || !agreed("Update it, with `rustup update stable`?", yes)? {
        return Err(format!("update Rust to {needed} or newer, and run this again"));
    }
    call(Command::new("rustup").args(["update", "stable"]))?;
    let have = rust_version()?;
    if numbers(&have) < numbers(needed) {
        return Err(format!(
            "Rust is still {have} here: `rustup default stable` makes the new one yours"
        ));
    }
    Ok(())
}

fn agreed(question: &str, yes: bool) -> Result<bool, String> {
    if yes {
        return Ok(true);
    }
    if !io::stdin().is_terminal() {
        return Err(format!("{question} There's nobody to ask here: add --yes"));
    }
    let answer = answer(&format!("{question} [Y/n] "))?;
    Ok(answer.is_empty() || answer.to_lowercase().starts_with('y'))
}

fn answer(question: &str) -> Result<String, String> {
    print!("{question}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(line.trim().to_owned())
}

fn ask_for_folder(kind: &game::Kind) -> Result<PathBuf, String> {
    if !io::stdin().is_terminal() {
        return Err(format!("say where: {}", kind.folder));
    }
    println!("\nWhere to? That's {}.", kind.folder);
    let said = answer("Drag the folder here, or type its path, and press Enter: ")?;
    if said.is_empty() {
        return Err("no folder, so nothing was done".into());
    }
    Ok(tidy(&said))
}

/// Runs `command`, showing it and what it says.
fn call(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy()).collect();
    let line = format!("{program} {}", args.join(" "));
    println!("> {line}");
    let status = command.status().map_err(|e| format!("{program} doesn't run: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{line}` failed: what it said is above"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(args: &[&str]) -> Result<Options, String> {
        options(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn options_are_read_in_any_order() {
        let o = read(&["--no-inspector", "\"C:/My Game\"", "--yes", "--no-emoji"]).unwrap();
        assert_eq!(o.game.as_deref(), Some(Path::new("C:/My Game")));
        assert_eq!(
            (o.inspector, o.yes, o.debug, o.no_emoji),
            (Some(false), true, false, true)
        );
    }

    #[test]
    fn mistakes_on_the_command_line_are_said() {
        assert!(read(&["--fast"]).is_err_and(|e| e.contains("--fast")));
        assert!(read(&["My", "Game"]).is_err_and(|e| e.contains("quotes")));
        assert!(read(&["--from"]).is_err_and(|e| e.contains("value")));
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(numbers("1.100.0") > numbers("1.97.1"));
        assert!(numbers("1.93.0") >= numbers("1.93"));
        assert_eq!(numbers("1.99.0-nightly"), [1, 99, 0]);
    }
}
