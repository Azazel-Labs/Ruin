//! A game launcher for Linux handhelds: it shows the games there are, runs the one that's picked, and comes back.
//!
//! The page isn't in memory while a game plays. This program starts itself again to show the page, which ends by saying
//! what was picked, and then starts that. So the game has the screen, the buttons and the memory to itself.

mod fb;
mod library;
mod menu;
mod pads;
mod play;
mod show;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use library::Library;

const HELP: &str = "\
handheld [GAMES]    shows the games in a folder, which has a folder for each system, and the ones built in
  --play NAME       plays a game that's built in: snake, bricks, merge, lamps or fifteen";

/// What the page's process says before the game that was picked.
const PICKED: &str = "picked\t";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1).peekable();
    let ran = match args.peek().map(String::as_str) {
        Some("--help" | "-h") => {
            println!("{HELP}");
            Ok(())
        }
        Some("--play") => play::run(&args.nth(1).unwrap_or_default(), &home()),
        Some("--page") => page(args.nth(1).map(PathBuf::from)),
        _ => launcher(args.next().map(PathBuf::from)),
    };
    match ran {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Where the launcher keeps where it was and the best scores: beside the program, as a memory card may have the rest
/// of the system on it read-only.
fn home() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Shows the page, runs what's picked, and again, until nothing is.
fn launcher(games: Option<PathBuf>) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    loop {
        let mut page = Command::new(&me);
        page.arg("--page").args(&games).stdout(Stdio::piped());
        let said = page
            .output_and_errors()
            .map_err(|e| format!("can't show the page: {e}"))?;
        if !said.status.success() {
            return Err("the page stopped".to_owned());
        }
        let said = String::from_utf8_lossy(&said.stdout).into_owned();
        let Some(picked) = said.lines().find_map(|line| line.strip_prefix(PICKED)) else {
            return Ok(());
        };
        let library = Library::read(games.as_deref());
        let Some(game) = library.find(picked) else { continue };
        // A game that fails is no reason to stop: its own words say why.
        match game.command(&me, games.as_deref()) {
            Ok(mut command) => match command.status() {
                Ok(status) if status.success() => {}
                Ok(status) => eprintln!("{}: {status}", game.name),
                Err(e) => eprintln!("{}: can't start it: {e}", game.name),
            },
            Err(e) => eprintln!("{}: {e}", game.name),
        }
    }
}

trait Said {
    fn output_and_errors(&mut self) -> std::io::Result<std::process::Output>;
}

impl Said for Command {
    /// Its output, with its errors going where this program's do.
    fn output_and_errors(&mut self) -> std::io::Result<std::process::Output> {
        self.stderr(Stdio::inherit()).spawn()?.wait_with_output()
    }
}

/// The page, in a process of its own: it ends by saying what was picked.
fn page(games: Option<PathBuf>) -> Result<(), String> {
    let kept = home().join("handheld.last");
    let last = std::fs::read_to_string(&kept).unwrap_or_default();
    let menu = menu::Menu::new(Library::read(games.as_deref()), last.trim());
    let picked = show::show("Games", menu::page(), menu)?.and_then(|menu| menu.picked);
    if let Some(picked) = picked {
        if let Err(e) = std::fs::write(&kept, &picked) {
            eprintln!("can't keep where it was: {e}");
        }
        println!("{PICKED}{picked}");
    }
    Ok(())
}
