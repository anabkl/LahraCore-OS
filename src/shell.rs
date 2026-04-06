// LahraCore-OS – Interactive Shell
//
// Provides a Read-Eval-Print Loop (REPL) over UART0.
//
// Features:
//  • Case-insensitive command dispatch ('HELP' == 'help')
//  • Fuzzy "Did you mean …?" suggestions via Levenshtein distance
//  • Educational Mode ('info') – memory stats + CPU state
//
// Commands: help, clear, uname, free, info

extern crate alloc;

use alloc::vec::Vec;

use crate::{uart_getc, uart_putc, uart_puts};

/// All recognised command names (lowercase).
const COMMANDS: &[&str] = &["help", "clear", "uname", "free", "info"];

/// Shell entry point – never returns.
pub fn run() -> ! {
    uart_puts("\r\nLahraCore-OS Shell v0.1.0\r\n");
    uart_puts("Type 'help' for a list of commands.\r\n");

    loop {
        uart_puts("\r\nLahraCore> ");

        let input = read_line();
        let trimmed = trim_ascii(&input);

        if trimmed.is_empty() {
            continue;
        }

        // Normalise to lowercase for case-insensitive dispatch.
        let lower = to_lower(trimmed);
        dispatch(&lower);
    }
}

// ---------------------------------------------------------------------------
// Line editor
// ---------------------------------------------------------------------------

/// Read one line from UART0 into a heap-allocated buffer.
///
/// Handles:
///  • Enter (CR or LF)          – end of line
///  • Backspace (0x08) / DEL (0x7F) – erase last character
///  • Ctrl-C (0x03)             – discard line
///  • Printable ASCII (0x20–0x7E) – echo and accumulate
fn read_line() -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::new();
    loop {
        let c = uart_getc();
        match c {
            b'\r' | b'\n' => {
                uart_puts("\r\n");
                break;
            }
            0x7F | 0x08 => {
                // Backspace / DEL: erase last character.
                if !buf.is_empty() {
                    buf.pop();
                    uart_puts("\x08 \x08");
                }
            }
            0x03 => {
                // Ctrl-C: discard current line.
                buf.clear();
                uart_puts("^C\r\n");
                break;
            }
            0x20..=0x7E => {
                // Printable ASCII: echo and accumulate.
                buf.push(c);
                uart_putc(c);
            }
            _ => {
                // Ignore other control characters.
            }
        }
    }
    buf
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Return a sub-slice with leading and trailing ASCII spaces stripped.
fn trim_ascii(s: &[u8]) -> &[u8] {
    let start = match s.iter().position(|&b| b != b' ') {
        Some(i) => i,
        None => return &[],
    };
    let end = s.iter().rposition(|&b| b != b' ').map(|i| i + 1).unwrap_or(0);
    if start >= end { &[] } else { &s[start..end] }
}

/// Return a heap-allocated lowercase copy of `s`.
fn to_lower(s: &[u8]) -> Vec<u8> {
    s.iter()
        .map(|&b| if b.is_ascii_uppercase() { b + 32 } else { b })
        .collect()
}

// ---------------------------------------------------------------------------
// Command dispatcher
// ---------------------------------------------------------------------------

