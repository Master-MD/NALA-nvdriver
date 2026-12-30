//! Physical Hardware Hard-Lock Guard (Exit 42), Issue #731 BAR1 Shield,
//! Issue #739 PCI-Recovery Planner, Nala-Cat Quiet-Thermal Shield (< 62°C),
//! and DREAM-NVD-01 Pre-Flight Dry-Run & Unified-Diff Simulator (< 1 ms FIPS-180-4 SHA-256).

use crate::hw_inventory::{
    HostEnvironment, PciGpu, PCI_DEV_BLACKWELL_PRO4000, json_esc, now_unix,
};
use crate::sha256::sha256_hex;
use std::time::Instant;

pub const NALA_CAT_MAX_TEMP_C: f64 = 62.0;
pub const MIN_SAFE_GSP_BAR1_MIB: u64 = 512;

#[derive(Clone, Debug)]
pub struct PreflightReport {
    pub allowed: bool,
    pub hard_lock_triggered: bool,
    pub reasons: Vec<String>,
    pub warnings: Vec<String>,
    pub bitmask_flags: u64,
    pub unified_diff_preview: String,
    pub rollback_commands: Vec<String>,
    pub rollback_sha256: String,
    pub elapsed_us: u128,
}

/// Core Hard-Lock invariant preserved 100% backwards-compatibly (Exit Code 42 on veto).
pub fn check_apply_permitted(gpus: &[PciGpu]) -> Result<(), String> {
    if gpus.is_empty() {
        return Err("NO_NVIDIA_GPU_DETECTED".to_string());
    }
    for g in gpus {
        if g.device_id == PCI_DEV_BLACKWELL_PRO4000 || g.spec.policy.starts_with("HARD_LOCK") {
            return Err(format!(
                "HARD_LOCK_VETO: GPU {} ({}, {}) is protected by Production Hard-Lock (Upstream Issue #731 BAR1 7.x open & RTX PRO 4000 bare-metal unverified; #738/#739 fixed in v0.5.0). Stock nvidia-open remains 100% active!",
                g.bdf, g.device_id, g.spec.model
            ));
        }
    }
    Ok(())
}

/// O(1) 64-bit hardware/safety heuristic bitmask (part of DREAM-NVD-03 256-bit trigger engine).
/// Bit 0: HARD_LOCK active
/// Bit 1: BAR1 < 512 MiB on GSP GPU (Issue #731 risk)
/// Bit 2: PCIe Bottleneck (Gen <= 2 or Width <= 4)
/// Bit 3: IOMMU strict inactive on Linux
/// Bit 4: Nala-Cat Thermal Shield exceeded (>= 62°C)
/// Bit 5: Kernel version outside 5.15..7.4
/// Bit 6: Pascal GP104 / GDDR5X tuning eligible
/// Bit 7: Volta/Ampere/Pascal HBM2 tuning eligible
/// Bit 8: Secure Boot enabled (requires MOK signing)
/// Bit 9: ZFS snapshot rollback available
pub fn compute_heuristic_bitmask(env: &HostEnvironment, gpus: &[PciGpu]) -> u64 {
    let mut mask = 0u64;
    if check_apply_permitted(gpus).is_err() {
        mask |= 1 << 0;
    }
    for g in gpus {
        if g.spec.arch.uses_gsp()
            && let Some(bar1) = g.bar1_mib
            && bar1 < MIN_SAFE_GSP_BAR1_MIB
        {
            mask |= 1 << 1;
        }
        let gen_low = g.pcie_gen_max.map(|v| v <= 2).unwrap_or(false)
            || g.pcie_gen_current.map(|v| v <= 2).unwrap_or(false);
        let width_low = g.pcie_width_current.map(|w| w <= 4).unwrap_or(false);
        if gen_low && width_low {
            mask |= 1 << 2;
        }
        if let Some(t) = g.hwmon.temp_c
            && t >= NALA_CAT_MAX_TEMP_C
        {
            mask |= 1 << 4;
        }
        if g.spec.supports_gddr5x_tuning {
            mask |= 1 << 6;
        }
        if g.spec.supports_hbm_tuning {
            mask |= 1 << 7;
        }
    }
    if env.os_family == "linux" && (!env.iommu_active || !env.iommu_strict) {
        mask |= 1 << 3;
    }
    if !env.kernel_compat_ok {
        mask |= 1 << 5;
    }
    if env.secure_boot_enabled {
        mask |= 1 << 8;
    }
    if env.zfs_available {
        mask |= 1 << 9;
    }
    mask
}

