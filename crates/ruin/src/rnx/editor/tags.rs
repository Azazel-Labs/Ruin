//! What could come next in markup and in CSS.

use ruin::dom::markup::{ARIA_ROLES, ATTRIBUTES, ELEMENTS};

use super::Sort;
use super::complete::Completer;
use super::css::{self, CssIn, Next};
use super::infer::{Shape, code_of};
use super::outline::{Item, Kind};
use super::project::{Project, Target};
use super::scan::{Frame, What};
use super::words::{self, words};
use crate::rnx::events;
use crate::rnx::markup::Needed;
use crate::rnx::types::{Literal, Type};

/// Attributes that only some elements have a use for.
const ONLY_ON: &[(&str, &str)] = &[
    ("href", "a link image use pattern lineargradient radialgradient"),
    ("src", "img video canvas source"),
    ("loop", "img video"),
    ("alt", "img input"),
    ("value", "input textarea select option button progress meter li"),
    ("type", "input button ol style"),
    ("checked", "input"),
    ("selected", "option"),
    ("multiple", "select input"),
    ("size", "select input"),
    ("placeholder minlength maxlength readonly", "input textarea"),
    ("required", "input textarea select"),
    ("name", "input textarea select button form template slot details"),
    ("min max", "input progress meter"),
    (
        "step inputmode enterkeyhint autocapitalize autocorrect spellcheck",
        "input textarea",
    ),
    ("for", "label output"),
    ("disabled", "button input textarea select option optgroup fieldset"),
    ("open", "details dialog"),
    ("closedby", "dialog"),
    ("method novalidate", "form"),
    (
        "formmethod formnovalidate popovertarget popovertargetaction command commandfor",
        "button input",
    ),
    ("label", "option optgroup"),
    ("start reversed", "ol"),
    ("colspan rowspan", "td th"),
    ("span", "col colgroup"),
    ("rel media charset content http-equiv", "link meta"),
    ("cite", "blockquote q del ins"),
    ("width height", "img svg rect canvas image video table td th"),
];

/// Those of SVG and MathML, and old ones, which only come up where an element is of those.
const OF_DRAWINGS: &str = "xmlns version viewbox preserveaspectratio fill fill-rule clip-rule clip-path mask mask-type \
    maskunits maskcontentunits clippathunits fill-opacity stroke stroke-width stroke-linecap stroke-linejoin \
    stroke-miterlimit stroke-opacity opacity transform transform-origin d pathlength dx dy text-anchor dominant-baseline \
    font-family font-size font-weight font-style x y rx ry cx cy r points stroke-dasharray stroke-dashoffset vector-effect \
    marker-start marker-mid marker-end markerwidth markerheight markerunits refx refy orient paint-order fx fy offset \
    stop-color stop-opacity patternunits patterncontentunits patterntransform gradientunits gradienttransform spreadmethod \
    xlink:href display alttext mathvariant mathsize mathcolor mathbackground displaystyle scriptlevel linethickness form \
    stretchy symmetric largeop movablelimits fence separator lspace rspace minsize maxsize accent accentunder depth voffset \
    columnspan cellpadding cellspacing border align valign bgcolor text clear nowrap encoding intent arg actiontype selection";

const DRAWN: &str = "svg g path rect circle ellipse line polyline polygon text tspan use defs symbol lineargradient \
    radialgradient stop pattern mask clippath marker image math mi mo mn mrow mtable mtr mtd mfrac msqrt mroot";

/// Attributes that say something by being there.
const BARE: &str = "checked selected disabled required readonly multiple hidden autofocus open novalidate formnovalidate \
    reversed loop inert";

/// What some attributes can be, in quotes.
fn values_of(tag: &str, name: &str) -> &'static str {
    match (tag, name) {
        ("button", "type") => "button submit reset",
        (_, "type") => "text search email url tel number password checkbox radio range",
        (_, "dir") => "ltr rtl",
        (_, "popover") => "auto manual hint",
        (_, "popovertargetaction") => "toggle show hide",
        (_, "method" | "formmethod") => "dialog",
        (_, "closedby") => "any closerequest none",
        (_, "draggable" | "spellcheck") => "true false",
        (_, "command") => "show-modal close toggle-popover show-popover hide-popover",
        (_, "inputmode") => "text decimal numeric tel search email url none",
        (_, "aria-live") => "polite assertive off",
        (_, "aria-current") => "page step location date time true",
        (_, "aria-haspopup") => "menu listbox tree grid dialog true",
        (_, "aria-orientation") => "horizontal vertical",
        (_, "aria-checked" | "aria-pressed") => "true false mixed",
        (
            _,
            "aria-hidden"
            | "aria-disabled"
            | "aria-expanded"
            | "aria-selected"
            | "aria-required"
            | "aria-invalid"
            | "aria-readonly"
            | "aria-multiselectable"
            | "aria-modal"
            | "aria-busy"
            | "aria-atomic",
        ) => "true false",
        _ => "",
    }
}

