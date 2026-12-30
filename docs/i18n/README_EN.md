# NALA-nvdriver `v0.5.0-nala.2.0.0` (English)

> **Languages:** [Deutsch](README_DE.md) · **English** · [Français](README_FR.md) · [Italiano](README_IT.md) · [Rumantsch](README_RM.md) · [⚡ Caveman (ADHD)](README_CAVEMAN.md)

## Overview
**NALA-nvdriver** pairs the clean-room `#![no_std]` Rust Linux kernel driver **`nvdriver/nvdriver` (`v0.5.0`, commit `33db6aa4`, `+2,829` commits)** with the **100% Pure Safe Rust Sovereign Control-Plane `nala-nvdriver-ctl v2.0.0`** (`#![forbid(unsafe_code)]`, `0` external crates, `0.0%` runtime Python).

## Core Highlights & Security Architecture
- **Merge-Safe Dual-Layer:** Upstream kernel code (`src/nvidia/` + `kernel-open/`) remains 100% conflict-free for `git merge upstream/master`. Upstream offline Python/Java oracle harnesses are marked `linguist-vendored` in `.gitattributes`.
- **Upstream `v0.5.0` Security & UB Fixes Absorbed:** `#3197` (GSP heap `&mut` UB), `#3200` (`ce_scrub` aliasing UB), `#4859` (UVM `DMA_BIDIRECTIONAL`), `#4824` (20 silent-error fixes in `kernel-open`), `#4821` (`msgq elemCount`), `#738`/`#739` (closed), `#2647`/`#2663` (`sleep_save_vram` suspend/hibernation).
- **Physical Hard-Lock (`Exit 42`):** Protects unverified production GPUs (including `0x2c34` RTX PRO 4000 Blackwell while upstream Issue `#731` short-BAR1 validation remains open).
- **Pascal Rescue & Turing VFIO Sandbox:** Extends the life of `GP104GL` (Quadro P5000 16 GB GDDR5X) and `TU104GL` (Quadro RTX 4000 8 GB) on modern Linux `6.12–7.4+` behind `< 2 s` Proxmox ZFS snapshots, with GDDR5X timing profiles, mediated vGPU (`mdev`) without GRID timers, and native `/sys/class/hwmon`.
- **Latest Dreams (`DREAM-NVD-01..06`):** `< 0.05 ms` Pre-Flight Dry-Run Unified-Diff + FIPS-180-4 SHA-256 rollback seal, Zero-PII 4,096-slot telemetry ring buffer, O(1) 256-bit trigger mask, 12 MINJA-safe MCP tools, and AAA Swiss-Obsidian 2-Click Cockpit (`script-src 'sha256-...'`, `0` external CDNs).

## Quick Start
```bash
cd nala-nvdriver-ctl
RUSTFLAGS="-D warnings" cargo test && cargo build --release
./target/release/nala-nvdriver-ctl --selftest
./target/release/nala-nvdriver-ctl preflight
./target/release/nala-nvdriver-ctl serve 18742
```
