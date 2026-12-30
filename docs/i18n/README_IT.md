# NALA-nvdriver `v0.5.0-nala.2.0.0` (Italiano)

> **Lingue:** [Deutsch](README_DE.md) · [English](README_EN.md) · [Français](README_FR.md) · **Italiano** · [Rumantsch](README_RM.md) · [⚡ Caveman](README_CAVEMAN.md)

## Panoramica
**NALA-nvdriver** unisce il driver kernel Linux open-source in `#![no_std]` Rust **`nvdriver/nvdriver` (`v0.5.0`, commit `33db6aa4`, `+2.829` commit)** al **Control-Plane sovrano 100 % Pure Safe Rust `nala-nvdriver-ctl v2.0.0`** (`#![forbid(unsafe_code)]`, `0` crate esterne, `0,0 %` Python in runtime).

## Punti di forza & Sicurezza
- **Dual-Layer Merge-Safe:** Il codice kernel upstream (`src/nvidia/` + `kernel-open/`) resta sincronizzabile al 100 % senza conflitti.
- **Fix di sicurezza e UB `v0.5.0` integrati:** `#3197`, `#3200`, `#4859`, `#4824`, `#4821`, `#738`, `#739` e `sleep_save_vram` (`#2647`/`#2663`).
- **Hard-Lock fisico (`Exit 42`):** Protegge le GPU Blackwell di produzione (`0x2c34`) finché `#731` (BAR1 Kernel 7.x) rimane aperto.
- **Salvataggio Pascal (`GP104GL`) & Sandbox Turing (`TU104GL`):** Sandbox VFIO su Proxmox con snapshot ZFS (`< 2 s` rollback), tuning GDDR5X, vGPU `mdev` senza timer GRID e telemetria `/sys/class/hwmon`.
- **Cockpit AAA 2-Clic & 12 Tool MCP:** CSP SHA-256 rigorosa (`0` CDN, `0` socket in uscita), Dry-Run Unified-Diff (`< 1 ms`), ring-buffer Zero-PII e compilatore prompt 4-IDE.

```bash
cd nala-nvdriver-ctl && RUSTFLAGS="-D warnings" cargo test && cargo build --release
./target/release/nala-nvdriver-ctl --selftest
```
