**One page becomes another with a view transition.** Call `Document::start_view_transition`, change the page, and the page
as it was fades into what it is, while each element with a `view-transition-name` travels to where the one with that name
is now: a card's picture grows into its screen's. `::view-transition-group()` and the rest style it, as in a browser. The page
takes input as what it has become from the first frame.
