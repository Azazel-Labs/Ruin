# ThorVG's own build is Meson, so its comparison is a Meson project too. ThorVG 1.1.4 comes from its release tag
# (subprojects/thorvg.wrap) with its default options, but for the loaders the scenes use: Lottie and TrueType.
project('ruin-thorvg', 'cpp',
  default_options: ['cpp_std=c++17', 'buildtype=release', 'default_library=static', 'warning_level=1'])
thorvg = dependency('thorvg-1',
  fallback: ['thorvg', 'thorvg_dep'],
  default_options: ['engines=cpu', 'loaders=lottie,ttf', 'tools=', 'bindings=', 'tests=false'])
executable('ruin-thorvg', 'main.cpp', dependencies: [thorvg, dependency('threads')])
# The same engine on drawing alone, from the scenes ruin-bench --drawing writes.
executable('ruin-thorvg-drawing', 'drawing.cpp', dependencies: [thorvg, dependency('threads')])
