# NALA-nvdriver `v0.5.0-nala.2.0.0` (Français)

> **Langues :** [Deutsch](README_DE.md) · [English](README_EN.md) · **Français** · [Italiano](README_IT.md) · [Rumantsch](README_RM.md) · [⚡ Caveman](README_CAVEMAN.md)

## Présentation
**NALA-nvdriver** associe le pilote noyau Linux open-source en `#![no_std]` Rust **`nvdriver/nvdriver` (`v0.5.0`, commit `33db6aa4`, `+2 829` commits)** au **plan de contrôle souverain 100 % Pure Safe Rust `nala-nvdriver-ctl v2.0.0`** (`#![forbid(unsafe_code)]`, `0` crate externe, `0,0 %` Python à l'exécution).

## Points clés & Sécurité
- **Architecture Dual-Layer Merge-Safe :** Le noyau upstream (`src/nvidia/` + `kernel-open/`) reste 100 % synchronisable sans conflit.
- **Correctifs de sécurité et d'UB `v0.5.0` absorbés :** `#3197`, `#3200`, `#4859`, `#4824`, `#4821`, `#738`, `#739`, `#2647`/`#2663` (`sleep_save_vram`).
- **Verrou matériel physique (`Exit 42`) :** Protège automatiquement les GPU Blackwell de production (`0x2c34`) tant que le ticket `#731` (BAR1 Kernel 7.x) reste ouvert.
- **Sauvetage Pascal (`GP104GL`) & Sandbox Turing (`TU104GL`) :** Isolation VFIO Proxmox + instantanés ZFS (`< 2 s` rollback), réglage GDDR5X, vGPU `mdev` sans minuterie GRID et télémétrie `/sys/class/hwmon`.
- **Cockpit AAA 2-Clics & 12 Outils MCP :** CSP SHA-256 stricte (`0` CDN, `0` socket sortant), simulateur Dry-Run Unified-Diff (`< 1 ms`), télémétrie Zero-PII et compilateur de prompts 4-IDE.

```bash
cd nala-nvdriver-ctl && RUSTFLAGS="-D warnings" cargo test && cargo build --release
./target/release/nala-nvdriver-ctl --selftest
```
