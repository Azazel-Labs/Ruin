Breaking: `Recording`'s field `frames` is private now, as a recording has more than its reports. Read them with
`Recording::frames()`, and make a recording of reports alone with `Recording::new(reports)`. Files have a new version: an
older Ruin can't open a recording this one saves, and this one still opens the old files.

<!-- upgrade: none, a compiler finds it -->
