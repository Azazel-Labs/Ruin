**Screen readers through the C API.** An engine can give its platform's screen reader Ruin's page:
`ruin_document_access_update` says which nodes changed since the last frame, `ruin_document_access_nodes` has each
one's role, name, value, states and place, its row and column in a table too, `ruin_document_access_announcements` has what
the live regions say, `ruin_document_access_controls` says which nodes change which others, and
`ruin_document_access_action` does what the reader asks. The C# and Lua bindings have them too.
