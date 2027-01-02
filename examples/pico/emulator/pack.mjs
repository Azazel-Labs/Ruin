// The Pico and Pimoroni's Pico Display Pack 2.0 on it. rp2040js (github.com/wokwi/rp2040js) is the chip: it runs the
// program's own machine code. The display, its buttons and its light are here, from the ST7789's datasheet and the
// pack's schematic. The display is strict: a command it doesn't know, or one sent too early, is an error.
import { readFileSync } from "node:fs";
import { GPIOPinState, LogLevel, ConsoleLogger, Simulator } from "rp2040js";

export const WIDTH = 320, HEIGHT = 240;
const FLASH = 0x10000000;
const PINS = { data: 16, select: 17, backlight: 20 };
const KEYS = { a: 12, b: 13, x: 14, y: 15 };
const LIGHT = [6, 7, 8];
const MS = 1e6;

/** An ST7789 whose memory is read as the pack has it: on its side, with A and B left of it. */
class Display {
  pixels = new Uint16Array(WIDTH * HEIGHT).fill(0xf81f);
  on = false;
  written = 0;
  #command = null;
  #data = [];
  #asleep = true;
  #inverted = false;
  #ready = 0;
  #columns = [0, 0];
  #rows = [0, 0];
  #at = [0, 0];
  #set = {};

