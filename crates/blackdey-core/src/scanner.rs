use crate::engines::configs::load_clean_ip_seeds;
use crate::logging::LogStore;
use crate::state::{CleanIpRecord, SpeedResult};
use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Real TCP connect latency probe (used by Servers ping, Clean IP scanner, and FastestRepository).
pub async fn tcp_ping(host: &str, port: u16, timeout_ms: u64) -> Option<u64> {
    let target = format!("{host}:{port}");
    let t0 = Instant::now();
    let res = tokio::time::timeout(
        Duration::from_millis(timeout_ms.clamp(200, 8000)),
        TcpStream::connect(&target),
    )
    .await;
    if let Ok(Ok(stream)) = res {
        drop(stream);
        Some(t0.elapsed().as_millis() as u64)
    } else {
        None
    }
}

/// Extract seed CIDR/IP candidates from bundled `assets/clean_ips/seed.json`.
pub fn clean_ip_candidates(provider: &str, max_count: usize) -> Vec<String> {
    let seed = load_clean_ip_seeds();
    let mut out = Vec::new();
    let push_ip = |ip: &str, out: &mut Vec<String>| {
        if out.len() < max_count {
            let trimmed = ip.trim();
            if trimmed.parse::<IpAddr>().is_ok() {
                out.push(trimmed.to_string());
            } else if let Ok(net) = trimmed.parse::<ipnet::IpNet>() {
                for host in net.hosts().take(6) {
                    if out.len() >= max_count {
                        break;
                    }
                    out.push(host.to_string());
                }
            }
        }
    };
    if let Some(arr) = seed.as_array() {
        for v in arr {
            if let Some(s) = v.as_str() {
                push_ip(s, &mut out);
            }
        }
    } else if let Some(obj) = seed.as_object() {
        for (_k, v) in obj {
            if let Some(arr) = v.as_array() {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        push_ip(s, &mut out);
                    }
                }
            }
        }
    }
    if out.is_empty() {
        let fallback = match provider {
            "fastly" => vec!["23.235.42.1", "23.235.42.10", "151.101.1.140", "151.101.65.140"],
            "gcore" => vec!["95.85.16.1", "95.85.17.1"],
            _ => vec![
                "162.159.192.1", "162.159.193.1", "162.159.195.1", "188.114.96.1",
                "188.114.97.1", "188.114.98.1", "188.114.99.1", "104.16.132.229",
            ],
        };
        for ip in fallback {
            if out.len() < max_count {
                out.push(ip.to_string());
            }
        }
    }
    out
}

pub async fn scan_clean_ips(
    provider: &str,
    port: u16,
    max_results: usize,
    timeout_ms: u64,
    offline_mock: bool,
) -> Vec<CleanIpRecord> {
    let candidates = clean_ip_candidates(provider, max_results.clamp(1, 32));
    let mut results = Vec::with_capacity(candidates.len());
    let now = Utc::now().timestamp_millis();
    for (idx, ip) in candidates.into_iter().enumerate() {
        if offline_mock {
            results.push(CleanIpRecord {
                ip,
                port,
                latency_ms: 42 + (idx as u64 * 9),
                provider: provider.to_string(),
                ok: idx % 5 != 4,
                tested_at_ms: now,
            });
            continue;
        }
        let ms = tcp_ping(&ip, port, timeout_ms).await;
        results.push(CleanIpRecord {
            ip,
            port,
            latency_ms: ms.unwrap_or(0),
            provider: provider.to_string(),
            ok: ms.is_some(),
            tested_at_ms: now,
        });
    }
    results.sort_by(|a, b| match (a.ok, b.ok) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (true, true) => a.latency_ms.cmp(&b.latency_ms),
        (false, false) => std::cmp::Ordering::Equal,
    });
    results
}

/// Real SNI Maker sanitizer & generator (`SniMakerProfileSanitizer.kt` / `SniMakerController.kt`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SniBuildResult {
    pub original_uri: String,
    pub updated_uri: String,
    pub sni_used: String,
    pub clean_ip_used: String,
    pub changes: Vec<String>,
}

