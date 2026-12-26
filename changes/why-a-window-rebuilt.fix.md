In a window, the inspector's Cost tab says why a frame was built again and for which element, as it did in the browser,
and a captured frame says what the renderer did. An engine that draws on another thread can do the same with
`Document::note_render_of` and `InspectorPanel::note_render`.