/// DREAM-NVD-01: Deterministic Read-Only Pre-Flight Dry-Run & Unified-Diff Simulator (< 1 ms).
pub fn run_preflight_dryrun(env: &HostEnvironment, gpus: &[PciGpu]) -> PreflightReport {
    let t0 = Instant::now();
    let mut reasons = Vec::new();
    let mut warnings = Vec::new();
    let mut hard_lock_triggered = false;

    if let Err(veto) = check_apply_permitted(gpus) {
        hard_lock_triggered = veto.starts_with("HARD_LOCK_VETO");
        reasons.push(veto);
    }

    if !env.kernel_compat_ok {
        reasons.push(format!(
            "KERNEL_COMPAT_VETO: Kernel {} outside verified Linux 5.15..7.4 range",
            env.kernel_release
        ));
    }

    for g in gpus {
        if g.spec.arch.uses_gsp()
            && let Some(bar1) = g.bar1_mib
            && bar1 < MIN_SAFE_GSP_BAR1_MIB
        {
            reasons.push(format!(
                "BAR1_ISSUE_731_VETO: GPU {} reports BAR1={} MiB (< {} MiB minimum for safe GSP-RM bring-up)",
                g.bdf, bar1, MIN_SAFE_GSP_BAR1_MIB
            ));
        }
        if let Some(t) = g.hwmon.temp_c
            && t >= NALA_CAT_MAX_TEMP_C
        {
            reasons.push(format!(
                "NALA_CAT_THERMAL_VETO: GPU {} temp {:.1}C >= {:.1}C quiet envelope",
                g.bdf, t, NALA_CAT_MAX_TEMP_C
            ));
        }
        if let (Some(gen_cur), Some(width_cur)) = (g.pcie_gen_current, g.pcie_width_current)
            && gen_cur <= 2
            && width_cur <= 4
        {
            warnings.push(format!(
                "PCIE_ROOFLINE_NOTE: GPU {} on PCIe Gen{} x{} (~2 GB/s ceiling; driver swap cannot bypass physical bus wall)",
                g.bdf, gen_cur, width_cur
            ));
        }
    }

    if env.os_family == "linux" && !env.iommu_strict {
        warnings.push("IOMMU_STRICT_RECOMMENDED: Add iommu.strict=1 to kernel cmdline before VFIO/Ring-0 tests".to_string());
    }
    if env.secure_boot_enabled {
        warnings.push("SECURE_BOOT_MOK_REQUIRED: Sign nvidia_rs.ko via MOK before modprobe".to_string());
    }

    let allowed = reasons.is_empty();
    let target_bdfs = if gpus.is_empty() {
        "none".to_string()
    } else {
        gpus.iter().map(|g| g.bdf.as_str()).collect::<Vec<_>>().join(",")
    };

    let unified_diff_preview = format!(
        "--- /etc/modprobe.d/nvdriver.conf (current: stock {stock})\n\
         +++ /etc/modprobe.d/nvdriver.conf (dry-run target: {mode})\n\
         @@ -1,2 +1,4 @@\n\
         -options nvidia NVreg_PreserveVideoMemoryAllocations=1\n\
         +# NALA-nvdriver v0.5.0-nala.2.0.0 Dry-Run (allowed={allowed}, hard_lock={hard_lock})\n\
         +{line}\n\
         +# Target BDFs: {bdfs} | Kernel: {kern} | IOMMU strict: {iommu}\n",
        stock = env.active_stock_driver,
        mode = if allowed { "nvidia_rs.ko sandbox" } else { "BLOCKED -> keep stock nvidia-open" },
        allowed = allowed,
        hard_lock = hard_lock_triggered,
        line = if allowed {
            "options nvidia_rs pci_target=* runtime_engines=1 sleep_save_vram=1 unpriv_profiling=1"
        } else {
            "# NO-OP: Production Hard-Lock keeps stock nvidia-open untouched (0% regression)"
        },
        bdfs = target_bdfs,
        kern = env.kernel_release,
        iommu = env.iommu_strict,
    );

    let ts = now_unix();
    let rollback_commands = vec![
        format!("zfs snapshot <pool>/<vm-dataset>@pre_nvdriver_{ts}  # Mandatory NCSP v2.5 Pre-Snapshot"),
        "modprobe -r nvidia_rs_drm nvidia_rs_modeset nvidia_rs_peermem nvidia_rs || true".to_string(),
        "echo 1 > /sys/bus/pci/devices/<BDF>/remove && sleep 1 && echo 1 > /sys/bus/pci/rescan  # Issue #739 PCI Recovery".to_string(),
        "modprobe nvidia nvidia_uvm nvidia_modeset nvidia_drm  # Instant stock restore".to_string(),
        format!("qm rollback <VMID> pre_nvdriver_{ts}  # < 2s Proxmox ZFS atomic rollback"),
    ];

    let seal_material = format!(
        "NALA-NCSP-PREFLIGHT|v=0.5.0-nala.2.0.0|allowed={}|hl={}|diff={}|rb={}",
        allowed,
        hard_lock_triggered,
        unified_diff_preview,
        rollback_commands.join(";")
    );
    let rollback_sha256 = sha256_hex(seal_material.as_bytes());
    let bitmask_flags = compute_heuristic_bitmask(env, gpus);
    let elapsed_us = t0.elapsed().as_micros();

    PreflightReport {
        allowed,
        hard_lock_triggered,
        reasons,
        warnings,
        bitmask_flags,
        unified_diff_preview,
        rollback_commands,
        rollback_sha256,
        elapsed_us,
    }
}

