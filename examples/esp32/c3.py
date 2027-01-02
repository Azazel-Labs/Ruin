"""An ESP32-C3 to run a program on, for the checks here and in ../epaper: Espressif's QEMU, and beside it what that lacks.

QEMU (github.com/espressif/qemu) is the chip's processor, ROM, memory, flash and clock. It has no SPI port but the flash's,
no I2C, no wires on the pins and no deep sleep: what a program writes there goes nowhere, and it reads zeros. So this
watches those registers, as a debugger does. QEMU stops before each access to one, this does what the chip would have done,
puts what it would have read in the processor's register, and QEMU goes on after it. The program is the one for the real chip,
unchanged.

No time passes in QEMU while it's stopped, and each instruction takes it as long as the last, so every run is the same. That
says nothing about how fast the chip is. Each stop costs some real time, and a program stops tens of thousands of times: half a
minute of them on Linux, and a few minutes on Windows."""
import os
import pathlib
import re
import shutil
import socket
import struct
import subprocess
import tempfile
import time

GPIO, IO_MUX, SPI, I2C, RTC = 0x60004000, 0x60009000, 0x60024000, 0x60013000, 0x60008000
UART_FIFO, USB_FIFO, USB_CONF = 0x60000000, 0x60043000, 0x60043004
CLOCK = 0x60023040
MEMORY, MEMORY_SIZE = 0x3FC80000, 0x60000

# Which of the chip's own signals a pin has, as the pins' matrix numbers them.
SPI_CLOCK, SPI_DATA, I2C_CLOCK, I2C_DATA, PLAIN = 63, 65, 53, 54, 128
# Those that have a pin of their own, which they reach without the matrix.
DIRECT = {(6, SPI_CLOCK), (7, SPI_DATA)}

# Why it started.
POWER, DEEP_SLEEP = 1, 5
# The longest a program may take, in real seconds, without touching anything that's watched.
QUIET = 60


class Failed(Exception):
    pass


class Debugger:
    """QEMU's end for a debugger, spoken to as GDB does."""

    def __init__(self, port, process):
        until = time.monotonic() + 20
        while True:
            try:
                self.wire = socket.create_connection(("127.0.0.1", port), timeout=QUIET)
                break
            except OSError:
                if process.poll() is not None or time.monotonic() > until:
                    raise Failed("QEMU didn't start") from None
                time.sleep(0.05)
        self.wire.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        self.come = b""

    def send(self, *packets):
        self.wire.sendall(b"".join(b"+$%s#%02x" % (p, sum(p) & 255) for p in packets))

    def answer(self):
        while True:
            start = self.come.find(b"$")
            end = self.come.find(b"#", start) if start >= 0 else -1
            if end >= 0 and len(self.come) >= end + 3:
                packet, self.come = self.come[start + 1 : end], self.come[end + 3 :]
                return packet
            try:
                more = self.wire.recv(1 << 16)
            except TimeoutError:
                raise Failed(f"the program has done nothing for {QUIET} seconds") from None
            if not more:
                raise Failed("QEMU has ended")
            self.come += more

    def ask(self, packet):
        self.send(packet)
        return self.answer()

    def do(self, packet):
        got = self.ask(packet)
        if got != b"OK":
            raise Failed(f"QEMU doesn't take {packet[:40]}: {got}")

    def words(self, at, count):
        return struct.unpack(f"<{count}I", bytes.fromhex(self.ask(b"m%x,%x" % (at, count * 4)).decode()))


def signed(value, bits):
    return value - (1 << bits) if value >> (bits - 1) else value


def access(code):
    """What an instruction does with memory: whether it stores, its register, the one with the address, what's added to that,
    how many bytes, and how long the instruction is itself. None for one that does nothing with it."""
    if code & 3 == 0 and code >> 13 & 7 in (2, 6):
        offset = (code >> 7 & 0x38) | (code >> 4 & 4) | (code << 1 & 0x40)
        return code >> 13 & 7 == 6, (code >> 2 & 7) + 8, (code >> 7 & 7) + 8, offset, 4, 2
    kind, size = code & 0x7F, code >> 12 & 7
    if kind == 0x03 and size in (0, 1, 2, 4, 5):
        return False, code >> 7 & 31, code >> 15 & 31, signed(code >> 20, 12), 1 << (size & 3), 4
    if kind == 0x23 and size < 3:
        return True, code >> 20 & 31, code >> 15 & 31, signed(code >> 25 << 5 | code >> 7 & 31, 12), 1 << size, 4
    return None


