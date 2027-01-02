//! The files that belong together, found from any one of them, and what their names mean in each other.

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use super::outline::{File, Import, Item, Kind};
use super::scan::What;

/// The texts that an editor has open, which may not be saved.
pub(super) type Open = HashMap<PathBuf, String>;

/// An app's files, as they are in the editor.
pub(super) struct Project {
    /// The main one first.
    pub files: Vec<File>,
    /// Where each is.
    pub paths: Vec<PathBuf>,
    /// The one that's asked about.
    pub here: usize,
    /// The stylesheets and pages in the main file's folder.
    pub pages: Vec<(PathBuf, String)>,
}

/// What a name stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Target {
    /// A file, as a module.
    File(usize),
    /// Something a file has: which of its items.
    Item(usize, usize),
}

pub(super) fn read(open: &Open, path: &Path) -> Option<String> {
    let text = open.get(path).cloned();
    text.or_else(|| std::fs::read_to_string(path).ok())
}

impl Project {
    /// The one that file `path` is of.
    pub fn of(path: &Path, open: &Open) -> Project {
        let main = main_of(path, open);
        let mut project = Project::from_main(&main, open);
        project.here = match project.paths.iter().position(|p| p == path) {
            Some(i) => i,
            None => {
                project
                    .files
                    .push(File::new(vec![], &read(open, path).unwrap_or_default()));
                project.paths.push(path.to_owned());
                project.files.len() - 1
            }
        };
        project
    }

    fn from_main(main: &Path, open: &Open) -> Project {
        let mut project = Project {
            files: vec![File::new(vec![], &read(open, main).unwrap_or_default())],
            paths: vec![main.to_owned()],
            here: 0,
            pages: vec![],
        };
        let mut next = 0;
        while let Some(file) = project.files.get(next) {
            let modules = file.items.iter().filter(|i| i.kind == Kind::Module);
            let modules: Vec<Vec<String>> = modules
                .map(|i| [&*file.module, std::slice::from_ref(&i.name)].concat())
                .collect();
            for module in modules {
                let path = main.with_file_name(format!("{}.rnx", module.join("/")));
                if let Some(text) = read(open, &path).filter(|_| !project.paths.contains(&path)) {
                    project.files.push(File::new(module, &text));
                    project.paths.push(path);
                }
            }
            next += 1;
        }
        let is_page = |p: &PathBuf| p.extension().is_some_and(|e| e == "css" || e == "html");
        let pages = files_in(main.parent().unwrap_or(Path::new("")), open).filter(is_page);
        project.pages = pages.filter_map(|p| Some((p.clone(), read(open, &p)?))).collect();
        project
    }

    pub fn file(&self) -> &File {
        &self.files[self.here]
    }

    pub fn main(&self) -> &Path {
        &self.paths[0]
    }

    pub fn item(&self, (file, item): (usize, usize)) -> &Item {
        &self.files[file].items[item]
    }

    /// What `path`, such as `parts::Panel`, is in file `file`.
    pub fn find<S: AsRef<str>>(&self, file: usize, path: &[S]) -> Option<Target> {
        self.find_from(file, path, 0)
    }

    fn find_from<S: AsRef<str>>(&self, file: usize, path: &[S], depth: usize) -> Option<Target> {
        // `use a::b;` in `b`, and the other way around
        if depth > 8 {
            return None;
        }
        let (first, rest) = path.split_first()?;
        let mut at = match first.as_ref() {
            "crate" => Target::File(0),
            "self" => Target::File(file),
            "super" => {
                let up = self.files[file].module.split_last()?.1;
                Target::File(self.files.iter().position(|f| f.module == up)?)
            }
            name => self.name(file, name, depth)?,
        };
        for name in rest {
            let Target::File(f) = at else { return None };
            at = self.name(f, name.as_ref(), depth)?;
        }
        Some(at)
    }

    /// What `name` is in file `file`: its own, or what it has a `use` for.
    fn name(&self, file: usize, name: &str, depth: usize) -> Option<Target> {
        let f = &self.files[file];
        if let Some(i) = f.items.iter().position(|i| i.name == name) {
            return match f.items[i].kind {
                Kind::Module => {
                    let is_it = |m: &File| m.module.split_last().is_some_and(|(l, up)| l == name && up == f.module);
                    self.files.iter().position(is_it).map(Target::File)
                }
                _ => Some(Target::Item(file, i)),
            };
        }
        if let Some(import) = f.imports.iter().find(|i| i.name == name) {
            return self.imported(file, import, depth);
        }
        let mut globs = f.imports.iter().filter(|i| i.name == "*");
        globs.find_map(|i| match self.imported(file, i, depth)? {
            Target::File(f) if f != file => self.name(f, name, depth + 1),
            _ => None,
        })
    }