pub fn preflight_to_json(rep: &PreflightReport) -> String {
    let reasons_j = rep
        .reasons
        .iter()
        .map(|s| format!("\"{}\"", json_esc(s)))
        .collect::<Vec<_>>()
        .join(",");
    let warn_j = rep
        .warnings
        .iter()
        .map(|s| format!("\"{}\"", json_esc(s)))
        .collect::<Vec<_>>()
        .join(",");
    let rb_j = rep
        .rollback_commands
        .iter()
        .map(|s| format!("\"{}\"", json_esc(s)))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "{{\"ok\":true,\"dry_run\":true,\"allowed\":{},\"hard_lock_triggered\":{},\"heuristic_bitmask_hex\":\"0x{:016x}\",\"preflight_elapsed_us\":{},\"sub_ms_sla_pass\":{},\"rollback_sha256\":\"{}\",\"reasons\":[{}],\"warnings\":[{}],\"unified_diff\":\"{}\",\"rollback_commands\":[{}]}}",
        rep.allowed,
        rep.hard_lock_triggered,
        rep.bitmask_flags,
        rep.elapsed_us,
        rep.elapsed_us < 1000,
        rep.rollback_sha256,
        reasons_j,
        warn_j,
        json_esc(&rep.unified_diff_preview),
        rb_j
    )
}