class Spi:
    """The SPI port, sending from its own 64 bytes. It gives them to `send` as they'd be on the wire."""

    def __init__(self, send):
        self.registers, self.send = {}, send

    def read(self, at):
        # A transfer is over as soon as it's begun.
        return self.registers.get(at, 0)

    def write(self, at, value):
        if at != 0:
            self.registers[at] = value
            return
        self.registers[0] = value & ~(3 << 23)
        if not value >> 24 & 1:
            return
        control, user, misc = (self.registers.get(r, 0) for r in (0x08, 0x10, 0x20))
        # It may take data in as well, as no pin has any: only what it sends has to be plain data.
        if user >> 29 or not user >> 27 & 1:
            raise Failed(f"an SPI transfer that isn't plain data out: {user:08x}")
        if control >> 25 & 3 or misc >> 29 & 1 or user >> 9 & 1:
            raise Failed("an SPI transfer that isn't in mode 0 with the highest bit first")
        bits = (self.registers.get(0x1C, 0) & 0x3FFFF) + 1
        if bits % 8 or bits > 512:
            raise Failed(f"an SPI transfer of {bits} bits")
        words = [self.registers.get(0x98 + i * 4, 0) for i in range(16)]
        self.send(struct.pack("<16I", *words)[: bits // 8])


class I2c:
    """The I2C port, and what's on its wires: each by its address, with `write(bytes)` and `read(count)`."""

    START, WRITE, READ, STOP, END = 6, 1, 3, 2, 4
    ENDED, COMPLETE, REFUSED = 1 << 3, 1 << 7, 1 << 10

    def __init__(self, parts):
        self.registers, self.parts = {}, parts
        self.out, self.come, self.raw, self.wants_address, self.part = bytearray(), bytearray(), 0, False, None

    def read(self, at):
        if at == 0x08:
            # How much has come, and that the last byte was answered for.
            return len(self.come) << 8 | len(self.out) << 18 | 1
        if at == 0x1C:
            if not self.come:
                raise Failed("a read of more than has come on I2C")
            return self.come.pop(0)
        if at == 0x20:
            return self.raw
        return self.registers.get(at, 0)

    def write(self, at, value):
        self.registers[at] = value
        if at == 0x18:
            if value >> 12 & 1:
                self.come.clear()
            if value >> 13 & 1:
                self.out.clear()
        elif at == 0x1C:
            self.out.append(value & 255)
        elif at == 0x24:
            self.raw &= ~value
        elif at == 0x04:
            self.registers[at] = value & ~(1 << 5 | 1 << 10 | 1 << 11)
            if value >> 5 & 1:
                self.run()

    def run(self):
        for at in range(0x58, 0x78, 4):
            command = self.registers.get(at, 0)
            kind, count = command >> 11 & 7, command & 255
            self.registers[at] = command | 1 << 31
            if kind == self.START:
                self.wants_address = True
            elif kind == self.WRITE:
                if len(self.out) < count:
                    raise Failed("an I2C write of more than there is")
                part, self.out = self.out[:count], self.out[count:]
                if self.wants_address and part:
                    self.wants_address, address = False, part.pop(0)
                    self.part = self.parts.get(address >> 1)
                if self.part is None:
                    self.raw |= self.REFUSED | self.COMPLETE
                    return
                if part:
                    self.part.write(bytes(part))
            elif kind == self.READ:
                self.come += self.part.read(count)
            elif kind == self.STOP:
                self.raw |= self.COMPLETE
                return
            elif kind == self.END:
                self.raw |= self.ENDED
                return
            else:
                raise Failed(f"an I2C command there isn't: {command:08x}")
        raise Failed("I2C commands without an end")


class Chip:
    """The chip with the program, and what's wired to it: `parts` has the I2C ones by address, and a `display` gets what the
    SPI port sends in `send(bytes)` and each output that changes in `pin(number, level)`, and says in `levels()` what it
    holds pins of the chip at. `wires` has the signal that each pin is to have by the first transfer, and
    `port` is the one that the program talks on: UART_FIFO or USB_FIFO."""

    def __init__(self, program, display, wires, port, parts=None):
        self.port = port
        self.display, self.wires, self.said, self.heard = display, wires, "", 0
        self.parts, self.reason, self.slept, self.sleeps = parts or {}, POWER, 0, []
        self.now, self.resume, self.codes, self.folder = 0, [], {}, tempfile.mkdtemp(prefix="ruin-c3-")
        self.plug_in()
        try:
            self.start(program)
        except BaseException:
            self.close()
            raise

    def plug_in(self):
        """What's lost without power."""
        self.spi, self.i2c, self.rtc = Spi(self.sent), I2c(self.parts), {}
        self.pins, self.out_signals, self.pads = 0xFFFFFFFF, {}, {}

    def start(self, program):
        self.process = self.gdb = None
        flash = pathlib.Path(self.folder) / "flash.bin"
        tool = os.environ.get("ESPFLASH", "espflash")
        image = [tool, "save-image", "--chip", "esp32c3", "--merge", "--flash-size", "4mb", "--skip-update-check"]
        made = subprocess.run([*image, program, flash], capture_output=True, text=True)
        if made.returncode:
            raise Failed(f"espflash made no flash of it: {made.stdout}{made.stderr}")
        with socket.socket() as free:
            free.bind(("127.0.0.1", 0))
            port = free.getsockname()[1]
        run = [os.environ.get("QEMU_RISCV32", "qemu-system-riscv32"), "-machine", "esp32c3", "-display", "none"]
        run += ["-icount", "shift=3,sleep=off", "-drive", f"file={flash},if=mtd,format=raw", "-serial", "null"]
        # The program feeds no watchdog that QEMU has.
        run += ["-monitor", "none", "-S", "-gdb", f"tcp:127.0.0.1:{port}"]
        self.process = subprocess.Popen(run, stdin=subprocess.DEVNULL)
        self.gdb = Debugger(port, self.process)
        self.gdb.ask(b"?")
        watched = [*range(GPIO + 0x04, GPIO + 0x10, 4), GPIO + 0x3C, *range(GPIO + 0x554, GPIO + 0x5AC, 4)]
        watched += [*range(SPI, SPI + 0xF4, 4), *range(I2C, I2C + 0x88, 4), *range(RTC + 0x04, RTC + 0x50, 4)]
        watched += [*range(RTC + 0x60, RTC + 0xB8, 4), UART_FIFO, USB_FIFO, USB_CONF]
        watched += range(IO_MUX + 0x04, IO_MUX + 0x5C, 4)
        for at in watched:
            self.gdb.do(b"Z4,%x,4" % at)

    def close(self):
        if self.gdb:
            self.gdb.wire.close()
        if self.process:
            self.process.kill()
            self.process.wait()
        shutil.rmtree(self.folder, ignore_errors=True)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def sent(self, data):
        for pin, signal in self.wires.items():
            mux, matrix = self.pads.get(4 + pin * 4, 0) >> 12 & 7, self.out_signals.get(pin, PLAIN) & 0xFF
            if not (mux == 1 and matrix == signal or mux == 2 and (pin, signal) in DIRECT):
                raise Failed(f"GPIO {pin} has signal {matrix} (and {mux} of its own), and {signal} is wired to it")
        # They stay as they are once they've been right.
        self.wires = {}
        self.display.send(data)

    def level(self, pin):
        return self.pins >> pin & 1

    def write(self, at, value):
        page, offset = at & ~0xFFF, at & 0xFFF
        if page == SPI:
            self.spi.write(offset, value)
        elif page == I2C:
            self.i2c.write(offset, value)
        elif page == GPIO and offset < 0x10:
            was = self.pins
            self.pins = {4: value, 8: was | value, 12: was & ~value}[offset] & 0xFFFFFFFF
            for pin in range(22):
                if (was ^ self.pins) >> pin & 1:
                    self.display.pin(pin, self.level(pin))
        elif page == IO_MUX:
            self.pads[offset] = value
        elif page == GPIO and offset >= 0x554:
            self.out_signals[(offset - 0x554) // 4] = value
        elif at in (UART_FIFO, USB_FIFO):
            # The chip's own ROM says it all on both.
            if at == self.port:
                self.said += chr(value & 127)
            if self.said.endswith("\n") and "panicked" in self.said:
                raise Failed("the program panicked")
        elif page == RTC:
            self.rtc[offset] = value
            if offset == 0x0C and value >> 31:
                # The slow clock ticks 136,000 times a second.
                ticks = (self.now + self.slept) * 136 // 1000
                self.rtc[0x10], self.rtc[0x14] = ticks & 0xFFFFFFFF, ticks >> 32
            elif offset == 0x18 and value >> 31:
                self.sleep()

    def read(self, at):
        """What the program reads there."""
        page, offset = at & ~0xFFF, at & 0xFFF
        if page == SPI:
            return self.spi.read(offset)
        if page == I2C:
            return self.i2c.read(offset)
        if page == IO_MUX:
            return self.pads.get(offset, 0)
        if at == GPIO + 0x3C:
            pins = self.pins
            for pin, level in self.display.levels().items():
                pins = pins & ~(1 << pin) | level << pin
            return pins
        if at == USB_CONF:
            # There's always room for more.
            return 2
        if at == RTC + 0x38:
            return self.reason
        if page == RTC:
            return self.rtc.get(offset, 0)
        return self.pins if offset == 4 else self.out_signals.get((offset - 0x554) // 4, PLAIN)

    def sleep(self):
        if not self.rtc.get(0x88, 0) >> 31:
            raise Failed("a sleep that isn't a deep one")
        if self.rtc.get(0x3C, 0) >> 15 != 1 << 3 or not self.rtc.get(0x08, 0) >> 16 & 1:
            raise Failed("a deep sleep that the clock doesn't end")
        until = (self.rtc.get(0x08, 0) & 0xFFFF) << 32 | self.rtc.get(0x04, 0)
        now = (self.now + self.slept) * 136 // 1000
        if until <= now:
            raise Failed("a deep sleep until a time that has been")
        self.sleeps.append((until - now) / 136_000)
        self.slept = until * 1000 // 136
        self.reason, self.now = DEEP_SLEEP, 0
        self.plug_in()
        # It begins again, so not after this instruction.
        self.resume = []
        # Its memory is gone, but for the clock's own. QEMU takes no more than this at once.
        part = 0x400
        for at in range(MEMORY, MEMORY + MEMORY_SIZE, part):
            self.gdb.do(b"M%x,%x:%s" % (at, part, b"a5" * part))
        self.gdb.ask(b"qRcmd," + b"system_reset".hex().encode())
        until = time.monotonic() + 10
        while int.from_bytes(bytes.fromhex(self.gdb.ask(b"g").decode())[128:132], "little") != 0x40000000:
            if time.monotonic() > until:
                raise Failed("QEMU doesn't start again")
            time.sleep(0.01)

    def step(self):
        """Goes on to the next access to something watched, and does it."""
        self.gdb.send(*self.resume, b"c")
        for packet in self.resume:
            if self.gdb.answer() != b"OK":
                raise Failed(f"QEMU doesn't take {packet}")
        stop = self.gdb.answer()
        found = re.search(rb"watch:([0-9a-f]+)", stop)
        if not found:
            raise Failed(f"QEMU stopped for something else: {stop}")
        at = int(found[1], 16) & 0xFFFFFFFF
        self.gdb.send(b"g", b"m%x,8" % CLOCK)
        registers = struct.unpack("<33I", bytes.fromhex(self.gdb.answer().decode())[:132])
        pc = registers[32]
        high, low = struct.unpack("<2I", bytes.fromhex(self.gdb.answer().decode()))
        # When the program last looked, which it does all the time as it waits. 16 ticks a microsecond.
        self.now = max(self.now, (high << 32 | low) // 16)
        code = self.codes.get(pc)
        if code is None:
            code = self.gdb.words(pc, 1)[0]
            # What's in the flash stays as it is, and memory may not.
            if 0x42000000 <= pc < 0x42800000:
                self.codes[pc] = code
        what = access(code)
        if what is None:
            raise Failed(f"the instruction at {pc:08x} that uses {at:08x} isn't known here: {code:08x}")
        stores, register, base, offset, size, length = what
        if registers[base] + offset & 0xFFFFFFFF != at or size != 4 and at not in (UART_FIFO, USB_FIFO):
            raise Failed(f"the instruction at {pc:08x} doesn't use all of {at:08x}")
        self.resume = [b"P20=" + struct.pack("<I", pc + length).hex().encode()]
        if stores:
            self.write(at, registers[register])
        elif register:
            value = struct.pack("<I", self.read(at) & 0xFFFFFFFF)
            self.resume.append(b"P%x=%s" % (register, value.hex().encode()))

    def play(self, script, most):
        """Runs the program as `script` goes: it yields text to wait for the program to say, or milliseconds to wait. No wait
        may take longer than `most` of the chip's milliseconds."""
        for want in script:
            began, seen = self.now, len(self.sleeps)
            while True:
                if isinstance(want, str):
                    found = self.said.find(want, self.heard)
                    if found >= 0:
                        self.heard = found + len(want)
                        break
                elif self.now - began >= want * 1000:
                    break
                if len(self.sleeps) != seen:
                    began, seen = 0, len(self.sleeps)
                if self.now - began > most * 1000:
                    raise Failed(f"it's been {most} ms, and the program hasn't said {want!r}")
                self.step()
