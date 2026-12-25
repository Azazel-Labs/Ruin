**An element takes declarations as a value.** `doc.set_style(bar, style! { height: 4px; width: {health}% })` sets what a
`style` attribute would, with your program's values in braces: the property is checked as it compiles, the rest is
compiled, and setting the same again does nothing. Any number of elements, in any document, share one.