fn dispatch(cmd: &[u8]) {
    match cmd {
        b"help" => cmd_help(),
        b"clear" => cmd_clear(),
        b"uname" => cmd_uname(),
        b"free" => cmd_free(),
        b"info" => cmd_info(),
        _ => {
            if let Some(suggestion) = find_suggestion(cmd) {
                uart_puts("Unknown command. Did you mean '");
                uart_puts(suggestion);
                uart_puts("'?\r\n");
            } else {
                uart_puts("Unknown command: '");
                for &b in cmd {
                    uart_putc(b);
                }
                uart_puts("'\r\n");
            }
            uart_puts("Type 'help' for a list of commands.\r\n");
        }
    }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn cmd_help() {
    uart_puts("Available commands:\r\n");
    uart_puts("  help   - List all commands\r\n");
    uart_puts("  clear  - Clear the terminal screen\r\n");
    uart_puts("  uname  - Print system information\r\n");
    uart_puts("  free   - Show heap memory statistics\r\n");
    uart_puts("  info   - Show memory usage and CPU state (Educational Mode)\r\n");
}

fn cmd_clear() {
    // ANSI: erase entire screen, then move cursor to top-left.
    uart_puts("\x1b[2J\x1b[H");
}

fn cmd_uname() {
    uart_puts("LahraCore-OS v0.1.0 (ARM64) - Developed by Anas Lahraoui\r\n");
}

fn cmd_free() {
    let (used, free, total) = heap_stats();
    uart_puts("Heap memory:\r\n");
    uart_puts("  Total : ");
    print_usize(total);
    uart_puts(" bytes\r\n");
    uart_puts("  Used  : ");
    print_usize(used);
    uart_puts(" bytes\r\n");
    uart_puts("  Free  : ");
    print_usize(free);
    uart_puts(" bytes\r\n");
}

fn cmd_info() {
    uart_puts("=== Educational Mode: System Information ===\r\n");

    // Memory
    let (used, free, total) = heap_stats();
    uart_puts("\r\n[Memory]\r\n");
    uart_puts("  Heap Total : ");
    print_usize(total);
    uart_puts(" bytes\r\n");
    uart_puts("  Heap Used  : ");
    print_usize(used);
    uart_puts(" bytes\r\n");
    uart_puts("  Heap Free  : ");
    print_usize(free);
    uart_puts(" bytes\r\n");

    // CPU
    uart_puts("\r\n[CPU]\r\n");
    uart_puts("  Architecture : AArch64\r\n");
    uart_puts("  CPU Model    : ARM Cortex-A57 (QEMU)\r\n");

    let mpidr = read_mpidr();
    uart_puts("  MPIDR_EL1    : 0x");
    print_hex_u64(mpidr);
    uart_puts("\r\n");
    uart_puts("  Core ID (Aff0) : ");
    print_usize((mpidr & 0xFF) as usize);
    uart_puts("\r\n");

    let currentel = read_currentel();
    uart_puts("  Exception Level: EL");
    print_usize(((currentel >> 2) & 0x3) as usize);
    uart_puts("\r\n");

    // System
    uart_puts("\r\n[System]\r\n");
    uart_puts("  OS Name  : LahraCore-OS\r\n");
    uart_puts("  Version  : 0.1.0\r\n");
    uart_puts("  Target   : aarch64-unknown-none\r\n");
    uart_puts("  Machine  : QEMU virt\r\n");
    uart_puts("\r\n");
}

// ---------------------------------------------------------------------------
// Fuzzy matching – Levenshtein distance
// ---------------------------------------------------------------------------

/// Maximum edit distance for a "Did you mean …?" suggestion.
const MAX_EDIT_DISTANCE: usize = 3;

/// Return the closest known command if within edit-distance 3, else `None`.
fn find_suggestion(input: &[u8]) -> Option<&'static str> {
    let mut best: Option<(&'static str, usize)> = None;
    for &cmd in COMMANDS {
        let dist = levenshtein(input, cmd.as_bytes());
        if dist <= MAX_EDIT_DISTANCE {
            match best {
                None => best = Some((cmd, dist)),
                Some((_, d)) if dist < d => best = Some((cmd, dist)),
                _ => {}
            }
        }
    }
    best.map(|(cmd, _)| cmd)
}

/// Compute the Levenshtein distance between two byte slices.
///
/// Uses a stack-allocated DP table capped at `MAX` characters per operand to
/// keep this fully allocation-free.  The cap is sized to the longest known
/// command name plus a small margin, keeping stack usage minimal.
fn levenshtein(a: &[u8], b: &[u8]) -> usize {
    const MAX: usize = 8;
    let n = a.len().min(MAX);
    let m = b.len().min(MAX);

    let mut dp = [[0usize; MAX + 1]; MAX + 1];
    for i in 0..=n {
        dp[i][0] = i;
    }
    for j in 0..=m {
        dp[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }
    dp[n][m]
}

// ---------------------------------------------------------------------------
// Low-level output helpers (no heap)
// ---------------------------------------------------------------------------

/// Query the global allocator for (used, free, total) heap byte counts.
fn heap_stats() -> (usize, usize, usize) {
    let heap = crate::ALLOCATOR.lock();
    let total = heap.size();
    let free = heap.free();
    (total - free, free, total)
}

fn read_mpidr() -> u64 {
    let val: u64;
    unsafe { core::arch::asm!("mrs {}, mpidr_el1", out(reg) val) };
    val
}

fn read_currentel() -> u64 {
    let val: u64;
    unsafe { core::arch::asm!("mrs {}, CurrentEL", out(reg) val) };
    val
}

/// Print a `usize` in decimal over UART without heap allocation.
fn print_usize(mut n: usize) {
    let mut buf = [0u8; 20];
    if n == 0 {
        uart_putc(b'0');
        return;
    }
    let mut pos = buf.len();
    while n > 0 {
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    for &b in &buf[pos..] {
        uart_putc(b);
    }
}

/// Print a `u64` in zero-padded hexadecimal over UART without heap allocation.
fn print_hex_u64(n: u64) {
    let mut buf = [b'0'; 16];
    for i in 0..16 {
        let nibble = ((n >> (60 - i * 4)) & 0xF) as u8;
        buf[i] = if nibble < 10 { b'0' + nibble } else { b'a' + nibble - 10 };
    }
    for &b in &buf {
        uart_putc(b);
    }
}
