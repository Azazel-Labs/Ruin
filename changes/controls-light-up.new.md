**Ruin on Apple Vision Pro.** An iPad app made with Ruin opens there as it is, and the control the user looks at lights
up, though visionOS never tells an app which that is: the window tells the system where the page's controls are. An
iPad's pointer lights them up the same way. It has run in Apple's simulator, but not on a real Vision Pro yet.

`Document::tap_areas` is where the page's controls are and how round their corners are, for an app that shows a page in
a view of its own.
