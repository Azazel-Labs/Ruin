Share named templates across pages with `<link rel="components" href="cards.html">`.
`Document::open`, `PageFiles` and `ruin::page!` load them. Hosts can supply the file before binding with
`Document::load_components` or the C file kind `RUIN_FILE_COMPONENTS`.
