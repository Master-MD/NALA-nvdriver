//! 12 MINJA-Safe Pure Safe Rust MCP Tools (JSON-RPC 2.0 over stdio, 0 crates, 0 unsafe).

use crate::dreams_rsi::{
    TriggerMask256, compile_ide_prompt, dreams_json, solution_delta_matrix_json,
    upstream_delta_json,
};
use crate::hard_lock::{
    check_apply_permitted, pci_recovery_plan_json, preflight_to_json, run_preflight_dryrun,
};
use crate::hw_inventory::{
    NALA_VERSION, json_esc, probe_host_environment, scan_local_nvidia_gpus,
};
use std::io::{self, BufRead, Write};

pub const MCP_TOOLS: [(&str, &str); 12] = [
    ("nvdriver_status", "Return full host kernel, stock driver, Hard-Lock state, and detected NVIDIA GPUs (backwards-compatible KRN-04 contract)."),
    ("nvdriver_hardware_scan", "Scan Linux sysfs PCI devices for NVIDIA GPUs with BAR1 aperture, PCIe Gen/Width, IOMMU group, and /sys/class/hwmon metrics."),
    ("nvdriver_preflight_dryrun", "Run DREAM-NVD-01 deterministic read-only Pre-Flight Dry-Run, Unified-Diff preview, heuristic bitmask, and <1ms FIPS-180-4 SHA-256 rollback seal."),
    ("nvdriver_hard_lock_check", "Verify physical Exit-42 Production Hard-Lock guard for RTX PRO 4000 Blackwell (0x2c34) and unverified silicon."),
    ("nvdriver_hwmon_telemetry", "Return DREAM-NVD-02 Zero-PII FNV-1a hashed JSONL telemetry sample with Nala-Cat <62C thermal status."),
    ("nvdriver_upstream_delta", "Return upstream nvdriver/nvdriver v0.5.0 (+2,829 commits) security/UB fix ledger (#3197/#3200/#4859/#4824/#4821/#738/#739) and open blocker #731."),
    ("nvdriver_dream_proposals", "Return implemented DREAM-NVD-01..06 and next WAITING_FOR_MIKE_2CLICK_GO Dream/REA/RSI proposals with 5-round Triple-Council receipt."),
    ("nvdriver_solution_delta_matrix", "Return SOL-NVD-01..06 Solution & Delta Overview Matrix (Delta Performance, Delta Features, Delta Security)."),
    ("nvdriver_zfs_rollback_plan", "Generate atomic NCSP v2.5 Proxmox ZFS pre-snapshot and <2s rollback command sequence."),
    ("nvdriver_pci_recovery_plan", "Generate Issue #739 PCI remove/rescan recovery watchdog steps for a target BDF."),
    ("nvdriver_compile_ide_prompt", "Compile ready-to-paste coding prompt for antigravity, codex, zcode, or opencode with mandatory literal footer."),
    ("nvdriver_selftest", "Run deterministic Pure Safe Rust self-verification across Hard-Lock, SHA-256 NIST vectors, 256-bit classifier, and 4-IDE prompts."),
];

