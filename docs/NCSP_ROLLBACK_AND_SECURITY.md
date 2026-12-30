# NCSP v2.5 Backup, ZFS Rollback, Security Gates & Merge-Safe Upstream Sync

## 1. Eiserne Sicherheits-Invarianten (`sHeriFF` & `TheStandart`)

1. **Production Hard-Lock (`Exit 42`):** `nala-nvdriver-ctl apply` prüft jedes NVIDIA PCI-Gerät über `/sys/bus/pci/devices/*`. Nicht-verifizierte Produktions-GPUs (insbesondere `0x2c34` RTX PRO 4000 Blackwell bei offenem Upstream-Issue `#731` / `256 MiB` BAR1) werden **physisch mit Exit-Code `42` blockiert**.
2. **Pure Safe Rust (`#![forbid(unsafe_code)]`, `0` Crates, `0.0 %` Python):** Die gesamte Control-Plane arbeitet deklarativ über Linux `sysfs`/`procfs` und besitzt **null `unsafe`-Blöcke** sowie **null ausgehende Netzwerk-Sockets** (Cockpit bindet strikt auf `127.0.0.1`).
3. **Strict SHA-256 CSP & Anti-AI-Slop UI:** Sowohl der lokale HTTP-Server als auch die exportierte Standalone-HTML-Datei berechnen kryptografische `sha256-...` Hashes für `<style>` und `<script>` (keine externen CDNs, kein `unsafe-inline`, keine DOM-HTML-Injection).
4. **Nala-Cat Quiet-Thermal Shield (`< 62 °C`):** Preflight blockiert automatisch, sobald eine GPU `>= 62.0 °C` meldet.
5. **Gate-7 Zero-PII Policy:** Vor jedem GitHub-Push wird das gesamte NALA-Verzeichnis inkl. Doku und Release-Archiven gegen private IPs, Benutzernamen, Tokens und Geheimnisse geprüft (`0/0/0 CLEAN`).

---

## 2. Proxmox VFIO Sandbox & `< 2 s` ZFS Rollback-Protokoll

Teste Kernel-Treiber-Builds (`nvidia_rs.ko`) **ausschliesslich** in einer isolierten VFIO-VM (z. B. mit `GP104GL` Quadro P5000 oder `TU104GL` Quadro RTX 4000):

```bash
# 1. Atomarer Pre-Snapshot VOR jeder Änderung (NCSP v2.5 Pflicht)
qm snapshot <VMID> pre_nvdriver_v050 --description "NCSP v2.5 Pre-nvdriver v0.5.0"

# 2. Pre-Flight Dry-Run & FIPS-180-4 Rollback-Hash prüfen
./nala-nvdriver-ctl preflight

# 3. Issue-#739 Defense-in-Depth PCI-Recovery bei fehlgeschlagenem GSP-Boot
modprobe -r nvidia_rs_drm nvidia_rs_modeset nvidia_rs_peermem nvidia_rs || true
echo 1 > /sys/bus/pci/devices/<BDF>/remove && sleep 1 && echo 1 > /sys/bus/pci/rescan
modprobe nvidia nvidia_uvm nvidia_modeset nvidia_drm

# 4. Sofort-Rollback der gesamten VM in < 2 Sekunden
qm rollback <VMID> pre_nvdriver_v050
```

---

## 3. Konfliktfreier Upstream-Sync (`nvdriver/nvdriver` -> `Master-MD/NALA-nvdriver`)

Weil `src/nvidia/` und `kernel-open/` zu 100 % unverändert bleiben und alle NALA-Komponenten isoliert unter `nala-nvdriver-ctl/` und `docs/i18n/` liegen, bleibt jeder Upstream-Update trivial:

```bash
git fetch upstream master --tags
git merge upstream/master
cd nala-nvdriver-ctl && RUSTFLAGS="-D warnings" cargo test && cargo build --release
```
