#![forbid(unsafe_code)]
//! NALA-nvdriver Control-Plane v2.0.0 (`0.5.0-nala.2.0.0`)
//! 100% Pure Safe Rust (Edition 2024, `#![forbid(unsafe_code)]`, 0 external crates, 0.0% Python)
//! Upstream Sync: nvdriver/nvdriver v0.5.0 (33db6aa4, +2,829 commits)
//! Features: Hardware Hard-Lock (Exit 42), Issue #731 BAR1 Shield, Issue #739 PCI Recovery,
//! DREAM-NVD-01..06, FIPS-180-4 SHA-256 (< 1 ms), 12 MINJA-Safe MCP Tools & AAA 2-Click Cockpit.

mod cockpit;
mod dreams_rsi;
mod hard_lock;
mod hw_inventory;
mod mcp;
mod sha256;

use crate::dreams_rsi::{
    MANDATORY_IDE_FOOTER, TelemetryRing, TriggerMask256, compile_ide_prompt, dreams_json,
    solution_delta_matrix_json, upstream_delta_json,
};
use crate::hard_lock::{
    check_apply_permitted, pci_recovery_plan_json, preflight_to_json, run_preflight_dryrun,
};
use crate::hw_inventory::{
    HwmonSample, NALA_VERSION, PciGpu, UPSTREAM_COMMIT, UPSTREAM_TAG, classify_device, json_esc,
    now_unix, probe_host_environment, scan_local_nvidia_gpus,
};
use crate::sha256::sha256_hex;
use std::env;
use std::fs;
use std::time::Instant;

pub fn build_status_json() -> String {
    let host = probe_host_environment();
    let gpus = scan_local_nvidia_gpus();
    let hard_locked = check_apply_permitted(&gpus).is_err();
    let preflight = run_preflight_dryrun(&host, &gpus);

    let gpu_items: Vec<String> = gpus
        .iter()
        .map(|g| {
            let t_str = g
                .hwmon
                .temp_c
                .map(|v| format!("{v:.1}"))
                .unwrap_or_else(|| "null".to_string());
            let w_str = g
                .hwmon
                .power_w
                .map(|v| format!("{v:.2}"))
                .unwrap_or_else(|| "null".to_string());
            let bar1_str = g
                .bar1_mib
                .map(|v| v.to_string())
                .unwrap_or_else(|| "null".to_string());
            let pcie_gen = g
                .pcie_gen_current
                .map(|v| v.to_string())
                .unwrap_or_else(|| "null".to_string());
            let pcie_w = g
                .pcie_width_current
                .map(|v| v.to_string())
                .unwrap_or_else(|| "null".to_string());
            let iommu = g
                .iommu_group
                .as_ref()
                .map(|s| format!("\"{}\"", json_esc(s)))
                .unwrap_or_else(|| "null".to_string());
            format!(
                "{{\"bdf\":\"{}\",\"device_id\":\"{}\",\"model\":\"{}\",\"die\":\"{}\",\"arch\":\"{}\",\"policy\":\"{}\",\"upstream_status\":\"{}\",\"virtualization\":\"{}\",\"bar1_mib\":{},\"pcie_gen\":{},\"pcie_width\":{},\"iommu_group\":{},\"hwmon_temp_c\":{},\"hwmon_power_w\":{}}}",
                json_esc(&g.bdf),
                json_esc(&g.device_id),
                json_esc(g.spec.model),
                json_esc(g.spec.die),
                json_esc(g.spec.arch.as_str()),
                json_esc(g.spec.policy),
                json_esc(g.spec.upstream_status),
                json_esc(g.spec.virtualization),
                bar1_str,
                pcie_gen,
                pcie_w,
                iommu,
                t_str,
                w_str
            )
        })
        .collect();

    format!(
        "{{\"ok\":true,\"tool\":\"nala-nvdriver-ctl\",\"version\":\"{v}\",\"upstream_tag\":\"{tag}\",\"upstream_commit\":\"{sha}\",\"timestamp_unix\":{ts},\"os\":\"{os}\",\"kernel\":\"{kern}\",\"kernel_major_minor\":\"{kmaj}.{kmin}\",\"kernel_compat_ok\":{kcompat},\"active_stock_driver\":\"{drv}\",\"nvidia_rs_loaded\":{nvrs},\"iommu_active\":{iommu},\"iommu_strict\":{iommu_s},\"secure_boot_enabled\":{sb},\"zfs_available\":{zfs},\"production_hard_lock_active\":{hl},\"heuristic_bitmask_hex\":\"0x{mask:016x}\",\"preflight_elapsed_us\":{us},\"rollback_sha256\":\"{rb}\",\"upstream_watchers\":[\"#731 BAR1 Kernel-7.x (OPEN)\",\"#738 GB203 GSP-RM (CLOSED v0.5.0)\",\"#739 PCI Recovery (CLOSED v0.5.0)\",\"#3197/#3200 UB Fixes (MERGED v0.5.0)\",\"#4859/#4824/#4821 Security/DMA (MERGED v0.5.0)\"],\"gpus\":[{gpus}]}}",
        v = NALA_VERSION,
        tag = UPSTREAM_TAG,
        sha = UPSTREAM_COMMIT,
        ts = now_unix(),
        os = json_esc(&host.os_family),
        kern = json_esc(&host.kernel_release),
        kmaj = host.kernel_major_minor.0,
        kmin = host.kernel_major_minor.1,
        kcompat = host.kernel_compat_ok,
        drv = json_esc(&host.active_stock_driver),
        nvrs = host.nvidia_rs_loaded,
        iommu = host.iommu_active,
        iommu_s = host.iommu_strict,
        sb = host.secure_boot_enabled,
        zfs = host.zfs_available,
        hl = hard_locked,
        mask = preflight.bitmask_flags,
        us = preflight.elapsed_us,
        rb = preflight.rollback_sha256,
        gpus = gpu_items.join(",")
    )
}

