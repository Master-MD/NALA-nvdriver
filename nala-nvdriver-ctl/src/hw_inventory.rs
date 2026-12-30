//! Pure Safe Rust Hardware & Sysfs/Procfs Inventory (0 unsafe, 0 crates, 0% Python).
//! Classifies NVIDIA GPUs across Maxwell -> Rubin aligned with upstream nvdriver v0.5.0 (33db6aa4).

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const NALA_VERSION: &str = "0.5.0-nala.2.0.0";
pub const UPSTREAM_TAG: &str = "v0.5.0";
pub const UPSTREAM_COMMIT: &str = "33db6aa4";

pub const PCI_VENDOR_NVIDIA: &str = "0x10de";
pub const PCI_DEV_BLACKWELL_PRO4000: &str = "0x2c34"; // GB203GL — HARD-LOCKED ON PRODUCTION
pub const PCI_DEV_PASCAL_P5000: &str = "0x1bb0";      // GP104GL — Pascal Rescue (VFIO Sandbox)
pub const PCI_DEV_TURING_RTX4000: &str = "0x1eb1";    // TU104GL — Turing GSP (VFIO Sandbox)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuArch {
    Maxwell,
    Pascal,
    Volta,
    Turing,
    Ampere,
    Hopper,
    Ada,
    Blackwell1,
    Blackwell2,
    Rubin,
    Unknown,
}

impl GpuArch {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Maxwell => "Maxwell",
            Self::Pascal => "Pascal",
            Self::Volta => "Volta",
            Self::Turing => "Turing",
            Self::Ampere => "Ampere",
            Self::Hopper => "Hopper",
            Self::Ada => "Ada Lovelace",
            Self::Blackwell1 => "Blackwell 1",
            Self::Blackwell2 => "Blackwell 2",
            Self::Rubin => "Rubin",
            Self::Unknown => "Unknown",
        }
    }

    pub fn uses_gsp(self) -> bool {
        matches!(
            self,
            Self::Turing
                | Self::Ampere
                | Self::Hopper
                | Self::Ada
                | Self::Blackwell1
                | Self::Blackwell2
                | Self::Rubin
        )
    }
}

#[derive(Clone, Debug)]
pub struct ChipSpec {
    pub model: &'static str,
    pub die: &'static str,
    pub arch: GpuArch,
    pub policy: &'static str,
    pub upstream_status: &'static str,
    pub virtualization: &'static str,
    pub supports_gddr5x_tuning: bool,
    pub supports_hbm_tuning: bool,
}

