//! [`css!`](crate::css!) and [`include_css!`](crate::include_css!), style sheets compiled with the program, and
//! [`style!`](crate::style!), one element's declarations.

/// A style sheet written as CSS, checked and parsed as your program compiles:
/// `css! { .quest { display: flex; gap: 10px } }`. It's a [`&'static CompiledSheet`](ruin::style::CompiledSheet), for
/// [`Document::set_stylesheet`](ruin::Document::set_stylesheet), which reads its rules rather than parse them; and
/// where a `&str` is asked for, it's the sheet's text.
///
/// Write CSS as in a `.css` file, with Rust comments (`//` and `/* */`) between the rules. A property Ruin
/// doesn't know, a value it can't read or a selector it refuses is a compile error on the token it starts at, with
/// the fix when Ruin knows one, where a string would only show up as a diagnostic at run time:
///
/// ```
/// # let mut doc = ruin::Document::new();
/// doc.set_stylesheet("app.css", ruin::css! {
///     // The accent the theme's widgets use.
///     body.ru-root { --ru-accent: #ff8a3d; background: linear-gradient(160deg, #2a1d14, #120d0a) }
///     .gold { color: #ffd166; font-weight: 700 }
///     .quest:hover { background: rgba(255, 255, 255, 0.08); transition: background-color 0.3s }
/// });
/// # assert!(doc.diagnostics().is_empty());
/// ```
///
/// Rust reads the CSS as its own tokens first, which costs two things: strings take double quotes (`"Inter"`,
/// not `'Inter'`), and a color whose digits Rust reads as a broken number (a digit, then an `e` and a letter, as
/// in `#3ecf8e`) is written as a string after its `#`, with a space, which Rust 2024 asks for:
/// `# "3ecf8e"`. A sheet in a file, for [`include_css!`](crate::include_css!), has neither.
///
/// ```
/// let sheet: &str = ruin::css! { .a { color: # "3ecf8e"; margin: 0 auto } };
/// assert_eq!(sheet, ".a { color: #3ecf8e; margin: 0 auto }");
/// // A constant has its type written out.
/// const SHEET: &ruin::style::CompiledSheet = ruin::css! { .a { margin: 0 } };
/// const TEXT: &str = SHEET.text();
/// ```
///
/// ```compile_fail
/// // error: unknown property `colour`
/// let sheet: &str = ruin::css! { .a { colour: red } };
/// ```
#[macro_export]
macro_rules! css {
    ($($sheet:tt)*) => {
        $crate::__css! { $crate; $($sheet)* }
    };
}

/// [`css!`](crate::css!) of a file, or of several, one after another: `include_css!("app.css")`. Paths are from the
/// file it's written in, as [`include_str!`]'s are, and the program is built again when a file changes.
///
/// ```ignore
/// doc.set_stylesheet("app.css", ruin::include_css!("app.css"));
/// ```
///
/// What Ruin doesn't read in the file is a compile error, which says where in the file it is. The program doesn't
/// need the file once it's compiled, so it doesn't follow it live: a page that links to its sheet does.
#[macro_export]
macro_rules! include_css {
    ($($path:literal),+ $(,)?) => {
        $crate::__include_css! { $crate; $($path),+ }
    };
}

/// Declarations for one element, checked and parsed as your program compiles, for
/// [`Document::set_style`](ruin::Document::set_style): `style! { width: 40px; color: red }`. It's what a `style`
/// attribute says, written as [`css!`](crate::css!) writes a sheet, and it's a
/// [`&'static CompiledStyle`](ruin::style::CompiledStyle): any number of elements share its declarations.
///
/// ```
/// let mut doc = ruin::Document::from_html("app", "<p id=note>Saved</p>");
/// let note = doc.element_by_id("note").unwrap();
/// doc.set_style(note, ruin::style! { color: #ffd166; padding: 0 1.5 em; opacity: 0.8 });
/// ```
///
/// A value of the program's goes in braces, whole or in part, and is written as its [`Display`](std::fmt::Display)
/// writes it. The style is then an [`InlineStyle`](ruin::style::InlineStyle), made each time this runs: the rest is still
/// compiled, and setting one that says what the last did does nothing.
///
/// ```
/// # let mut doc = ruin::Document::from_html("app", "<div id=bar></div>");
/// # let bar = doc.element_by_id("bar").unwrap();
/// let (health, color) = (62.5, "#3fcf8e");
/// doc.set_style(bar, ruin::style! { height: 4px; width: {health}%; background: linear-gradient(90deg, {color}, white) });
/// ```
///
/// ```compile_fail
/// let style = ruin::style! { colour: red }; // error: unknown property `colour`
/// ```
///
/// ```compile_fail
/// let w = 40;
/// let style = ruin::style! { widht: {w}px }; // error: unknown property `widht`
/// ```
///
/// What a value turns out to be is checked as the program runs: one that the property doesn't take leaves that
/// declaration out, with a diagnostic from the document.
#[macro_export]
macro_rules! style {
    ($($declarations:tt)*) => {
        $crate::__style! { $crate; $($declarations)* }
    };
}
