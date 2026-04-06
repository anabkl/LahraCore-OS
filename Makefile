# LahraCore-OS – Makefile
#
# Targets:
#   make          – build the kernel in release mode  (default)
#   make build    – same as above
#   make run      – build, then launch under QEMU
#   make clean    – remove all build artefacts
#
# Prerequisites (must be installed on the host):
#   rustup target add aarch64-unknown-none
#   qemu-system-aarch64
# ---------------------------------------------------------------------------

TARGET     := aarch64-unknown-none
KERNEL_ELF := target/$(TARGET)/release/lahracore-os

QEMU       := qemu-system-aarch64
QEMU_FLAGS := -M virt            \
              -cpu cortex-a57    \
              -nographic

.PHONY: all build run clean

all: build

## Compile the kernel using Cargo (release profile).
build:
	cargo build --release

## Build and launch the kernel in QEMU.
## Exit QEMU with:  Ctrl-A  X
run: build
	$(QEMU) $(QEMU_FLAGS) \
	    -kernel $(KERNEL_ELF)

## Remove all compiled artefacts.
clean:
	cargo clean
