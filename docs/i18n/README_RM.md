# NALA-nvdriver `v0.5.0-nala.2.0.0` (Rumantsch)

> **Linguas:** [Deutsch](README_DE.md) · [English](README_EN.md) · [Français](README_FR.md) · [Italiano](README_IT.md) · **Rumantsch** · [⚡ Caveman](README_CAVEMAN.md)

## Survista
**NALA-nvdriver** cumbinescha il driver da kernel Linux open-source en `#![no_std]` Rust **`nvdriver/nvdriver` (`v0.5.0`, commit `33db6aa4`, `+2'829` commits)** cun la **Control-Plane suverana 100 % Pure Safe Rust `nala-nvdriver-ctl v2.0.0`** (`#![forbid(unsafe_code)]`, `0` crates externas, `0.0 %` Python en il runtime).

## Punts centrals & Segirezza
- **Dual-Layer Merge-Safe:** Il cor dal kernel (`src/nvidia/` + `kernel-open/`) resta 100 % cumpatibel cun `git merge upstream/master`.
- **Correcturas da segirezza `v0.5.0`:** `#3197`, `#3200`, `#4859`, `#4824`, `#4821`, `#738`, `#739` e `sleep_save_vram` (`#2647`/`#2663`).
- **Hard-Lock fisic (`Exit 42`):** Protegia GPUs Blackwell da producziun (`0x2c34`) fin che `#731` (BAR1 Kernel 7.x) è schlià.
- **Spendrament Pascal (`GP104GL`) & Sandbox Turing (`TU104GL`):** Tests isolads en VM VFIO cun snapshots ZFS (`< 2 s` rollback), tuning GDDR5X, vGPU `mdev` senza timer GRID e telemetria `/sys/class/hwmon`.
- **Cockpit AAA 2-Clics & 12 Tools MCP:** CSP SHA-256 stricta (`0` CDNs), Dry-Run Unified-Diff (`< 1 ms`), telemetria Zero-PII e compilader da prompts 4-IDE.

```bash
cd nala-nvdriver-ctl && RUSTFLAGS="-D warnings" cargo test && cargo build --release
./target/release/nala-nvdriver-ctl --selftest
```
