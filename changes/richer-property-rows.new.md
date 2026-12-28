**Property rows in `ruin::widgets` and `ui!` do what immediate mode's do.** A row can have a tip, be turned off or say
that several objects differ (`Prop::new("Speed").tip("..").enabled(..)`, or `prop("Speed", tip = "..")` in `ui!`).
`prop_many` edits the same property of several objects, and `prop_list` and `prop_list_nodes` a list, whose items are
added, removed, duplicated and dragged to another place.
