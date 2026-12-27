# Pinned quotation data

`cldr-quotes-48.json` is a flattened delimiter snapshot from Unicode CLDR **48.0.0**, package
[`cldr-misc-full`](https://registry.npmjs.org/cldr-misc-full/-/cldr-misc-full-48.0.0.tgz).
The original archive SHA-256 is
`c72d7aef0022206f0c65bbad9fb3d5524078c89066febb397d94cca9e2983176`.
The snapshot SHA-256 is
`5617567141f6889aff487858812e6c211d2d23d5adac11333be69aafa4a2848c`.

For each `main/*/delimiters.json` in the archive, the lowercase locale key maps to
`quotationStart`, `quotationEnd`, `alternateQuotationStart`, `alternateQuotationEnd`, in that order.
The snapshot has 766 locales and 26 unique systems. It is UTF-8 JSON with sorted keys, two-space
indentation, unescaped Unicode and a trailing newline. The package's original Unicode License V3 is
preserved in [UNICODE-LICENSE.txt](../../crates/ruin-css/src/style/quotes/UNICODE-LICENSE.txt) and covers the snapshot and generated tables.

Run `python scripts/update-quotes.py` to regenerate the compact Rust tables offline, or append `--check`
to validate the pinned checksum and generated output. CI runs the check. To update CLDR, select a release,
verify its archive, extract the same fields and license, update the snapshot and checksum in the generator,
regenerate, and review language changes alongside quotation tests and documentation. No npm package executes
and no runtime dependency is added.
