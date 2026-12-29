**Find, highlight and link to text on the page.** `Document::find_text` finds what a page says, and
`Document::set_highlight` draws it as the page's `::highlight(found) { background-color: gold }` has it: a search, code in
many colors or a log need no element for each piece, and nothing is laid out again.

- `Document::set_text_marks` marks what a spelling or grammar checker found, which `::spelling-error` and
  `::grammar-error` style: a wavy line unless the page says otherwise.
- `Document::follow_fragment` goes where a link leads, to the element it names or the text it quotes
  (`#:~:text=quick,fox`), which `::target-text` styles. The browser component does so too.
- `::selection` takes `text-decoration` and `text-shadow` besides its colors.
- `Document::text_rects`, `range_text` and `scroll_text_into_view` say where a range of text is and what it says, and
  scroll to it.
- C and C++ have all of these: `ruin_document_find_text`, `ruin_document_set_highlight`, `ruin_document_follow_fragment` and
  the rest.
