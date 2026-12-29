Breaking: the C library built with `--no-default-features` (`ruin-capi`) leaves out the functions of immediate mode, values in markup, 3D views and your own GPU drawing too. Add `--features api` for all the functions in `ruin.h`, or name the ones you use of `im`, `bind`, `views3d` and `gpu`. A build with the default features is as it was.

<!-- upgrade: none, how the C library is built isn't in the files it reads -->
