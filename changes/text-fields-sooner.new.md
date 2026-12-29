**Text that's zoomed or turned stays sharp from 20 pixels up**, where only text of 48 and up was drawn from distance fields
(MSDF). That goes for the whole of an animation: a label that grows is sharp from its first frame. Still text looks and costs
the same as before. An app can choose from what sizes, and how fine the fields are: `Document::set_text_fields`,
`ruin_document_set_text_fields` in C and C#, `set_text_fields` in Godot and `SetTextFields` in Unreal.
