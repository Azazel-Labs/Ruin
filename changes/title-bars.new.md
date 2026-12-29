**A page can draw its own title bar.** `window-drag: move` in its CSS is what the window is dragged by, as in Chrome: a
double click there maximizes it, and a right click opens the system's menu on Windows and Wayland. `app-region: drag`, the
older name that Electron apps use, works too.

- `AppFrame::is_maximized` says whether the window is maximized, for a maximize button's icon.
- `Document::window_drag_at`, and `ruin_document_window_drag_at` in C, say whether a press at a point moves the window, for
  a host with a window of its own.
