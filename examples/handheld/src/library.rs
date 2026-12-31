//! The games there are: those built in, and a folder's, laid out as handhelds have them.
//!
//! ```text
//! GAMES/
//!   commands.txt        what plays each system's: gba = retroarch -L /path/to/mgba_libretro.so {}
//!   GBA/
//!     A game.gba
//!     Imgs/A game.png   its picture (or images/A game.png, or images/A game-image.png)
//!   Ports/
//!     Another.sh        run as it is
//! ```

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Its name for `--play`.
    BuiltIn(&'static str),
    File(PathBuf),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub name: String,
    /// What the page says under the name.
    pub about: String,
    /// The page's color for it, by its class.
    pub tone: &'static str,
    pub kind: Kind,
}

pub struct System {
    pub name: String,
    pub games: Vec<Game>,
}

pub struct Library {
    pub systems: Vec<System>,
}

const TONES: [&str; 4] = ["amber", "green", "blue", "plum"];
/// The files beside games that aren't games.
const NOT_GAMES: [&str; 12] = [
    "txt", "xml", "png", "jpg", "jpeg", "srm", "sav", "state", "cfg", "db", "json", "log",
];

impl Library {
    pub fn read(folder: Option<&Path>) -> Library {
        let built_in = |name: &str, about: &str, tone, play| Game {
            name: name.to_owned(),
            about: about.to_owned(),
            tone,
            kind: Kind::BuiltIn(play),
        };
        let mut systems = vec![
            System {
                name: "Arcade".to_owned(),
                games: vec![
                    built_in("Snake", "Eat, grow, and mind your tail", "green", "snake"),
                    built_in("Bricks", "Keep the ball up until they're gone", "amber", "bricks"),
                ],
            },
            System {
                name: "Puzzles".to_owned(),
                games: vec![
                    built_in("Merge", "Slide equal tiles together, up to 2048", "plum", "merge"),
                    built_in("Lamps", "Each press turns five over. Light them all", "blue", "lamps"),
                    built_in("Fifteen", "Slide the tiles back into order", "plum", "fifteen"),
                ],
            },
        ];
        let mut folders = folder.map(entries).unwrap_or_default();
        folders.retain(|path| path.is_dir());
        for path in folders {
            let name = name_of(&path);
            let files = entries(&path).into_iter().filter(|f| f.is_file() && is_game(f));
            let games: Vec<Game> = files
                .map(|file| {
                    let title = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                    Game {
                        about: name.clone(),
                        tone: TONES[title.bytes().map(usize::from).sum::<usize>() % TONES.len()],
                        name: title,
                        kind: Kind::File(file),
                    }
                })
                .collect();
            if !games.is_empty() {
                systems.push(System { name, games });
            }
        }
        Library { systems }
    }

    /// The game whose [`Game::id`] is `id`.
    pub fn find(&self, id: &str) -> Option<&Game> {
        self.systems.iter().flat_map(|s| &s.games).find(|g| g.id() == id)
    }
}

impl Game {
    /// What tells it from the others, from one run to the next.
    pub fn id(&self) -> String {
        match &self.kind {
            Kind::BuiltIn(name) => (*name).to_owned(),
            Kind::File(path) => path.to_string_lossy().into_owned(),
        }
    }

    /// Its picture's bytes and what kind of file they're from, if it has one.
    pub fn picture(&self) -> Option<(String, Vec<u8>)> {
        let path = match &self.kind {
            Kind::BuiltIn(name) => {
                let picture: &[u8] = match *name {
                    "snake" => include_bytes!("../covers/snake.svg"),
                    "bricks" => include_bytes!("../covers/bricks.svg"),
                    "fifteen" => include_bytes!("../covers/fifteen.svg"),
                    "merge" => include_bytes!("../covers/merge.svg"),
                    _ => include_bytes!("../covers/lamps.svg"),
                };
                return Some((format!("{name}.svg"), picture.to_vec()));
            }
            Kind::File(path) => path,
        };
        let folder = path.parent()?;
        let places = [
            format!("Imgs/{}.png", self.name),
            format!("images/{}.png", self.name),
            format!("images/{}-image.png", self.name),
        ];
        let (name, bytes) = places
            .into_iter()
            .find_map(|place| Some((place.clone(), std::fs::read(folder.join(place)).ok()?)))?;
        Some((name, bytes))
    }

