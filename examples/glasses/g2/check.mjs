#!/usr/bin/env node
// Uses the guide in Even's own simulator: through every constellation and its star by swipes and taps, comparing each pixel
// of the glasses with the pictures `cargo test --features g2` drew. The simulator opens a window, and needs no account.
//
// First `cargo test --features g2`, `node build.mjs g2`, and `npm ci` here. With `--film` it compares nothing, and saves
// what the glasses show, 10 times a second, in target/film-g2, for scripts/webp-anim.py.
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import { becomes, film, ppm, save, screens, sleep, unpng } from "../check.mjs";
import { serve } from "../serve.mjs";

const PORT = 9898;
const [WIDTH, HEIGHT] = [576, 288];
const { platform, arch } = process;
const simulator = createRequire(import.meta.url).resolve(
  `@evenrealities/sim-${platform}-${arch}/bin/evenhub-simulator${platform === "win32" ? ".exe" : ""}`);

const site = await serve("g2");
const program = spawn(simulator, ["--no-glow", "--automation-port", String(PORT), site.address], { stdio: "inherit" });
const ask = (path, body) =>
  fetch(`http://127.0.0.1:${PORT}/api/${path}`, body
    && { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });

/** How lit each pixel of the glasses is, from 0 to 255. The simulator's picture is all green, and that's its alpha. */
const shown = async () => light(await picture());
const picture = async () => Buffer.from(await (await ask("screenshot/glasses")).arrayBuffer());
function light(png) {
  const { width, height, pixels } = unpng(png);
  if (width !== WIDTH || height !== HEIGHT) throw new Error("the simulator's picture isn't 576 by 288");
  return Uint8Array.from({ length: WIDTH * HEIGHT }, (_, i) => pixels[i * 4 + 3]);
}

/** In color: green, with a little white in it as the glasses' own light has. */
function color(lit) {
  const rgb = Buffer.alloc(lit.length * 3);
  lit.forEach((v, i) => rgb.set([v * 0.25, v, v * 0.45], i * 3));
  return rgb;
}

/** What the simulator shows for a picture `cargo test` drew. It has levels from 9 up fully lit. */
function expected(file) {
  const p = ppm(file, WIDTH, HEIGHT);
  return Uint8Array.from({ length: WIDTH * HEIGHT }, (_, i) => {
    const gray = (p[i * 3] * 54 + p[i * 3 + 1] * 183 + p[i * 3 + 2] * 19 + 128) >> 8;
    const level = Math.round((gray / 255) ** 2.2 * 15);
    return Math.round(Math.min(level / 9, 1) ** (1 / 2.25) * 255);
  });
}

const hand = (action) => ask("input", { action });

async function check() {
  const all = screens("g2");
  const see = ({ file, light }) => {
    const want = expected(light);
    const off = async () => (await shown()).reduce((n, v, i) => n + (Math.abs(v - want[i]) > 3), 0);
    return becomes(file, off, async () => save("g2", file, WIDTH, HEIGHT, color(await shown())));
  };
  for (const [i, screen] of all.entries()) {
    // A tap looks at a star, and a swipe goes on from it.
    if (i > 0) await hand(i % 2 ? "click" : "down");
    await see(screen);
  }
  await hand("click");
  await see(all[8]);
  await hand("up");
  await see(all[6]);
  const said = await (await ask("console")).json();
  const bad = said.entries.filter((e) => e.level === "error" || /^\[(uncaught|unhandledrejection)\]/.test(e.message));
  if (bad.length) throw new Error(bad.map((e) => e.message).join("\n"));
}

let failed;
try {
  for (let i = 0; ; i++) {
    if (await shown().then((s) => s.some((v) => v > 0), () => false)) break;
    if (i > 300) throw new Error("the glasses stay dark");
    await sleep(100);
  }
  if (process.argv.includes("--film")) {
    await film("film-g2", WIDTH, HEIGHT, picture, (png) => color(light(png)), hand,
      [[null, 28], ["click", 32], ["down", 30], ["down", 30], ["click", 32], ["down", 30], ["down", 34], ["click", 32], ["down", 4]]);
  } else await check();
} catch (e) {
  failed = e;
}
program.kill();
site.close();
if (failed) throw failed;
process.exit();
