Breaking: an address in a linked sheet is from where that sheet is, as the web has it, not from the page. A page that links
`ui/main.css` and has `url(ui/dot.png)` in it needs `url(dot.png)` there now, and `ruin check` says so where the file isn't found. Sheets beside their page, `<style>` blocks and
`Document::set_stylesheet` are as they were. `Document::load_links_with` and `Document::wanted_stylesheets` also ask for the
sheets that sheets import, so ask again after each until there are none. `StyleSheet` has new fields, `address` and
`imports`.

<!-- upgrade: with linked-addresses -->
