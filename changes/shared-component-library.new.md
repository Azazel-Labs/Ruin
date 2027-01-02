Front ends can reuse HTML templates with typed inputs, slots and events through `ruin::bind::ComponentLibrary`.
The Rune example uses it for the trip meter. `Model::bind` and `ruin_model_bind` can also bind a single
component in place. Looking up an ID now skips the contents of template definitions.
