//! Pure Safe Rust Loopback-Only (127.0.0.1) HTTP Server & Standalone HTML Exporter
//! with real runtime-computed FIPS-180-4 SHA-256 CSP headers (0 unsafe-inline, 0 outbound sockets).

use crate::dreams_rsi::{
    compile_ide_prompt, dreams_json, solution_delta_matrix_json, upstream_delta_json,
};
use crate::hard_lock::{preflight_to_json, run_preflight_dryrun};
use crate::hw_inventory::{NALA_VERSION, json_esc, probe_host_environment, scan_local_nvidia_gpus};
use crate::sha256::csp_sha256_token;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

const COCKPIT_TEMPLATE: &str = include_str!("../web/cockpit.html");

pub fn build_bundle_json() -> String {
    let env = probe_host_environment();
    let gpus = scan_local_nvidia_gpus();
    let status = crate::build_status_json();
    let preflight = preflight_to_json(&run_preflight_dryrun(&env, &gpus));
    let matrix = solution_delta_matrix_json();
    let dreams = dreams_json();
    let upstream = upstream_delta_json();
    let prompts = format!(
        "{{\"antigravity\":\"{}\",\"codex\":\"{}\",\"zcode\":\"{}\",\"opencode\":\"{}\"}}",
        json_esc(&compile_ide_prompt("antigravity")),
        json_esc(&compile_ide_prompt("codex")),
        json_esc(&compile_ide_prompt("zcode")),
        json_esc(&compile_ide_prompt("opencode"))
    );
    format!(
        "{{\"status\":{status},\"preflight\":{preflight},\"matrix\":{matrix},\"dreams\":{dreams},\"upstream\":{upstream},\"prompts\":{prompts}}}"
    )
}

fn extract_tag_inner<'a>(html: &'a str, open_tag: &str, close_tag: &str) -> Option<&'a str> {
    let start = html.find(open_tag)? + open_tag.len();
    let end = html[start..].find(close_tag)? + start;
    Some(&html[start..end])
}

/// Renders the complete standalone HTML with real SHA-256 CSP tokens for both `<style>` and `<script>`.
pub fn render_cockpit_html() -> (String, String) {
    let bundle = build_bundle_json();
    // Neutralize any `</script` sequence inside JSON strings for strict HTML5 script-tag safety.
    let safe_bundle = bundle.replace("</", "<\\/");
    let with_data = COCKPIT_TEMPLATE.replace("__OFFLINE_SNAPSHOT_JSON__", &safe_bundle);

    let style_inner = extract_tag_inner(&with_data, "<style id=\"nala-style\">", "</style>")
        .unwrap_or("");
    let script_inner = extract_tag_inner(&with_data, "<script id=\"nala-script\">", "</script>")
        .unwrap_or("");

    let style_hash = csp_sha256_token(style_inner.as_bytes());
    let script_hash = csp_sha256_token(script_inner.as_bytes());

    let final_html = with_data
        .replace("__STYLE_SHA256__", &style_hash)
        .replace("__SCRIPT_SHA256__", &script_hash);
    let csp_header = format!(
        "default-src 'none'; style-src {style_hash}; script-src {script_hash}; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
    );
    (final_html, csp_header)
}

fn write_http(stream: &mut TcpStream, status: &str, content_type: &str, csp: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Content-Security-Policy: {csp}\r\n\
         X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\n\
         Referrer-Policy: no-referrer\r\n\
         X-NALA-Version: {NALA_VERSION}\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

pub fn serve_loopback(port: u16) -> Result<(), String> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).map_err(|e| format!("bind {addr} failed: {e}"))?;
    eprintln!(
        "[nala-nvdriver-ctl {NALA_VERSION}] AAA Swiss-Obsidian Cockpit listening strictly on http://{addr}/ (0 outbound sockets)"
    );
    for conn in listener.incoming().flatten() {
        let mut stream = conn;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]);
        let path = req
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .unwrap_or("/");
        let (html, csp) = render_cockpit_html();
        match path {
            "/" | "/index.html" => {
                write_http(&mut stream, "200 OK", "text/html; charset=utf-8", &csp, html.as_bytes());
            }
            "/api/bundle" => {
                let body = build_bundle_json();
                write_http(&mut stream, "200 OK", "application/json; charset=utf-8", "default-src 'none'", body.as_bytes());
            }
            "/api/status" => {
                let body = crate::build_status_json();
                write_http(&mut stream, "200 OK", "application/json; charset=utf-8", "default-src 'none'", body.as_bytes());
            }
            "/api/preflight" => {
                let env = probe_host_environment();
                let gpus = scan_local_nvidia_gpus();
                let body = preflight_to_json(&run_preflight_dryrun(&env, &gpus));
                write_http(&mut stream, "200 OK", "application/json; charset=utf-8", "default-src 'none'", body.as_bytes());
            }
            "/api/matrix" => {
                let body = solution_delta_matrix_json();
                write_http(&mut stream, "200 OK", "application/json; charset=utf-8", "default-src 'none'", body.as_bytes());
            }
            "/api/dreams" => {
                let body = dreams_json();
                write_http(&mut stream, "200 OK", "application/json; charset=utf-8", "default-src 'none'", body.as_bytes());
            }
            "/api/upstream" => {
                let body = upstream_delta_json();
                write_http(&mut stream, "200 OK", "application/json; charset=utf-8", "default-src 'none'", body.as_bytes());
            }
            _ => {
                write_http(&mut stream, "404 Not Found", "application/json; charset=utf-8", "default-src 'none'", b"{\"ok\":false,\"error\":\"NOT_FOUND\"}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cockpit_has_strict_sha256_csp_and_zero_inline_slop() {
        let (html, csp) = render_cockpit_html();
        assert!(csp.contains("script-src 'sha256-"));
        assert!(csp.contains("style-src 'sha256-"));
        assert!(!csp.contains("unsafe-inline"));
        assert!(!html.contains("__SCRIPT_SHA256__"));
        assert!(!html.contains("__STYLE_SHA256__"));
        assert!(!html.contains("innerHTML"));
        assert!(!html.contains("onclick="));
        assert!(!html.contains("https://cdn"));
    }
}
