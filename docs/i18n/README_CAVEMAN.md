# ⚡ NALA-nvdriver `v0.5.0-nala.2.0.0` — 30-Sekunden Caveman Guide (ADHS-Fokus)

> **Sprachen:** [Deutsch](README_DE.md) · [English](README_EN.md) · [Français](README_FR.md) · [Italiano](README_IT.md) · [Rumantsch](README_RM.md) · **⚡ Caveman**

## Kurz & Direkt
1. **Was neu?** Upstream `nvdriver` auf **`v0.5.0`** (`+2'829` Commits!) aktualisiert. Alle grossen Sicherheits-/UB-Fixes (`#3197`, `#3200`, `#4859`, `#4824`, `#4821`, `#738`, `#739`, `sleep_save_vram`) sind drin!
2. **Kein Python?** Kernel = Rust (`#![no_std]`). NALA Control-Plane (`nala-nvdriver-ctl`) = **100 % Pure Safe Rust** (`0` Crates, `0` `unsafe`, `0.0 %` Python). Alte Upstream-Testskripte liegen stumm als `linguist-vendored`.
3. **Produktiv-Blackwell sicher?** **JA!** `RTX PRO 4000 Blackwell` (`0x2c34`) hat physischen **Exit-42 Hard-Lock**, weil `#731` (BAR1 auf Kernel 7.x) noch offen ist. Stock `nvidia-open` bleibt unberührt.
4. **Wo lohnt es sich JETZT?** Auf **Pascal (`Quadro P5000 16 GB`)** & **Turing (`Quadro RTX 4000 8 GB`)** in der isolierten Proxmox VFIO-VM mit `< 2 s` ZFS-Rollback!
5. **Was ist im Tool drin?**
   - `preflight`: Dry-Run Diff + SHA-256 Rollback-Hash in **`< 0.05 ms`**.
   - `serve 18742`: Offline AAA Swiss-Obsidian **2-Klick Cockpit** (*1. Klick -> Wollen Sie wirklich? -> Abbrechen / AUSFÜHREN*).
   - `mcp`: **12 sichere MCP-Tools** + **4-IDE Prompt-Compiler** (`Antigravity`, `Codex`, `ZCode`, `OpenCode`).

## 3 Befehle, fertig:
```bash
./nala-nvdriver-ctl --selftest     # Prüft Hard-Lock, SHA-256, CSP, 12 MCP-Tools
./nala-nvdriver-ctl preflight      # Zeigt Diff & ZFS-Rollback ohne Risiko
./nala-nvdriver-ctl serve 18742    # Öffnet 2-Klick Cockpit auf 127.0.0.1:18742
```
