#!/usr/bin/env bash
# Builds the C examples against a static library of Ruin's C API and runs each, with gcc and clang, as C99 and C23:
#
#     scripts/c-examples.sh target/release/libruin_capi.a OUT
#
# OUT gets the programs, and the frames main.c draws (frames-gcc and frames-clang). CI runs it for the library as it
# comes and for the lean one, built with `api` alone (docs/guide.md, "Embedding from C").
set -euo pipefail

lib="$1"
out="$2"
cd "$(dirname "$0")/.."
strict=(-Wall -Wextra -Werror -pedantic)

for cc in gcc clang; do
  frames="$out/frames-$cc"
  mkdir -p "$frames"
  for standard in c99 c23; do
    # Older compilers spell their C23 mode c2x.
    flag="-std=$standard"
    if ! echo 'int main(void) { return 0; }' | "$cc" "$flag" -x c -fsyntax-only - 2>/dev/null; then
      test "$standard" = c23
      flag=-std=c2x
    fi
    # main.c comes before world.c, which reads the frames folder that it's given too.
    for example in first strings main immediate effects localization binding classes jobs frames layouts looks world; do
      echo "-- $example.c, $cc $flag"
      "$cc" "$flag" -O2 "${strict[@]}" "examples/c/$example.c" -Icrates/ruin-capi/include \
        "$lib" -lpthread -ldl -lm -o "$out/ruin-$example-$cc"
      case "$example" in
        main | world) "$out/ruin-$example-$cc" "$frames" ;;
        binding) "$out/ruin-$example-$cc" examples/binding/shop.html ;;
        *) "$out/ruin-$example-$cc" ;;
      esac
    done
  done
done

# And each as C++, but main.c, which is C alone. strings.cpp, menu.cpp, by_name.cpp and element.cpp are C++ alone, and run too.
for example in first strings immediate effects localization binding classes jobs frames layouts looks world; do
  g++ -x c++ -std=c++11 "${strict[@]}" -fsyntax-only "examples/c/$example.c" -Icrates/ruin-capi/include
done
for cxx in g++ clang++; do
  for standard in c++11 c++17; do
    echo "-- strings.cpp, $cxx -std=$standard"
    "$cxx" "-std=$standard" -O2 "${strict[@]}" examples/c/strings.cpp -Icrates/ruin-capi/include \
      "$lib" -lpthread -ldl -lm -o "$out/ruin-strings-$cxx"
    "$out/ruin-strings-$cxx"
  done
  echo "-- menu.cpp, $cxx"
  "$cxx" -std=c++11 -O2 "${strict[@]}" examples/c/menu.cpp -Icrates/ruin-capi/include \
    "$lib" -lpthread -ldl -lm -o "$out/ruin-menu-$cxx"
  "$out/ruin-menu-$cxx"
  echo "-- by_name.cpp, $cxx"
  "$cxx" -std=c++17 -O2 "${strict[@]}" examples/c/by_name.cpp -Icrates/ruin-capi/include \
    "$lib" -lpthread -ldl -lm -o "$out/ruin-by-name-$cxx"
  "$out/ruin-by-name-$cxx"
  # Unreal and many a game compile without exceptions and RTTI.
  for standard in c++17 c++20; do
    echo "-- element.cpp, $cxx -std=$standard"
    "$cxx" "-std=$standard" -O2 -fno-exceptions -fno-rtti "${strict[@]}" examples/c/element.cpp -Icrates/ruin-capi/include \
      "$lib" -lpthread -ldl -lm -o "$out/ruin-element-$cxx"
    "$out/ruin-element-$cxx"
  done
done
