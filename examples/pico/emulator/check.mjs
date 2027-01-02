#!/usr/bin/env node
// Runs the program in an emulator of the Pico, presses the buttons as tests/steps.txt says, and compares each pixel of the
// display with the pictures `cargo test` drew.
//
// First `cargo test`, `cargo build --release` in board/, and `npm ci` here. It opens no window, and needs no account.
//
// `--film` compares nothing, and presses them for the README's animation: its screens go in target/film, 20 a second,
// for scripts/webp-anim.py. While the tea steeps, most of the time is left out.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { Pack, shares } from "./pack.mjs";

/** The most of the chip's program that Ruin may be, so that most of 64 KB is left for an app and what it's connected to. */
const RUIN_BYTES = 30 * 1024;

const at = (path) => new URL(`../${path}`, import.meta.url);
const program = process.env.TEA_TIMER ?? at("target/thumbv6m-none-eabi/release/board");
const pack = new Pack(program);
pack.until("frame 1:", 2000);

function film() {
  const folder = at("target/film/");
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  let frames = 0;
  const show = (count, ms = 50) => {
    for (; count > 0; count--) {
      writeFileSync(new URL(`${String(frames++).padStart(4, "0")}.ppm`, folder), pack.picture());
      pack.run(ms);
    }
  };
  const press = (key, after) => {
    pack.press(key);
    show(4);
    pack.release(key);
    show(after);
  };
  // To the next one and on to the third, then back.
  show(24);
  press("b", 12);
  press("b", 14);
  press("a", 16);
  press("x", 50);
  // Three seconds a frame, and a little, so that the steam still rises.
  show(28, 3300);
  show(16);
  press("b", 60);
  show(24, 3300);
  // The last few seconds as they are.
  while (!done()) show(1);
  show(50);
  press("x", 16);
  press("a", 10);
  console.log(`${frames} frames`);
}

/** Whether only green is lit, or was a moment ago. */
function done() {
  return !pack.light[0];
}

function check() {
  const shots = at("target/emulator/");
  rmSync(shots, { recursive: true, force: true });
  mkdirSync(shots, { recursive: true });
  let wrong = 0;
  const lights = {};
  for (const line of readFileSync(at("tests/steps.txt"), "utf8").split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const [ms, what, name] = line.split(" ");
    pack.run(ms - pack.nanos / 1e6);
    if (what === "down") pack.press(name);
    else if (what === "up") pack.release(name);
    else {
      const [ours, drawn] = [pack.picture(), readFileSync(at(`target/tmp/${name}.ppm`))];
      writeFileSync(new URL(`${name}.ppm`, shots), ours);
      let off = ours.length === drawn.length ? 0 : Infinity;
      for (let i = 0; i < ours.length; i += 3) if (ours.compare(drawn, i, i + 3, i, i + 3)) off++;
      console.log(`${name}: ${off} pixels differ`);
      wrong += off;
      lights[name] = pack.light.map(Number).join("");
    }
  }
  console.log(pack.log.split("\n").slice(0, 3).join("\n"));
  console.log(`The program is ${pack.bytes} bytes. It drew ${pack.log.trim().split("\n").length} times.`);
  const fail = (why) => (console.log(why), wrong++);
  const { ruin, timer, chip } = shares(program);
  const rest = pack.bytes - ruin - timer - chip;
  console.log(`Ruin is ${ruin} of them, the timer ${timer}, the chip and display ${chip}, and tables and gaps ${rest}.`);
  if (!ruin || ruin > RUIN_BYTES) fail(`Ruin may be ${RUIN_BYTES} bytes at most`);
  if (pack.display.trouble) fail(`The display: ${pack.display.trouble}`);
  if (!pack.lit) fail("The backlight is off");
  // Amber while it steeps.
  for (const [name, light] of Object.entries({ "1-start": "000", "3-steeping": "110", "7-stopped": "000" }))
    if (lights[name] !== light) fail(`${name}: the light is ${lights[name]}`);
  process.exitCode = wrong ? 1 : 0;
}

if (process.argv.includes("--film")) film();
else check();
