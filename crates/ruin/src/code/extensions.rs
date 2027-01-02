//! VS Code's extensions: the languages and themes an editor knows.

use super::grammar::{Grammars, Highlighter};
use super::json::Json;
use super::theme::{Base, Theme};

/// A language: what it's called, which files are in it and the grammar that colors it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Language {
    /// VS Code's name for it: `rust`, `cpp`, `shellscript`.
    pub id: String,
    /// What people call it, the best first: `C++`, `Cpp`.
    pub names: Vec<String>,
    /// The ends of its files' names: `.rs`.
    pub extensions: Vec<String>,
    /// Whole names of files that are in it: `Makefile`.
    pub files: Vec<String>,
    /// The scope of its grammar: `source.rust`.
    pub scope: Option<String>,
}

/// The languages and themes an editor knows. A folder of VS Code's extensions is used as it is: give
/// [`Extensions::add`] each one's `package.json`.
#[derive(Default)]
pub struct Extensions {
    languages: Vec<Language>,
    grammars: Grammars,
    themes: Vec<Theme>,
}

impl Extensions {
    /// None yet.
    pub fn new() -> Extensions {
        Extensions::default()
    }

    /// Adds what a VS Code extension has: its `package.json`'s languages, grammars and themes. `read` is asked for the files it
    /// names, by their paths in it (`./syntaxes/rust.tmLanguage.json`).
    ///
    /// It adds all it can, and says what it couldn't read: one for each file.
    pub fn add(&mut self, package: &str, mut read: impl FnMut(&str) -> Option<String>) -> Result<(), Vec<String>> {
        let package = Json::read(package).map_err(|e| vec![format!("package.json: {e}")])?;
        let Some(contributes) = package.get("contributes") else {
            return Ok(());
        };
        self.add_languages(listed(contributes, "languages"));
        let mut problems = Vec::new();
        for (path, problem) in self.add_grammars(listed(contributes, "grammars"), &mut read) {
            problems.push(format!("{path}: {problem}"));
        }
        for theme in listed(contributes, "themes") {
            let Some(path) = theme.text_of("path") else { continue };
            match self.add_theme_file(theme, path, &mut read) {
                Ok(()) => {}
                Err(problem) => problems.push(format!("{path}: {problem}")),
            }
        }
        if problems.is_empty() { Ok(()) } else { Err(problems) }
    }

    fn add_languages(&mut self, all: &[Json]) {
        for json in all {
            let texts = |name: &str| listed(json, name).iter().filter_map(Json::text).map(str::to_owned);
            let Some(language) = json.text_of("id").map(|id| self.language(id)) else {
                continue;
            };
            language.names.extend(texts("aliases"));
            language.extensions.extend(texts("extensions"));
            language.files.extend(texts("filenames"));
        }
    }

