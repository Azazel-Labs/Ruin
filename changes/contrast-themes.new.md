**Pages follow Windows' contrast themes.** Someone who reads everything in a few colors of their own now has every page
in them, buttons, fields and lists too, in Ruin's window, in the engines and on the web. What CSS has for it works:
`@media (forced-colors: active)`, `forced-color-adjust` and the system colors, such as `Highlight` and `GrayText`. See
any page this way with `ruin view --forced-colors`, and let a game set the colors itself with
`Document::set_contrast_theme` or `ruin_document_set_contrast_theme`.
