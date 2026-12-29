**A page fits its window at once when the app maximizes it, on Windows with everything on one thread.** With
`threads: false`, the page kept its old size until the next event, and missed a click that came first.
