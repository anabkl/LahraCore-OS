/*
 * LahraCore-OS – Linker Script
 *
 * Target   : AArch64 bare-metal
 * Machine  : QEMU "virt" (-M virt)
 *
 * QEMU's virt board loads the kernel ELF entry-point at 0x4008_0000 when the
 * -kernel flag is used.  All sections are therefore placed starting at that
 * address.
 *
 * Memory map (simplified):
 *   0x4008_0000  .text     – executable code  (boot stub first)
 *                .rodata   – read-only data
 *                .data     – initialised data
 *                .bss      – zero-initialised data
 *   (after BSS)  stack     – 64 KiB initial kernel stack (grows downward)
 */

ENTRY(_start)

SECTIONS
{
    . = 0x40080000;

    /* -----------------------------------------------------------------------
     * .text – executable code
     *   The boot stub (.text.boot) must be the very first thing in the image
     *   so that the CPU's initial PC lands inside it.
     * --------------------------------------------------------------------- */
    .text : {
        KEEP(*(.text.boot))
        *(.text .text.*)
    }

    /* -----------------------------------------------------------------------
     * .rodata – read-only data (string literals, constant tables, …)
     * --------------------------------------------------------------------- */
    .rodata : ALIGN(8) {
        *(.rodata .rodata.*)
    }

    /* -----------------------------------------------------------------------
     * .data – initialised read-write data
     * --------------------------------------------------------------------- */
    .data : ALIGN(8) {
        *(.data .data.*)
    }

    /* -----------------------------------------------------------------------
     * .bss – zero-initialised data
     *   __bss_start and __bss_end are used by the boot stub to zero this
     *   region before calling kernel_main.
     * --------------------------------------------------------------------- */
    .bss : ALIGN(8) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        __bss_end = .;
    }

    /* -----------------------------------------------------------------------
     * Stack – 64 KiB reserved immediately after BSS.
     *   stack_top is the initial stack pointer (stacks grow downward on ARM).
     * --------------------------------------------------------------------- */
    . = ALIGN(16);
    . += 0x10000;
    stack_top = .;

    /* -----------------------------------------------------------------------
     * Heap – 1 MiB reserved immediately after the stack.
     *   __heap_start and __heap_end are used by the Rust allocator init code.
     * --------------------------------------------------------------------- */
    __heap_start = .;
    . += 0x100000;
    __heap_end = .;
}
