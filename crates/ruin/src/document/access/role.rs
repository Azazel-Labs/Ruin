//! What each element is to assistive technology: its [`Role`], from its `role` attribute or its tag.

/// What an element is to a screen reader, a test or an agent driving the page: see [`crate::document::AccessNode`].
///
/// Each role is one of ARIA's, named as ARIA names it in [`Role::name`]; an element gets its role from its first
/// `role` token Ruin knows, or else from its tag (`button`, `input type="checkbox"`, `h2`...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// The page itself: the tree's root.
    Document,
    /// An element that means nothing more than its content, kept in the tree because it has a name, a
    /// description, the focus or an action.
    Generic,
    /// Text: a run of a text node's characters.
    StaticText,
    Paragraph,
    Heading,
    Link,
    Button,
    CheckBox,
    Switch,
    RadioButton,
    RadioGroup,
    Slider,
    SpinButton,
    /// A one-line text field.
    TextInput,
    /// A text area.
    MultilineTextInput,
    SearchInput,
    PasswordInput,
    EmailInput,
    UrlInput,
    PhoneNumberInput,
    /// A closed `select`, or `role="combobox"`.
    ComboBox,
    /// A `select` showing its options as a list (`multiple` or `size` over 1), or `role="listbox"`.
    ListBox,
    ListBoxOption,
    Image,
    List,
    ListItem,
    Table,
    Row,
    Cell,
    ColumnHeader,
    RowHeader,
    Grid,
    GridCell,
    Dialog,
    AlertDialog,
    Alert,
    Status,
    Log,
    Marquee,
    Timer,
    Tooltip,
    Navigation,
    Main,
    Banner,
    ContentInfo,
    Complementary,
    Region,
    Form,
    Search,
    Article,
    Group,
    Separator,
    ProgressBar,
    Meter,
    Scrollbar,
    Tab,
    TabList,
    TabPanel,
    Menu,
    MenuBar,
    MenuItem,
    MenuItemCheckBox,
    MenuItemRadio,
    Toolbar,
    Tree,
    TreeItem,
    TreeGrid,
    Label,
    Figure,
    /// A `<canvas>`, a `<scene>` or a `<lottie>`: what it draws has no tree of its own.
    Canvas,
    Code,
    Blockquote,
    Emphasis,
    Strong,
    Note,
    Term,
    Definition,
    Feed,
    Math,
    Application,
}

/// ARIA's role names, with the roles they are.
const NAMES: &[(&str, Role)] = &[
    ("document", Role::Document),
    ("generic", Role::Generic),
    ("paragraph", Role::Paragraph),
    ("heading", Role::Heading),
    ("link", Role::Link),
    ("button", Role::Button),
    ("checkbox", Role::CheckBox),
    ("switch", Role::Switch),
    ("radio", Role::RadioButton),
    ("radiogroup", Role::RadioGroup),
    ("slider", Role::Slider),
    ("spinbutton", Role::SpinButton),
    ("textbox", Role::TextInput),
    ("searchbox", Role::SearchInput),
    ("combobox", Role::ComboBox),
    ("listbox", Role::ListBox),
    ("option", Role::ListBoxOption),
    ("img", Role::Image),
    ("image", Role::Image),
    ("list", Role::List),
    ("listitem", Role::ListItem),
    ("table", Role::Table),
    ("row", Role::Row),
    ("cell", Role::Cell),
    ("columnheader", Role::ColumnHeader),
    ("rowheader", Role::RowHeader),
    ("grid", Role::Grid),
    ("gridcell", Role::GridCell),
    ("dialog", Role::Dialog),
    ("alertdialog", Role::AlertDialog),
    ("alert", Role::Alert),
    ("status", Role::Status),
    ("log", Role::Log),
    ("marquee", Role::Marquee),
    ("timer", Role::Timer),
    ("tooltip", Role::Tooltip),
    ("navigation", Role::Navigation),
    ("main", Role::Main),
    ("banner", Role::Banner),
    ("contentinfo", Role::ContentInfo),
    ("complementary", Role::Complementary),
    ("region", Role::Region),
    ("form", Role::Form),
    ("search", Role::Search),
    ("article", Role::Article),
    ("group", Role::Group),
    ("separator", Role::Separator),
    ("progressbar", Role::ProgressBar),
    ("meter", Role::Meter),
    ("scrollbar", Role::Scrollbar),
    ("tab", Role::Tab),
    ("tablist", Role::TabList),
    ("tabpanel", Role::TabPanel),
    ("menu", Role::Menu),
    ("menubar", Role::MenuBar),
    ("menuitem", Role::MenuItem),
    ("menuitemcheckbox", Role::MenuItemCheckBox),
    ("menuitemradio", Role::MenuItemRadio),
    ("toolbar", Role::Toolbar),
    ("tree", Role::Tree),
    ("treeitem", Role::TreeItem),
    ("treegrid", Role::TreeGrid),
    ("figure", Role::Figure),
    ("code", Role::Code),
    ("blockquote", Role::Blockquote),
    ("emphasis", Role::Emphasis),
    ("strong", Role::Strong),
    ("note", Role::Note),
    ("term", Role::Term),
    ("definition", Role::Definition),
    ("feed", Role::Feed),
    ("math", Role::Math),
    ("application", Role::Application),
];

