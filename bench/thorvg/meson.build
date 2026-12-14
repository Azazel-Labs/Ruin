# ThorVG's own build is Meson, so its comparison is a Meson project too. ThorVG 1.1.4 comes from its release tag
# (subprojects/thorvg.wrap) with its default options, but for the loaders the scenes use: Lottie and TrueType.
project('sprig-thorvg', 'cpp',
  default_options: ['cpp_std=c++17', 'buildtype=release', 'default_library=static', 'warning_level=1'])
thorvg = dependency('thorvg-1',
  fallback: ['thorvg', 'thorvg_dep'],
  default_options: ['engines=cpu', 'loaders=lottie,ttf', 'tools=', 'bindings=', 'tests=false'])
executable('sprig-thorvg', 'main.cpp', dependencies: [thorvg, dependency('threads')])
