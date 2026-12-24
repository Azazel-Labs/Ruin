//! The device: memory, pixels out, and where the program starts.
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr::null_mut;

const HEAP: usize = 96 * 1024;

#[repr(align(16))]
struct Heap(UnsafeCell<[u8; HEAP]>, UnsafeCell<(usize, [*mut u8; 20])>);
// SAFETY: one thread.
unsafe impl Sync for Heap {}
#[global_allocator]
static ALLOC: Heap = Heap(UnsafeCell::new([0; HEAP]), UnsafeCell::new((0, [null_mut(); 20])));

/// Freed blocks are kept by size, a power of two, and used again.
fn class(l: Layout) -> usize {
    l.size().max(l.align()).max(8).next_power_of_two().trailing_zeros() as usize
}

// SAFETY: blocks come from the heap once each, aligned to 16, which nothing here needs more than.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        unsafe {
            let (top, free) = &mut *self.1.get();
            let c = class(l);
            if c >= free.len() {
                return null_mut();
            }
            let p = free[c];
            if !p.is_null() {
                free[c] = *(p as *mut *mut u8);
                return p;
            }
            let at = (*top + 15) & !15;
            if at + (1 << c) > HEAP {
                return null_mut();
            }
            *top = at + (1 << c);
            (self.0.get() as *mut u8).add(at)
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe {
            let free = &mut (*self.1.get()).1;
            let c = class(l);
            *(p as *mut *mut u8) = free[c];
            free[c] = p;
        }
    }
}

/// The most heap used so far.
pub fn heap_used() -> usize {
    unsafe { (*ALLOC.1.get()).0 }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    exit()
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod os {
    core::arch::global_asm!(".globl _start", "_start:", "and rsp, -16", "call {}", "ud2", sym crate::main);
    pub fn call(n: usize, a: usize, b: usize, c: usize) -> isize {
        let r;
        unsafe {
            core::arch::asm!("syscall", inlateout("rax") n => r, in("rdi") a, in("rsi") b, in("rdx") c,
                out("rcx") _, out("r11") _)
        };
        r
    }
    pub const WRITE: usize = 1;
    pub const EXIT: usize = 60;
}
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
mod os {
    core::arch::global_asm!(".globl _start", "_start:", "bl {}", "brk 1", sym crate::main);
    pub fn call(n: usize, a: usize, b: usize, c: usize) -> isize {
        let r;
        unsafe { core::arch::asm!("svc 0", in("x8") n, inlateout("x0") a => r, in("x1") b, in("x2") c) };
        r
    }
    pub const WRITE: usize = 64;
    pub const EXIT: usize = 93;
}
#[cfg(all(target_os = "linux", target_arch = "arm"))]
mod os {
    core::arch::global_asm!(".syntax unified", ".thumb", ".globl _start", ".type _start, %function", ".thumb_func",
        "_start:", "bl {}", "udf #0", sym crate::main);
    pub fn call(n: usize, a: usize, b: usize, c: usize) -> isize {
        let r;
        unsafe {
            core::arch::asm!("mov {t}, r7", "mov r7, {n}", "svc 0", "mov r7, {t}", t = out(reg) _, n = in(reg) n,
                inlateout("r0") a => r, in("r1") b, in("r2") c)
        };
        r
    }
    pub const WRITE: usize = 4;
    pub const EXIT: usize = 1;
}

#[cfg(target_os = "linux")]
pub fn write(fd: usize, mut b: &[u8]) {
    while !b.is_empty() {
        let n = os::call(os::WRITE, fd, b.as_ptr() as usize, b.len());
        if n <= 0 {
            return;
        }
        b = &b[n as usize..];
    }
}
#[cfg(target_os = "linux")]
pub fn exit() -> ! {
    os::call(os::EXIT, 0, 0, 0);
    loop {}
}

// With no operating system: bytes go to a made-up display register, as they would to a panel over SPI.
#[cfg(target_os = "none")]
pub fn write(_: usize, b: &[u8]) {
    for &b in b {
        unsafe { core::ptr::write_volatile(0x4000_0000 as *mut u8, b) };
    }
}
#[cfg(target_os = "none")]
pub fn exit() -> ! {
    loop {}
}
#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
extern "C" fn _start() -> ! {
    crate::main()
}
