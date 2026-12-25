**Screen readers through the C API.** An engine can give its platform's screen reader Ruin's page:
`ruin_document_access_update` says which nodes changed since the last frame, `ruin_document_access_nodes` has each
one's role, name, value, states and place, `ruin_document_access_announcements` what the live regions say, and
`ruin_document_access_action` does what the reader asks, and `ruin_document_access_controls` says which nodes change which
others. The C# and Lua bindings have them too.
