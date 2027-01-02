Adding or removing inputs and slots through `ComponentLibrary` keeps unaffected controls, their focus
and typed text. A slot can switch between its own fallback and the caller's content without replacing
its siblings or losing the events declared in the fallback.
