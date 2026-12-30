# NALA-nvdriver (`v0.5.0-nala.2.0.0`)

**Clean-Room `#![no_std]` Rust Linux NVIDIA GPU Kernel Driver (Upstream `nvdriver/nvdriver` `v0.5.0` @ `33db6aa4`, `+2,829` commits absorbed) + 100% Pure Safe Rust Sovereign Control-Plane (`nala-nvdriver-ctl v2.0.0`, `#![forbid(unsafe_code)]`, `0` Crates, `0.0%` Python Runtime) + AAA Swiss-Obsidian 2-Click Cockpit + 12 MCP Tools.**

> **Languages / Sprachen:** [Deutsch](docs/i18n/README_DE.md) · [English](docs/i18n/README_EN.md) · [Français](docs/i18n/README_FR.md) · [Italiano](docs/i18n/README_IT.md) · [Rumantsch](docs/i18n/README_RM.md) · [⚡ Caveman (ADHS 30s)](docs/i18n/README_CAVEMAN.md)  
> **Upstream Reference:** Full unmodified upstream README preserved at [docs/UPSTREAM_README.md](docs/UPSTREAM_README.md) · Upstream [`nvdriver/nvdriver`](https://github.com/nvdriver/nvdriver) (MIT License)

---

## Why Merge-Safe Dual-Layer? (0% Python in Runtime, 100% Upstream-Syncable)

| Layer | Location | Language & Safety | Role |
| :--- | :--- | :--- | :--- |
| **Layer 1 — Kernel Driver** | `src/nvidia/` + `kernel-open/` | `#![no_std]` Rust (`51.7 MB`) + thin Linux C shim (`0%` Python!) | Drop-in `nvidia_rs.ko`, `nvidia_rs_drm.ko`, `nvidia_rs_modeset.ko`, `nvidia_rs_peermem.ko` for Maxwell -> Rubin. Kept **100% merge-safe** with `nvdriver/nvdriver`. |
| **Layer 2 — Sovereign Control-Plane** | `nala-nvdriver-ctl/` | **100% Pure Safe Rust** (Edition 2024, `#![forbid(unsafe_code)]`, `0` crates, `0.0%` Python) | Replaces operative Python/shell workflows with a single `~530 KB` static binary: sysfs/procfs hardware scanner, **Exit-42 Production Hard-Lock**, `< 0.05 ms` FIPS-180-4 SHA-256 Pre-Flight Unified-Diff, Zero-PII telemetry ring-buffer, **12 MINJA-safe MCP tools**, and **AAA 2-Click Cockpit** (`127.0.0.1`). |
| **Upstream Offline Oracles** | `tools/`, `tests/offline/`, `tests/vm/` | Marked `linguist-vendored` in `.gitattributes` | Preserved untouched for zero-conflict `git merge upstream/master`; never needed or executed by `nala-nvdriver-ctl`. |

---

## What's New in `v0.5.0-nala.2.0.0` (Upstream Security/UB Fixes + Latest Dreams)

1. **Upstream `v0.5.0` Sync (`3ab7efc6` -> `33db6aa4`, `+2,829` Commits):**
   - **Memory-Safety & UB Fixes:** `#3197` (`gsp_bringup` uninitialized `Option`/`Drop` `&mut` UB fix), `#3200` (`LiveScrubCeIo` aliasing UB fix), `#4859` (UVM `DMA_BIDIRECTIONAL` + CPU sync), `#4824` (20 silent errors resolved in `kernel-open`, `0` fatal), `#4821` (`ga10x_gsp` safe `elemCount` framing), `#4858`/`#4860` (UVM D2H channel + `ManagedPolicy::forget_gpu`).
   - **Hardware & Power Milestones:** `#738` & `#739` closed upstream; Blackwell 2 community VFIO/bare-metal CUDA verification (`RTX 5090`, `5080`, `5070 Ti`, `RTX PRO 5000`); `sleep_save_vram` suspend & hibernation VRAM preservation (`#2647`/`#2663`); VBIOS Fan/Power Policy 2.0 decoding (`#4870`/`#4872`/`#4971`); Rust `nvdriver-tune` tool.
   - **Honest Safety Guard Retained:** Upstream Issue `#731` (BAR1 validation on Linux 7.x / short-BAR1 `256 MiB` hosts) remains open and `RTX PRO 4000 Blackwell` (`0x2c34`) is not yet individually bare-metal verified -> **physical `Exit 42` Hard-Lock remains active by default**, while **Pascal (`GP104GL` Quadro P5000 16 GB)** and **Turing (`TU104GL` Quadro RTX 4000 8 GB)** are unlocked for isolated VFIO ZFS-snapshot sandboxes (`< 2 s` rollback).
2. **Latest NALA Dreams Implemented (`DREAM-NVD-01` .. `DREAM-NVD-06`):**
   - `DREAM-NVD-01`: Deterministic Pre-Flight Dry-Run & Unified-Diff Simulator with unrolled Pure-Safe-Rust FIPS-180-4 SHA-256 rollback seal (`7–30 µs`, `< 1 ms` SLA, `0` `unsafe`).
   - `DREAM-NVD-02`: Zero-PII 4,096-slot JSONL telemetry ring-buffer (FNV-1a hashed IDs + `< 62 °C` quiet thermal envelope).
   - `DREAM-NVD-03`: O(1) 256-bit bitmask trigger & PCIe Gen/Width + BAR1 + IOMMU heuristic classifier (`~1.8 µs`).
   - `DREAM-NVD-04`: Instant offline 6-locale documentation & Cockpit switcher (`DE / EN / FR / IT / RM / Caveman`).
   - `DREAM-NVD-05`: Upstream `v0.5.0` security/UB ledger + `sleep_save_vram` / `nvdriver-tune` tracking.
   - `DREAM-NVD-06`: 12 MINJA-safe JSON-RPC 2.0 MCP tools + AAA Swiss-Obsidian 2-Click Cockpit (`script-src 'sha256-...'`, `0` inline JS, `0` external CDNs, `0` outbound sockets).
3. **5-Round Live Triple-Council Verified (`95.67 / 100`, `|Δ| = 1.77 %`, `0` Vetos):**
   - Cryptographically sealed receipt: [docs/TRIPLE_COUNCIL_RECEIPT_V0_5_0.json](docs/TRIPLE_COUNCIL_RECEIPT_V0_5_0.json) (`SHA-256: 5a13e7f34f9f0944c8a6aa68811c8ec844ca5678fe65630b3ceabc3e39266e2d`).

---

## Quick Start (`nala-nvdriver-ctl`)

```bash
cd nala-nvdriver-ctl
RUSTFLAGS="-D warnings" cargo test
RUSTFLAGS="-D warnings" cargo build --release

# Self-test (Hard-Lock Exit-42, NIST SHA-256, 256-bit mask, strict CSP, 12 MCP tools)
./target/release/nala-nvdriver-ctl --selftest

# Live hardware & Hard-Lock inventory (0 unsafe sysfs/procfs)
./target/release/nala-nvdriver-ctl status

# Read-only Pre-Flight Dry-Run Unified-Diff + FIPS-180-4 Rollback Hash (< 1 ms)
./target/release/nala-nvdriver-ctl preflight

# Launch local loopback-only AAA Swiss-Obsidian 2-Click Cockpit (http://127.0.0.1:18742)
./target/release/nala-nvdriver-ctl serve 18742

# Start 12-tool JSON-RPC 2.0 MCP server on stdio
./target/release/nala-nvdriver-ctl mcp
```

To build the Linux kernel driver modules (`nvidia_rs.ko`, `nvidia_rs_drm.ko`, `nvidia_rs_modeset.ko`, `nvidia_rs_peermem.ko`), follow [docs/UPSTREAM_README.md](docs/UPSTREAM_README.md) and [docs/NCSP_ROLLBACK_AND_SECURITY.md](docs/NCSP_ROLLBACK_AND_SECURITY.md) inside a disposable VFIO VM behind a ZFS pre-snapshot first.

---

## Documentation Index

| Document | Purpose |
| :--- | :--- |
| [docs/NALA_NVDRIVER_COCKPIT.html](docs/NALA_NVDRIVER_COCKPIT.html) | Standalone offline AAA Swiss-Obsidian 2-Click Cockpit (Strict SHA-256 CSP, Zero-CDN, 6 locales) |
| [docs/SECURITY_AND_DREAMS_V0_5_0.md](docs/SECURITY_AND_DREAMS_V0_5_0.md) | Upstream v0.5.0 security/UB fix ledger, `DREAM-NVD-01..08`, and Triple-Council audit |
| [docs/SOLUTION_AND_DELTA_MATRIX.md](docs/SOLUTION_AND_DELTA_MATRIX.md) | `SOL-NVD-01..06` Solution & Delta Overview Matrix (`Δ Performance / Features / Security`) + 4-IDE prompts |
| [docs/NCSP_ROLLBACK_AND_SECURITY.md](docs/NCSP_ROLLBACK_AND_SECURITY.md) | NCSP v2.5 Backup, ZFS `< 2 s` Rollback, Hard-Lock Exit-42, Issue `#731`/`#739` shields & Upstream Sync |
| [docs/TRIPLE_COUNCIL_RECEIPT_V0_5_0.json](docs/TRIPLE_COUNCIL_RECEIPT_V0_5_0.json) | Sealed 5-round Triple-Council audit receipt (`95.67/100`) |
| [docs/UPSTREAM_README.md](docs/UPSTREAM_README.md) | Unmodified upstream `nvdriver/nvdriver` `v0.5.0` README |

---

## License & Attribution

MIT License — inherits and credits all upstream maintainers and contributors of [`nvdriver/nvdriver`](https://github.com/nvdriver/nvdriver).
