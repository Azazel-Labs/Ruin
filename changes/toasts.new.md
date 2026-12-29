**Toasts**: short messages in the page's corner that go away by themselves. The app keeps a `Toasts`, adds to it from
anywhere with `toasts.show("Saved")`, and draws it with `ui.toasts(..)` in immediate mode, in `ruin::widgets` and in
`ui!`. A toast can have a level, a time of its own, or stay until it's closed; the time stops while the pointer is over
them or the focus is in them, and screen readers say each one.
