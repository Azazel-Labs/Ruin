#!/usr/bin/env bash
# Builds programs that use Ruin as it is, a few ways, and says how big they are: `probes.sh target`.
set -uo pipefail
cd "$(dirname "$0")"
target=$1
exe=
case $target in *windows*) exe=.exe ;; esac
out=out
mkdir -p $out

build() { # name toolchain profile flags cargo-args...
  local name=$1 toolchain=$2 profile=$3 flags=$4
  shift 4
  if ! RUSTFLAGS="$flags -Csymbol-mangling-version=v0" cargo "+$toolchain" build --manifest-path probes/Cargo.toml \
    --profile "$profile" --target "$target" "$@" > "$out/$name.log" 2>&1; then
    echo "$name failed:"
    grep -E -A12 '^error' "$out/$name.log" | head -60
    return
  fi
  for bin in hello still app; do
    local built=probes/target/$target/$profile/$bin$exe
    cp "$built" "$out/$name-$bin.full$exe"
    llvm-strip --strip-all -o "$out/$name-$bin$exe" "$built"
    printf '%-24s %-6s %9d bytes, %8d xz\n' "$name" "$bin" "$(stat -c %s "$out/$name-$bin$exe")" \
      "$(xz -9e --stdout "$out/$name-$bin$exe" | wc -c)"
  done
}

std=(-Zbuild-std=std,panic_abort -Zbuild-std-features=optimize_for_size)
abort="-Zunstable-options -Cpanic=immediate-abort -Cforce-unwind-tables=no"
build release stable release ""
build small stable small ""
build smallest nightly small "$abort" "${std[@]}"
# The built-in fonts in place of a 10 KB subset: what they cost.
cp ../crates/ruin/fonts/InterSubset.ttf ../crates/ruin/fonts/InterVariable.ttf
cp ../crates/ruin/fonts/InterSubset.ttf ../crates/ruin/fonts/InterVariable-Italic.ttf
build smallest-no-fonts nightly small "$abort" "${std[@]}"
if [ -z "$exe" ]; then
  echo "== app, smallest, no fonts"
  python3 parts.py $out/smallest-no-fonts-app.full
fi
git checkout -q ../crates/ruin/fonts
