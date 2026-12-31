// What the checks of both pairs share: the screens to go through, and pictures.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { inflateSync } from "node:zlib";

const at = (path) => new URL(path, import.meta.url);
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** The pixels of a PNG with 8 bits to a channel, as RGBA. */
export function unpng(png) {
  const [width, height] = [png.readUInt32BE(16), png.readUInt32BE(20)];
  const channels = { 2: 3, 6: 4 }[png[25]];
  if (png[24] !== 8 || !channels || png[28]) throw new Error("not a PNG this reads");
  const data = [];
  for (let i = 8; i < png.length; i += png.readUInt32BE(i) + 12) {
    if (png.toString("latin1", i + 4, i + 8) === "IDAT") data.push(png.subarray(i + 8, i + 8 + png.readUInt32BE(i)));
  }
  const rows = inflateSync(Buffer.concat(data));
  const wide = width * channels;
  const pixels = Buffer.alloc(width * height * 4, 255);
  let above = Buffer.alloc(wide);
  for (let y = 0; y < height; y++) {
    const kind = rows[y * (wide + 1)];
    const row = Buffer.from(rows.subarray(y * (wide + 1) + 1, (y + 1) * (wide + 1)));
    for (let x = 0; x < wide; x++) {
      const [a, b, c] = [x < channels ? 0 : row[x - channels], above[x], x < channels ? 0 : above[x - channels]];
      const p = a + b - c;
      const [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - b), Math.abs(p - c)];
      row[x] += [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][kind];
    }
    for (let x = 0; x < width; x++) row.copy(pixels, (y * width + x) * 4, x * channels, (x + 1) * channels);
    above = row;
  }
  return { width, height, pixels };
}

/** The pictures `cargo test` drew for a pair, in order: each constellation, and then its star. */
export function screens(pair) {
  const names = [...readFileSync(at("src/sky.rs"), "utf8").matchAll(/^ {8}(?:star_)?name: "(.*)"/gm)];
  if (names.length !== 10) throw new Error("src/sky.rs doesn't have five constellations with a star each");
  return names.map(([, name], i) => {
    const file = `${pair}-${Math.floor(i / 2)}-${name.toLowerCase().replaceAll(" ", "-")}.ppm`;
    return { name, file, light: readFileSync(at(`target/tmp/${file}`)) };
  });
}

/** The red, green and blue of a PPM's pixels. */
export const ppm = (file, width, height) => file.subarray(file.length - width * height * 3);

export function save(folder, name, width, height, rgb) {
  mkdirSync(at(`target/${folder}/`), { recursive: true });
  writeFileSync(at(`target/${folder}/${name}`), Buffer.concat([Buffer.from(`P6 ${width} ${height} 255\n`), rgb]));
}

/** Waits until `off`, which counts the pixels that are something else, finds none. */
export async function becomes(name, off, instead) {
  const from = Date.now();
  let wrong;
  while (Date.now() - from < 15000) {
    wrong = await off();
    if (wrong === 0) {
      console.log(`${name}: every pixel, after ${Date.now() - from} ms`);
      return;
    }
    await sleep(100);
  }
  await instead();
  throw new Error(`${name}: ${wrong} pixels are something else`);
}

/**
 * Films the screen ten times a second into `target/FOLDER`: `grab` takes it, and `color` makes that red, green and blue,
 * afterwards, as it takes longer than a frame. `steps` are what a hand does, and how many frames come after it.
 */
export async function film(folder, width, height, grab, color, hand, steps) {
  const frames = [];
  const from = Date.now();
  for (const [does, count] of steps) {
    if (does) await hand(does);
    for (let i = 0; i < count; i++) {
      frames.push(await grab());
      await sleep(Math.max(from + frames.length * 100 - Date.now(), 0));
    }
  }
  const took = (Date.now() - from) / 1000;
  rmSync(at(`target/${folder}/`), { recursive: true, force: true });
  let last;
  for (const [i, frame] of frames.entries()) {
    if (i === 0 || frame !== frames[i - 1]) last = color(frame);
    save(folder, `${String(i).padStart(4, "0")}.ppm`, width, height, last);
  }
  console.log(`${frames.length} frames in ${took.toFixed(1)} s, in target/${folder}`);
}
