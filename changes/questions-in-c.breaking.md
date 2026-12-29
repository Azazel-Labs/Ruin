Breaking: in C, `ruin_document_checked`, `ruin_document_is_valid`, `ruin_document_option_selected`,
`ruin_document_is_open` and `ruin_document_indeterminate` answer with a `bool`. They returned -1 for an element they
don't fit, which `if (ruin_document_checked(doc, node))` took for a yes. That's `false` now, and `ruin_last_error` says
why. **Take out a comparison with -1:** C still compiles it, and it's never true now.

<!-- upgrade: with c-answers -->