    /// What plays it.
    pub fn command(&self, me: &Path, games: Option<&Path>) -> Result<Command, String> {
        let path = match &self.kind {
            Kind::BuiltIn(name) => {
                let mut command = Command::new(me);
                command.arg("--play").arg(name);
                return Ok(command);
            }
            Kind::File(path) => path,
        };
        if path.extension().is_some_and(|e| e == "sh") {
            let mut command = Command::new("sh");
            command.arg(path);
            command.current_dir(path.parent().unwrap_or(Path::new(".")));
            return Ok(command);
        }
        let list = games.map(|g| g.join("commands.txt")).unwrap_or_default();
        let list = std::fs::read_to_string(&list).map_err(|e| format!("{}: {e}", list.display()))?;
        let system = path.parent().map(name_of).unwrap_or_default();
        let words = words_for(&list, &system).ok_or_else(|| format!("commands.txt has nothing for {system}"))?;
        let mut words = words.iter().map(|w| match w.as_str() {
            "{}" => path.clone().into_os_string(),
            word => word.into(),
        });
        let mut command = Command::new(words.next().ok_or("an empty command")?);
        command.args(words);
        Ok(command)
    }
}

/// The words of `system`'s command in `list`, a line of it being `system = command`.
fn words_for(list: &str, system: &str) -> Option<Vec<String>> {
    list.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case(system))
        .map(|(_, command)| command.split_whitespace().map(str::to_owned).collect())
}

fn is_game(path: &Path) -> bool {
    let hidden = name_of(path).starts_with('.');
    let ends = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    !hidden && !ends.is_empty() && !NOT_GAMES.contains(&ends.as_str())
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// What's in a folder, by name. One that can't be read has nothing.
fn entries(folder: &Path) -> Vec<PathBuf> {
    let read = std::fs::read_dir(folder).inspect_err(|e| eprintln!("{}: {e}", folder.display()));
    let mut all: Vec<PathBuf> = read.into_iter().flatten().flatten().map(|e| e.path()).collect();
    all.sort_by_key(|path| name_of(path).to_lowercase());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_read_and_its_games_run() {
        let games = std::env::temp_dir().join(format!("handheld-{}", std::process::id()));
        for folder in ["GBA/Imgs", "Ports", "Empty"] {
            std::fs::create_dir_all(games.join(folder)).unwrap();
        }
        for file in [
            "GBA/Zed.gba",
            "GBA/an egg.gba",
            "GBA/an egg.srm",
            "GBA/.hidden.gba",
            "GBA/Imgs/Zed.png",
            "Ports/Go.sh",
        ] {
            std::fs::write(games.join(file), file).unwrap();
        }
        std::fs::write(
            games.join("commands.txt"),
            "# what plays what\ngba = play -L core.so {}\n",
        )
        .unwrap();
        let library = Library::read(Some(&games));
        let names: Vec<_> = library.systems.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Arcade", "Puzzles", "GBA", "Ports"]);
        let [egg, zed] = &library.systems[2].games[..] else {
            panic!()
        };
        assert_eq!((egg.name.as_str(), zed.name.as_str()), ("an egg", "Zed"));
        assert_eq!(egg.picture(), None);
        assert_eq!(
            zed.picture(),
            Some(("Imgs/Zed.png".to_owned(), b"GBA/Imgs/Zed.png".to_vec()))
        );
        assert_eq!(library.find(&zed.id()), Some(zed));

        let command = zed.command(Path::new("me"), Some(&games)).unwrap();
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(command.get_program(), "play");
        assert_eq!(
            args,
            [
                "-L".as_ref(),
                "core.so".as_ref(),
                games.join("GBA").join("Zed.gba").as_os_str()
            ]
        );
        let port = library.systems[3].games[0]
            .command(Path::new("me"), Some(&games))
            .unwrap();
        assert_eq!(port.get_program(), "sh");
        std::fs::remove_dir_all(&games).unwrap();
    }
}