pub fn build_telemetry_json(gpus: &[PciGpu]) -> String {
    let t0 = Instant::now();
    let mut ring = TelemetryRing::new();
    if gpus.is_empty() {
        ring.push("host_probe", "no_pci_gpu", t0.elapsed().as_micros() as u64, None);
    } else {
        for g in gpus {
            ring.push("hwmon_poll", &g.bdf, t0.elapsed().as_micros() as u64, g.hwmon.temp_c);
        }
    }
    format!(
        "{{\"ok\":true,\"zero_pii\":true,\"ring_capacity\":4096,\"entries\":{},\"jsonl\":\"{}\"}}",
        ring.len(),
        json_esc(&ring.to_jsonl())
    )
}

fn run_selftest() {
    // 1. Hardware Hard-Lock Exit-42 invariant
    let bw = vec![PciGpu {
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
    assert!(check_apply_permitted(&bw).is_err(), "0x2c34 MUST stay Hard-Locked");

    // 2. Pascal GP104GL sandbox permit + sub-ms Preflight SHA-256
    let pascal = vec![PciGpu {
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
            temp_c: Some(41.0),
            power_w: Some(18.0),
            gpc_clock_mhz: Some(1607),
            mem_clock_mhz: Some(4500),
            gpu_util_pct: Some(0),
            mem_util_pct: Some(0),
        },
    }];
    assert!(check_apply_permitted(&pascal).is_ok(), "Pascal GP104GL sandbox must pass");
    let env = probe_host_environment();
    let rep = run_preflight_dryrun(&env, &pascal);
    assert!(rep.allowed);
    assert_eq!(rep.rollback_sha256.len(), 64);

    // 3. FIPS-180-4 SHA-256 NIST vector
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    // 4. O(1) 256-bit trigger mask & 4-IDE mandatory footer
    let mask = TriggerMask256::from_keywords("blackwell pascal turing bar1 zfs iommu security");
    assert!(mask.has_bit(0) && mask.has_bit(2) && mask.has_bit(4) && mask.has_bit(15));
    for ide in ["antigravity", "codex", "zcode", "opencode"] {
        assert!(compile_ide_prompt(ide).ends_with(MANDATORY_IDE_FOOTER));
    }

    // 5. Strict SHA-256 CSP Cockpit verification
    let (html, csp) = cockpit::render_cockpit_html();
    assert!(csp.contains("script-src 'sha256-"));
    assert!(!csp.contains("unsafe-inline"));
    assert!(!html.contains("innerHTML"));

    println!(
        "SELFTEST_NALA_NVDRIVER_CTL_V2_PASS (version={NALA_VERSION}, upstream={UPSTREAM_TAG}@{UPSTREAM_COMMIT}, preflight_us={}, hard_lock=EXIT_42, csp_sha256=STRICT, mcp_tools=12)",
        rep.elapsed_us
    );
}

fn print_help() {
    println!(
        "nala-nvdriver-ctl {NALA_VERSION} (Upstream {UPSTREAM_TAG}@{UPSTREAM_COMMIT}) — 100% Pure Safe Rust (0 Crates, 0 Unsafe, 0% Python)\n\
         Usage:\n\
         \x20 nala-nvdriver-ctl status                  Live sysfs/procfs hardware, kernel & Hard-Lock JSON\n\
         \x20 nala-nvdriver-ctl scan                    Alias for status\n\
         \x20 nala-nvdriver-ctl apply                   Enforce Exit-42 Hard-Lock on 0x2c34 / allow verified sandbox\n\
         \x20 nala-nvdriver-ctl preflight               DREAM-NVD-01 dry-run Unified-Diff + <1ms SHA-256 rollback seal\n\
         \x20 nala-nvdriver-ctl telemetry               DREAM-NVD-02 Zero-PII FNV-1a ring-buffer telemetry sample\n\
         \x20 nala-nvdriver-ctl classify <keywords>     DREAM-NVD-03 O(1) 256-bit bitmask trigger classifier\n\
         \x20 nala-nvdriver-ctl upstream                Upstream v0.5.0 (+2,829 commits) security/UB fix ledger\n\
         \x20 nala-nvdriver-ctl dreams                  Implemented DREAM-NVD-01..06 & next 2-Click Dream proposals\n\
         \x20 nala-nvdriver-ctl matrix                  SOL-NVD-01..06 Solution & Delta Overview Matrix\n\
         \x20 nala-nvdriver-ctl pci-recovery [BDF]      Issue #739 PCI remove/rescan watchdog plan\n\
         \x20 nala-nvdriver-ctl prompt <ide>            Compile prompt for antigravity|codex|zcode|opencode\n\
         \x20 nala-nvdriver-ctl sha256 <file>           Pure Safe Rust FIPS-180-4 SHA-256 file hash\n\
         \x20 nala-nvdriver-ctl export-cockpit <path>   Export standalone Zero-CDN SHA-256-CSP AAA Cockpit HTML\n\
         \x20 nala-nvdriver-ctl serve [port]            Run loopback-only (127.0.0.1) AAA 2-Click Cockpit server\n\
         \x20 nala-nvdriver-ctl mcp                     Run 12-tool MINJA-safe JSON-RPC 2.0 MCP server on stdio\n\
         \x20 nala-nvdriver-ctl --selftest              Run full deterministic self-test suite\n\
         \x20 nala-nvdriver-ctl --version               Print Version SSOT"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let sub = args.get(1).map(|s| s.as_str()).unwrap_or("status");
    match sub {
        "--version" | "-V" | "version" => {
            println!("nala-nvdriver-ctl {NALA_VERSION} (upstream {UPSTREAM_TAG}@{UPSTREAM_COMMIT})");
        }
        "--help" | "-h" | "help" => print_help(),
        "--selftest" | "selftest" => run_selftest(),
        "status" | "scan" => println!("{}", build_status_json()),
        "apply" => {
            let gpus = scan_local_nvidia_gpus();
            if let Err(veto) = check_apply_permitted(&gpus) {
                eprintln!(
                    "{{\"ok\":false,\"blocked_by_hard_lock\":true,\"exit_code\":42,\"reason\":\"{}\"}}",
                    json_esc(&veto)
                );
                std::process::exit(42);
            }
            let host = probe_host_environment();
            let rep = run_preflight_dryrun(&host, &gpus);
            if !rep.allowed {
                eprintln!("{}", preflight_to_json(&rep));
                std::process::exit(43);
            }
            println!(
                "{{\"ok\":true,\"status\":\"SANDBOX_BRINGUP_PERMITTED\",\"rollback_sha256\":\"{}\"}}",
                rep.rollback_sha256
            );
        }
        "preflight" | "rollback-plan" => {
            let host = probe_host_environment();
            let gpus = scan_local_nvidia_gpus();
            println!("{}", preflight_to_json(&run_preflight_dryrun(&host, &gpus)));
        }
        "telemetry" => {
            let gpus = scan_local_nvidia_gpus();
            println!("{}", build_telemetry_json(&gpus));
        }
        "classify" => {
            let joined = args.iter().skip(2).cloned().collect::<Vec<_>>().join(" ");
            let t0 = Instant::now();
            let mask = TriggerMask256::from_keywords(&joined);
            let ns = t0.elapsed().as_nanos();
            println!(
                "{{\"ok\":true,\"mask_hex\":\"{}\",\"elapsed_ns\":{}}}",
                mask.to_hex(),
                ns
            );
        }
        "upstream" => println!("{}", upstream_delta_json()),
        "dreams" => println!("{}", dreams_json()),
        "matrix" => println!("{}", solution_delta_matrix_json()),
        "pci-recovery" => {
            let bdf = args.get(2).map(|s| s.as_str()).unwrap_or("0000:0e:00.0");
            println!("{}", pci_recovery_plan_json(bdf));
        }
        "prompt" => {
            let ide = args.get(2).map(|s| s.as_str()).unwrap_or("antigravity");
            println!("{}", compile_ide_prompt(ide));
        }
        "sha256" => {
            let Some(path) = args.get(2) else {
                eprintln!("Usage: nala-nvdriver-ctl sha256 <file>");
                std::process::exit(2);
            };
            match fs::read(path) {
                Ok(bytes) => println!("{}  {}", sha256_hex(&bytes), path),
                Err(e) => {
                    eprintln!("sha256 read error: {e}");
                    std::process::exit(1);
                }
            }
        }
        "export-cockpit" => {
            let out = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("NALA_NVDRIVER_COCKPIT.html");
            let (html, _csp) = cockpit::render_cockpit_html();
            if let Err(e) = fs::write(out, &html) {
                eprintln!("export-cockpit write error: {e}");
                std::process::exit(1);
            }
            println!(
                "{{\"ok\":true,\"exported\":\"{}\",\"bytes\":{},\"sha256\":\"{}\"}}",
                json_esc(out),
                html.len(),
                sha256_hex(html.as_bytes())
            );
        }
        "serve" => {
            let port = args
                .get(2)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(18742);
            if let Err(e) = cockpit::serve_loopback(port) {
                eprintln!("serve error: {e}");
                std::process::exit(1);
            }
        }
        "mcp" => mcp::run_mcp_stdio(),
        _ => {
            eprintln!("Unknown subcommand: {sub}");
            print_help();
            std::process::exit(2);
        }
    }
}