#[derive(Clone, Debug)]
pub struct HwmonSample {
    pub temp_c: Option<f64>,
    pub power_w: Option<f64>,
    pub gpc_clock_mhz: Option<u32>,
    pub mem_clock_mhz: Option<u32>,
    pub gpu_util_pct: Option<u32>,
    pub mem_util_pct: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct PciGpu {
    pub bdf: String,
    pub device_id: String,
    pub spec: ChipSpec,
    pub bar1_mib: Option<u64>,
    pub pcie_gen_current: Option<u8>,
    pub pcie_gen_max: Option<u8>,
    pub pcie_width_current: Option<u8>,
    pub pcie_width_max: Option<u8>,
    pub iommu_group: Option<String>,
    pub hwmon: HwmonSample,
}

#[derive(Clone, Debug)]
pub struct HostEnvironment {
    pub os_family: String,
    pub kernel_release: String,
    pub kernel_major_minor: (u32, u32),
    pub kernel_compat_ok: bool,
    pub active_stock_driver: String,
    pub nvidia_rs_loaded: bool,
    pub iommu_active: bool,
    pub iommu_strict: bool,
    pub secure_boot_enabled: bool,
    pub zfs_available: bool,
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                out.push_str(&format!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out
}

pub fn classify_device(dev_id: &str) -> ChipSpec {
    match dev_id.trim().to_ascii_lowercase().as_str() {
        // Blackwell 2 — Production Hard-Lock vs. Community-Verified VFIO
        PCI_DEV_BLACKWELL_PRO4000 => ChipSpec {
            model: "RTX PRO 4000 Blackwell (GB203GL)",
            die: "GB203GL",
            arch: GpuArch::Blackwell2,
            policy: "HARD_LOCK_STOCK_ONLY_UNVERIFIED_BAR1_731",
            upstream_status: "25-50% offline/partial; #738/#739 closed, #731 BAR1 open; PRO 4000 bare-metal unverified",
            virtualization: "SR-IOV capable (stock nvidia-open recommended)",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        "0x2bb3" => ChipSpec {
            model: "RTX PRO 5000 Blackwell (GB202)",
            die: "GB202",
            arch: GpuArch::Blackwell2,
            policy: "SANDBOX_VFIO_ALLOWED_BLACKWELL_V050",
            upstream_status: "75% VFIO verified (#3818: 37/37 CUDA parity, pageable_memory_access=0)",
            virtualization: "SR-IOV / VFIO",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        "0x2b85" => ChipSpec {
            model: "GeForce RTX 5090 (GB202)",
            die: "GB202",
            arch: GpuArch::Blackwell2,
            policy: "SANDBOX_VFIO_ALLOWED_BLACKWELL_V050",
            upstream_status: "75% silicon verified (#1836: 37/37 CUDA parity + Ollama)",
            virtualization: "VFIO",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        "0x2c02" => ChipSpec {
            model: "GeForce RTX 5080 (GB203)",
            die: "GB203",
            arch: GpuArch::Blackwell2,
            policy: "SANDBOX_VFIO_ALLOWED_BLACKWELL_V050",
            upstream_status: "75% VFIO verified (#1981: GSP-RM 580.196.07 + CUDA)",
            virtualization: "VFIO",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        "0x2c05" => ChipSpec {
            model: "GeForce RTX 5070 Ti (GB203)",
            die: "GB203",
            arch: GpuArch::Blackwell2,
            policy: "SANDBOX_VFIO_ALLOWED_BLACKWELL_V050",
            upstream_status: "75% silicon verified (#1242/#896: clean unload + CUDA)",
            virtualization: "VFIO",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        // Pascal — Native Rust Pre-GSP Rescue (NVIDIA EOL bypass)
        PCI_DEV_PASCAL_P5000 => ChipSpec {
            model: "Quadro P5000 16GB Pascal (GP104GL)",
            die: "GP104GL",
            arch: GpuArch::Pascal,
            policy: "SANDBOX_VM261_ALLOWED_PASCAL_RESCUE",
            upstream_status: "75% Pre-GSP native Rust; GDDR5X timing + mdev vGPU + hwmon",
            virtualization: "Mediated vGPU (mdev RM 0xa080-0xa084, no hardware SR-IOV)",
            supports_gddr5x_tuning: true,
            supports_hbm_tuning: false,
        },
        "0x15f8" | "0x15f7" | "0x15f9" => ChipSpec {
            model: "Tesla P100 Pascal (GP100)",
            die: "GP100",
            arch: GpuArch::Pascal,
            policy: "SANDBOX_ALLOWED_PASCAL_HBM2",
            upstream_status: "75% verified (+22% BW / +7% tok/s via p100_hbm_ndiv)",
            virtualization: "Mediated vGPU (mdev)",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: true,
        },
        "0x1bb3" | "0x1b06" | "0x1b80" | "0x1b81" | "0x1b82" => ChipSpec {
            model: "Pascal GP102/GP104 (P4/GTX 1070-1080 Ti)",
            die: "GP102/GP104",
            arch: GpuArch::Pascal,
            policy: "SANDBOX_ALLOWED_PASCAL_RESCUE",
            upstream_status: "75% Pre-GSP native Rust + GDDR5X timing controller",
            virtualization: "Mediated vGPU (mdev)",
            supports_gddr5x_tuning: true,
            supports_hbm_tuning: false,
        },
        // Turing — GSP-RM bring-up
        PCI_DEV_TURING_RTX4000 => ChipSpec {
            model: "Quadro RTX 4000 8GB Turing (TU104GL)",
            die: "TU104GL",
            arch: GpuArch::Turing,
            policy: "SANDBOX_VM261_ALLOWED_TURING_GSP",
            upstream_status: "50-75% Proxmox VFIO bring-up (#544/#590 SEC2 scrubber)",
            virtualization: "Mediated vGPU (mdev RM 0xa080-0xa084, no hardware SR-IOV)",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        "0x1eb8" | "0x1f08" | "0x1e82" => ChipSpec {
            model: "Turing TU104/TU106 (T4 / RTX 2060 / 2080)",
            die: "TU104/TU106",
            arch: GpuArch::Turing,
            policy: "SANDBOX_ALLOWED_TURING_GSP",
            upstream_status: "75% CUDA parity on TU106 (#436); compute verified on TU104 (#1573)",
            virtualization: "Mediated vGPU (mdev)",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        // Volta — 100% Reference Silicon
        "0x1db1" | "0x1db4" | "0x1db5" | "0x1db6" | "0x1df4" => ChipSpec {
            model: "Volta GV100 (Tesla V100 / Quadro GV100 / CMP 100-210)",
            die: "GV100",
            arch: GpuArch::Volta,
            policy: "VERIFIED_SILICON_VOLTA_ALLOWED",
            upstream_status: "100% live silicon verified (+26.8% HBM2 BW via v100_hbm_ndiv=82)",
            virtualization: "Mediated vGPU (mdev) / NVLink 2.0",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: true,
        },
        // Ampere & Ada — Community verified
        "0x20b0" | "0x20b2" | "0x20f1" => ChipSpec {
            model: "Ampere GA100 (Tesla A100)",
            die: "GA100",
            arch: GpuArch::Ampere,
            policy: "SANDBOX_ALLOWED_AMPERE_HBM2E",
            upstream_status: "75% live 4x 80 GiB verified (#378) + HBM2e tuning",
            virtualization: "Hardware SR-IOV + MIG",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: true,
        },
        "0x2231" | "0x2204" | "0x2208" | "0x2504" => ChipSpec {
            model: "Ampere GA102/GA106 (RTX A4500 / 3090 / 3080 Ti / 3060)",
            die: "GA102/GA106",
            arch: GpuArch::Ampere,
            policy: "SANDBOX_ALLOWED_AMPERE_GSP",
            upstream_status: "75% verified (llama.cpp parity + Wayland/Vulkan on GA102/GA106)",
            virtualization: "VFIO / SR-IOV (workstation)",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        "0x2684" | "0x2882" | "0x28b8" => ChipSpec {
            model: "Ada Lovelace AD102/AD107 (RTX 4090 / 4060 / RTX 2000 Ada)",
            die: "AD102/AD107",
            arch: GpuArch::Ada,
            policy: "SANDBOX_ALLOWED_ADA_GSP",
            upstream_status: "75-100% live silicon verified (Stage 2 desktop on AD107 + CUDA parity)",
            virtualization: "VFIO / SR-IOV (workstation)",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
        _ => ChipSpec {
            model: "NVIDIA GPU (Generic / Unverified Silicon)",
            die: "UNKNOWN",
            arch: GpuArch::Unknown,
            policy: "HARD_LOCK_UNVERIFIED_SILICON",
            upstream_status: "Requires disposable VFIO VM bring-up first",
            virtualization: "Unknown",
            supports_gddr5x_tuning: false,
            supports_hbm_tuning: false,
        },
    }
}

pub fn parse_kernel_major_minor(release: &str) -> (u32, u32) {
    let mut parts = release.trim().split('.');
    let major = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let minor = parts
        .next()
        .map(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    (major, minor)
}

pub fn is_kernel_compat(major: u32, minor: u32) -> bool {
    (major == 5 && minor >= 15) || major == 6 || (major == 7 && minor <= 4)
}

pub fn parse_pcie_gen_from_speed(raw: &str) -> Option<u8> {
    let s = raw.trim().to_ascii_lowercase();
    if s.contains("32.0") || s.contains("32 ") {
        Some(5)
    } else if s.contains("16.0") || s.contains("16 ") {
        Some(4)
    } else if s.contains("8.0") || s.contains("8 ") {
        Some(3)
    } else if s.contains("5.0") || s.contains("5 ") {
        Some(2)
    } else if s.contains("2.5") {
        Some(1)
    } else {
        None
    }
}

/// Parses Linux sysfs `/sys/bus/pci/devices/<bdf>/resource` line 1 (BAR1 = Region 1 prefetchable VRAM aperture).
pub fn parse_bar1_mib_from_resource(resource_txt: &str) -> Option<u64> {
    // Typical NVIDIA PCI layout: line 0 = BAR0 (16 MiB MMIO), line 1 or 2 = BAR1 (64-bit prefetchable VRAM)
    let mut best_mib: Option<u64> = None;
    for (idx, line) in resource_txt.lines().enumerate() {
        if idx == 0 || idx > 4 {
            continue;
        }
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 3 {
            continue;
        }
        let start = u64::from_str_radix(cols[0].trim_start_matches("0x"), 16).ok()?;
        let end = u64::from_str_radix(cols[1].trim_start_matches("0x"), 16).ok()?;
        let flags = u64::from_str_radix(cols[2].trim_start_matches("0x"), 16).ok()?;
        // IORESOURCE_MEM (0x200) + IORESOURCE_PREFETCH (0x2000)
        if end > start && (flags & 0x2200) == 0x2200 {
            let size_bytes = (end - start).saturating_add(1);
            let mib = size_bytes / (1024 * 1024);
            if mib >= 32 {
                best_mib = Some(best_mib.map_or(mib, |prev| prev.max(mib)));
            }
        }
    }
    best_mib
}

fn read_u32_file(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse::<u32>().ok()
}

fn read_u8_file(path: &Path) -> Option<u8> {
    fs::read_to_string(path).ok()?.trim().parse::<u8>().ok()
}

fn read_hwmon(pci_dir: &Path) -> HwmonSample {
    let mut sample = HwmonSample {
        temp_c: None,
        power_w: None,
        gpc_clock_mhz: None,
        mem_clock_mhz: None,
        gpu_util_pct: None,
        mem_util_pct: None,
    };
    let Ok(rd) = fs::read_dir(pci_dir.join("hwmon")) else {
        return sample;
    };
    for entry in rd.flatten() {
        let dir = entry.path();
        if sample.temp_c.is_none()
            && let Ok(raw) = fs::read_to_string(dir.join("temp1_input"))
            && let Ok(milli) = raw.trim().parse::<f64>()
        {
            sample.temp_c = Some(milli / 1000.0);
        }
        if sample.power_w.is_none()
            && let Ok(raw) = fs::read_to_string(dir.join("power1_average"))
            && let Ok(micro) = raw.trim().parse::<f64>()
        {
            sample.power_w = Some(micro / 1_000_000.0);
        }
        if sample.gpc_clock_mhz.is_none() {
            sample.gpc_clock_mhz = read_u32_file(&dir.join("gpc_clock_mhz"));
        }
        if sample.mem_clock_mhz.is_none() {
            sample.mem_clock_mhz = read_u32_file(&dir.join("mem_clock_mhz"));
        }
        if sample.gpu_util_pct.is_none() {
            sample.gpu_util_pct = read_u32_file(&dir.join("gpu_util_pct"));
        }
        if sample.mem_util_pct.is_none() {
            sample.mem_util_pct = read_u32_file(&dir.join("mem_util_pct"));
        }
    }
    sample
}

pub fn scan_local_nvidia_gpus() -> Vec<PciGpu> {
    let mut gpus = Vec::new();
    let Ok(rd) = fs::read_dir("/sys/bus/pci/devices") else {
        return gpus;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        let vendor = fs::read_to_string(p.join("vendor"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if vendor != PCI_VENDOR_NVIDIA {
            continue;
        }
        let class_hex = fs::read_to_string(p.join("class"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if !class_hex.starts_with("0x0300") && !class_hex.starts_with("0x0302") {
            continue;
        }
        let dev_id = fs::read_to_string(p.join("device"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let spec = classify_device(&dev_id);
        let bar1_mib = fs::read_to_string(p.join("resource"))
            .ok()
            .and_then(|s| parse_bar1_mib_from_resource(&s));
        let pcie_gen_current = fs::read_to_string(p.join("current_link_speed"))
            .ok()
            .and_then(|s| parse_pcie_gen_from_speed(&s));
        let pcie_gen_max = fs::read_to_string(p.join("max_link_speed"))
            .ok()
            .and_then(|s| parse_pcie_gen_from_speed(&s));
        let pcie_width_current = read_u8_file(&p.join("current_link_width"));
        let pcie_width_max = read_u8_file(&p.join("max_link_width"));
        let iommu_group = fs::read_link(p.join("iommu_group"))
            .ok()
            .and_then(|l| l.file_name().map(|n| n.to_string_lossy().to_string()));
        let hwmon = read_hwmon(&p);

        gpus.push(PciGpu {
            bdf: entry.file_name().to_string_lossy().to_string(),
            device_id: dev_id,
            spec,
            bar1_mib,
            pcie_gen_current,
            pcie_gen_max,
            pcie_width_current,
            pcie_width_max,
            iommu_group,
            hwmon,
        });
    }
    gpus.sort_by(|a, b| a.bdf.cmp(&b.bdf));
    gpus
}

pub fn probe_host_environment() -> HostEnvironment {
    let os_family = std::env::consts::OS.to_string();
    let kernel_release = fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH));
    let kernel_major_minor = parse_kernel_major_minor(&kernel_release);
    let kernel_compat_ok = if os_family == "linux" {
        is_kernel_compat(kernel_major_minor.0, kernel_major_minor.1)
    } else {
        true
    };
    let active_stock_driver = fs::read_to_string("/proc/driver/nvidia/version")
        .ok()
        .and_then(|s| s.lines().next().map(|l| l.trim().to_string()))
        .unwrap_or_else(|| {
            if os_family == "linux" {
                "none-or-vfio".to_string()
            } else {
                "host-control-plane-only".to_string()
            }
        });
    let nvidia_rs_loaded = Path::new("/sys/module/nvidia_rs/initstate").exists();
    let iommu_active = Path::new("/sys/kernel/iommu_groups")
        .read_dir()
        .map(|mut rd| rd.next().is_some())
        .unwrap_or(false);
    let cmdline = fs::read_to_string("/proc/cmdline").unwrap_or_default();
    let iommu_strict = cmdline.contains("iommu.strict=1") || !cmdline.contains("iommu.passthrough=1");
    let secure_boot_enabled = Path::new("/sys/firmware/efi/efivars").exists()
        && fs::read_dir("/sys/firmware/efi/efivars")
            .ok()
            .and_then(|mut rd| {
                rd.find_map(|e| {
                    let e = e.ok()?;
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with("SecureBoot-") {
                        let bytes = fs::read(e.path()).ok()?;
                        return bytes.last().map(|&b| b == 1);
                    }
                    None
                })
            })
            .unwrap_or(false);
    let zfs_available = Path::new("/sbin/zfs").exists()
        || Path::new("/usr/sbin/zfs").exists()
        || Path::new("/usr/bin/zfs").exists();

    HostEnvironment {
        os_family,
        kernel_release,
        kernel_major_minor,
        kernel_compat_ok,
        active_stock_driver,
        nvidia_rs_loaded,
        iommu_active,
        iommu_strict,
        secure_boot_enabled,
        zfs_available,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_blackwell_pascal_turing_volta() {
        assert_eq!(classify_device("0x2c34").arch, GpuArch::Blackwell2);
        assert!(classify_device("0x2c34").policy.starts_with("HARD_LOCK"));
        assert_eq!(classify_device("0x1bb0").arch, GpuArch::Pascal);
        assert!(classify_device("0x1bb0").supports_gddr5x_tuning);
        assert_eq!(classify_device("0x1eb1").arch, GpuArch::Turing);
        assert_eq!(classify_device("0x1db1").arch, GpuArch::Volta);
        assert!(classify_device("0x1db1").supports_hbm_tuning);
    }

    #[test]
    fn parses_bar1_and_pcie_and_kernel() {
        let sample = "\
0x00000000fb000000 0x00000000fbffffff 0x0000000000040200
0x0000030010000000 0x000003001fffffff 0x000000000014220c
0x0000000000000000 0x0000000000000000 0x0000000000000000";
        assert_eq!(parse_bar1_mib_from_resource(sample), Some(256));
        assert_eq!(parse_pcie_gen_from_speed("8.0 GT/s PCIe"), Some(3));
        assert_eq!(parse_pcie_gen_from_speed("5.0 GT/s PCIe"), Some(2));
        assert_eq!(parse_kernel_major_minor("7.3.0-1007-oem"), (7, 3));
        assert!(is_kernel_compat(7, 3));
        assert!(is_kernel_compat(5, 15));
        assert!(!is_kernel_compat(5, 10));
    }
}