pub(super) fn has(list: &str, name: &str) -> bool {
    list.split_whitespace().any(|n| n == name)
}

fn is_useful_on(name: &str, tag: &str) -> bool {
    let only = ONLY_ON.iter().find(|(names, _)| has(names, name));
    only.map_or_else(
        || !has(OF_DRAWINGS, name) || has(DRAWN, tag),
        |(_, tags)| has(tags, tag),
    )
}

impl Completer<'_> {
    /// In a tag: its name, an attribute, or what one is given.
    pub fn tag(&mut self) {
        let Some(Frame::Tag(name, attributes)) = self.before.inside.last().cloned() else {
            return;
        };
        let text = &self.file.text;
        if name.end == self.at {
            self.typed = name;
            return self.tags();
        }
        let tag = text[name].to_owned();
        let Some(last) = self.before.tokens.last().cloned() else {
            return;
        };
        if last.what == What::Sign('=') {
            return self.value(&tag);
        }
        if last.what == What::Attribute && last.at.end == self.at {
            self.typed = last.at;
        } else if !text[..self.at].ends_with(char::is_whitespace) {
            return;
        } else {
            self.typed = self.at..self.at;
        }
        let given = attributes
            .iter()
            .filter(|at| **at != self.typed)
            .map(|at| text[at.clone()].to_owned());
        let given: Vec<_> = given.collect();
        self.attributes(&tag, &given);
    }

    fn tags(&mut self) {
        let typed = self.file.text[self.typed.clone()].to_owned();
        if let Some((path, _)) = typed.rsplit_once("::") {
            self.typed.start += path.len() + 2;
            let path: Vec<_> = path.split("::").collect();
            let Some(Target::File(f)) = self.project.find(self.project.here, &path) else {
                return;
            };
            for i in 0..self.project.files[f].items.len() {
                let item = self.project.item((f, i));
                if item.is_component() && item.is_pub {
                    let (name, about, detail) = (item.name.clone(), item.about.clone(), self.project.written(f, item));
                    if let Some(new) = self.add(Sort::Component, &name, 0) {
                        (new.about, new.detail) = (about, detail);
                    }
                }
            }
            return;
        }
        for (f, i) in self.items(|i| i.is_component() && i.name != "App") {
            self.item(Sort::Component, f, i);
        }
        for import in &self.file.imports {
            // A component of the app's own
            let is_one = import.name.starts_with(char::is_uppercase);
            if is_one && self.project.imported(self.project.here, import, 0).is_none() {
                self.add(Sort::Component, &import.name, 3);
            }
        }
        for word in words(words::COMPONENTS) {
            if let Some(new) = self.add(Sort::Component, word.name, 3) {
                new.about = word.about.into();
            }
        }
        let names: Vec<String> = self
            .project
            .html_components()
            .map(|(_, name, _)| name.to_owned())
            .collect();
        for name in names {
            if let Some(new) = self.add(Sort::Component, &name, 1) {
                new.about = "An HTML component of the app's pages.".into();
            }
        }
        for element in ELEMENTS {
            if matches!(element.name, "html" | "head" | "body" | "title" | "meta" | "link") {
                continue;
            }
            let order = if has(DRAWN, element.name) && element.name != "svg" {
                4
            } else {
                2
            };
            if let Some(new) = self.add(Sort::Element, element.name, order) {
                new.about = element.meaning.into();
            }
        }
    }

    /// The name that closes what's open, after a `</` or a `<`.
    pub fn close(&mut self) {
        let Some(last) = self
            .before
            .tokens
            .last()
            .filter(|t| t.what == What::Close && t.at.end == self.at)
        else {
            return;
        };
        self.typed = last.at.clone();
        let open = self.before.inside.iter().rev().find_map(|f| match f {
            Frame::Element(name) => Some(self.file.text[name.clone()].to_owned()),
            _ => None,
        });
        let is_closed = self.next_char() == Some('>');
        if let Some(name) = open
            && let Some(new) = self.add(Sort::Element, &name, 0)
            && !is_closed
        {
            new.insert.push('>');
        }
    }

    fn attributes(&mut self, tag: &str, given: &[String]) {
        let has_value = self.file.text[self.at..].starts_with('=');
        let is_given = |name: &str| given.iter().any(|g| g == name);
        let target = tag.split("::").collect::<Vec<_>>();
        if let Some(Target::Item(f, i)) = self.project.find(self.project.here, &target) {
            let item = self.project.item((f, i));
            for prop in item.props.iter().flat_map(|s| &s.props) {
                if is_given(&prop.name) || prop.name == "children" {
                    continue;
                }
                let choices = self.infer.literals(&Shape::Of(prop.of.clone(), f));
                let is_choice = !choices.is_empty();
                let is_text = is_choice && choices.iter().all(|c| c.starts_with('"'));
                let order = u8::from(prop.needed != Needed::Yes);
                let insert = match (&prop.of, &prop.default) {
                    (Type::Function, _) => "{|$1| $2}",
                    (Type::Text, _) => "\"$1\"",
                    _ if is_text => "\"$1\"",
                    (Type::Any, Some((Literal::Text(_), _))) => "\"$1\"",
                    _ => "{$1}",
                };
                let detail = format!(
                    "{}{}: {}",
                    prop.name,
                    if order == 1 { "?" } else { "" },
                    code_of(&prop.of)
                );
                if let Some(new) = self.add(Sort::Property, &prop.name, order) {
                    new.detail = detail;
                    new.again = is_choice && !has_value;
                    if !has_value {
                        new.insert = format!("{}={insert}", prop.name);
                    }
                }
            }
        }
        let built_in = words(words::COMPONENTS).find(|w| w.name == tag);
        if let Some(word) = built_in {
            let name = word.args.unwrap_or_default();
            if !is_given(name)
                && name != "key"
                && let Some(new) = self.add(Sort::Property, name, 0)
            {
                new.insert = match name {
                    "name" => "${1:name}={$2}".into(),
                    "fallback" => "fallback={|e| $1}".into(),
                    name => format!("{name}={{$1}}"),
                };
                new.label = if name == "name" {
                    "name={…}".into()
                } else {
                    name.into()
                };
            }
        }
        if !is_given("key")
            && let Some(new) = self.add(Sort::Property, "key", 2)
        {
            new.about = "Which one of a list it is, so that it stays the same one when others come and go.".into();
            if !has_value {
                new.insert = "key={$1}".into();
            }
        }
        if !tag.starts_with(|c: char| c.is_ascii_lowercase()) || tag.contains("::") {
            return;
        }
        if !is_given("ref")
            && let Some(new) = self.add(Sort::Property, "ref", 3)
        {
            new.about = "The `use_ref()` that has this element as its `current`.".into();
            if !has_value {
                new.insert = "ref={$1}".into();
            }
        }
        for name in events::NAMES.into_iter().filter(|n| !is_given(n)) {
            if let Some(new) = self.add(Sort::Event, name, 3) {
                new.about = words::when(name).into();
                if !has_value {
                    let takes = words::of_event(name).next().is_some() && !matches!(name, "onclick" | "ondblclick");
                    new.insert = format!("{name}={{{} $1}}", if takes { "|e|" } else { "||" });
                }
            }
        }
        for &(name, about) in ATTRIBUTES {
            if is_given(name) || !is_useful_on(name, tag) {
                continue;
            }
            let order = match name {
                "class" | "id" | "style" => 1,
                _ if ONLY_ON.iter().any(|(names, _)| has(names, name)) => 1,
                _ if name.starts_with("aria-") || name == "role" => 4,
                _ if name.starts_with("touch-") || name.starts_with("drag-") => 6,
                _ => 5,
            };
            let has_values =
                !values_of(tag, name).is_empty() || matches!(name, "class" | "role" | "for" | "popovertarget");
            if let Some(new) = self.add(Sort::Property, name, order) {
                new.about = about.into();
                if !has_value && !has(BARE, name) {
                    new.insert = format!("{name}=\"$1\"");
                    new.again = has_values;
                }
            }
        }
    }

    /// Right after an attribute's `=`.
    fn value(&mut self, tag: &str) {
        let equals = self.before.tokens.len() - 1;
        let name = self.file.str(equals.wrapping_sub(1)).to_owned();
        let literals = self.prop_of(equals - 1).map_or(vec![], |of| self.infer.literals(&of));
        for literal in literals {
            let is_text = literal.starts_with('"');
            if let Some(new) = self.add(Sort::Value, &literal, 0)
                && !is_text
            {
                new.insert = format!("{{{literal}}}");
            }
        }
        for value in values_of(tag, &name).split_whitespace() {
            self.add(Sort::Value, &format!("\"{value}\""), 0);
        }
        if let Some(new) = self.add(Sort::Value, "{…}", 1) {
            new.insert = if name.starts_with("on") {
                "{|| $1}".into()
            } else {
                "{$1}".into()
            };
            new.about = "A value from code".into();
        }
        if let Some(new) = self.add(Sort::Value, "\"…\"", 1) {
            new.insert = "\"$1\"".into();
            new.about = "A text".into();
        }
    }

    /// Between the quotes of an attribute, which are from `start`.
    pub fn given(&mut self, start: usize) {
        let Some(Frame::Tag(tag, attributes)) = self.before.inside.last().cloned() else {
            return;
        };
        let text = self.file.text.clone();
        let (tag, name) = (&text[tag], attributes.last().map_or("", |at| &text[at.clone()]));
        if name == "style" {
            return self.css(start, CssIn::Attribute);
        }
        let written = &text[start..self.at];
        let word = written.rfind(char::is_whitespace).map_or(0, |i| i + 1);
        self.typed = start + word..self.at;
        if name == "class" {
            return self.classes();
        }
        // The attribute's own token is before the `=` and the quote.
        let attribute = self.before.tokens.len().wrapping_sub(4);
        let literals = self.before.tokens.get(attribute).and_then(|_| self.prop_of(attribute));
        for literal in literals.map_or(vec![], |of| self.infer.literals(&of)) {
            if let Some(text) = literal.strip_prefix('"').and_then(|l| l.strip_suffix('"')) {
                self.add(Sort::Value, text, 0);
            }
        }
        for value in values_of(tag, name).split_whitespace() {
            self.add(Sort::Value, value, 0);
        }
        if name == "role" {
            ARIA_ROLES.iter().for_each(|role| {
                self.add(Sort::Value, role, 0);
            });
        }
        if matches!(name, "for" | "popovertarget" | "commandfor") || (name.starts_with("aria-") && name.ends_with("by"))
        {
            self.ids();
        }
    }

    /// The `id`s that the markup of the files has.
    fn ids(&mut self) {
        for file in &self.project.files {
            for i in 3..file.tokens.len() {
                if file.tokens[i].what == What::Given && file.str(i - 3) == "id" {
                    self.add(Sort::Value, file.str(i), 0);
                }
            }
        }
    }

    fn classes(&mut self) {
        let here = &self.project.paths[self.project.here];
        for class in self.project.classes() {
            let order = u8::from(class.path != here);
            if let Some(new) = self.add(Sort::Class, &class.name[1..], order) {
                new.about = format!("`{}`", class.about);
            }
        }
    }

    /// In a text of the code, which is from `start`.
    pub fn text(&mut self, start: usize) {
        let f = self.file;
        let text = f.text.clone();
        let written = &text[start + 1..self.at];
        let word = written.rfind(char::is_whitespace).map_or(0, |i| i + 1);
        let number = self.before.tokens.len() - 1;
        let call = number
            .checked_sub(2)
            .filter(|_| f.is(number - 1, '('))
            .map_or("", |i| f.str(i));
        self.typed = start + 1..self.at;
        match call {
            "use_event" => {
                for name in events::NAMES {
                    if let Some(new) = self.add(Sort::Event, name, 0) {
                        new.about = words::when(name).into();
                    }
                }
                return;
            }
            "use_context" => return self.provided(),
            _ => {}
        }
        let is_class = self.before.inside.iter().any(|frame| {
            let Frame::Bracket('{', at) = frame else { return false };
            text[..*at].trim_end_matches('=').ends_with(" class")
        });
        if is_class {
            self.typed.start += word;
            return self.classes();
        }
        // `size == "`, and `size={"`
        let of = match number {
            n if n >= 3 && f.is(n - 1, '=') && (f.is(n - 2, '=') || f.is(n - 2, '!')) => {
                Some(self.infer.ending_at(self.project.here, n - 3))
            }
            n if n >= 3 && f.is(n - 1, '{') && f.is(n - 2, '=') => self.prop_of(n - 3),
            _ => None,
        };
        for literal in of.map_or(vec![], |of| self.infer.literals(&of)) {
            if let Some(text) = literal.strip_prefix('"').and_then(|l| l.strip_suffix('"')) {
                self.add(Sort::Value, text, 0);
            }
        }
    }

    /// The names that a `<Provide>` gives.
    fn provided(&mut self) {
        for file in &self.project.files {
            for (i, token) in file.tokens.iter().enumerate() {
                if token.what != What::Tag || file.str(i) != "Provide" {
                    continue;
                }
                let inside = (i + 1..file.tokens.len()).take_while(|&n| file.tokens[n].depth > token.depth);
                for name in inside
                    .filter(|&n| file.tokens[n].what == What::Attribute && file.tokens[n].depth == token.depth + 1)
                {
                    self.add(Sort::Value, file.str(name), 0);
                }
            }
        }
    }

    /// In CSS that's from `start`.
    pub fn css(&mut self, start: usize, place: CssIn) {
        let text = self.file.text.clone();
        let (next, typed) = css::next(&text[start..self.at], place);
        self.typed = self.at - typed..self.at;
        match next {
            Next::Nothing => {}
            Next::Class => self.classes(),
            Next::Pseudo => {
                // After a second `:`, it's one of the elements.
                for name in css::pseudos() {
                    let name = name.trim_start_matches(':');
                    if let Some(new) = self.add(Sort::Keyword, name, 0)
                        && let Some(short) = name.strip_suffix("()")
                    {
                        new.insert = format!("{short}($1)");
                    }
                }
            }
            Next::AtRule => {
                for (name, insert) in css::AT_RULES {
                    if let Some(new) = self.add(Sort::Keyword, name, 0) {
                        new.insert = insert.into();
                    }
                }
            }
            Next::Variable => self.css_variables(0),
            Next::Value(property) => {
                for (number, value) in css::values(property).into_iter().enumerate() {
                    let order = u8::from(number > 12);
                    let is_color = ruin::style::values::named_color(value).is_some();
                    let sort = if is_color { Sort::Color } else { Sort::Value };
                    if let Some(new) = self.add(sort, value, order)
                        && value.ends_with('(')
                    {
                        new.label = format!("{value})");
                        new.insert = format!("{value}$1)");
                        new.again = value == "var(";
                    }
                }
            }
            Next::Selector { is_in_rule } => self.selector(is_in_rule),
        }
    }

    fn css_variables(&mut self, order: u8) {
        for variable in self.project.css_variables() {
            if let Some(new) = self.add(Sort::Variable, variable.name, order) {
                new.detail = variable.about.into();
            }
        }
    }

    fn selector(&mut self, is_in_rule: bool) {
        if is_in_rule {
            for property in ruin::style::props::PROPERTIES {
                let is_followed = self.file.text[self.at..].starts_with(':');
                if let Some(new) = self.add(Sort::Property, property.name, 0) {
                    new.about = property.syntax.into();
                    if !is_followed {
                        new.insert = format!("{}: $1;", property.name);
                        new.again = true;
                    }
                }
            }
            self.css_variables(2);
        }
        // What this file has of elements
        for (i, token) in self.file.tokens.iter().enumerate() {
            let name = self.file.str(i);
            let is_element =
                token.what == What::Tag && name.starts_with(|c: char| c.is_ascii_lowercase()) && !name.contains(':');
            if is_element && name != "style" {
                let order = if is_in_rule { 3 } else { 0 };
                self.add(Sort::Element, name, order);
            }
        }
        if !is_in_rule {
            for class in self.written_classes() {
                self.add(Sort::Class, &format!(".{class}"), 0);
            }
            for element in ELEMENTS {
                self.add(Sort::Element, element.name, 2);
            }
        }
    }

    /// The classes that this file's markup gives in quotes.
    fn written_classes(&self) -> Vec<String> {
        let f = self.file;
        let given = (3..f.tokens.len()).filter(|&i| f.tokens[i].what == What::Given && f.str(i - 3) == "class");
        given
            .flat_map(|i| f.str(i).split_whitespace().map(str::to_owned).collect::<Vec<_>>())
            .collect()
    }
}

impl Project {
    /// How item `item` of file `file` is declared, in a line.
    pub fn written(&self, file: usize, item: &Item) -> String {
        let f = &self.files[file];
        match item.kind {
            Kind::Function => {
                let args = f.args_text(item).split_whitespace().collect::<Vec<_>>().join(" ");
                format!("fn {}{args}", item.name)
            }
            Kind::Module => format!("mod {}", item.name),
            Kind::Struct => format!("struct {}", item.name),
            Kind::Type | Kind::Const => {
                let all = f.text[item.all.clone()]
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                all.trim_start_matches("pub ").trim_end_matches(';').to_owned()
            }
        }
    }
}