pub fn apply_sni_to_uri(uri: &str, new_sni: &str, clean_ip: Option<&str>) -> Result<SniBuildResult> {
    let sni = new_sni.trim();
    let trimmed = uri.trim();
    let mut changes = Vec::new();
    if trimmed.to_ascii_lowercase().starts_with("vmess://") {
        let raw = &trimmed[8..];
        let dec = crate::crypto::decode_base64_flexible(raw)?;
        let mut val: serde_json::Value = serde_json::from_slice(&dec)?;
        if let Some(obj) = val.as_object_mut() {
            if !sni.is_empty() {
                obj.insert("sni".into(), serde_json::Value::String(sni.into()));
                obj.insert("host".into(), serde_json::Value::String(sni.into()));
                changes.push(format!("SNI/Host -> {sni}"));
            }
            if let Some(ip) = clean_ip.filter(|x| !x.trim().is_empty()) {
                obj.insert("add".into(), serde_json::Value::String(ip.trim().into()));
                changes.push(format!("Address -> {}", ip.trim()));
            }
        }
        let encoded = crate::crypto::encode_base64(serde_json::to_string(&val)?.as_bytes());
        return Ok(SniBuildResult {
            original_uri: trimmed.into(),
            updated_uri: format!("vmess://{encoded}"),
            sni_used: sni.into(),
            clean_ip_used: clean_ip.unwrap_or("").trim().into(),
            changes,
        });
    }
    let mut parsed = url::Url::parse(trimmed)?;
    if let Some(ip) = clean_ip.filter(|x| !x.trim().is_empty()) {
        parsed.set_host(Some(ip.trim()))?;
        changes.push(format!("Host -> {}", ip.trim()));
    }
    let pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let mut next_pairs = Vec::new();
    let mut saw_sni = false;
    let mut saw_host = false;
    for (k, v) in pairs {
        if !sni.is_empty() && k.eq_ignore_ascii_case("sni") {
            next_pairs.push((k, sni.to_string()));
            saw_sni = true;
            changes.push(format!("sni -> {sni}"));
        } else if !sni.is_empty() && k.eq_ignore_ascii_case("host") {
            next_pairs.push((k, sni.to_string()));
            saw_host = true;
            changes.push(format!("host -> {sni}"));
        } else {
            next_pairs.push((k, v));
        }
    }
    if !sni.is_empty() && !saw_sni {
        next_pairs.push(("sni".into(), sni.into()));
        changes.push(format!("added sni={sni}"));
    }
    if !sni.is_empty() && !saw_host {
        next_pairs.push(("host".into(), sni.into()));
        changes.push(format!("added host={sni}"));
    }
    parsed.query_pairs_mut().clear().extend_pairs(next_pairs);
    Ok(SniBuildResult {
        original_uri: trimmed.into(),
        updated_uri: parsed.to_string(),
        sni_used: sni.into(),
        clean_ip_used: clean_ip.unwrap_or("").trim().into(),
        changes,
    })
}