/// The `role` tokens that take an element out of the tree, leaving its content in its place.
pub(crate) const PRESENTATION: [&str; 2] = ["none", "presentation"];

/// Every `role` value Ruin knows, for diagnostics and the guide.
pub fn role_names() -> impl Iterator<Item = &'static str> {
    crate::dom::markup::ARIA_ROLES.iter().copied()
}

#[cfg(test)]
#[test]
fn markup_knows_every_role() {
    let known: Vec<_> = NAMES.iter().map(|(n, _)| *n).chain(PRESENTATION).collect();
    let mut markup: Vec<_> = role_names().collect();
    let mut ours = known.clone();
    markup.sort_unstable();
    ours.sort_unstable();
    assert_eq!(markup, ours);
    assert!(NAMES.iter().all(|(_, r)| Role::ALL.contains(r)));
}

impl Role {
    /// Every role, in the order they're declared.
    pub const ALL: [Role; 80] = [
        Role::Document,
        Role::Generic,
        Role::StaticText,
        Role::Paragraph,
        Role::Heading,
        Role::Link,
        Role::Button,
        Role::CheckBox,
        Role::Switch,
        Role::RadioButton,
        Role::RadioGroup,
        Role::Slider,
        Role::SpinButton,
        Role::TextInput,
        Role::MultilineTextInput,
        Role::SearchInput,
        Role::PasswordInput,
        Role::EmailInput,
        Role::UrlInput,
        Role::PhoneNumberInput,
        Role::ComboBox,
        Role::ListBox,
        Role::ListBoxOption,
        Role::Image,
        Role::List,
        Role::ListItem,
        Role::Table,
        Role::Row,
        Role::Cell,
        Role::ColumnHeader,
        Role::RowHeader,
        Role::Grid,
        Role::GridCell,
        Role::Dialog,
        Role::AlertDialog,
        Role::Alert,
        Role::Status,
        Role::Log,
        Role::Marquee,
        Role::Timer,
        Role::Tooltip,
        Role::Navigation,
        Role::Main,
        Role::Banner,
        Role::ContentInfo,
        Role::Complementary,
        Role::Region,
        Role::Form,
        Role::Search,
        Role::Article,
        Role::Group,
        Role::Separator,
        Role::ProgressBar,
        Role::Meter,
        Role::Scrollbar,
        Role::Tab,
        Role::TabList,
        Role::TabPanel,
        Role::Menu,
        Role::MenuBar,
        Role::MenuItem,
        Role::MenuItemCheckBox,
        Role::MenuItemRadio,
        Role::Toolbar,
        Role::Tree,
        Role::TreeItem,
        Role::TreeGrid,
        Role::Label,
        Role::Figure,
        Role::Canvas,
        Role::Code,
        Role::Blockquote,
        Role::Emphasis,
        Role::Strong,
        Role::Note,
        Role::Term,
        Role::Definition,
        Role::Feed,
        Role::Math,
        Role::Application,
    ];

