#!/usr/bin/env node
// Builds the film as one HTML file that needs nothing else: its scenes, Ruin, the sounds and the player, compiled to
// WebAssembly and packed into page.html.
//
//   node examples/film/player/pack.mjs OUT.html
//
// With FILM_ENGLISH=1 it's in English alone, and 1 MB smaller. With FILM_STREAMED=1 it's the website's page: files/ beside
// it has the film, the voice, the larger pictures and the other languages' fonts, which the page fetches as it needs them.
//
// It needs the wasm32-unknown-unknown target, and wasm-bindgen at the version Cargo.toml names. wasm-opt makes the file
// smaller where it's on the path.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, constants, gzipSync } from "node:zlib";

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.resolve(process.argv[2] ?? "film.html");
const run = (command, args, options = {}) => {
  const r = spawnSync(command, args, { cwd: here, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8", ...options });
  if (r.error || r.status !== 0) throw new Error(`${command} ${args.join(" ")} failed${r.error ? `: ${r.error.message}` : ""}`);
  return r.stdout;
};

const built = run("cargo", ["build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics"],
  { maxBuffer: 1 << 28 });
const messages = built.split("\n").filter((l) => l.startsWith("{")).map((l) => JSON.parse(l));
const wasm = messages
  .filter((m) => m.reason === "compiler-artifact" && m.target.name === "ruin_film_player")
  .flatMap((m) => m.filenames).find((f) => f.endsWith(".wasm"));
if (!wasm) throw new Error("Cargo built no .wasm file");

const streamed = !!process.env.FILM_STREAMED;
const work = path.join(path.dirname(wasm), streamed ? "film-player-streamed" : "film-player");
fs.mkdirSync(work, { recursive: true });
run("wasm-bindgen", ["--target", "no-modules", "--no-typescript", "--remove-name-section", "--remove-producers-section", "--out-dir", work, "--out-name", "film", wasm]);
const module = path.join(work, "film_bg.wasm");
if (!spawnSync("wasm-opt", ["--version"]).error) {
  run("wasm-opt", ["-O3", "--all-features", module, "-o", module]);
}

const bytes = fs.readFileSync(module);
// As text, 7 bits in every character, which page.html reads back: 1.17 times the size, where base64 is 1.33. The three
// characters that a page can't hold as they are become two bytes each.
const text = (bytes) => {
  const chars = Buffer.alloc(Math.ceil(bytes.length * 8 / 7));
  let bits = 0, held = 0, to = 0;
  const put = (value) => { chars[to++] = [0, 13, 60].includes(value) ? value + 128 : value; };
  for (const byte of bytes) {
    bits = bits << 8 | byte;
    for (held += 8; held >= 7; bits &= (1 << held) - 1) put(bits >> (held -= 7));
  }
  if (held) put(bits << (7 - held));
  return chars.toString("latin1");
};
const pack = (bytes) => gzipSync(bytes, { level: constants.Z_BEST_COMPRESSION });
const packed = pack(bytes);
// In parts of 1%, for the bar the page shows as it arrives. Each is a multiple of 7 bytes long, so whole characters hold it.
const size = Math.ceil(packed.length / 100 / 7) * 7;
const parts = streamed ? [] : Array.from({ length: Math.ceil(packed.length / size) }, (_, i) => packed.subarray(i * size, (i + 1) * size));
// What the page says until then, in each language: words it has before the film does.
const says = ["The secret life of a button", "Loading the film", "Getting the film ready", "Waiting for the connection"];
const languages = fs.readFileSync(path.join(here, "../words/languages.txt"), "utf8").trim().split("\n").map((l) => l.split(" ")[0]);
const loading = languages.filter((code) => code === "en" || !process.env.FILM_ENGLISH).map((code) => {
  if (code === "en") return [code, says];
  const lines = fs.readFileSync(path.join(here, `../words/${code}.txt`), "utf8").split("\n");
  return [code, says.map((english) => {
    const line = lines.find((l) => l.startsWith(`${english} => `));
    if (!line) throw new Error(`words/${code}.txt has no words for ${english}`);
    return line.slice(english.length + 4).trim();
  })];
});
// What goes beside the page. The names are made of what's in the files, so a browser never mixes two films.
const files = [];
if (streamed) {
  const folder = path.join(path.dirname(out), "files");
  fs.rmSync(folder, { recursive: true, force: true });
  fs.mkdirSync(folder, { recursive: true });
  const name = `film-${createHash("sha256").update(bytes).digest("hex").slice(0, 16)}`;
  const smaller = brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length } });
  for (const [end, packed_, kind] of [["br", smaller, "brotli"], ["gz", packed, "gzip"]]) {
    fs.writeFileSync(path.join(folder, `${name}.${end}`), packed_);
    files.push([`${name}.${end}`, packed_.length, kind]);
  }
  const built = messages.find((m) => m.reason === "build-script-executed" && m.package_id.includes("ruin-film-player"));
  for (const line of fs.readFileSync(path.join(built.out_dir, "beside.txt"), "utf8").trim().split("\n")) {
    const at = line.indexOf(" ");
    fs.copyFileSync(line.slice(at + 1), path.join(folder, line.slice(0, at)));
  }
}
const glue = fs.readFileSync(path.join(work, "film.js"), "utf8").replaceAll("</script", "<\\/script");
const page = fs.readFileSync(path.join(here, "page.html"), "utf8")
  .replace("/*LICENSE*/", () => fs.readFileSync(path.join(here, "../emoji-LICENSE.txt"), "utf8").trim())
  .replace("/*WORDS*/", () => process.env.FILM_ENGLISH ? "" : `Its other languages have fonts of their own (examples/film/words).\n\n${fs.readFileSync(path.join(here, "../words/OFL.txt"), "utf8").trim().replace(/-{2,}/g, "")}`)
  .replace("/*GLUE*/", () => glue)
  .replace("/*FILE*/", () => streamed ? JSON.stringify(files) : "null")
  .replace("/*PARTS*/", () => parts.length)
  .replace("/*WASM*/", () => parts.map((part) => `<script type="application/octet-stream">${text(part)}</script><script>film_parts.here();</script>`).join("\n"))
  .replace("/*LOADING*/", () => loading.map(([code, words]) => `${JSON.stringify(code)}: ${JSON.stringify(words)}`).join(", "))
  .replace("/*AWAKE*/", () => text(pack(fs.readFileSync(path.join(here, "awake.mp4")))));
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, page);
const kb = (n) => `${Math.round(n / 1024).toLocaleString("en")} KB`;
console.log(`wrote ${out}: ${kb(Buffer.byteLength(page))}${files.map(([name, size]) => `, ${name} ${kb(size)}`).join("")} (the film and player ${kb(bytes.length)}, ${kb(packed.length)} packed)`);
