// LahraCore-OS – AArch64 Boot Stub
//
// Responsibilities:
//   1. Identify the primary CPU core (Aff0 == 0) and park all secondary cores.
//   2. Initialise the stack pointer.
//   3. Zero-initialise the BSS section.
//   4. Transfer control to kernel_main() in Rust.

    .section ".text.boot"
    .global _start

_start:
    // -----------------------------------------------------------------------
    // Core selection: read MPIDR_EL1 and extract the Aff0 field (bits [7:0]).
    // Only core 0 continues booting; all other cores spin with WFE.
    // -----------------------------------------------------------------------
    mrs     x0, mpidr_el1
    and     x0, x0, #0xFF
    cbz     x0, primary_core

secondary_wait:
    wfe
    b       secondary_wait

primary_core:
    // -----------------------------------------------------------------------
    // Stack pointer – must be set before calling any C/Rust function.
    // stack_top is defined in the linker script, placed after BSS.
    // -----------------------------------------------------------------------
    ldr     x0, =stack_top
    mov     sp, x0

    // -----------------------------------------------------------------------
    // Zero-initialise the BSS section (__bss_start .. __bss_end).
    // Both symbols are 8-byte aligned in the linker script.
    // -----------------------------------------------------------------------
    ldr     x0, =__bss_start
    ldr     x1, =__bss_end

bss_loop:
    cmp     x0, x1
    b.ge    bss_done
    str     xzr, [x0], #8
    b       bss_loop

bss_done:
    // -----------------------------------------------------------------------
    // Branch to the Rust kernel entry point.
    // kernel_main() is declared `-> !` so it must never return, but we add
    // a hang loop here as a safety net.
    // -----------------------------------------------------------------------
    bl      kernel_main

hang:
    wfe
    b       hang
