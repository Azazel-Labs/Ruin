"""Runs the calculator's own program, target/numworks/grade.nwa, on an emulated Cortex-M7, with no calculator and no window.
NumWorks' tool links it as for a calculator. This stands in for the calculator's system: it answers the program's calls,
types the keys of tests/steps.txt, compares the screen after each with the pictures `cargo test` drew, every pixel, and
says how much memory and how many instructions that took.

    cargo test && ./build.sh && pip install unicorn pyelftools && python3 chip/check.py
"""

import pathlib
import struct
import subprocess
import sys

from elftools.elf.elffile import ELFFile
from unicorn import UC_ARCH_ARM, UC_HOOK_BLOCK, UC_HOOK_CODE, UC_HOOK_INTR, UC_MODE_MCLASS, UC_MODE_THUMB, Uc, UcError
from unicorn.arm_const import (
    UC_ARM_REG_FPEXC, UC_ARM_REG_LR, UC_ARM_REG_PC, UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2,
    UC_ARM_REG_SP, UC_CPU_ARM_CORTEX_M7,
)

HERE = pathlib.Path(__file__).resolve().parent.parent
OUT = HERE / "target" / "numworks"
W, H = 320, 240
# Where NumWorks' software for the N0120, as its source builds it, puts an app, how much of the calculator's 256 KB of
# memory is left for one, and the stack it gives it.
FLASH, FLASH_SIZE = 0x90170000, 0x280000
RAM, RAM_SIZE, STACK = 0x24012000, 0x25000, 32 * 1024
STACK_TOP, END = 0x30000000 + STACK, 0x10000
# The numbers of the system's calls (ion/src/device/shared/drivers/svcall.h), and of the keys (eadk.h).
PUSH_RECT, GET_EVENT = 19, 23
KEYS = {
    "Left": 0, "Up": 1, "Down": 2, "Right": 3, "OK": 4, "Back": 5, "Backspace": 17, "Seven": 30, "Eight": 31, "Nine": 32,
    "Four": 36, "Five": 37, "Six": 38, "One": 42, "Two": 43, "Three": 44, "Plus": 45, "Minus": 46, "Zero": 48, "EXE": 52,
}


def picture(i):
    data = (HERE / "target" / "tmp" / f"step-{i:04}.ppm").read_bytes()[-W * H * 3 :]
    return [data[p] >> 3 << 11 | data[p + 1] >> 2 << 5 | data[p + 2] >> 3 for p in range(0, len(data), 3)]


class Calculator:
    def __init__(self, elf, steps):
        self.steps, self.events, self.wrong = steps, 0, 0
        self.screen = [0] * (W * H)
        self.instructions, self.most, self.pushed = 0, 0, 0
        uc = self.uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
        uc.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
        uc.mem_map(FLASH, FLASH_SIZE)
        uc.mem_map(RAM, RAM_SIZE)
        uc.mem_map(STACK_TOP - STACK, STACK)
        uc.mem_map(END, 0x1000)
        for part in elf.iter_segments("PT_LOAD"):
            if part["p_filesz"]:
                uc.mem_write(part["p_paddr"], part.data())
        # Memory holds what the last app left there.
        uc.mem_write(RAM, b"\xa5" * RAM_SIZE)
        uc.mem_write(STACK_TOP - STACK, b"\xa5" * STACK)
        uc.hook_add(UC_HOOK_INTR, self.call)
        uc.hook_add(UC_HOOK_BLOCK, self.block)
        self.entry = elf["e_entry"]

    def block(self, uc, address, size, _):
        self.instructions += size // 3

    def call(self, uc, number, _):
        pc = uc.reg_read(UC_ARM_REG_PC)
        what = uc.mem_read(pc - 2, 1)[0]
        if number != 2:
            sys.exit(f"the program failed at {pc:#x}: exception {number}")
        if what == PUSH_RECT:
            xy, size, pixels = (uc.reg_read(r) for r in (UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2))
            x, y, w, h = xy & 0xFFFF, xy >> 16, size & 0xFFFF, size >> 16
            assert x + w <= W and y + h <= H, (x, y, w, h)
            data = struct.unpack(f"<{w * h}H", uc.mem_read(pixels, w * h * 2))
            for row in range(h):
                at = (y + row) * W + x
                self.screen[at : at + w] = data[row * w : row * w + w]
            self.pushed += w * h
        elif what == GET_EVENT:
            self.shown()
            step = self.steps[self.events] if self.events < len(self.steps) else "Back"
            self.events += 1
            uc.reg_write(UC_ARM_REG_R0, KEYS[step])
        else:
            sys.exit(f"the program made call {what}, which this doesn't know")

    def shown(self):
        i = self.events
        off = sum(a != b for a, b in zip(self.screen, picture(i), strict=True))
        if off:
            print(f"after {i} keys, {off} pixels aren't those of step-{i:04}.ppm")
            self.wrong += 1
        if i == 0:
            self.first = self.instructions
        else:
            self.most = max(self.most, self.instructions)
        self.instructions = 0

    def run(self):
        uc = self.uc
        # As the system does: floating point is on, and `main` returns to it.
        uc.reg_write(UC_ARM_REG_FPEXC, 1 << 30)
        uc.reg_write(UC_ARM_REG_SP, STACK_TOP)
        uc.reg_write(UC_ARM_REG_LR, END | 1)
        try:
            uc.emu_start(self.entry | 1, END, timeout=300 * 1_000_000)
        except UcError as error:
            sys.exit(f"the program failed at {uc.reg_read(UC_ARM_REG_PC):#x}: {error}")
        if uc.reg_read(UC_ARM_REG_PC) & ~1 != END:
            sys.exit(f"the program is still running, at {uc.reg_read(UC_ARM_REG_PC):#x}")
        stack = bytes(uc.mem_read(STACK_TOP - STACK, STACK))
        return STACK - (len(stack) - len(stack.lstrip(b"\xa5")))


def main():
    steps = [s for s in (HERE / "tests" / "steps.txt").read_text().splitlines() if not s.startswith("#")]
    file = OUT / "grade.elf"
    place = ["--flash-start", hex(FLASH), "--flash-length", hex(FLASH_SIZE), "--ram-start", hex(RAM), "--ram-length",
             hex(RAM_SIZE)]
    subprocess.run(["npx", "--yes", "--", "nwlink@1.0.0", "nwa-elf", *place, OUT / "grade.nwa", file], check=True)
    with file.open("rb") as f:
        elf = ELFFile(f)
        sizes = {s.name: s["sh_size"] for s in elf.iter_sections()}
        calculator = Calculator(elf, steps)
    stack = calculator.run()
    if calculator.events != len(steps) + 1 or calculator.wrong:
        sys.exit(f"{calculator.events} keys were asked for, and {calculator.wrong} screens are wrong")
    program = sum(sizes.get(s, 0) for s in (".text", ".rodata", ".data", ".rodata.eadk_app_icon"))
    memory = sizes.get(".data", 0) + sizes.get(".bss", 0)
    print(f"The calculator's program: {len(steps)} keys, and every pixel of {len(steps) + 1} screens is as `cargo test` drew it.")
    print(f"It's {program / 1024:.0f} KB, with {memory / 1024:.0f} KB of memory and {stack / 1024:.1f} KB of stack.")
    print(f"About {calculator.first / 1e6:.1f} million instructions start it, and {calculator.most / 1e6:.2f} the slowest key.")
    # Limits, so that growing is noticed.
    assert program < 128 * 1024 and memory < 80 * 1024 and stack < 16 * 1024, "that's more than it was"


if __name__ == "__main__":
    main()
