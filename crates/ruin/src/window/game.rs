//! A window for a page and the struct that is its values and handlers.

use std::path::Path;

use crate::bind::{Game, PageOf};
use crate::document::Later;
use crate::window::{AppFrame, Options, open_page, run_page};

/// Opens the page in the file `page` in a window, with `game` as what it shows and calls, by name (see
/// [`PageOf`]), and runs until it's closed. `frame` is called each frame, after what the player did went to `game` and
/// before the page is given what changed. Saving the page, or a style sheet it links to, shows at once, and `game` stays
/// as it is.
///
/// ```no_run
/// use std::path::Path;
///
/// use ruin::bind::{Bind, calls};
/// use ruin::window::{Options, run_game};
///
/// #[derive(Bind)]
/// struct Shop {
///     gold: i32, // {{gold}}
/// }
///
/// #[calls]
/// impl Shop {
///     fn buy(&mut self, price: i32) { // on:activated="{{buy(5)}}"
///         self.gold -= price;
///     }
/// }
///
/// fn main() -> Result<(), String> {
///     run_game(Path::new("shop.html"), Options::default(), Shop { gold: 25 }, |_shop, _frame| {})
/// }
/// ```
///
/// A picture or Lottie file that the page names by a value, as in `src="{{item.icon}}"`, is read once it has one,
/// from the page's folder or one in it.
///
/// What's wrong between the two, such as a name in the page that `game` doesn't have, is printed. For a page that isn't a
/// file, or a page to change by hand too, use [`run_app`](crate::window::run_app) with a [`PageOf`] of your own.
pub fn run_game<T: Game + Send>(
    page: &Path,
    options: Options,
    mut game: T,
    mut frame: impl FnMut(&mut T, &mut AppFrame<'_>) + Send + 'static,
) -> Result<(), String> {
    let mut page = open_page(page, options)?;
    page.set_make(Some(Box::new(move |doc, _| {
        let mut files = Later::new(doc);
        let mut bound = PageOf::new(doc, &game);
        Box::new(move |doc, now| {
            if now.page_reloaded() {
                files = Later::new(doc);
                bound = PageOf::new(doc, &game);
            }
            bound.take_events(doc, &mut game);
            frame(&mut game, now);
            bound.flush(doc, &game);
            for problem in bound.take_problems() {
                eprintln!("{problem}");
            }
            let wrong = files.load(doc);
            if !wrong.is_empty() {
                eprint!("{}", doc.render_diagnostics(&wrong));
            }
        })
    })));
    run_page(page)
}
