#!/usr/bin/env node
// Builds the film as one HTML file that needs nothing else: its scenes, Ruin, the sounds and the player, compiled to
// WebAssembly and packed into page.html.
//
//   node examples/film/player/pack.mjs OUT.html
//
// It needs the wasm32-unknown-unknown target, and wasm-bindgen at the version Cargo.toml names. wasm-opt makes the file
// smaller where it's on the path.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { constants, gzipSync } from "node:zlib";

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.resolve(process.argv[2] ?? "film.html");
const run = (command, args, options = {}) => {
  const r = spawnSync(command, args, { cwd: here, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8", ...options });
  if (r.error || r.status !== 0) throw new Error(`${command} ${args.join(" ")} failed${r.error ? `: ${r.error.message}` : ""}`);
  return r.stdout;
};

const built = run("cargo", ["build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics"],
  { maxBuffer: 1 << 28 });
const wasm = built.split("\n").filter((l) => l.startsWith("{")).map((l) => JSON.parse(l))
  .filter((m) => m.reason === "compiler-artifact" && m.target.name === "ruin_film_player")
  .flatMap((m) => m.filenames).find((f) => f.endsWith(".wasm"));
if (!wasm) throw new Error("Cargo built no .wasm file");

const work = path.join(path.dirname(wasm), "film-player");
fs.mkdirSync(work, { recursive: true });
run("wasm-bindgen", ["--target", "no-modules", "--no-typescript", "--remove-name-section", "--remove-producers-section", "--out-dir", work, "--out-name", "film", wasm]);
const module = path.join(work, "film_bg.wasm");
if (!spawnSync("wasm-opt", ["--version"]).error) {
  run("wasm-opt", ["-O3", "--all-features", module, "-o", module]);
}

const bytes = fs.readFileSync(module);
// As text, 13 bits in every two characters, which page.html reads back: 1.23 times the size, where base64 is 1.33.
const text = (bytes) => {
  const chars = Buffer.alloc(Math.ceil(bytes.length * 8 / 13) * 2);
  let bits = 0, held = 0, to = 0;
  const put = (value) => {
    for (const v of [Math.floor(value / 91), value % 91]) chars[to++] = v + (v < 25 ? 35 : 36);
  };
  for (const byte of bytes) {
    bits = bits << 8 | byte;
    held += 8;
    if (held < 13) continue;
    put(bits >> (held -= 13));
    bits &= (1 << held) - 1;
  }
  if (held) put(bits << (13 - held));
  return `data-bytes="${bytes.length}">${chars.toString("latin1")}`;
};
const pack = (bytes) => gzipSync(bytes, { level: constants.Z_BEST_COMPRESSION });
const packed = pack(bytes);
const glue = fs.readFileSync(path.join(work, "film.js"), "utf8").replaceAll("</script", "<\\/script");
const page = fs.readFileSync(path.join(here, "page.html"), "utf8")
  .replace("/*GLUE*/", () => glue)
  .replace("/*WASM*/", () => text(packed))
  .replace("/*AWAKE*/", () => text(pack(fs.readFileSync(path.join(here, "awake.mp4")))));
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, page);
const kb = (n) => `${Math.round(n / 1024).toLocaleString("en")} KB`;
console.log(`wrote ${out}: ${kb(page.length)} (the film and player ${kb(bytes.length)}, ${kb(packed.length)} packed)`);
