# CSS compatibility inventory

The [online report](https://azazel-labs.github.io/Ruin/conform/#compatibility)
lists missing features as well as implemented subsets. The results of the standards'
own tests (web-platform-tests) and of the layout pages, on the same page, are separate:
neither measures CSS coverage.

## Scope and sources

`catalog.json` preserves **every entry** from W3C Webref CSS **8.8.3**: 843 properties,
162 selectors, 55 at-rules, 172 functions and 531 grammar definitions, plus all 106
descriptors extracted from at-rules. Duplicate function names with different
contexts are intentionally separate. All definition and extension URLs and
grammars are retained. No npm package is installed or needed to build the report.

This is a pinned inventory, not a claim that it covers every future CSS proposal.
It includes editor drafts and legacy aliases as well as published specifications.
CSS has independent module levels; “CSS3” is not one exhaustive checklist. See
[CSS Snapshot 2025](https://www.w3.org/TR/css-2025/) for the W3C's module-based
scope, and each entry's linked definition for its specification and maturity.
Webref itself can have extraction gaps. Basic selectors, units, custom properties,
CSS-wide keywords and declaration priority are supplemented by the local audit.

The data package is pinned by its registry SHA-1, recorded in `catalog.json` and
`scripts/update-css-catalog.py`. Its [MIT license](LICENSE.webref) is retained.
Upstream: [W3C Webref](https://github.com/w3c/webref), package
[`@webref/css@8.8.3`](https://www.npmjs.com/package/@webref/css/v/8.8.3).

## Browser availability

Whether browsers ship a feature comes from [web-features](https://github.com/web-platform-dx/web-features)
**3.50.0**, the W3C WebDX group's Baseline data: `baseline.json` gives each catalog entry that a
browser-compat-data key names its Baseline (**widely available**: in every major browser for 30 months;
**newly available**: in every one; **limited**: not yet in all of them) and the first version of Chrome, Edge,
Firefox and Safari with it. Media features, which Webref lists as `@media` descriptors, take their key's status.
Entries no key names have no browser data; that says nothing about them either way. A feature ships in **most**
browsers when at least three of the four have it (Chromium and one other engine), or it's Baseline, and in at least
**half** of them when two do (almost always Chrome and Edge, which alone are most of the browsers in use). The
report's “Gaps browsers all ship”, “Gaps most browsers ship” and “Gaps half the browsers ship” buttons list the
missing, planned, excluded and differing entries every major browser, most of them, or half of them has: what to
support next, in that order.

Vendor-prefixed spellings (`-webkit-`, `-moz-`, `-ms-` and the like) stay in the inventory, but coverage, the gap
buttons and the backlog leave them out: Ruin isn't any of those engines, and the standard spelling of almost
every one is its own entry. `scripts/update-css-baseline.py` pins the package by its registry SHA-1 and regenerates the file;
its [Apache-2.0 license](LICENSE.web-features) is retained.

## Status and evidence

- **Implemented subset:** recognized by Ruin; only the listed syntax and behavior
  are claimed. This is not a full browser-conformance pass. The specification's
  grammar is available beside the accepted grammar, including values not supported.
- **Missing:** no implementation in the audited scope.
- **Planned:** recognized as future work, not usable now. Property milestones and
  exclusions come directly from `ruin::style::props::lookup`, including prefix rules.
- **Deliberately unsupported:** rejected with the implementation's reason or alternative.
- **Behavior differs:** accepted syntax whose semantics differ from the browser.
- **Ruin addition:** syntax outside this standards inventory, explained separately.
- **Grammar reference:** a value/type production. It is not independently rated as
  supported or missing; support depends on the property/function using it.

`spec_json()` supplies current accepted property syntax and pseudo-classes.
`audit.json` supplies other feature statuses, known gaps, additions and differences,
with repository evidence paths. Function audits may restrict the specification
module: grid's `repeat()` does not imply support for gap-decoration's `repeat()`.
Descriptor status is independent of property status (`@font-face`'s `font-family`
does not work just because the `font-family` property works).

The audit is an implementation review, not a complete WPT run. Differences and
accepted grammars can themselves need corrections as the implementation changes.
The report makes that distinction explicit rather than presenting an overall CSS
conformance percentage. Source links target `main`; generated `results.json` keeps
the exact catalog, audit, property statuses and library version used for that report.

## Updating and checking

When support changes, update the property registry and any affected audit entries,
then regenerate the [CSS backlog](../../docs/css-backlog.md) from a fresh report
(`node conform/compatibility/backlog.js`): every feature not yet supported, by module, what
every browser ships first, then what most of them ship, then half. `report.test.cjs` fails when it's out of date.
Unknown standard properties must stay in the inventory. Document new nonstandard
properties in `audit.json`; a Rust test rejects unexplained additions. Each addition
has a `proposal`: the closest one for CSS, a link to it, how far along it is and how
Ruin's differs, or `null` when a search found none. `view.test.cjs` asks for it. Before
adding something, look for a proposal: what browsers ship gets the standard name alone,
and what's only proposed gets the proposal's name with `-ruin-` in front. Keep test
coverage for real value behavior in the style/document crates.

To refresh the upstream data, review the new package/version/checksum and update
the pin in `scripts/update-css-catalog.py`, then run:

```sh
python scripts/update-css-catalog.py
cargo test -p ruin-conform --locked
node --test conform/compatibility/view.test.cjs
cargo run --release --locked -p ruin-conform -- --report target/conform
node --test conform/compatibility/report.test.cjs
```

`--archive path/to/css-8.8.3.tgz` regenerates offline; `--check` compares byte-for-byte
without writing. Update count assertions after reviewing an upstream change, not
to conceal dropped entries. Rendering needs no network (except optional fonts).
The Pages workflow builds this same report at `/conform/` on publication.
