**Style sheets can import others.** `@import "theme.css" layer(theme) supports(display: grid) (width > 600px);` works in a
sheet, a `<style>` and a sheet a host sets, and in turn in what it imports. `Document::open`, `PageFiles`, the browser
component and the C API's `ruin_document_wanted_file` read imported sheets with the page's own.
