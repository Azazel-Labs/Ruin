**`ruin upgrade` moves a project to a newer Ruin.** It shows what it would change in your pages, style sheets and code where
something has another name now, and `ruin upgrade --write` changes it. It touches only what it's sure of, and lists the rest
with what to do there. In C it also mends the comparisons with `RUIN_OK` that this release would turn into their opposite.
`ruin check` warns about old names in a page: [moving to a newer Ruin](docs/guide.md#moving-to-a-newer-ruin).
