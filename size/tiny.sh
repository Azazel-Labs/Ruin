#!/usr/bin/env bash
# Bakes page.html, builds the tiny program for each target, runs those this machine can, and says how big they are.
set -uo pipefail
cd "$(dirname "$0")"
out=${1:-out}
mkdir -p "$out"

# Ruin's layout code, with the three calls no_std has no name for changed.
rm -rf tiny/src/flow
cp -r ../crates/ruin/src/flow tiny/src/flow
sed -i -e 's/(value + 0.5).floor()/floor(value + 0.5)/' -e 's/^\( *\)value\.ceil()/\1-floor(-value)/' \
  -e 's/^\( *\)value\.floor()/\1{ let t = value as i32 as f32; if t > value { t - 1.0 } else { t } }/' \
  tiny/src/flow/util/sys.rs
# And two files that use the prelude's Vec, which no_std doesn't have.
sed -i '0,/^use /s//use alloc::vec::Vec;\nuse /' tiny/src/flow/tree/cache.rs tiny/src/flow/util/pool.rs

bake() {
  cargo run --quiet --manifest-path bake/Cargo.toml -- page.html tiny/src/page.rs "$out/ruin" "$1" || exit 1
}

size() { # name file
  printf '%-52s %8d bytes, %7d xz' "$1" "$(stat -c %s "$2")" "$(xz -9e --stdout "$2" | wc -c)"
  if cp "$2" "$out/packed" && upx -qqq --ultra-brute "$out/packed" 2>/dev/null; then
    printf ', %7d upx' "$(stat -c %s "$out/packed")"
  fi
  echo
}

common="-Cforce-unwind-tables=no -Crelocation-model=static"
lld="-Clinker=rust-lld -Clinker-flavor=ld.lld -Clink-arg=-static -Clink-arg=--build-id=none -Clink-arg=-znoseparate-code -Clink-arg=-zmax-page-size=4096 -Clink-arg=--gc-sections -Clink-arg=-znognustack"
for variant in all used flex-only used-flex-only; do
  opt=z
  features=
  case $variant in *flex-only) features=flex-only ;; esac
  case $variant in used*) bake used ;; *) bake all ;; esac
  for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu thumbv7neon-unknown-linux-gnueabihf \
    thumbv7em-none-eabihf thumbv6m-none-eabi riscv32imc-unknown-none-elf; do
    for how in stable nightly; do
      if [ $variant != all ] && [ $how = stable ]; then continue; fi
      flags="$common $lld -Copt-level=$opt"
      build=()
      if [ $how = nightly ]; then
        flags="$flags -Zunstable-options -Cpanic=immediate-abort"
        build=(-Zbuild-std=core,alloc -Zbuild-std-features=optimize_for_size)
      fi
      name="$target-$how-$variant"
      if ! RUSTFLAGS="$flags" cargo +$how build --manifest-path tiny/Cargo.toml --release --target "$target" --features "$features" \
        --target-dir "tiny/target/$name" "${build[@]}" > "$out/$name.log" 2>&1; then
        echo "$name failed:"
        grep -E -A7 '^error' "$out/$name.log" | head -400
        exit 1
      fi
      bin="tiny/target/$name/$target/release/tiny"
      cp "$bin" "$out/$name.full"
      llvm-strip --strip-all -o "$out/$name" "$bin"
      size "$name" "$out/$name"
      cp "$out/packed" "$out/$name.packed"
      llvm-size "$out/$name.full" | tail -1
      run=
      case $target in
        x86_64*) run= ;;
        aarch64*) run=qemu-aarch64 ;;
        thumbv7neon*) run=qemu-arm ;;
        *) continue ;;
      esac
      if $run "$out/$name" > "$out/$name.ppm"; then
        head -c 230415 "$out/$name.ppm" > "$out/$name.0.ppm"
        tail -c 230415 "$out/$name.ppm" > "$out/$name.1.ppm"
        python3 compare.py "$out/ruin0.ppm" "$out/$name.0.ppm" "$out/$name.0.png"
        python3 compare.py "$out/ruin1.ppm" "$out/$name.1.ppm" "$out/$name.1.png"
        $run "$out/$name.packed" 2>/dev/null | cmp - "$out/$name.ppm" && echo "  packed, it draws the same"
      else
        echo "  it stopped with $?"
      fi
    done
  done
done
for name in thumbv7em-none-eabihf-nightly-all thumbv7em-none-eabihf-nightly-used-flex-only x86_64-unknown-linux-gnu-nightly-all; do
  echo "== $name"
  python3 parts.py "$out/$name.full"
done
