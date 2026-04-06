# LahraCore-OS

> **A next-generation, AI-native, distributed microkernel operating system**  
> Written in Rust · Targeting ARM64 (AArch64) · Built for the future

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Language: Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)
[![Architecture: AArch64](https://img.shields.io/badge/arch-AArch64-blue.svg)]()

---

## Table of Contents

1. [Overview](#overview)
2. [Current Status – Foundational Boilerplate](#current-status--foundational-boilerplate)
3. [Project Structure](#project-structure)
4. [Getting Started](#getting-started)
5. [Architecture Vision](#architecture-vision)
   - [Rust-Based Secure Microkernel](#1-rust-based-secure-microkernel)
   - [AI-Native Resource Management](#2-ai-native-resource-management)
   - [Zero-Trust Immutable State](#3-zero-trust-immutable-state)
   - [Distributed Mesh Computing](#4-distributed-mesh-computing)
   - [Context-Aware Generative UI](#5-context-aware-generative-ui)
6. [Roadmap](#roadmap)
7. [Contributing](#contributing)
8. [License](#license)

---

## Overview

LahraCore-OS is an ambitious, ground-up operating system designed around the principles of **memory safety**, **intelligent resource management**, and **zero-trust security**. By combining Rust's compile-time guarantees with AI-driven scheduling and a WASM-based application sandbox, LahraCore-OS aims to redefine what a modern OS can be.

---

## Current Status – Foundational Boilerplate

The repository currently contains a clean, compilable bare-metal foundation that boots on **QEMU** (`virt` machine, `cortex-a57` CPU):

| Component | File | Description |
|-----------|------|-------------|
| Build configuration | `Cargo.toml` | `no_std` / `no_main` crate, panic = abort |
| Cargo target config | `.cargo/config.toml` | Default target `aarch64-unknown-none`, linker script |
| Boot stub | `boot.s` | Core selection, stack init, BSS zeroing, jump to Rust |
| Linker script | `linker.ld` | Memory layout for QEMU virt (load @ 0x4008_0000) |
| Kernel entry point | `src/main.rs` | PL011 UART output, panic handler |
| Build automation | `Makefile` | `build` / `run` / `clean` targets |

On first boot the kernel prints:

```
LahraCore-OS Initialized: Welcome Anas Lahraoui
```

---

## Project Structure

```
LahraCore-OS/
├── .cargo/
│   └── config.toml      # Cargo target + linker flags
├── src/
│   └── main.rs          # Kernel entry point (no_std, no_main)
├── boot.s               # AArch64 boot stub (assembly)
├── linker.ld            # Kernel linker script
├── Cargo.toml           # Crate manifest
├── Makefile             # Build & run automation
├── LICENSE
└── README.md
```

---

## Getting Started

### Prerequisites

```bash
# Install the AArch64 bare-metal Rust target
rustup target add aarch64-unknown-none

# Install QEMU (Ubuntu / Debian)
sudo apt install qemu-system-arm
```

### Build

```bash
make build
# or equivalently:
cargo build --release
```

### Run in QEMU

```bash
make run
# Exit QEMU:  Ctrl-A  X
```

Expected serial output:

```
LahraCore-OS Initialized: Welcome Anas Lahraoui
```

### Clean

```bash
make clean
```

---

## Architecture Vision

LahraCore-OS is designed around five transformative pillars:

---

### 1. Rust-Based Secure Microkernel

The kernel follows a strict microkernel architecture where only the absolute minimum runs in privileged mode:

- **Minimal Trusted Computing Base (TCB)** – memory management, IPC, and basic scheduling are the only kernel-space components.
- **Capability-Based Security** – every resource (memory region, device, IPC endpoint) is accessed through an unforgeable, typed capability token, eliminating ambient authority.
- **Rust Memory Safety** – the use of Rust's ownership model and the type system eliminates entire classes of vulnerabilities (use-after-free, buffer overflows, data races) at compile time rather than at runtime.
- **Formal Verification Targets** – critical paths (IPC fast-path, page-table walker) are designed for future verification using tools such as [Kani](https://github.com/model-checking/kani) or [Creusot](https://github.com/creusot-rs/creusot).
- **Minimal Privilege Separation** – device drivers, file systems, and network stacks run as isolated user-space servers communicating over a typed IPC channel, so a driver bug cannot compromise the kernel.

---

### 2. AI-Native Resource Management

Rather than relying on hand-crafted heuristics, LahraCore-OS embeds lightweight machine-learning models directly into the scheduler and memory manager:

- **Predictive CPU Scheduling** – a time-series model observes per-task CPU burst patterns and predicts the next burst length, enabling preemptive context switches _before_ a task exhausts its quantum and reducing tail latency.
- **Intelligent Cache Management** – an on-device neural cache-replacement policy learns access patterns per workload, outperforming LRU/LFU for mixed access profiles (streaming + random I/O).
- **Adaptive Memory Pressure Response** – the memory manager infers which pages are "cold" before a traditional page-fault storm occurs, pre-evicting them to keep the working set resident.
- **Energy-Aware Placement** – on heterogeneous SoCs (big.LITTLE / DynamIQ), the scheduler models per-core power-efficiency curves and places tasks on the most cost-effective core for their current load class.
- **Inference Runtime** – all models are quantised to INT8 and executed by a tiny, `no_std`-compatible inference engine embedded in kernel space, adding negligible latency.

---

### 3. Zero-Trust Immutable State

LahraCore-OS treats every piece of mutable state as a potential attack surface:

- **WASM Application Sandbox** – all user-space applications are compiled to WebAssembly and executed inside a capability-gated WASM runtime (targeting [wasmtime](https://wasmtime.dev/) or a custom `no_std` engine). A buggy or malicious application cannot access memory, files, or devices it was not explicitly granted.
- **Immutable System Image** – the core OS image is stored in a read-only, cryptographically signed partition. Integrity is verified at each boot via a lightweight measured-boot chain anchored in the CPU's TrustZone secure world.
- **Append-Only Audit Log** – every capability grant, IPC message, and system-call invocation is recorded in an append-only log backed by a Merkle tree; tampering is detectable.
- **Ephemeral Per-Application State** – application state lives in isolated, versioned sandboxes. "Upgrading" an application is a pure function: the new version starts with a snapshot of the old state, validated against a schema.
- **Formal Policy Language** – a declarative, formally-typed policy language (think a Rust-embedded DSL) describes which capabilities each application may request, enabling automated policy verification before installation.

---

### 4. Distributed Mesh Computing

Every device running LahraCore-OS is a first-class node in a self-organising mesh:

- **Peer-to-Peer Capability Delegation** – capabilities can be serialised, cryptographically signed, and delegated to remote nodes over a secure channel, enabling seamless distributed computation without a central authority.
- **Transparent Remote IPC** – the kernel's IPC abstraction is network-transparent; calling a service on a remote node looks identical to calling one locally, with latency hidden by a futures-based async runtime.
- **Distributed Shared Memory (DSM)** – a software DSM layer exposes a consistent view of selected memory regions across nodes, backed by a conflict-free replicated data type (CRDT) for automatic merge.
- **Resilient Task Migration** – the scheduler can checkpoint a running task (serialising its register state and memory pages) and migrate it to a less-loaded node, transparently re-attaching its capabilities.
- **Gossip-Based Service Discovery** – nodes advertise available services via a gossip protocol; the capability system ensures that advertisements are authenticated and cannot be spoofed.
- **Latency-Aware Placement** – a distributed version of the AI scheduler models network topology and places computation near the data it consumes.

---

### 5. Context-Aware Generative UI

The user interface layer adapts dynamically to the user's current context:

- **Semantic Intent Layer** – rather than exposing raw system calls to UI toolkits, LahraCore-OS offers a high-level, intention-based API ("open a document", "share this with that person") that the kernel resolves to appropriate capability grants.
- **Generative Layout Engine** – a lightweight on-device language model generates UI layouts in response to user intent and current context (screen size, ambient light, active tasks), producing accessible, task-optimised interfaces on the fly.
- **Context Graph** – the kernel maintains a live, privacy-preserving context graph: what the user is working on, which applications are active, environmental sensor data. UI components query this graph to adapt without polling.
- **Multimodal Input** – voice, gesture, gaze, and touch are first-class input channels; the intent layer fuses them into unified, disambiguated actions.
- **Privacy by Design** – the context graph is stored locally and only leaves the device in a differentially-private, aggregated form. Applications see only the subset of context they have been explicitly granted access to.

---

## Roadmap

| Milestone | Status | Description |
|-----------|--------|-------------|
| **M0** – Boot | ✅ Done | Boots on QEMU, prints to serial |
| **M1** – Memory Management | 🔲 Planned | Physical page allocator, virtual address space, page tables |
| **M2** – Interrupt Handling | 🔲 Planned | GIC-v2/v3 driver, timer interrupt, exception vectors |
| **M3** – Process & IPC | 🔲 Planned | Capability system, task creation, synchronous IPC |
| **M4** – WASM Runtime | 🔲 Planned | Embed a `no_std` WASM interpreter, capability-gated syscalls |
| **M5** – Drivers | 🔲 Planned | VirtIO block, VirtIO net, USB (user-space drivers) |
| **M6** – AI Scheduler | 🔲 Planned | INT8 inference engine, predictive scheduling policy |
| **M7** – Distributed Mesh | 🔲 Planned | Peer discovery, remote IPC, task migration |
| **M8** – Generative UI | 🔲 Planned | Context graph, intent API, on-device LLM layout engine |

---

## Contributing

Contributions, ideas, and feedback are warmly welcome. Please open an issue to discuss your idea before submitting a pull request.

---

## License

[MIT](LICENSE) © 2026 Anas Lahraoui
