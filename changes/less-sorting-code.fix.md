The code that sorts short lists is in the program once, rather than once for each kind of list. On x86-64 Linux,
`cargo library` keeps one copy of functions that came out the same.
