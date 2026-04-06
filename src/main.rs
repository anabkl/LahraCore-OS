#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

// Include the AArch64 boot stub. `global_asm!` is stable since Rust 1.59.
global_asm!(include_str!("../boot.s"));

// ---------------------------------------------------------------------------
// PL011 UART – QEMU virt machine exposes it at 0x0900_0000
//
// Registers used:
//   DR  (offset 0x000) – Data Register  (write a byte to transmit)
//   FR  (offset 0x018) – Flag Register  (bit 5 = TXFF, TX FIFO full)
// ---------------------------------------------------------------------------
const UART0_BASE: usize = 0x0900_0000;
const UART_DR: *mut u32 = UART0_BASE as *mut u32;
const UART_FR: *const u32 = (UART0_BASE + 0x018) as *const u32;
const UART_FR_TXFF: u32 = 1 << 5;

/// Transmit a single byte via UART0, blocking until the TX FIFO has room.
fn uart_putc(byte: u8) {
    while unsafe { UART_FR.read_volatile() } & UART_FR_TXFF != 0 {}
    unsafe { UART_DR.write_volatile(byte as u32) };
}

/// Transmit a UTF-8 string via UART0.
/// Bare '\n' characters are expanded to '\r\n' for serial terminals.
fn uart_puts(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            uart_putc(b'\r');
        }
        uart_putc(byte);
    }
}

// ---------------------------------------------------------------------------
// Kernel entry point
//
// Called from boot.s after the stack is set up and BSS is zeroed.
// Declared `extern "C"` so the assembly caller can link to it by name.
// ---------------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    uart_puts("LahraCore-OS Initialized: Welcome Anas Lahraoui\n");

    // Idle loop – nothing else to do yet.
    loop {
        unsafe { core::arch::asm!("wfe") };
    }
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