    /// What `import` of file `file` brings in.
    pub fn imported(&self, file: usize, import: &Import, depth: usize) -> Option<Target> {
        // `use store;` doesn't bring in itself.
        let is_itself = import.path.len() == 1 && import.path[0] == import.name;
        let from = if is_itself { 0 } else { file };
        if is_itself && file == 0 {
            return None;
        }
        self.find_from(from, &import.path, depth + 1)
    }

    /// The path in `<parts::Panel>`, or in the code that has token `token` in it, up to that token.
    pub fn path_to(&self, file: usize, token: usize) -> Vec<String> {
        let f = &self.files[file];
        if matches!(f.tokens[token].what, What::Tag | What::Close) {
            return f.str(token).split("::").map(str::to_owned).collect();
        }
        let mut path = vec![f.str(token).to_owned()];
        let mut i = token;
        while i >= 3 && f.is(i - 1, ':') && f.is(i - 2, ':') && f.tokens[i - 3].what == What::Word {
            i -= 3;
            path.insert(0, f.str(i).to_owned());
        }
        path
    }

    /// The type called `name` in file `file`, and the file that's in.
    pub fn type_of(&self, file: usize, name: &str) -> Option<(usize, usize)> {
        match self.find(file, &[name])? {
            Target::Item(f, i) if self.files[f].items[i].of.is_some() => Some((f, i)),
            _ => None,
        }
    }

    /// How file `from` names what file `of` has: `crate::parts`, or `parts` in the main file.
    pub fn module_path(&self, from: usize, of: usize) -> Vec<String> {
        let mut path = self.files[of].module.clone();
        if from != 0 || path.is_empty() {
            path.insert(0, "crate".into());
        }
        path
    }

    /// The name of each HTML component that the pages have, and where that is.
    pub fn html_components(&self) -> impl Iterator<Item = (&Path, &str, Range<usize>)> {
        self.pages.iter().flat_map(|(path, text)| {
            let starts = text.match_indices("<template name=\"").map(|(i, m)| i + m.len());
            starts.filter_map(|at| {
                let len = text[at..].find('"')?;
                Some((&**path, &text[at..at + len], at..at + len))
            })
        })
    }
}

/// What's in folder `folder`, saved or only open, in order.
pub(super) fn files_in(folder: &Path, open: &Open) -> impl Iterator<Item = PathBuf> + use<> {
    let here = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    let mut all: Vec<_> = std::fs::read_dir(here)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(folder.join(e.ok()?.file_name())))
        .chain(open.keys().filter(|p| p.parent() == Some(folder)).cloned())
        .collect();
    all.sort();
    all.dedup();
    all.into_iter()
}

/// The main file of the app that file `path` is in: the one that no other has as a module.
fn main_of(path: &Path, open: &Open) -> PathBuf {
    let mut seen = vec![path.to_owned()];
    loop {
        let at = seen.last().expect("there's one at least");
        match module_in(at, open).filter(|up| !seen.contains(up)) {
            Some(up) => seen.push(up),
            None => return at.clone(),
        }
    }
}

/// The file with the `mod` for `path`.
fn module_in(path: &Path, open: &Open) -> Option<PathBuf> {
    let name = path.file_stem()?.to_str()?;
    let folder = path.parent()?;
    let has_it = |p: &PathBuf| {
        let Some(text) = read(open, p).filter(|t| t.contains("mod ") && t.contains(name)) else {
            return false;
        };
        let file = File::new(vec![], &text);
        file.items.iter().any(|i| i.kind == Kind::Module && i.name == name)
    };
    // `market/stall.rnx` is a module of `market.rnx`.
    let above = folder.with_extension("rnx");
    if folder.file_name().is_some() && has_it(&above) {
        return Some(above);
    }
    let is_rnx = |p: &PathBuf| p.extension().is_some_and(|e| e == "rnx") && p != path;
    let mut beside: Vec<_> = files_in(folder, open).filter(is_rnx).filter(has_it).collect();
    // One that isn't an app's main file has its modules in a folder.
    let has_app = |p: &&PathBuf| read(open, p).is_some_and(|t| t.contains("fn App"));
    let first = beside.iter().find(has_app).cloned();
    first.or_else(|| (!beside.is_empty()).then(|| beside.remove(0)))
}
