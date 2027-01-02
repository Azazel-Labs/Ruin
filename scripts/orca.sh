#!/usr/bin/env bash
# What a real screen reader says of a page: opens it on a screen of its own (Xvfb) with Orca on, presses keys, and prints
# what Orca said after each (or just before the next: it can be behind). It needs no display, speakers or desktop, so it runs
# on a server or in a container. It checks nothing: read what it prints. scripts/orca-check.sh compares it.
#
#   scripts/orca.sh page.html Tab Tab space               in Ruin's window (cargo build -p ruin --features cli,access,window-software)
#   scripts/orca.sh --site site page.html Tab Up Return   in Chrome, drawn by the exported playground in `site`
#   scripts/orca.sh --run "godot --path game" Tab space   in a program of yours, such as an engine's sample
#
# Keys are xdotool's names. In Orca, Up and Down read on from where it is, h goes to the next heading, b to the next
# button, and Return clicks what it's at. Needs, on Ubuntu:
#   apt install orca at-spi2-core dbus-x11 xvfb openbox xdotool speech-dispatcher python3-speechd libxkbcommon-x11-0
# RUIN names the `ruin` command (target/debug/ruin), and CHROME Chrome.
set -euo pipefail

if [ "${1:-}" != --in-session ]; then
  root=$(cd "$(dirname "$0")/.." && pwd)
  site= run= page=
  if [ "${1:-}" = --run ]; then
    run=$2; shift 2
  else
    if [ "${1:-}" = --site ]; then site=$(realpath "$2"); shift 2; fi
    page=$(realpath "$1"); shift
  fi
  work=$(mktemp -d)
  trap 'kill "$screen" 2> "$work/end" || true; sleep 1; rm -rf "$work"' EXIT
  display=:$((90 + RANDOM % 900))
  Xvfb "$display" -screen 0 1200x800x24 > "$work/xvfb.log" 2>&1 &
  screen=$!
  sleep 1
  mkdir -m 700 "$work/run"
  # Settings of its own, so that yours stay as they are, and a sound card that plays into nothing: with none at all, the
  # program Orca speaks through (speech-dispatcher 0.12) waits for ever once it's told to stop, and Orca with it.
  mkdir -p "$work/config/speech-dispatcher"
  cp -r /etc/speech-dispatcher/. "$work/config/speech-dispatcher"
  printf 'AudioOutputMethod "alsa"\nAudioALSADevice "null"\n' >> "$work/config/speech-dispatcher/speechd.conf"
  DISPLAY=$display XDG_RUNTIME_DIR=$work/run XDG_CONFIG_HOME=$work/config \
    WORK=$work SITE=$site RUN=$run PAGE=$page RUIN=${RUIN:-$root/target/debug/ruin} \
    dbus-run-session -- bash "$0" --in-session "$@" 2> "$work/errors.log" || { cat "$work/errors.log" >&2; exit 1; }
  exit
fi
shift

started=()
trap 'kill "${started[@]}" 2> "$WORK/end" || true' EXIT
start() { "$@" > "$WORK/$(basename "$1").log" 2>&1 & started+=($!); }
# Waits until the command after the number of seconds goes well, and says so when it never does: a busy machine takes long.
until_it() {
  local seconds=$1 i
  shift
  for ((i = 0; i < seconds * 4; i++)); do
    if "$@" > "$WORK/wait" 2>&1; then return; fi
    sleep 0.25
  done
  echo "waited $seconds seconds in vain for: $*"
}

start openbox
gsettings set org.gnome.desktop.interface toolkit-accessibility true
gsettings set org.gnome.desktop.a11y.applications screen-reader-enabled true
start /usr/libexec/at-spi-bus-launcher --launch-immediately --a11y=1 --screen-reader=1
sleep 1
# The system's Python has Orca's modules, whichever `python3` is the default.
for python in /usr/bin/python3 /usr/bin/python3.[0-9] /usr/bin/python3.[0-9][0-9]; do
  if "$python" -c "import gi, speechd" 2> "$WORK/python"; then break; fi
done
start "$python" "$(command -v orca)" --replace --debug-file="$WORK/orca.txt"
until_it 60 test -e "$WORK/orca.txt"
sleep 4
if [ ! -e "$WORK/orca.txt" ]; then cat "$WORK/$(basename "$python").log" >&2; exit 1; fi

if [ -n "$RUN" ]; then
  # shellcheck disable=SC2086
  start $RUN
  sleep 8
elif [ -z "$SITE" ]; then
  start "$RUIN" view "$PAGE" --renderer software --size 900x600
  # Keys that come before its window is there, or before Orca speaks, go nowhere.
  until_it 60 xdotool search --onlyvisible --class ruin
  until_it 60 grep -q "SPEECH OUTPUT" "$WORK/orca.txt"
  sleep 5
else
  start python3 -m http.server --bind 127.0.0.1 --directory "$SITE" 8099
  start "${CHROME:-google-chrome}" --no-first-run --force-renderer-accessibility --disable-gpu --disable-features=WebGPU \
    --window-size=1200,760 --user-data-dir="$WORK/profile" --remote-debugging-port=8098 \
    "http://127.0.0.1:8099/?hide-code#library.html"
  node --input-type=module - "$PAGE" <<'JS'
import fs from "node:fs";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let page;
for (let i = 0; !page && i < 100; i++) {
  await sleep(200);
  const tabs = await fetch("http://127.0.0.1:8098/json").then((r) => r.json()).catch(() => []);
  page = tabs.find((t) => t.type === "page" && t.url.includes("8099"));
}
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => (socket.onopen = r));
let next = 0;
const evaluate = (expression) => new Promise((resolve) => {
  const id = ++next;
  socket.addEventListener("message", (e) => {
    const m = JSON.parse(e.data);
    if (m.id === id) resolve(m.result.result?.value);
  });
  socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression } }));
});
while (!await evaluate(`typeof ready !== "undefined" && ready && !!drawn()`)) await sleep(200);
await evaluate(`markup = ${JSON.stringify(fs.readFileSync(process.argv[2], "utf8"))}; syncRuin(); drawn().focus(); 0`);
await sleep(3000);
process.exit(0);
JS
fi

heard=0
said() {
  local all
  all=$(python3 -c '
import re, sys
text = open(sys.argv[1], errors="replace").read()
print("\n".join(" ".join(s.split()) for s in re.findall(r"SPEECH OUTPUT: .(.*?). [{]", text, re.S) if s.strip()))' "$WORK/orca.txt")
  tail -n "+$((heard + 1))" <<< "$all" | sed 's/^/    /'
  heard=$(wc -l <<< "$all")
}
# Waits until Orca has done with what it was told: it writes all it does down, and a busy machine can keep it seconds behind.
until_done() {
  local i size last=-1 quiet=0
  sleep 1
  for ((i = 0; i < 80 && quiet < 8; i++)); do
    size=$(stat -c %s "$WORK/orca.txt")
    if [ "$size" = "$last" ]; then quiet=$((quiet + 1)); else quiet=0; fi
    last=$size
    sleep 0.25
  done
}
echo "opened"; said
for key in "$@"; do
  xdotool key "$key"
  until_done
  echo "$key"; said
done
sleep 4
echo "end"; said
if [ -n "$RUN" ]; then cat "$WORK/$(basename "${RUN%% *}").log"; fi
if ! grep -q "SPEECH OUTPUT" "$WORK/orca.txt"; then
  echo "Orca said nothing. What it and the others wrote:" >&2
  tail -n 40 "$WORK"/*.log "$WORK/orca.txt" >&2
  xdotool search --onlyvisible --name . getwindowname %@ >&2
  exit 1
fi
