#![no_std]
#![no_main]

extern crate alloc;

use core::arch::global_asm;
use core::panic::PanicInfo;
use linked_list_allocator::LockedHeap;

mod shell;

// Include the AArch64 boot stub. `global_asm!` is stable since Rust 1.59.
global_asm!(include_str!("../boot.s"));

// ---------------------------------------------------------------------------
// Global heap allocator
//
// `LockedHeap::empty()` is a const-constructible, spin-locked wrapper around
// the linked-list allocator.  We initialise it in `heap_init()` before any
// allocation can occur.
// ---------------------------------------------------------------------------
#[global_allocator]
pub static ALLOCATOR: LockedHeap = LockedHeap::empty();

// Symbols defined by the linker script that mark the heap region.
unsafe extern "C" {
    static __heap_start: u8;
    static __heap_end: u8;
}

/// Initialise the global heap allocator with the region defined in linker.ld.
fn heap_init() {
    let start = &raw const __heap_start as usize;
    let end = &raw const __heap_end as usize;
    let size = end - start;
    unsafe { ALLOCATOR.lock().init(start as *mut u8, size) };
}

// ---------------------------------------------------------------------------
// PL011 UART – QEMU virt machine exposes it at 0x0900_0000
//
// Registers used:
//   DR  (offset 0x000) – Data Register  (read a byte to receive / write to TX)
//   FR  (offset 0x018) – Flag Register  (bit 5 = TXFF, bit 4 = RXFE)
// ---------------------------------------------------------------------------
const UART0_BASE: usize = 0x0900_0000;
const UART_DR: *mut u32 = UART0_BASE as *mut u32;
const UART_FR: *const u32 = (UART0_BASE + 0x018) as *const u32;
const UART_FR_TXFF: u32 = 1 << 5; // TX FIFO full
const UART_FR_RXFE: u32 = 1 << 4; // RX FIFO empty

/// Transmit a single byte via UART0, blocking until the TX FIFO has room.
pub fn uart_putc(byte: u8) {
    while unsafe { UART_FR.read_volatile() } & UART_FR_TXFF != 0 {}
    unsafe { UART_DR.write_volatile(byte as u32) };
}

/// Transmit a UTF-8 string via UART0.
/// Bare '\n' characters are expanded to '\r\n' for serial terminals.
pub fn uart_puts(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            uart_putc(b'\r');
        }
        uart_putc(byte);
    }
}

/// Receive a single byte from UART0, blocking until one is available.
pub fn uart_getc() -> u8 {
    while unsafe { UART_FR.read_volatile() } & UART_FR_RXFE != 0 {}
    (unsafe { UART_DR.read_volatile() } & 0xFF) as u8
}

// ---------------------------------------------------------------------------
// Kernel entry point
//
// Called from boot.s after the stack is set up and BSS is zeroed.
// Declared `extern "C"` so the assembly caller can link to it by name.
// ---------------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    heap_init();
    uart_puts("LahraCore-OS Initialized: Welcome Anas Lahraoui\n");
    shell::run()
}

// ---------------------------------------------------------------------------
// Panic handler
//
// Required by `#![no_std]`.  Prints a minimal diagnostic and spins forever.
// ---------------------------------------------------------------------------
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    uart_puts("\n[PANIC]");
    if let Some(location) = info.location() {
        uart_puts(" at ");
        uart_puts(location.file());
        uart_putc(b':');
        uart_puts(u32_to_str(location.line()).as_str());
    }
    uart_puts("\n");

    loop {
        unsafe { core::arch::asm!("wfe") };
    }
}

// ---------------------------------------------------------------------------
// Minimal numeric-to-string helper (no heap / alloc needed)
// ---------------------------------------------------------------------------

/// Stack-allocated buffer holding the ASCII representation of a `u32`.
struct NumStr {
    buf: [u8; 10],
    start: usize,
}

impl NumStr {
    /// Return the formatted number as a `&str`.
    fn as_str(&self) -> &str {
        // SAFETY: `buf[start..]` was written exclusively with ASCII digit
        // bytes (b'0'..=b'9') by `u32_to_str`.
        unsafe { core::str::from_utf8_unchecked(&self.buf[self.start..]) }
    }
}

/// Convert a `u32` into its decimal ASCII representation without allocation.
fn u32_to_str(mut n: u32) -> NumStr {
    let mut s = NumStr {
        buf: [0u8; 10],
        start: 10,
    };
    if n == 0 {
        s.start = 9;
        s.buf[9] = b'0';
        return s;
    }
    while n > 0 {
        s.start -= 1;
        s.buf[s.start] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    s
}