  byte(value, isData, now) {
    if (isData) return this.#take(value);
    this.#finish();
    if (now < this.#ready) throw new Error(`command ${hex(value)} came ${(this.#ready - now) / MS} ms too early`);
    this.#command = value;
    this.#data = [];
    if (value === 0x01) {
      // It wakes from a reset asleep, dark and not inverted, with an upright picture.
      Object.assign(this, { on: false });
      this.#asleep = true;
      this.#inverted = false;
      this.#set = {};
      this.#ready = now + 120 * MS;
    } else if (value === 0x11) {
      this.#asleep = false;
      this.#ready = now + 120 * MS;
    } else if (value === 0x21) this.#inverted = true;
    else if (value === 0x29) this.on = true;
    else if (value === 0x2c) this.#at = [this.#columns[0], this.#rows[0]];
    else if (![0x2a, 0x2b, 0x36, 0x3a].includes(value)) throw new Error(`an unknown command: ${hex(value)}`);
  }

  #take(value) {
    this.#data.push(value);
    if (this.#command !== 0x2c) return;
    if (this.#data.length < 2) return;
    const [x, y] = this.#at;
    if (y > this.#rows[1]) throw new Error("more pixels than there's room for");
    this.pixels[y * WIDTH + x] = (this.#data[0] << 8) | this.#data[1];
    this.#data = [];
    this.written++;
    this.#at = x < this.#columns[1] ? [x + 1, y] : [this.#columns[0], y + 1];
  }

  /** What the last command's data was for. */
  #finish() {
    const [command, data] = [this.#command, this.#data];
    const range = (most) => {
      const [a, b] = [(data[0] << 8) | data[1], (data[2] << 8) | data[3]];
      if (data.length !== 4 || a > b || b >= most) throw new Error(`${hex(command)} with ${data}`);
      return [a, b];
    };
    if (command === 0x2a) this.#columns = range(WIDTH);
    else if (command === 0x2b) this.#rows = range(HEIGHT);
    else if (command === 0x36 || command === 0x3a) this.#set[command] = data.join();
    else if (data.length) throw new Error(`${hex(command)} has ${data.length} bytes too many`);
  }

  /** What's wrong with how it was set up, if anything is. */
  get trouble() {
    if (this.#asleep) return "it's asleep";
    if (!this.on) return "it's off";
    if (!this.#inverted) return "its colors are inverted";
    if (this.#set[0x3a] !== "85") return "it doesn't have 16-bit colors";
    if (this.#set[0x36] !== "112") return "it's turned another way";
    return null;
  }
}

const hex = (n) => `0x${n?.toString(16)}`;

/** Copies what an ELF file has for the chip's flash. */
function load(flash, file) {
  const elf = readFileSync(file);
  if (elf.readUInt32BE(0) !== 0x7f454c46) throw new Error(`${file} isn't an ELF file`);
  const [from, size, count] = [elf.readUInt32LE(28), elf.readUInt16LE(42), elf.readUInt16LE(44)];
  let bytes = 0;
  for (let i = 0; i < count; i++) {
    const part = elf.subarray(from + i * size, from + (i + 1) * size);
    // What's loaded, by its place in the flash. Some of it is copied to memory from there as the program starts.
    const [kind, offset, , to, long] = [0, 4, 8, 12, 16].map((n) => part.readUInt32LE(n));
    if (kind !== 1 || !long) continue;
    if (to < FLASH) throw new Error(`a part of ${file} goes to ${hex(to)}, which isn't flash`);
    flash.set(elf.subarray(offset, offset + long), to - FLASH);
    bytes += long;
  }
  return bytes;
}

/**
 * How many bytes of a program are Ruin, with the parts of Rust it's built on (memory, sorting, arithmetic); how many are
 * the timer, its page and letters; and how many are for the chip and its display. By the names of what's in it, so it has
 * to be a build that kept them.
 */
export function shares(file) {
  const elf = readFileSync(file);
  const [from, size, count] = [elf.readUInt32LE(32), elf.readUInt16LE(46), elf.readUInt16LE(48)];
  const section = (i) => [4, 16, 20, 24].map((n) => elf.readUInt32LE(from + i * size + n));
  const sum = { ruin: 0, timer: 0, chip: 0 };
  const seen = new Set();
  for (let i = 0; i < count; i++) {
    const [kind, offset, long, link] = section(i);
    if (kind !== 2) continue;
    const names = section(link)[1];
    for (let at = offset; at < offset + long; at += 16) {
      const [name, where, bytes] = [0, 4, 8].map((n) => elf.readUInt32LE(at + n));
      // Functions and constants, once each, and not what's in memory.
      if (![1, 2].includes(elf[at + 12] & 15) || !bytes || where >= 0x20000000 || seen.has(where)) continue;
      seen.add(where);
      const word = elf.toString("latin1", names + name, elf.indexOf(0, names + name));
      // Ruin's code for this page has both their names.
      if (/5board|embassy|cortex_m|BOOT2|IRQ|^__(INTERRUPTS|EXCEPTIONS|RESET_VECTOR|pre_init)|^(Reset|DefaultHandler_|HardFault_)$/.test(word)) sum.chip += bytes;
      else if (/9tea_timer/.test(word) && !/10ruin_small/.test(word)) sum.timer += bytes;
      else sum.ruin += bytes;
    }
  }
  return sum;
}

export class Pack {
  display = new Display();
  log = "";
  #sim = new Simulator();
  #chip = this.#sim.rp2040;

  constructor(file) {
    const chip = this.#chip;
    // What the emulator leaves out, such as the pads' settings, isn't news.
    chip.logger = new ConsoleLogger(LogLevel.Error);
    this.bytes = load(chip.flash, file);
    for (const pin of Object.values(KEYS)) chip.gpio[pin].setInputValue(true);
    const spi = chip.spi[0];
    const low = (pin) => chip.gpio[pin].value === GPIOPinState.Low;
    // A byte takes as long as on the wire.
    const sent = this.#sim.clock.createAlarm(() => spi.completeTransmit(0));
    spi.onTransmit = (byte) => {
      if (low(PINS.select)) this.display.byte(byte, !low(PINS.data), this.nanos);
      sent.schedule((8e9 / spi.clockFrequency));
    };
    chip.uart[0].onByte = (byte) => (this.log += String.fromCharCode(byte));
    // As the chip's own ROM starts what's in the flash.
    const { core } = chip;
    core.SP = 0x20042000;
    core.LR = 0;
    core.PC = FLASH;
  }

  get nanos() {
    return this.#sim.clock.nanos;
  }

  /** Runs the chip for some milliseconds of its own time. */
  run(ms, most = 60) {
    const { core } = this.#chip;
    const { clock } = this.#sim;
    const until = this.nanos + ms * MS;
    while (this.nanos < until) clock.tick(core.waiting ? clock.nanosToNextAlarm : core.executeInstruction() * 8);
  }

  /** Runs until the program has said some words, or for too long. */
  until(words, ms) {
    for (const end = this.nanos + ms * MS; !this.log.includes(words); this.run(1))
      if (this.nanos > end) throw new Error(`the program didn't say "${words}" in ${ms} ms, but:\n${this.log}`);
  }

  press(key) {
    this.#chip.gpio[KEYS[key]].setInputValue(false);
  }

  release(key) {
    this.#chip.gpio[KEYS[key]].setInputValue(true);
  }

  /** Red, green and blue: whether each is lit. */
  get light() {
    return LIGHT.map((pin) => this.#chip.gpio[pin].value === GPIOPinState.Low);
  }

  get lit() {
    return this.#chip.gpio[PINS.backlight].value === GPIOPinState.High;
  }

  /** The screen as a PPM file. */
  picture() {
    const rgb = Buffer.alloc(WIDTH * HEIGHT * 3);
    this.display.pixels.forEach((p, i) => {
      rgb[i * 3] = Math.floor(((p >> 11) * 255) / 31);
      rgb[i * 3 + 1] = Math.floor((((p >> 5) & 63) * 255) / 63);
      rgb[i * 3 + 2] = Math.floor(((p & 31) * 255) / 31);
    });
    return Buffer.concat([Buffer.from(`P6 ${WIDTH} ${HEIGHT} 255\n`), rgb]);
  }
}
