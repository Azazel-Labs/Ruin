`Document::lay_out_now` lays out what changed since the last update, so that code can add something and ask at once how big it
is, or scroll to it, in the same frame. The next update still tells of everything that changed. `Document::set_viewport` says
how big the page will be, for code that measures before the first update, and the window calls it for you.