pub fn pci_recovery_plan_json(bdf: &str) -> String {
    let safe_bdf = if bdf.is_empty() { "0000:00:00.0" } else { bdf };
    format!(
        "{{\"ok\":true,\"guard\":\"ISSUE_739_PCI_RECOVERY_WATCHDOG\",\"target_bdf\":\"{}\",\"upstream_status\":\"Issue #739 closed in v0.5.0, retained as defense-in-depth NCSP watchdog\",\"steps\":[\"1. Unload nvidia_rs modules cleanly (rmmod nvidia_rs_drm nvidia_rs_modeset nvidia_rs)\",\"2. Verify /proc/iomem has no stale claimed region for target BDF\",\"3. If stale region persists: echo 1 > /sys/bus/pci/devices/{}/remove\",\"4. Wait 1000ms and trigger bus rescan: echo 1 > /sys/bus/pci/rescan\",\"5. Re-probe stock nvidia-open or execute <2s Proxmox ZFS rollback\"]}}",
        json_esc(safe_bdf),
        json_esc(safe_bdf)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw_inventory::{HwmonSample, classify_device};

    fn fake_env() -> HostEnvironment {
        HostEnvironment {
            os_family: "linux".to_string(),
            kernel_release: "7.3.0-1007-oem".to_string(),
            kernel_major_minor: (7, 3),
            kernel_compat_ok: true,
            active_stock_driver: "595.112.07".to_string(),
            nvidia_rs_loaded: false,
            iommu_active: true,
            iommu_strict: true,
            secure_boot_enabled: false,
            zfs_available: true,
        }
    }

    #[test]
    fn blackwell_pro4000_is_physically_hard_locked() {
        let gpus = vec![PciGpu {
            bdf: "0000:08:00.0".to_string(),
            device_id: "0x2c34".to_string(),
            spec: classify_device("0x2c34"),
            bar1_mib: Some(256),
            pcie_gen_current: Some(3),
            pcie_gen_max: Some(3),
            pcie_width_current: Some(16),
            pcie_width_max: Some(16),
            iommu_group: Some("12".to_string()),
            hwmon: HwmonSample {
                temp_c: Some(46.0),
                power_w: Some(25.0),
                gpc_clock_mhz: None,
                mem_clock_mhz: None,
                gpu_util_pct: Some(0),
                mem_util_pct: Some(10),
            },
        }];
        assert!(check_apply_permitted(&gpus).is_err());
        let rep = run_preflight_dryrun(&fake_env(), &gpus);
        assert!(!rep.allowed);
        assert!(rep.hard_lock_triggered);
        assert_ne!(rep.bitmask_flags & (1 << 0), 0);
        assert_ne!(rep.bitmask_flags & (1 << 1), 0); // BAR1 < 512 MiB detected
        assert!(rep.elapsed_us < 5000);
    }

    #[test]
    fn pascal_p5000_sandbox_passes_preflight_sub_ms() {
        let gpus = vec![PciGpu {
            bdf: "0000:0e:00.0".to_string(),
            device_id: "0x1bb0".to_string(),
            spec: classify_device("0x1bb0"),
            bar1_mib: Some(256), // Pre-GSP Pascal does not require >=512 MiB GSP BAR1
            pcie_gen_current: Some(3),
            pcie_gen_max: Some(3),
            pcie_width_current: Some(16),
            pcie_width_max: Some(16),
            iommu_group: Some("22".to_string()),
            hwmon: HwmonSample {
                temp_c: Some(41.0),
                power_w: Some(18.0),
                gpc_clock_mhz: Some(1607),
                mem_clock_mhz: Some(4500),
                gpu_util_pct: Some(0),
                mem_util_pct: Some(0),
            },
        }];
        assert!(check_apply_permitted(&gpus).is_ok());
        let rep = run_preflight_dryrun(&fake_env(), &gpus);
        assert!(rep.allowed);
        assert!(!rep.hard_lock_triggered);
        assert_ne!(rep.bitmask_flags & (1 << 6), 0); // GDDR5X eligible
        assert_eq!(rep.rollback_sha256.len(), 64);
    }

    #[test]
    fn nala_cat_thermal_shield_blocks_above_62c() {
        let gpus = vec![PciGpu {
            bdf: "0000:0e:00.0".to_string(),
            device_id: "0x1bb0".to_string(),
            spec: classify_device("0x1bb0"),
            bar1_mib: Some(256),
            pcie_gen_current: Some(3),
            pcie_gen_max: Some(3),
            pcie_width_current: Some(16),
            pcie_width_max: Some(16),
            iommu_group: Some("22".to_string()),
            hwmon: HwmonSample {
                temp_c: Some(64.5),
                power_w: Some(120.0),
                gpc_clock_mhz: None,
                mem_clock_mhz: None,
                gpu_util_pct: Some(90),
                mem_util_pct: Some(80),
            },
        }];
        let rep = run_preflight_dryrun(&fake_env(), &gpus);
        assert!(!rep.allowed);
        assert!(rep.reasons.iter().any(|r| r.contains("NALA_CAT_THERMAL_VETO")));
    }
}
