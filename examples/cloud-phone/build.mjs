#!/usr/bin/env node
// Builds the app as a folder of files that any web server can have:
//
//   node examples/cloud-phone/build.mjs [OUT]        (out/site here, unless told another)
//
// It needs the wasm32-unknown-unknown target, and wasm-bindgen at the version Cargo.toml names. wasm-opt makes it smaller
// where it's on the path.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.resolve(process.argv[2] ?? path.join(here, "out/site"));
const run = (command, args) => {
  const r = spawnSync(command, args, { cwd: here, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8", maxBuffer: 1 << 28 });
  if (r.error || r.status !== 0) throw new Error(`${command} ${args.join(" ")} failed${r.error ? `: ${r.error.message}` : ""}`);
  return r.stdout;
};

const built = run("cargo", ["build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics"]);
const wasm = built.split("\n").filter((l) => l.startsWith("{")).map((l) => JSON.parse(l))
  .filter((m) => m.reason === "compiler-artifact" && m.target.name === "market_stall")
  .flatMap((m) => m.filenames).find((f) => f.endsWith(".wasm"));
if (!wasm) throw new Error("Cargo built no .wasm file");

fs.mkdirSync(out, { recursive: true });
run("wasm-bindgen", ["--target", "web", "--no-typescript", "--remove-name-section", "--remove-producers-section", "--out-dir", out, "--out-name", "market_stall", wasm]);
const module = path.join(out, "market_stall_bg.wasm");
if (!spawnSync("wasm-opt", ["--version"]).error) run("wasm-opt", ["-Os", "--all-features", module, "-o", module]);
for (const file of ["index.html", "main.js"]) fs.copyFileSync(path.join(here, "web", file), path.join(out, file));
fs.copyFileSync(path.join(here, "../../crates/ruin/src/cast/player.js"), path.join(out, "player.js"));
console.log(`${out}: ${Math.round(fs.statSync(module).size / 1024)} KB of WebAssembly`);
