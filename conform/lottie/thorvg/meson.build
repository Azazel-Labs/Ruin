# The Lottie conformance suite's reference images: each case in ../cases.txt drawn by ThorVG 1.1.4 (the release
# tag that bench/thorvg pins too) with its default options, all the loaders a Lottie file can reach (embedded
# images, fonts) and the CPU engine. It never becomes a Sprig dependency.
project('sprig-thorvg-lottie', 'cpp',
  default_options: ['cpp_std=c++17', 'buildtype=release', 'default_library=static', 'warning_level=1'])
thorvg = dependency('thorvg-1',
  fallback: ['thorvg', 'thorvg_dep'],
  default_options: ['engines=cpu', 'loaders=lottie,ttf,png,jpg,webp', 'tools=', 'bindings=', 'tests=false',
    'threads=false'])
executable('sprig-thorvg-lottie', 'main.cpp', dependencies: [thorvg])