    /// The role ARIA's `role` token `name` names (ASCII case ignored), if Ruin knows it.
    pub fn from_aria(name: &str) -> Option<Role> {
        NAMES
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, r)| *r)
    }

    /// ARIA's name for the role, as a `role` attribute writes it: `button`, `checkbox`, `textbox`. Roles ARIA
    /// has no token for are named as the HTML-AAM maps them (`StaticText` is `text`, `Canvas` is `canvas`, the
    /// text fields are `textbox`).
    pub fn name(self) -> &'static str {
        match self {
            Role::StaticText => "text",
            Role::MultilineTextInput
            | Role::PasswordInput
            | Role::EmailInput
            | Role::UrlInput
            | Role::PhoneNumberInput => "textbox",
            Role::Label => "label",
            Role::Canvas => "canvas",
            r => NAMES.iter().find(|(_, n)| *n == r).map_or("generic", |(n, _)| n),
        }
    }

    /// Whether an element with this role is named by its content when nothing else names it (ARIA's "name from
    /// content"): a button by its text, a link, a heading, a tab, an option.
    pub(crate) fn named_by_content(self) -> bool {
        matches!(
            self,
            Role::Button
                | Role::CheckBox
                | Role::Switch
                | Role::RadioButton
                | Role::Link
                | Role::Heading
                | Role::Cell
                | Role::GridCell
                | Role::ColumnHeader
                | Role::RowHeader
                | Role::ListBoxOption
                | Role::MenuItem
                | Role::MenuItemCheckBox
                | Role::MenuItemRadio
                | Role::Tab
                | Role::Tooltip
                | Role::TreeItem
                | Role::Row
                | Role::Label
                | Role::StaticText
                | Role::Code
                | Role::Emphasis
                | Role::Strong
                | Role::Term
                | Role::Definition
                | Role::Generic
                | Role::ListItem
                | Role::Paragraph
                | Role::Blockquote
                | Role::Note
        )
    }

    /// Whether an element with this role stands for its whole content, so what's inside it isn't in the tree
    /// (ARIA's "children presentational"): a button's text is its name, not text beside it.
    pub(crate) fn hides_content(self) -> bool {
        matches!(
            self,
            Role::Button
                | Role::CheckBox
                | Role::Switch
                | Role::RadioButton
                | Role::Slider
                | Role::SpinButton
                | Role::Image
                | Role::Separator
                | Role::ProgressBar
                | Role::Meter
                | Role::Scrollbar
                | Role::Tab
                | Role::MenuItemCheckBox
                | Role::MenuItemRadio
                | Role::ListBoxOption
                | Role::Math
                | Role::TextInput
                | Role::MultilineTextInput
                | Role::SearchInput
                | Role::PasswordInput
                | Role::EmailInput
                | Role::UrlInput
                | Role::PhoneNumberInput
                | Role::Canvas
        )
    }

    /// Whether this is one of the text fields.
    pub fn is_text_input(self) -> bool {
        matches!(
            self,
            Role::TextInput
                | Role::MultilineTextInput
                | Role::SearchInput
                | Role::PasswordInput
                | Role::EmailInput
                | Role::UrlInput
                | Role::PhoneNumberInput
        )
    }

    /// Whether the role is one a user acts on: a control, a link, an item of a widget.
    pub fn is_control(self) -> bool {
        self.is_text_input()
            || matches!(
                self,
                Role::Button
                    | Role::Link
                    | Role::CheckBox
                    | Role::Switch
                    | Role::RadioButton
                    | Role::Slider
                    | Role::SpinButton
                    | Role::ComboBox
                    | Role::ListBox
                    | Role::ListBoxOption
                    | Role::Tab
                    | Role::MenuItem
                    | Role::MenuItemCheckBox
                    | Role::MenuItemRadio
                    | Role::TreeItem
                    | Role::GridCell
                    | Role::Scrollbar
            )
    }

    /// Whether ARIA says an element with this role must have a name: every control, and the landmarks and
    /// containers a screen reader lists by name.
    pub(crate) fn needs_name(self) -> bool {
        (self.is_control() && !matches!(self, Role::GridCell | Role::Scrollbar))
            || matches!(
                self,
                Role::Image | Role::Dialog | Role::AlertDialog | Role::Heading | Role::ProgressBar | Role::Meter
            )
    }
}

/// The role of an element by its tag, with what else of it decides that: `input`'s `type`, whether an `a` has an
/// `href`, whether a `select` shows a list, whether an `img` has an empty `alt`. `None` for an element that's
/// nothing but its content (a `div`, a `span`).
pub(crate) fn native(tag: &str, attr: &dyn Fn(&str) -> Option<String>, list_select: bool) -> Option<Role> {
    Some(match tag {
        "a" if attr("href").is_some() => Role::Link,
        "button" => Role::Button,
        "input" => match attr("type").unwrap_or_default().to_ascii_lowercase().as_str() {
            "checkbox" => Role::CheckBox,
            "radio" => Role::RadioButton,
            "range" => Role::Slider,
            "number" => Role::SpinButton,
            "search" => Role::SearchInput,
            "password" => Role::PasswordInput,
            "email" => Role::EmailInput,
            "url" => Role::UrlInput,
            "tel" => Role::PhoneNumberInput,
            "button" | "submit" | "reset" | "image" => Role::Button,
            "hidden" => return None,
            _ => Role::TextInput,
        },
        "textarea" => Role::MultilineTextInput,
        "code-editor" if cfg!(feature = "code-editor") => Role::MultilineTextInput,
        "select" if list_select => Role::ListBox,
        "select" => Role::ComboBox,
        "option" => Role::ListBoxOption,
        "optgroup" | "fieldset" | "details" => Role::Group,
        "img" if attr("alt").is_some_and(|a| a.is_empty()) => return None,
        "img" | "svg" => Role::Image,
        "canvas" | "scene" | "lottie" => Role::Canvas,
        "p" => Role::Paragraph,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Role::Heading,
        "ul" | "ol" | "menu" => Role::List,
        "li" => Role::ListItem,
        "dl" => Role::List,
        "dt" => Role::Term,
        "dd" => Role::Definition,
        "table" => Role::Table,
        "tr" => Role::Row,
        "td" => Role::Cell,
        "th" => Role::ColumnHeader,
        "nav" => Role::Navigation,
        "main" => Role::Main,
        "header" => Role::Banner,
        "footer" => Role::ContentInfo,
        "aside" => Role::Complementary,
        "article" => Role::Article,
        "form" => Role::Form,
        "figure" => Role::Figure,
        "hr" => Role::Separator,
        "math" => Role::Math,
        "label" => Role::Label,
        "code" | "kbd" | "samp" => Role::Code,
        "blockquote" => Role::Blockquote,
        "em" | "i" => Role::Emphasis,
        "strong" | "b" => Role::Strong,
        "dfn" => Role::Term,
        "dialog" => Role::Dialog,
        "progress" => Role::ProgressBar,
        "meter" => Role::Meter,
        "section" if attr("aria-label").is_some() || attr("aria-labelledby").is_some() => Role::Region,
        _ => return None,
    })
}
