The feature `threads` brings in rayon's pool alone (`rayon-core`), not all of rayon: two crates fewer to build. It's the same global pool as before, shared with an app that uses rayon.
