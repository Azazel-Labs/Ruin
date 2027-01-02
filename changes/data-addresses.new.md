**A page can hold its files itself, in `data:` addresses:** `url("data:image/svg+xml,...")` and `data:image/png;base64,...` work for pictures,
style sheets, fonts and Lottie animations, in every engine and from C. Ruin reads them without asking the app for a file.
Only the browser component did before. An app that loads what `wanted_images` names by itself reads them with
`ruin::document::data_address`.
