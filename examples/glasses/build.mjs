#!/usr/bin/env node
// Builds the guide for both pairs: `dist/ray-ban`, a folder to put on any web server, and `dist/g2`, the same for Even's
// app. It takes Rust with the target `wasm32-unknown-unknown`, `wasm-bindgen`, and `npm ci` in g2/ for Even's SDK.
//
//   node build.mjs [ray-ban | g2]
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import path from "node:path";

const here = path.dirname(fileURLToPath(import.meta.url));
const run = (command, args) => {
  const { status, error } = spawnSync(command, args, { cwd: here, stdio: "inherit" });
  if (status !== 0) throw error ?? new Error(`${command} ${args.join(" ")} failed`);
};
const TARGET = "wasm32-unknown-unknown";

for (const pair of process.argv[2] ? [process.argv[2]] : ["ray-ban", "g2"]) {
  const out = path.join(here, "dist", pair);
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  run("cargo", ["build", "--release", "--locked", "--lib", "--target", TARGET,
    ...(pair === "g2" ? ["--features", "g2"] : [])]);
  run("wasm-bindgen", ["--target", "web", "--no-typescript", "--remove-name-section", "--remove-producers-section",
    "--out-dir", out, path.join(here, "target", TARGET, "release", "stargazer.wasm")]);
  const files = pair === "g2" ? ["index.html", "main.js"] : ["index.html", "main.js", "worker.js"];
  for (const file of files) cpSync(path.join(here, pair, file), path.join(out, file));
  if (pair === "g2") cpSync(path.join(here, "g2/node_modules/@evenrealities/even_hub_sdk/dist/index.js"), path.join(out, "sdk.js"));

  const all = readdirSync(out).sort().map((name) => [name, readFileSync(path.join(out, name))]);
  if (pair === "ray-ban") {
    const sum = createHash("sha256");
    for (const [, bytes] of all) sum.update(bytes);
    const worker = path.join(out, "worker.js");
    writeFileSync(worker, readFileSync(worker, "utf8").replace("VERSION", sum.digest("hex").slice(0, 12)));
  }
  const kb = (n) => `${(n / 1024).toFixed(0)} KB`;
  const packed = all.reduce((n, [, bytes]) => n + gzipSync(bytes, { level: 9 }).length, 0);
  const wasm = all.find(([name]) => name.endsWith(".wasm"))[1];
  console.log(`dist/${pair}: ${kb(packed)} to download, compressed. The program is ${kb(wasm.length)}, ${kb(gzipSync(wasm).length)} compressed.`);
}
