A front end of your own can build over a page that something else makes: `Reconciler::at_end(root)`, or in C
`ruin_reconciler_at_end`, puts what it says after what's in the element already. Any number of them can share one element, and
each leaves what the others built alone, so a menu of a component that's deep in the page can be at the end of it.