    /// Adds grammars, and says what was wrong with the files that couldn't be.
    fn add_grammars<'a>(
        &mut self,
        all: &'a [Json],
        read: &mut impl FnMut(&str) -> Option<String>,
    ) -> Vec<(&'a str, String)> {
        let mut problems = Vec::new();
        for json in all {
            let Some(path) = json.text_of("path") else { continue };
            let added = read(path).ok_or_else(missing).and_then(|text| self.grammars.add(&text));
            let scope = match added {
                Ok(scope) => scope,
                Err(problem) => {
                    problems.push((path, problem));
                    continue;
                }
            };
            for into in listed(json, "injectTo").iter().filter_map(Json::text) {
                self.grammars.inject(&scope, into);
            }
            if let Some(id) = json.text_of("language") {
                self.language(id).scope = Some(scope);
            }
        }
        problems
    }

    fn add_theme_file(
        &mut self,
        json: &Json,
        path: &str,
        read: &mut impl FnMut(&str) -> Option<String>,
    ) -> Result<(), String> {
        let text = read(path).ok_or_else(missing)?;
        // What it's built on is beside it.
        let folder = &path[..path.rfind('/').map_or(0, |at| at + 1)];
        let base = Base::named(json.text_of("uiTheme").unwrap_or_default());
        let mut theme = Theme::new(&text, base, |file| {
            read(&format!("{folder}{}", file.strip_prefix("./").unwrap_or(file)))
        })?;
        // The one in the package is the name people choose it by. `%name%` stands for a translation.
        let names = [json.text_of("id"), json.text_of("label")];
        if let Some(name) = names.into_iter().flatten().find(|name| !name.starts_with('%')) {
            theme.rename(name);
        }
        self.themes.push(theme);
        Ok(())
    }

    /// Adds a theme by itself.
    pub fn add_theme(&mut self, theme: Theme) {
        self.themes.push(theme);
    }

    /// Every theme, in the order they were added.
    pub fn themes(&self) -> &[Theme] {
        &self.themes
    }

    /// The theme with this name.
    pub fn theme(&self, name: &str) -> Option<&Theme> {
        self.themes.iter().find(|t| t.name() == name)
    }

    /// Adds a grammar by itself, for the language `id`, and says which scope it's for.
    pub fn add_grammar(&mut self, id: &str, text: &str) -> Result<String, String> {
        let scope = self.grammars.add(text)?;
        self.language(id).scope = Some(scope.clone());
        Ok(scope)
    }

    fn language(&mut self, id: &str) -> &mut Language {
        let at = self.languages.iter().position(|l| l.id == id).unwrap_or_else(|| {
            self.languages.push(Language {
                id: id.to_owned(),
                ..Language::default()
            });
            self.languages.len() - 1
        });
        &mut self.languages[at]
    }

    /// Every language, in the order they were added.
    pub fn languages(&self) -> &[Language] {
        &self.languages
    }

    /// The language a file is in, by its name: the longest end that fits, in any case.
    pub fn of_file(&self, name: &str) -> Option<&Language> {
        let name = name.rsplit(['/', '\\']).next()?.to_lowercase();
        let whole = self
            .languages
            .iter()
            .find(|l| l.files.iter().any(|f| f.to_lowercase() == name));
        whole.or_else(|| {
            let ends = self.languages.iter().filter_map(|l| {
                let ends = l.extensions.iter().filter(|e| name.ends_with(&e.to_lowercase()));
                ends.map(String::len).max().map(|len| (len, l))
            });
            ends.reduce(|a, b| if b.0 > a.0 { b } else { a }).map(|(_, l)| l)
        })
    }

    /// Colors text in the language `id`. `None` when there's no such language, or it has no grammar.
    pub fn highlighter(&self, id: &str) -> Option<Highlighter> {
        let language = self.languages.iter().find(|l| l.id == id)?;
        self.grammars.highlighter(language.scope.as_deref()?)
    }

    /// Colors text by the grammar for a scope, such as `source.rust`.
    pub fn highlighter_of_scope(&self, scope: &str) -> Option<Highlighter> {
        self.grammars.highlighter(scope)
    }
}

/// What's in the list `name` of `json`, which may not have it.
fn listed<'a>(json: &'a Json, name: &str) -> &'a [Json] {
    json.get(name).map_or(&[], Json::list)
}

fn missing() -> String {
    "the file isn't there".to_owned()
}

#[cfg(test)]
mod tests {
    use super::Extensions;

    #[test]
    fn reads_an_extension_as_it_is() {
        let package = r#"{"contributes": {
            "languages": [{"id": "a", "aliases": ["A!"], "extensions": [".a", ".in"]},
                {"id": "b", "extensions": [".A.in"], "filenames": ["Bfile"]}],
            "grammars": [{"language": "a", "scopeName": "source.a", "path": "./a.json"},
                {"language": "b", "scopeName": "source.b", "path": "./b.json"}],
            "themes": [{"id": "T", "label": "%t%", "uiTheme": "vs", "path": "./themes/t.json"}]}}"#;
        let mut all = Extensions::new();
        let problems = all
            .add(package, |path| {
                let text = match path {
                    "./a.json" => r#"{"scopeName": "source.a", "patterns": []}"#,
                    "./themes/t.json" => r#"{"name": "t", "include": "./u.json"}"#,
                    "./themes/u.json" => r##"{"colors": {"editor.background": "#123"}}"##,
                    _ => return None,
                };
                Some(text.to_owned())
            })
            .unwrap_err();
        assert_eq!(problems, ["./b.json: the file isn't there"]);
        let of = |name: &str| all.of_file(name).map(|l| l.id.as_str());
        assert_eq!(of("x/y.a"), Some("a"));
        assert_eq!(of("y.a.in"), Some("b"));
        assert_eq!(of("C:\\bfile"), Some("b"));
        assert_eq!(of("y.c"), None);
        assert!(all.highlighter("a").is_some());
        assert!(all.highlighter("b").is_none());
        let background = all.theme("T").and_then(|t| t.color("editor.background"));
        assert_eq!(background, Some([0x11, 0x22, 0x33, 255]));
    }
}
