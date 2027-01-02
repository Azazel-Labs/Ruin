//! Snippets in VS Code's files, which have a name and what's typed for them.

use super::json::Json;

/// A snippet of an extension's, or a person's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedSnippet {
    pub name: String,
    /// What's typed for it. A snippet with several is offered by each.
    pub prefixes: Vec<String>,
    /// What's put in, as [`Editor::insert_snippet`](super::Editor::insert_snippet) takes it.
    pub body: String,
    pub description: String,
    /// The languages it's for: all, when there are none.
    pub languages: Vec<String>,
}

impl NamedSnippet {
    /// Every one in a file. Those that have no text to put in are left out, as in VS Code.
    pub(super) fn read(id: Option<&str>, text: &str) -> Result<Vec<NamedSnippet>, String> {
        let file = Json::read(text)?;
        let mut all = Vec::new();
        for (name, json) in file.map() {
            if json.get("body").is_some() {
                all.extend(NamedSnippet::of(id, name, json));
            } else {
                // Older files have them in groups.
                let group = json.map().iter();
                all.extend(group.filter_map(|(name, json)| NamedSnippet::of(id, name, json)));
            }
        }
        Ok(all)
    }

    fn of(id: Option<&str>, name: &str, json: &Json) -> Option<NamedSnippet> {
        let lines = |name: &str| json.get(name).and_then(joined).unwrap_or_default();
        let prefix = json.get("prefix");
        let one = prefix.and_then(Json::text).into_iter();
        let several = prefix.map_or(&[][..], Json::list).iter().filter_map(Json::text);
        let scopes = || json.text_of("scope").unwrap_or_default().split(',').map(str::trim);
        Some(NamedSnippet {
            name: name.to_owned(),
            prefixes: one.chain(several).map(str::to_owned).collect(),
            body: joined(json.get("body")?).filter(|body| !body.is_empty())?,
            description: lines("description"),
            languages: match id {
                Some(id) => vec![id.to_owned()],
                None => scopes().filter(|s| !s.is_empty()).map(str::to_owned).collect(),
            },
        })
    }

    /// Whether it's for the language `id`. One for `text` is for `text.html` too.
    pub(super) fn is_for(&self, id: &str) -> bool {
        let inside = |of: &String| {
            id.strip_prefix(of.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        };
        self.languages.is_empty() || self.languages.iter().any(inside)
    }
}

/// Text that may be written as a list of its lines.
fn joined(json: &Json) -> Option<String> {
    match json {
        Json::Text(text) => Some(text.clone()),
        Json::List(lines) => Some(lines.iter().filter_map(Json::text).collect::<Vec<_>>().join("\n")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::NamedSnippet;
    use crate::code::Extensions;

    #[test]
    fn reads_vs_codes_files() {
        let text = r##"{
            // One of VS Code's own.
            "For Loop": {"prefix": ["for", "for-const"], "body": ["for (const $1 of ${2:all}) {", "\t$0", "}"],
                "description": ["For", "Loop"]},
            "group": {"one": {"prefix": "a", "body": "A", "scope": "b, c.d"}, "two": {"prefix": "b"}},
            "none": {"prefix": "n", "body": ""},
        }"##;
        let all = NamedSnippet::read(None, text).unwrap();
        let names: Vec<_> = all.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["For Loop", "one"]);
        assert_eq!(all[0].prefixes, ["for", "for-const"]);
        assert_eq!(all[0].body, "for (const $1 of ${2:all}) {\n\t$0\n}");
        assert_eq!(all[0].description, "For\nLoop");
        assert!(all[0].is_for("rust"));
        let is_for = ["b", "b.x", "bx", "c", "c.d"].map(|id| all[1].is_for(id));
        assert_eq!(is_for, [true, true, false, false, true]);
        assert!(NamedSnippet::read(None, "{").is_err());
    }

    #[test]
    fn an_extension_has_them() {
        let package = r#"{"contributes": {"snippets": [{"language": "c", "path": "./c.code-snippets"},
            {"path": "./no"}]}}"#;
        let mut all = Extensions::new();
        let file = r#"{"R": {"prefix": "r", "body": "R$0", "scope": "other"}}"#;
        let read = |path: &str| (path == "./c.code-snippets").then(|| file.to_owned());
        assert_eq!(
            all.add(package, read),
            Err(vec!["./no: the file isn't there".to_owned()])
        );
        assert_eq!(all.snippets("c").count(), 1);
        assert_eq!(all.snippets("other").count(), 0);
    }
}
