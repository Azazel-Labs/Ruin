// Packs a playground site's WebAssembly for the download, as the last step of building it:
//   node scripts/web-pack.mjs site
// Beside each ruin_*_bg.wasm go a .br, which is about a quarter smaller than what a server makes of the file as it sends
// it, and a .gz for a browser that can't unpack that. ruin_host.js is told how big they are: it unpacks them itself, and
// so knows how much is still to come, which it can't of a file the server packed. The plain file stays, for a browser that
// unpacks neither.
import fs from "node:fs";
import path from "node:path";
import { promisify } from "node:util";
import zlib from "node:zlib";

const site = process.argv[2];
if (!site) {
  console.error("usage: node scripts/web-pack.mjs SITE");
  process.exit(2);
}
const files = fs.readdirSync(site).filter((name) => /^ruin_\w+_bg\.wasm$/.test(name));
if (!files.length) throw new Error(`no ruin_web_bg.wasm in ${site}`);
const { BROTLI_PARAM_QUALITY, BROTLI_PARAM_LGWIN, BROTLI_PARAM_SIZE_HINT } = zlib.constants;
const sizes = {};
// All at once: each is one thread's work, of half a minute and more.
await Promise.all(files.map(async (name) => {
  const wasm = fs.readFileSync(path.join(site, name));
  const [br, gz] = await Promise.all([
    promisify(zlib.brotliCompress)(wasm, {
      params: { [BROTLI_PARAM_QUALITY]: 11, [BROTLI_PARAM_LGWIN]: 24, [BROTLI_PARAM_SIZE_HINT]: wasm.length },
    }),
    promisify(zlib.gzip)(wasm, { level: 9 }),
  ]);
  fs.writeFileSync(path.join(site, name + ".br"), br);
  fs.writeFileSync(path.join(site, name + ".gz"), gz);
  sizes[name + ".br"] = br.length;
  sizes[name + ".gz"] = gz.length;
  const mb = (bytes) => (bytes / 1048576).toFixed(2) + " MB";
  console.log(`${name}: ${mb(wasm.length)}, ${mb(gz.length)} as .gz, ${mb(br.length)} as .br`);
}));
const host = path.join(site, "ruin_host.js");
const script = fs.readFileSync(host, "utf8"), line = /^const PACKED = .*;$/m;
if (!line.test(script)) throw new Error(`${host} doesn't say which files are packed`);
fs.writeFileSync(host, script.replace(line, `const PACKED = ${JSON.stringify(sizes)};`));
