#!/usr/bin/env bash
# Whether Orca, a real screen reader, still says of scripts/orca/page.html what a person has approved, in Ruin's window
# (scripts/orca/window.txt) and in Chrome (chrome.txt). A line that differs fails it, though it may be for the better.
#
#   scripts/orca-check.sh window          with target/debug/ruin (cargo build -p ruin --features cli,access,window-software)
#   scripts/orca-check.sh chrome site     with the exported playground in `site`
#
# With --bless at the end, what it says now is written down in place of that: read the difference before you commit it, as
# someone who hears nothing else would. Orca 46.1 (Ubuntu 24.04's) said what's there: another may word it differently.
# What it needs is in scripts/orca.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

host=${1:?window or chrome}
shift
case $host in
  window) site=() ;;
  chrome) site=(--site "${1:?the exported playground}"); shift ;;
  *) echo "window or chrome, not $host" >&2; exit 2 ;;
esac
keys=(Tab Tab Left Left Right Tab Up Tab space Tab space Down Return Tab Tab)
# In Chrome Orca also reads on by itself, from where the focus is.
[ "$host" = window ] || keys+=(Up Up Down)

said=$(mktemp)
all=$(mktemp)
trap 'rm -f "$said" "$all"' EXIT
# From the first key on, which Orca says itself, and without which key each line came after: both the start and that depend
# on how fast the machine is.
scripts/orca.sh "${site[@]}" scripts/orca/page.html "${keys[@]}" > "$all" || { cat "$all"; exit 1; }
sed -n 's/^    //p' "$all" | sed -n '/^tab$/,$p' > "$said"
if [ "${1:-}" = --bless ]; then
  cp "$said" "scripts/orca/$host.txt"
else
  if ! diff -u "scripts/orca/$host.txt" "$said"; then
    printf '\nAll it said, after each key:\n'
    cat "$all"
    exit 1
  fi
  echo "Orca says what's approved ($host)"
fi
