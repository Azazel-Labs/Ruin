//! `ruin fmt`: lays out `.rnx` files with `ruin::rnx::format`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::rnx::is_one;
use crate::upgrade::files::in_folder;

/// What the command line gives it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Given {
    /// Files and folders.
    pub paths: Vec<PathBuf>,
    /// `-`: a file comes in, and goes out.
    pub input: bool,
    /// `--check`: changes nothing.
    pub check: bool,
    /// `--width`
    pub width: Option<usize>,
}

/// What came of some files.
#[derive(Debug, Default)]
struct Done {
    files: usize,
    /// Those that were laid out differently, or are still with `--check`.
    changed: Vec<PathBuf>,
    /// What was wrong with the others.
    problems: Vec<String>,
}

pub(crate) fn run(given: &Given) -> Result<ExitCode, String> {
    if given.input {
        if !given.paths.is_empty() {
            return Err("`-` is for one file from the input, without others".into());
        }
        return input(given);
    }
    let here = [PathBuf::from(".")];
    let paths = if given.paths.is_empty() {
        &here
    } else {
        &given.paths[..]
    };
    let done = files(paths, given)?;
    for path in &done.changed {
        println!("{}", path.display());
    }
    for problem in &done.problems {
        eprintln!("{}", problem.trim_end());
    }
    let many = |n: usize| {
        if n == 1 {
            "1 file".to_owned()
        } else {
            format!("{n} files")
        }
    };
    let (all, changed) = (many(done.files), many(done.changed.len()));
    if given.check && !done.changed.is_empty() {
        eprintln!("{changed} of {all} would change: `ruin fmt` lays them out");
    } else if done.problems.is_empty() {
        eprintln!("{all} read, {changed} changed");
    }
    let good = done.problems.is_empty() && !(given.check && !done.changed.is_empty());
    Ok(if good { ExitCode::SUCCESS } else { ExitCode::from(1) })
}

fn input(given: &Given) -> Result<ExitCode, String> {
    let mut text = String::new();
    let read = std::io::stdin().read_to_string(&mut text);
    read.map_err(|e| format!("can't read the input: {e}"))?;
    let new = match ruin::rnx::format("input.rnx", &text, given.width.unwrap_or(ruin::rnx::WIDTH)) {
        Ok(new) => new,
        Err(problem) => {
            eprint!("{problem}");
            return Ok(ExitCode::from(1));
        }
    };
    if given.check {
        return Ok(ExitCode::from(u8::from(new != text)));
    }
    let written = std::io::stdout().write_all(new.as_bytes());
    written.map_err(|e| format!("can't write the output: {e}"))?;
    Ok(ExitCode::SUCCESS)
}

/// Lays out the files of `paths`, and those in the folders of it.
fn files(paths: &[PathBuf], given: &Given) -> Result<Done, String> {
    let mut done = Done::default();
    for path in paths {
        let what = std::fs::metadata(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
        if !what.is_dir() {
            if !is_one(path) {
                return Err(format!("{} isn't an .rnx file", path.display()));
            }
            done.file(path, given);
            continue;
        }
        let (all, _) = in_folder(path);
        // A link's file is elsewhere in the folder, or isn't its own.
        let is_own = |p: &PathBuf| is_one(p) && p.symlink_metadata().is_ok_and(|m| m.is_file());
        for file in all.iter().filter(|p| is_own(p)) {
            done.file(file.strip_prefix(".").unwrap_or(file), given);
        }
    }
    Ok(done)
}

impl Done {
    fn file(&mut self, path: &Path, given: &Given) {
        self.files += 1;
        if let Err(problem) = self.lay_out(path, given) {
            self.problems.push(problem);
        }
    }

    fn lay_out(&mut self, path: &Path, given: &Given) -> Result<(), String> {
        let name = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {name}: {e}"))?;
        let new = ruin::rnx::format(&name, &text, given.width.unwrap_or(ruin::rnx::WIDTH))?;
        if new == text {
            return Ok(());
        }
        if !given.check {
            std::fs::write(path, new).map_err(|e| format!("can't write {name}: {e}"))?;
        }
        self.changed.push(path.to_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rnx::with_room;

    #[test]
    fn a_folder_is_laid_out_once() {
        let dir = std::env::temp_dir().join(format!("ruin-fmt-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("ui/target")).unwrap();
        let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        let (bad, good) = ("pub fn App( ) { <p  >Hi</p> }", "pub fn App() { <p>Hi</p> }\n");
        write("main.rnx", bad);
        write("ui/good.rnx", good);
        write("ui/target/built.rnx", bad);
        write("ui/broken.rnx", "fn App() { <p>Hi }");
        write("ui/notes.txt", bad);

        let mut given = Given {
            check: true,
            ..Given::default()
        };
        let all = |given: &Given| with_room(|| files(std::slice::from_ref(&dir), given).unwrap());
        let done = all(&given);
        assert_eq!((done.files, done.changed), (3, vec![dir.join("main.rnx")]));
        assert_eq!(read("main.rnx"), bad);
        assert!(done.problems[0].contains("broken.rnx"), "{:?}", done.problems);

        given.check = false;
        assert_eq!(all(&given).changed, [dir.join("main.rnx")]);
        assert_eq!(read("main.rnx"), good);
        assert_eq!(read("ui/target/built.rnx"), bad);
        assert_eq!(all(&given).changed, [] as [PathBuf; 0]);
        assert!(files(&[dir.join("ui/notes.txt")], &given).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