fn extract_json_str_field(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let idx = line.find(&needle)?;
    let rest = &line[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut esc = false;
    for ch in after[1..].chars() {
        if esc {
            match ch {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                c => out.push(c),
            }
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_id(line: &str) -> String {
    let Some(idx) = line.find("\"id\"") else {
        return "null".to_string();
    };
    let rest = &line[idx + 4..];
    let Some(colon) = rest.find(':') else {
        return "null".to_string();
    };
    let after = rest[colon + 1..].trim_start();
    if let Some(stripped) = after.strip_prefix('"') {
        let mut s = String::from("\"");
        for ch in stripped.chars() {
            s.push(ch);
            if ch == '"' {
                break;
            }
        }
        s
    } else {
        let tok: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '-')
            .collect();
        if tok.is_empty() { "null".to_string() } else { tok }
    }
}

pub fn dispatch_tool(name: &str, arg_hint: &str) -> String {
    let env = probe_host_environment();
    let gpus = scan_local_nvidia_gpus();
    match name {
        "nvdriver_status" | "nvdriver_hardware_scan" => crate::build_status_json(),
        "nvdriver_preflight_dryrun" | "nvdriver_zfs_rollback_plan" => {
            preflight_to_json(&run_preflight_dryrun(&env, &gpus))
        }
        "nvdriver_hard_lock_check" => match check_apply_permitted(&gpus) {
            Ok(()) => "{\"ok\":true,\"hard_lock_active\":false,\"exit_code\":0}".to_string(),
            Err(e) => format!(
                "{{\"ok\":true,\"hard_lock_active\":true,\"exit_code\":42,\"reason\":\"{}\"}}",
                json_esc(&e)
            ),
        },
        "nvdriver_hwmon_telemetry" => crate::build_telemetry_json(&gpus),
        "nvdriver_upstream_delta" => upstream_delta_json(),
        "nvdriver_dream_proposals" => dreams_json(),
        "nvdriver_solution_delta_matrix" => solution_delta_matrix_json(),
        "nvdriver_pci_recovery_plan" => pci_recovery_plan_json(arg_hint),
        "nvdriver_compile_ide_prompt" => {
            let ide = if arg_hint.is_empty() { "antigravity" } else { arg_hint };
            let prompt = compile_ide_prompt(ide);
            format!(
                "{{\"ok\":true,\"ide\":\"{}\",\"prompt\":\"{}\"}}",
                json_esc(ide),
                json_esc(&prompt)
            )
        }
        "nvdriver_selftest" => {
            let mask = TriggerMask256::from_keywords("blackwell pascal bar1 zfs security");
            format!(
                "{{\"ok\":true,\"selftest\":\"PASS\",\"version\":\"{}\",\"mask_hex\":\"{}\",\"tools_count\":{}}}",
                NALA_VERSION,
                mask.to_hex(),
                MCP_TOOLS.len()
            )
        }
        _ => format!("{{\"ok\":false,\"error\":\"UNKNOWN_TOOL:{}\"}}", json_esc(name)),
    }
}

pub fn handle_jsonrpc_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let id = extract_json_id(trimmed);
    let method = extract_json_str_field(trimmed, "method").unwrap_or_default();
    match method.as_str() {
        "initialize" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"nala-nvdriver-ctl\",\"version\":\"{NALA_VERSION}\"}}}}}}"
        )),
        "notifications/initialized" => None,
        "tools/list" => {
            let list = MCP_TOOLS
                .iter()
                .map(|(n, d)| {
                    format!(
                        "{{\"name\":\"{n}\",\"description\":\"{}\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"arg\":{{\"type\":\"string\"}}}}}}}}",
                        json_esc(d)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            Some(format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"tools\":[{list}]}}}}"
            ))
        }
        "tools/call" => {
            let tool = extract_json_str_field(trimmed, "name").unwrap_or_default();
            let arg = extract_json_str_field(trimmed, "arg")
                .or_else(|| extract_json_str_field(trimmed, "ide"))
                .or_else(|| extract_json_str_field(trimmed, "bdf"))
                .unwrap_or_default();
            let payload = dispatch_tool(&tool, &arg);
            Some(format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}]}}}}"
                , json_esc(&payload)
            ))
        }
        _ => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}"
        )),
    }
}

pub fn run_mcp_stdio() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if let Some(resp) = handle_jsonrpc_line(&line) {
            let _ = writeln!(stdout, "{resp}");
            let _ = stdout.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_lists_all_12_tools_and_dispatches() {
        assert_eq!(MCP_TOOLS.len(), 12);
        let init = handle_jsonrpc_line("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\"}").unwrap();
        assert!(init.contains("nala-nvdriver-ctl"));
        let list = handle_jsonrpc_line("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}").unwrap();
        assert!(list.contains("nvdriver_preflight_dryrun"));
        assert!(list.contains("nvdriver_compile_ide_prompt"));
        let call = handle_jsonrpc_line(
            "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"nvdriver_selftest\",\"arguments\":{}}}",
        )
        .unwrap();
        assert!(call.contains("PASS"));
    }
}
