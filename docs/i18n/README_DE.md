# NALA-nvdriver `v0.5.0-nala.2.0.0` (Deutsch)

> **Sprachen:** **Deutsch** · [English](README_EN.md) · [Français](README_FR.md) · [Italiano](README_IT.md) · [Rumantsch](README_RM.md) · [⚡ Caveman (ADHS)](README_CAVEMAN.md)

## Überblick
**NALA-nvdriver** verbindet den Open-Source `#![no_std]` Rust Linux-Kernel-Treiber **`nvdriver/nvdriver` (`v0.5.0`, Commit `33db6aa4`, `+2'829` Commits)** mit der **100 % Pure-Safe-Rust Control-Plane `nala-nvdriver-ctl v2.0.0`** (`#![forbid(unsafe_code)]`, `0` externe Crates, `0.0 %` Python zur Laufzeit).

## Kern-Vorteile & Sicherheits-Architektur
- **Merge-Safe Dual-Layer:** Der Upstream-Kernel-Kern (`src/nvidia/` + `kernel-open/`) bleibt zu `100 %` konfliktfrei synchronisierbar (`git merge upstream/master`). Alle Upstream-Offline-Python-Skripte sind per `.gitattributes` als `linguist-vendored` markiert.
- **Absorbierte Upstream-Sicherheits- & UB-Fixes (`v0.5.0`):** `#3197` (GSP Heap `&mut` UB), `#3200` (`ce_scrub` Aliasing UB), `#4859` (UVM `DMA_BIDIRECTIONAL`), `#4824` (20 Silent-Error-Fixes in `kernel-open`), `#4821` (`msgq elemCount`), `#738`/`#739` (geschlossen), `#2647`/`#2663` (`sleep_save_vram` Suspend/Hibernation).
- **Physischer Hard-Lock (`Exit 42`):** Produktive Blackwell-Workstations (`0x2c34` RTX PRO 4000 Blackwell bei offenem Issue `#731` / `256 MiB` BAR1) bleiben physisch gegen versehentliches Überschreiben gesperrt.
- **Pascal-Rettung & Turing-Sandbox:** `Quadro P5000` (`GP104GL`, 16 GB GDDR5X) und `Quadro RTX 4000` (`TU104GL`, 8 GB) laufen isoliert in Proxmox VFIO-VMs hinter `< 2 s` ZFS-Snapshots inkl. GDDR5X-Tuning, `mdev`-vGPU ohne GRID-Lizenz-Timer und nativem `/sys/class/hwmon`.
- **Neueste Dreams (`DREAM-NVD-01..06`):** `< 0.05 ms` Pre-Flight Dry-Run Unified-Diff + FIPS-180-4 SHA-256 Rollback-Siegel, Zero-PII 4'096-Slot Ring-Buffer, O(1) 256-Bit Trigger-Index, 12 MINJA-sichere MCP-Tools und AAA Swiss-Obsidian 2-Klick Cockpit (Strict SHA-256 CSP, `0` CDNs).

## Schnellstart
```bash
cd nala-nvdriver-ctl
RUSTFLAGS="-D warnings" cargo test && cargo build --release
./target/release/nala-nvdriver-ctl --selftest
./target/release/nala-nvdriver-ctl preflight
./target/release/nala-nvdriver-ctl serve 18742
```

Siehe [SECURITY_AND_DREAMS_V0_5_0.md](../SECURITY_AND_DREAMS_V0_5_0.md), [SOLUTION_AND_DELTA_MATRIX.md](../SOLUTION_AND_DELTA_MATRIX.md) und [NCSP_ROLLBACK_AND_SECURITY.md](../NCSP_ROLLBACK_AND_SECURITY.md).
