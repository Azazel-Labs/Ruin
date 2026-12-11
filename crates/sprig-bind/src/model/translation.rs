//! The host-owned translation boundary. Sprig does not load resources or select locales.

use super::Value;

/// A typed, named message argument. Names are unique within a request, in markup order.
#[derive(Clone, Debug, PartialEq)]
pub struct TranslationArg<'a> {
    pub name: &'a str,
    pub value: Value,
}

/// A message value or attribute to format. All references last for the callback only.
/// Numbers remain numbers for plural selection; strings may contain Unicode isolation marks.
#[derive(Clone, Copy, Debug)]
pub struct Translation<'a> {
    pub key: &'a str,
    pub attribute: Option<&'a str>,
    pub args: &'a [TranslationArg<'a>],
}

impl Translation<'_> {
    /// Reads a named argument without converting its type.
    pub fn arg(&self, name: &str) -> Option<&Value> {
        self.args.iter().find(|a| a.name == name).map(|a| &a.value)
    }

    /// Visible fallback when no translator or message exists: `key` or `key.attribute`.
    pub fn fallback(&self) -> String {
        match self.attribute {
            Some(attribute) => format!("{}.{attribute}", self.key),
            None => self.key.to_owned(),
        }
    }
}
