#!/usr/bin/env bash
# Fetches the source of NumWorks' own software, Epsilon 26, and builds its simulator, in target/epsilon or where EPSILON
# says. For Linux. It takes gcc, make, Python, ImageMagick, the headers of FreeType, libjpeg, libpng, X11 and Xext, and
# about ten minutes.
#
# NumWorks keeps all rights to it and lets anyone build it to try an app, so it stays on the computer that built it.
set -euo pipefail
cd "$(dirname "$0")/.."
commit=ea4d93bac83ccdf2ab7bc562e994408f3be11d60
to=${EPSILON:-$PWD/target/epsilon}
if [ "$(cat "$to/commit" 2>/dev/null || true)" != "$commit" ]; then
  mkdir -p "$to"
  curl -sSfL --retry 3 "https://github.com/numworks/epsilon/archive/$commit.tar.gz" | tar xz -C "$to" --strip-components=1
  python3 -m venv "$to/.venv"
  "$to/.venv/bin/pip" install --quiet setuptools lz4 pyelftools pypng pyyaml stringcase
  echo "$commit" > "$to/commit"
fi
PATH="$to/.venv/bin:$PATH" make -C "$to/epsilon" -j"$(nproc)" PLATFORM=linux PYTHON="$to/.venv/bin/python" epsilon.bin
