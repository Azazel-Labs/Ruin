With a `Model` in Rust, or in C, a press in a list with a `data-key` reaches the record that was pressed, even if your program
changed the list before it asked for the page's events. It used to reach whichever record had moved into that row. When the
record that was pressed is gone, the handler isn't called.
