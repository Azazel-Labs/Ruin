`Document::set_style` on an element whose `style` attribute has a parenthesis or a string that's never closed sets the
property, instead of adding it again each time without effect.
