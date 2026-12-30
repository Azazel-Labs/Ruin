The parts of form controls have the standard's names: `::checkmark`, `::picker-icon` and `::picker(select)`, as in Chrome and
Safari, and `::-ruin-slider-track`, `::-ruin-slider-fill` and `::-ruin-slider-thumb`, which are only proposed for CSS and so
have a prefix. A switch's knob is its `::-ruin-slider-thumb`. A state and `::before` or `::after` may follow one:
`select::picker(select):hover`, `select::picker-icon::before`. The elements' own names, such as `ruin-check`, still work in this
release and go in the next breaking one: `ruin check` points them out and `ruin upgrade` changes them.

<!-- upgrade: css part ruin-check of checkbox is checkmark -->
<!-- upgrade: css part ruin-check of switch is -ruin-slider-thumb -->
<!-- upgrade: css part ruin-track of range is -ruin-slider-track -->
<!-- upgrade: css part ruin-fill of range is -ruin-slider-fill -->
<!-- upgrade: css part ruin-thumb of range is -ruin-slider-thumb -->
<!-- upgrade: css part ruin-arrow of select is picker-icon -->
<!-- upgrade: css part ruin-picker of select is picker(select) -->
