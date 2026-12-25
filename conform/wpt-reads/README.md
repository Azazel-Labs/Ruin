# Tests that read styles

Many web-platform-tests ask for an element's computed style with JavaScript, which `ruin-conform --wpt` can't run. This
runs them in a browser instead, and records each value a test reads with the page as it was then. Ruin's cascade then
styles those same pages, and the values are compared:

```sh
git clone --filter=blob:none https://github.com/web-platform-tests/wpt   # at the revision in crates/ruin-conform
node conform/wpt-reads/record.js wpt reads.dat css/css-mixins/functions/function-layer.html
RUIN_WPT_READS=$PWD/reads.dat cargo test -p ruin-css recorded_reads -- --ignored --nocapture
```

The test file's path is from the root of the checkout, and `playwright` needs a Chromium. The recording isn't kept in the
repository.

- A test that the browser itself fails counts as failing here, since what it read isn't what the test wants. The
  exception is css-mixins' `--actual` and `--expected`, which are compared with each other.
- Tests that read no style, such as those of parsing and CSSOM, aren't counted, and one that reads only properties Ruin
  doesn't have says so.
- It's the cascade alone: there's no layout, `<link>`, `@import` or animation. A size container is taken to be as
  big as its style says, or 784px wide.
- An `auto` size, which a browser says in pixels, is taken to be that of an empty block in the body.
- `random()`'s numbers are each browser's own. Only what comes to one number (`random(100, 10)`, `fixed 0.5`) can pass.
