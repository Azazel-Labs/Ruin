**Ruin works from Python.** [A page](docs/python.md) shows ordinary values (lists, dicts, dataclasses, objects of your own)
and follows them when they change, calls the functions you mark with `@page.function` and `@page.handler`, and opens in a
window with `page.run()` or draws to an image. The package is built from the repository for now. The crate under it,
`ruin-app`, is a small API for apps that Swift, Kotlin and Ruby can be given too.