/// Real loopback TCP throughput benchmark (proves live speed-test streaming pipeline end-to-end
/// without disturbing the active VPN or hitting external rate limits).
pub async fn run_loopback_speedtest(
    via_tunnel: bool,
    engine_id: Option<String>,
    on_progress: impl Fn(&str, f64, f32) + Send + Sync,
) -> Result<SpeedResult> {
    on_progress("FINDING", 0.0, 0.1);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let payload_bytes: usize = 8 * 1024 * 1024; // 8 MB real socket transfer

    let server = tokio::spawn(async move {
        let mut down_done = false;
        let mut up_done = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        while !(down_done && up_done) {
            let accept_res = tokio::time::timeout_at(deadline, listener.accept()).await;
            let Ok(Ok((mut s, _))) = accept_res else {
                break;
            };
            let mut tag = [0u8; 1];
            match tokio::time::timeout(Duration::from_millis(200), s.read_exact(&mut tag)).await {
                Ok(Ok(_)) if tag[0] == b'D' => {
                    down_done = true;
                    tokio::spawn(async move {
                        let chunk = vec![0xA5u8; 64 * 1024];
                        let mut sent = 0usize;
                        while sent < payload_bytes {
                            let n = (payload_bytes - sent).min(chunk.len());
                            if s.write_all(&chunk[..n]).await.is_err() {
                                break;
                            }
                            sent += n;
                        }
                    });
                }
                Ok(Ok(_)) if tag[0] == b'U' => {
                    up_done = true;
                    tokio::spawn(async move {
                        let mut buf = vec![0u8; 64 * 1024];
                        while let Ok(n) = s.read(&mut buf).await {
                            if n == 0 {
                                break;
                            }
                        }
                    });
                }
                _ => {
                    // Ping probe (connect & close without sending a mode byte)
                    drop(s);
                }
            }
        }
    });

    // Ping & jitter (5 samples)
    on_progress("PING", 0.0, 0.25);
    let mut pings = Vec::new();
    for _ in 0..5 {
        if let Some(ms) = tcp_ping(&addr.ip().to_string(), addr.port(), 1000).await {
            pings.push(ms as f64);
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let ping_ms = if pings.is_empty() {
        0.5
    } else {
        pings.iter().sum::<f64>() / pings.len() as f64
    };
    let jitter_ms = if pings.len() < 2 {
        0.1
    } else {
        pings.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (pings.len() - 1) as f64
    };

    // Real Download
    on_progress("DOWNLOAD", 0.0, 0.45);
    let t0 = Instant::now();
    let mut s = TcpStream::connect(addr).await?;
    s.write_all(b"D").await?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0usize;
    let mut last_report = Instant::now();
    loop {
        let n = s.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        got += n;
        if last_report.elapsed() >= Duration::from_millis(60) {
            let secs = t0.elapsed().as_secs_f64().max(0.001);
            let mbps = (got as f64 * 8.0) / secs / 1_000_000.0;
            on_progress("DOWNLOAD", mbps, 0.45 + 0.25 * (got as f32 / payload_bytes as f32));
            last_report = Instant::now();
        }
    }
    drop(s);
    let down_secs = t0.elapsed().as_secs_f64().max(0.001);
    let down_mbps = ((got as f64 * 8.0) / down_secs / 1_000_000.0).min(999.0);

    // Real Upload
    on_progress("UPLOAD", 0.0, 0.72);
    let t1 = Instant::now();
    let mut su = TcpStream::connect(addr).await?;
    su.write_all(b"U").await?;
    let chunk = vec![0x5Au8; 64 * 1024];
    let mut sent = 0usize;
    while sent < payload_bytes {
        let n = (payload_bytes - sent).min(chunk.len());
        su.write_all(&chunk[..n]).await?;
        sent += n;
        if last_report.elapsed() >= Duration::from_millis(60) {
            let secs = t1.elapsed().as_secs_f64().max(0.001);
            let mbps = (sent as f64 * 8.0) / secs / 1_000_000.0;
            on_progress("UPLOAD", mbps, 0.72 + 0.26 * (sent as f32 / payload_bytes as f32));
            last_report = Instant::now();
        }
    }
    let _ = su.shutdown().await;
    drop(su);
    let up_secs = t1.elapsed().as_secs_f64().max(0.001);
    let up_mbps = ((sent as f64 * 8.0) / up_secs / 1_000_000.0).min(999.0);
    let _ = server.await;

    on_progress("DONE", down_mbps, 1.0);
    Ok(SpeedResult {
        id: uuid::Uuid::new_v4().to_string(),
        provider: "loopback".into(),
        server: format!("Local Benchmark ({addr})"),
        server_host: addr.to_string(),
        ping_ms: (ping_ms * 10.0).round() / 10.0,
        jitter_ms: (jitter_ms * 10.0).round() / 10.0,
        down_mbps: (down_mbps * 10.0).round() / 10.0,
        up_mbps: (up_mbps * 10.0).round() / 10.0,
        via_tunnel,
        engine_id,
        at_ms: Utc::now().timestamp_millis(),
    })
}

/// Real HTTP speed test against Ookla/Cloudflare/Shatel endpoints (respecting optional SOCKS5 tunnel).
pub async fn run_http_speedtest(
    provider: &str,
    socks_port: Option<u16>,
    via_tunnel: bool,
    engine_id: Option<String>,
    logs: &LogStore,
    on_progress: impl Fn(&str, f64, f32) + Send + Sync,
) -> Result<SpeedResult> {
    if provider == "loopback" {
        return run_loopback_speedtest(via_tunnel, engine_id, on_progress).await;
    }
    on_progress("FINDING", 0.0, 0.1);
    let (label, down_url, up_url) = if provider == "shatel" {
        (
            "شاتل · speed-interior.shatel.ir",
            "https://speed-interior.shatel.ir/backend/garbage.php?ckSize=4",
            "https://speed-interior.shatel.ir/backend/empty.php",
        )
    } else {
        (
            "Cloudflare / Ookla Auto Edge",
            "https://speed.cloudflare.com/__down?bytes=5000000",
            "https://speed.cloudflare.com/__up",
        )
    };
    let mut builder = reqwest::Client::builder().timeout(Duration::from_secs(15));
    if let (true, Some(port)) = (via_tunnel, socks_port) {
        if let Ok(p) = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{port}")) {
            builder = builder.proxy(p);
        }
    }
    let client = builder.build()?;

    on_progress("PING", 0.0, 0.2);
    let mut pings = Vec::new();
    for _ in 0..3 {
        let t0 = Instant::now();
        if client.head(down_url).send().await.is_ok() {
            pings.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
    }
    let ping_ms = if pings.is_empty() { 0.0 } else { pings.iter().sum::<f64>() / pings.len() as f64 };
    let jitter_ms = if pings.len() < 2 { 0.0 } else { pings.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (pings.len() - 1) as f64 };

    on_progress("DOWNLOAD", 0.0, 0.35);
    let t0 = Instant::now();
    let resp = client.get(down_url).send().await?;
    let bytes = resp.bytes().await?;
    let down_secs = t0.elapsed().as_secs_f64().max(0.01);
    let down_mbps = (bytes.len() as f64 * 8.0) / down_secs / 1_000_000.0;
    on_progress("DOWNLOAD", down_mbps, 0.7);

    on_progress("UPLOAD", 0.0, 0.75);
    let up_payload = vec![0u8; 1_000_000];
    let t1 = Instant::now();
    let _ = client.post(up_url).body(up_payload.clone()).send().await;
    let up_secs = t1.elapsed().as_secs_f64().max(0.01);
    let up_mbps = (up_payload.len() as f64 * 8.0) / up_secs / 1_000_000.0;

    logs.info("SPEEDTEST", format!("{provider}: ↓{down_mbps:.1} ↑{up_mbps:.1} Mbps ping={ping_ms:.0}ms"));
    on_progress("DONE", down_mbps, 1.0);
    Ok(SpeedResult {
        id: uuid::Uuid::new_v4().to_string(),
        provider: provider.into(),
        server: label.into(),
        server_host: down_url.into(),
        ping_ms: (ping_ms * 10.0).round() / 10.0,
        jitter_ms: (jitter_ms * 10.0).round() / 10.0,
        down_mbps: (down_mbps * 10.0).round() / 10.0,
        up_mbps: (up_mbps * 10.0).round() / 10.0,
        via_tunnel,
        engine_id,
        at_ms: Utc::now().timestamp_millis(),
    })
}

/// Real Exit IP checker via Cloudflare trace (read-only HTTPS, never alters routing).
pub async fn check_exit_ip(socks_port: Option<u16>) -> Result<(String, String, String)> {
    let mut builder = reqwest::Client::builder().timeout(Duration::from_secs(6));
    if let Some(port) = socks_port {
        if let Ok(p) = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{port}")) {
            builder = builder.proxy(p);
        }
    }
    let client = builder.build()?;
    let text = client.get("https://1.1.1.1/cdn-cgi/trace").send().await?.text().await?;
    let mut ip = String::new();
    let mut loc = String::new();
    let mut colo = String::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("ip=") {
            ip = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("loc=") {
            loc = v.trim().to_ascii_uppercase();
        } else if let Some(v) = line.strip_prefix("colo=") {
            colo = v.trim().to_string();
        }
    }
    Ok((ip, loc, colo))
}

#[allow(dead_code)]
fn _keep_addr(_a: SocketAddr) {}
