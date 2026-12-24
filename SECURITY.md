# Security

**Please don't open a public issue for a security problem.**
[Report it privately](https://github.com/Azazel-Labs/Ruin/security/advisories/new) on GitHub instead: only you and
Ruin's maintainers see the report, and a fix can be worked on there before anything is public. Say which version you
used and how to make it happen; a page, file or program that shows it is best.

## What counts

Ruin draws pages, fonts, images and animations that may come from someone else, and it's built into other people's
programs. So these are security problems:

- Anything that lets one of those files run code, or read or write memory or files it shouldn't.
- The C API (`ruin-capi`) corrupting memory when it's called as `ruin.h` says to.
- `ruin playground` giving out files, or answering another machine. It's meant to serve its own pages to this one only.
- The browser component's web fetcher accepting a connection it shouldn't.
- A known hole in one of Ruin's dependencies that a program can reach through Ruin.

A page or file that only makes Ruin panic, hang or draw wrong is an ordinary bug: please
[report it in the open](https://github.com/Azazel-Labs/Ruin/issues/new?template=bug.yml).

## Which versions get fixes

The newest release. Ruin is still 0.x and releases most nights, so a fix goes out in the next version rather than into
older ones. CI checks every dependency against the [RustSec advisories](https://rustsec.org) on each push.
