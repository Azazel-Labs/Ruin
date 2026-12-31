A mistake in a style sheet costs what CSS says it does, no more and no less. A `}` or `;` left over between two rules is
an error, and the rule after it is ignored, as in browsers (Ruin read that rule before). A `}` in parentheses or square
brackets no longer ends the rule it's in, what's still open where a sheet or a `style` attribute ends is closed there
(with an error), and `<!--` and `-->` between rules are skipped.
