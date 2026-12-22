use crate::assets::Assets;
use crate::crypto::{decode_base64_flexible, sha256_hex};
use crate::i18n::{jalali_to_gregorian, normalize_digits};
use anyhow::{anyhow, Result};
use chrono::{TimeZone, Utc};
use flate2::read::GzDecoder;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{BufRead, BufReader};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::Path;
use std::sync::OnceLock;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyProtocol {
    Vless,
    Vmess,
    Trojan,
    Shadowsocks,
    Ssr,
    Socks,
    Http,
    Wireguard,
    Hysteria2,
    Tuic,
    Juicity,
    Mieru,
    Snell,
    AnyTls,
    Naive,
}

impl ProxyProtocol {
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Vless => "vless",
            Self::Vmess => "vmess",
            Self::Trojan => "trojan",
            Self::Shadowsocks => "shadowsocks",
            Self::Ssr => "ssr",
            Self::Socks => "socks",
            Self::Http => "http",
            Self::Wireguard => "wireguard",
            Self::Hysteria2 => "hysteria2",
            Self::Tuic => "tuic",
            Self::Juicity => "juicity",
            Self::Mieru => "mieru",
            Self::Snell => "snell",
            Self::AnyTls => "anytls",
            Self::Naive => "naive",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProxyProfile {
    pub id: String,
    pub name: String,
    pub protocol: ProxyProtocol,
    pub server: String,
    pub port: u16,
    pub uuid_or_password: String,
    pub method: String,
    pub network: String, // "tcp" | "ws" | "grpc" | "httpupgrade" | "xhttp" | "h2" | "quic" | "kcp"
    pub security: String, // "none" | "tls" | "reality"
    pub sni: String,
    pub host: String,
    pub path: String,
    pub service_name: String,
    pub alpn: String,
    pub fingerprint: String,
    pub public_key: String,
    pub short_id: String,
    pub flow: String,
    pub allow_insecure: bool,
    pub subscription_id: Option<String>,
    pub country_code: String,
    pub raw_uri: String,
    pub latency_ms: Option<u64>,
    pub last_tested_ms: i64,
    pub extra: BTreeMap<String, String>,
}

impl Default for ProxyProfile {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Unnamed".into(),
            protocol: ProxyProtocol::Vless,
            server: String::new(),
            port: 443,
            uuid_or_password: String::new(),
            method: String::new(),
            network: "tcp".into(),
            security: "none".into(),
            sni: String::new(),
            host: String::new(),
            path: String::new(),
            service_name: String::new(),
            alpn: String::new(),
            fingerprint: "chrome".into(),
            public_key: String::new(),
            short_id: String::new(),
            flow: String::new(),
            allow_insecure: false,
            subscription_id: None,
            country_code: String::new(),
            raw_uri: String::new(),
            latency_ms: None,
            last_tested_ms: 0,
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Subscription {
    pub id: String,
    pub name: String,
    pub url: String,
    pub is_private: bool,
    pub update_interval_hours: u32,
    pub last_updated_ms: i64,
    pub last_error: Option<String>,
    pub used_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub remaining_bytes: Option<u64>,
    pub expire_epoch_secs: Option<i64>,
    pub profile_count: usize,
    pub unsupported_count: usize,
    pub support_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProfileLibrary {
    pub profiles: Vec<ProxyProfile>,
    pub subscriptions: Vec<Subscription>,
}

impl ProfileLibrary {
    pub fn load_or_default(path: &Path) -> Self {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(lib) = serde_json::from_str::<Self>(&text) {
                return lib;
            }
        }
        Self::default()
    }

    pub fn save_atomic(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn add_uri_batch(&mut self, text: &str, subscription_id: Option<String>) -> (usize, usize) {
        let (parsed, unsupported) = parse_subscription_content(text);
        let mut added = 0;
        for mut p in parsed {
            p.subscription_id = subscription_id.clone();
            if p.country_code.is_empty() {
                p.country_code = detect_country_from_text(&p.name)
                    .or_else(|| {
                        p.server
                            .parse::<IpAddr>()
                            .ok()
                            .and_then(|ip| OfflineGeoIp::global().lookup(ip))
                    })
                    .unwrap_or_default();
            }
            if !self.profiles.iter().any(|x| x.raw_uri == p.raw_uri && !p.raw_uri.is_empty()) {
                self.profiles.push(p);
                added += 1;
            }
        }
        (added, unsupported)
    }

    pub fn delete_profiles(&mut self, ids: &[String]) -> usize {
        let before = self.profiles.len();
        self.profiles.retain(|p| !ids.contains(&p.id));
        before - self.profiles.len()
    }
}

/// Usage & expiry parsed from panel remarks (`SubscriptionRemarkInfo.kt`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscriptionRemarkInfo {
    pub used_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub remaining_bytes: Option<u64>,
    pub expire_epoch_secs: Option<i64>,
}

impl SubscriptionRemarkInfo {
    pub fn is_empty(&self) -> bool {
        self.used_bytes.is_none()
            && self.total_bytes.is_none()
            && self.remaining_bytes.is_none()
            && self.expire_epoch_secs.is_none()
    }

    pub fn parse_header_userinfo(header: &str) -> Self {
        let mut info = Self::default();
        let mut upload = 0u64;
        let mut download = 0u64;
        let mut saw_traffic = false;
        for part in header.split(';') {
            let mut kv = part.trim().splitn(2, '=');
            let k = kv.next().unwrap_or("").trim().to_ascii_lowercase();
            let v = kv.next().unwrap_or("").trim();
            match k.as_str() {
                "upload" => {
                    if let Ok(n) = v.parse::<u64>() {
                        upload = n;
                        saw_traffic = true;
                    }
                }
                "download" => {
                    if let Ok(n) = v.parse::<u64>() {
                        download = n;
                        saw_traffic = true;
                    }
                }
                "total" => {
                    if let Ok(n) = v.parse::<u64>() {
                        if n > 0 {
                            info.total_bytes = Some(n);
                        }
                    }
                }
                "expire" => {
                    if let Ok(n) = v.parse::<i64>() {
                        if n > 0 {
                            info.expire_epoch_secs = Some(n);
                        }
                    }
                }
                _ => {}
            }
        }
        if saw_traffic {
            let used = upload.saturating_add(download);
            info.used_bytes = Some(used);
            if let Some(total) = info.total_bytes {
                info.remaining_bytes = Some(total.saturating_sub(used));
            }
        }
        info
    }

    pub fn parse_remarks(remarks: &[String], now_ms: i64) -> Option<Self> {
        let size_pat = r"(\d+(?:[.,]\d+)?)\s*(tb|gb|mb|kb|ترابایت|گیگابایت|گیگ|مگابایت|مگ|کیلوبایت|t|g|m|k)";
        let pair_re = Regex::new(&format!(r"(?i){size_pat}\s*(?:/|از|of)\s*{size_pat}")).unwrap();
        let rem_re = Regex::new(&format!(
            "(?i)(?:باقی\\s*\u{200c}?\\s*مانده|باقیمانده|مانده|remaining|left|remain)[^\\d]{{0,12}}{size_pat}"
        ))
        .unwrap();
        let rem_after_re = Regex::new(&format!(
            "(?i){size_pat}[^\\d]{{0,6}}(?:باقی\\s*\u{200c}?\\s*مانده|باقیمانده|مانده|remaining|left)"
        ))
        .unwrap();
        let used_re = Regex::new(&format!(
            r"(?i)(?:مصرف\s*شده|مصرفی|مصرف|used|usage)[^\d]{{0,12}}{size_pat}"
        ))
        .unwrap();
        let total_re = Regex::new(&format!(
            r"(?i)(?:حجم\s*کل|کل\s*حجم|total|حجم)[^\d]{{0,12}}{size_pat}"
        ))
        .unwrap();
        let days_re = Regex::new(r"(?i)(\d{1,4})\s*(?:روز|days?|d\b)").unwrap();
        let date_re = Regex::new(r"(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})").unwrap();

        let mut info = Self::default();
        for raw in remarks.iter().take(50) {
            let text = normalize_digits(raw);
            if info.used_bytes.is_none() && info.total_bytes.is_none() {
                if let Some(c) = pair_re.captures(&text) {
                    if let (Some(a), Some(b)) = (
                        parse_size_bytes(&c[1], &c[2]),
                        parse_size_bytes(&c[3], &c[4]),
                    ) {
                        if b >= a {
                            info.used_bytes = Some(a);
                            info.total_bytes = Some(b);
                            info.remaining_bytes = Some(b - a);
                        }
                    }
                }
            }
            if info.remaining_bytes.is_none() {
                if let Some(c) = rem_re.captures(&text).or_else(|| rem_after_re.captures(&text)) {
                    info.remaining_bytes = parse_size_bytes(&c[1], &c[2]);
                }
            }
            if info.used_bytes.is_none() {
                if let Some(c) = used_re.captures(&text) {
                    info.used_bytes = parse_size_bytes(&c[1], &c[2]);
                }
            }
            if info.total_bytes.is_none() && info.remaining_bytes.is_none() && !pair_re.is_match(&text)
            {
                if let Some(c) = total_re.captures(&text) {
                    info.total_bytes = parse_size_bytes(&c[1], &c[2]);
                }
            }
            if info.expire_epoch_secs.is_none() && looks_like_expiry(&text) {
                if let Some(c) = date_re.captures(&text) {
                    let y = c[1].parse::<i32>().unwrap_or(0);
                    let m = c[2].parse::<i32>().unwrap_or(0);
                    let d = c[3].parse::<i32>().unwrap_or(0);
                    if let Some(secs) = date_to_utc_secs(y, m, d) {
                        info.expire_epoch_secs = Some(secs + 86_399);
                    }
                }
            }
            if info.expire_epoch_secs.is_none() && looks_like_expiry(&text) {
                if let Some(c) = days_re.captures(&text) {
                    if let Ok(days) = c[1].parse::<i64>() {
                        if days > 0 {
                            info.expire_epoch_secs = Some(now_ms / 1000 + days * 86_400);
                        }
                    }
                }
            }
        }
        if info.is_empty() {
            None
        } else {
            Some(info)
        }
    }
}

fn looks_like_expiry(text: &str) -> bool {
    let t = text.to_lowercase();
    [
        "روز", "day", "انقضا", "expir", "⏳", "⌛", "📅", "تا پایان", "تاریخ", "date", "اعتبار",
        "valid",
    ]
    .iter()
    .any(|k| t.contains(k))
}

fn parse_size_bytes(num: &str, unit: &str) -> Option<u64> {
    let n: f64 = num.replace(',', ".").parse().ok()?;
    let mult: u64 = match unit.to_lowercase().as_str() {
        "tb" | "t" | "ترابایت" => 1u64 << 40,
        "gb" | "g" | "گیگابایت" | "گیگ" => 1u64 << 30,
        "mb" | "m" | "مگابایت" | "مگ" => 1u64 << 20,
        "kb" | "k" | "کیلوبایت" => 1u64 << 10,
        _ => return None,
    };
    Some((n * mult as f64) as u64)
}

fn date_to_utc_secs(y: i32, m: i32, d: i32) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let (gy, gm, gd) = if y < 1700 {
        jalali_to_gregorian(y, m, d)
    } else {
        (y, m, d)
    };
    if !(2000..=2100).contains(&gy) {
        return None;
    }
    Utc.with_ymd_and_hms(gy, gm as u32, gd as u32, 0, 0, 0)
        .single()
        .map(|dt| dt.timestamp())
}

/// Parse a subscription body (plain lines OR base64-encoded lines).
pub fn parse_subscription_content(raw: &str) -> (Vec<ProxyProfile>, usize) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (vec![], 0);
    }
    let text = if !trimmed.contains("://") && trimmed.len() > 24 {
        decode_base64_flexible(trimmed)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_else(|| trimmed.to_string())
    } else {
        trimmed.to_string()
    };
    let mut profiles = Vec::new();
    let mut unsupported = 0usize;
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("//") {
            continue;
        }
        if l.contains("://") {
            match parse_profile_uri(l) {
                Ok(p) => profiles.push(p),
                Err(_) => unsupported += 1,
            }
        }
    }
    (profiles, unsupported)
}

/// Parse a single proxy share URI (VLESS, VMess, Trojan, SS, SSR, SOCKS, HTTP, WireGuard, Hy2, TUIC, Juicity, AnyTLS, Naive).
pub fn parse_profile_uri(raw: &str) -> Result<ProxyProfile> {
    let uri = raw.trim();
    let lower = uri.to_ascii_lowercase();
    if lower.starts_with("vmess://") {
        return parse_vmess_uri(uri);
    }
    if lower.starts_with("ss://") {
        return parse_ss_uri(uri);
    }
    let parsed = Url::parse(uri).map_err(|e| anyhow!("invalid URI: {e}"))?;
    let scheme = parsed.scheme().to_ascii_lowercase();
    let protocol = match scheme.as_str() {
        "vless" => ProxyProtocol::Vless,
        "trojan" => ProxyProtocol::Trojan,
        "ssr" => ProxyProtocol::Ssr,
        "socks" | "socks5" | "socks4" => ProxyProtocol::Socks,
        "http" | "https" => ProxyProtocol::Http,
        "wg" | "wireguard" => ProxyProtocol::Wireguard,
        "hy2" | "hysteria2" => ProxyProtocol::Hysteria2,
        "tuic" => ProxyProtocol::Tuic,
        "juicity" => ProxyProtocol::Juicity,
        "mieru" | "mierus" => ProxyProtocol::Mieru,
        "snell" => ProxyProtocol::Snell,
        "anytls" => ProxyProtocol::AnyTls,
        "naive" | "naive+https" => ProxyProtocol::Naive,
        _ => return Err(anyhow!("unsupported scheme: {scheme}")),
    };
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow!("missing host"))?
        .trim_matches(|c| c == '[' || c == ']')
        .to_string();
    let port = parsed.port().unwrap_or(match protocol {
        ProxyProtocol::Http => 80,
        ProxyProtocol::Socks => 1080,
        ProxyProtocol::Wireguard => 51820,
        _ => 443,
    });
    let fragment = parsed
        .fragment()
        .map(percent_decode)
        .unwrap_or_else(|| format!("{host}:{port}"));
    let q: HashMap<String, String> = parsed
        .query_pairs()
        .map(|(k, v)| (k.to_ascii_lowercase(), v.into_owned()))
        .collect();
    let mut network = q
        .get("type")
        .or_else(|| q.get("network"))
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    // Matches v2-net rule: share links without type default to TCP (ws only when path/host set); raw = tcp.
    if network.is_empty() || network == "raw" {
        if q.contains_key("path") || q.contains_key("host") {
            network = if scheme == "vless" || scheme == "trojan" {
                "ws".into()
            } else {
                "tcp".into()
            };
        } else {
            network = "tcp".into();
        }
    }
    let security = q
        .get("security")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| {
            if matches!(
                protocol,
                ProxyProtocol::Trojan
                    | ProxyProtocol::Hysteria2
                    | ProxyProtocol::Tuic
                    | ProxyProtocol::Juicity
                    | ProxyProtocol::AnyTls
            ) {
                "tls".into()
            } else {
                "none".into()
            }
        });
    let allow_insecure = q
        .get("insecure")
        .or_else(|| q.get("allowinsecure"))
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false);
    let user = percent_decode(parsed.username());
    let pass = parsed.password().map(percent_decode).unwrap_or_default();
    let uuid_or_password = if !pass.is_empty() && !user.is_empty() {
        format!("{user}:{pass}")
    } else if !user.is_empty() {
        user
    } else {
        pass
    };
    let mut extra = BTreeMap::new();
    for (k, v) in &q {
        extra.insert(k.clone(), v.clone());
    }
    let id_hash = &sha256_hex(uri.as_bytes())[..16];
    let country_code = detect_country_from_text(&fragment).unwrap_or_default();
    Ok(ProxyProfile {
        id: format!("{}-{id_hash}", protocol.wire_name()),
        name: fragment,
        protocol,
        server: host,
        port,
        uuid_or_password,
        method: q.get("encryption").cloned().unwrap_or_default(),
        network,
        security,
        sni: q.get("sni").or_else(|| q.get("peer")).cloned().unwrap_or_default(),
        host: q.get("host").cloned().unwrap_or_default(),
        path: q.get("path").cloned().unwrap_or_default(),
        service_name: q.get("servicename").cloned().unwrap_or_default(),
        alpn: q.get("alpn").cloned().unwrap_or_default(),
        fingerprint: q.get("fp").cloned().unwrap_or_else(|| "chrome".into()),
        public_key: q.get("pbk").or_else(|| q.get("publickey")).cloned().unwrap_or_default(),
        short_id: q.get("sid").cloned().unwrap_or_default(),
        flow: q.get("flow").cloned().unwrap_or_default(),
        allow_insecure,
        subscription_id: None,
        country_code,
        raw_uri: uri.to_string(),
        latency_ms: None,
        last_tested_ms: 0,
        extra,
    })
}

fn parse_vmess_uri(uri: &str) -> Result<ProxyProfile> {
    let body = uri.strip_prefix("vmess://").or_else(|| uri.strip_prefix("VMESS://")).unwrap();
    let decoded = decode_base64_flexible(body)?;
    let v: Value = serde_json::from_slice(&decoded)?;
    let get_s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let server = get_s("add");
    if server.is_empty() {
        return Err(anyhow!("vmess missing add"));
    }
    let port = v
        .get("port")
        .and_then(|x| {
            x.as_u64()
                .or_else(|| x.as_str().and_then(|s| s.parse::<u64>().ok()))
        })
        .unwrap_or(443) as u16;
    let name = {
        let ps = get_s("ps");
        if ps.is_empty() {
            format!("{server}:{port}")
        } else {
            ps
        }
    };
    let mut net = get_s("net").to_ascii_lowercase();
    if net.is_empty() || net == "raw" {
        net = if !get_s("path").is_empty() || !get_s("host").is_empty() {
            "ws".into()
        } else {
            "tcp".into()
        };
    }
    let tls = get_s("tls").to_ascii_lowercase();
    let security = if tls == "tls" { "tls" } else { "none" }.to_string();
    let id_hash = &sha256_hex(uri.as_bytes())[..16];
    let country_code = detect_country_from_text(&name).unwrap_or_default();
    Ok(ProxyProfile {
        id: format!("vmess-{id_hash}"),
        name,
        protocol: ProxyProtocol::Vmess,
        server,
        port,
        uuid_or_password: get_s("id"),
        method: get_s("scy").if_empty_else("auto"),
        network: net,
        security,
        sni: get_s("sni"),
        host: get_s("host"),
        path: get_s("path"),
        service_name: String::new(),
        alpn: get_s("alpn"),
        fingerprint: get_s("fp").if_empty_else("chrome"),
        public_key: String::new(),
        short_id: String::new(),
        flow: String::new(),
        allow_insecure: false,
        subscription_id: None,
        country_code,
        raw_uri: uri.to_string(),
        latency_ms: None,
        last_tested_ms: 0,
        extra: BTreeMap::new(),
    })
}

fn parse_ss_uri(uri: &str) -> Result<ProxyProfile> {
    let body = &uri[5..];
    let (main, frag) = match body.split_once('#') {
        Some((m, f)) => (m, percent_decode(f)),
        None => (body, String::new()),
    };
    let (main_no_query, query) = match main.split_once('?') {
        Some((m, q)) => (m, Some(q)),
        None => (main, None),
    };
    let (method, password, server, port) = if let Some((userinfo, hostport)) = main_no_query.split_once('@') {
        let dec = decode_base64_flexible(userinfo)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_else(|| percent_decode(userinfo));
        let (m, p) = dec.split_once(':').ok_or_else(|| anyhow!("ss missing method:pass"))?;
        let (h, pr) = split_host_port(hostport)?;
        (m.to_string(), p.to_string(), h, pr)
    } else {
        let dec = decode_base64_flexible(main_no_query)?;
        let s = String::from_utf8(dec)?;
        let (userinfo, hostport) = s.split_once('@').ok_or_else(|| anyhow!("ss missing @"))?;
        let (m, p) = userinfo.split_once(':').ok_or_else(|| anyhow!("ss missing method:pass"))?;
        let (h, pr) = split_host_port(hostport)?;
        (m.to_string(), p.to_string(), h, pr)
    };
    let mut extra = BTreeMap::new();
    if let Some(q) = query {
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                extra.insert(k.to_ascii_lowercase(), percent_decode(v));
            }
        }
    }
    let name = if frag.is_empty() {
        format!("{server}:{port}")
    } else {
        frag
    };
    let id_hash = &sha256_hex(uri.as_bytes())[..16];
    let country_code = detect_country_from_text(&name).unwrap_or_default();
    Ok(ProxyProfile {
        id: format!("ss-{id_hash}"),
        name,
        protocol: ProxyProtocol::Shadowsocks,
        server,
        port,
        uuid_or_password: password,
        method,
        network: "tcp".into(),
        security: "none".into(),
        sni: String::new(),
        host: String::new(),
        path: String::new(),
        service_name: String::new(),
        alpn: String::new(),
        fingerprint: String::new(),
        public_key: String::new(),
        short_id: String::new(),
        flow: String::new(),
        allow_insecure: false,
        subscription_id: None,
        country_code,
        raw_uri: uri.to_string(),
        latency_ms: None,
        last_tested_ms: 0,
        extra,
    })
}

fn split_host_port(hp: &str) -> Result<(String, u16)> {
    let s = hp.trim().trim_end_matches('/');
    if s.starts_with('[') {
        let end = s.find(']').ok_or_else(|| anyhow!("invalid ipv6"))?;
        let host = s[1..end].to_string();
        let port: u16 = s[end + 1..]
            .strip_prefix(':')
            .ok_or_else(|| anyhow!("missing port"))?
            .parse()?;
        Ok((host, port))
    } else {
        let (h, p) = s.rsplit_once(':').ok_or_else(|| anyhow!("missing port"))?;
        Ok((h.to_string(), p.parse()?))
    }
}

trait StrFallback {
    fn if_empty_else(self, fallback: &str) -> String;
}
impl StrFallback for String {
    fn if_empty_else(self, fallback: &str) -> String {
        if self.trim().is_empty() {
            fallback.to_string()
        } else {
            self
        }
    }
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(val) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""),
                16,
            ) {
                out.push(val);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn detect_country_from_text(text: &str) -> Option<String> {
    // Check regional indicator flag emojis (e.g. 🇩🇪 -> DE)
    let chars: Vec<char> = text.chars().collect();
    for w in chars.windows(2) {
        let a = w[0] as u32;
        let b = w[1] as u32;
        if (0x1F1E6..=0x1F1FF).contains(&a) && (0x1F1E6..=0x1F1FF).contains(&b) {
            let c1 = (b'A' + (a - 0x1F1E6) as u8) as char;
            let c2 = (b'A' + (b - 0x1F1E6) as u8) as char;
            return Some(format!("{c1}{c2}"));
        }
    }
    let lower = text.to_lowercase();
    let hints: &[(&str, &str)] = &[
        ("germany", "DE"), ("frankfurt", "DE"), ("آلمان", "DE"), ("de-", "DE"),
        ("netherlands", "NL"), ("amsterdam", "NL"), ("هلند", "NL"), ("nl-", "NL"),
        ("united states", "US"), ("usa", "US"), ("new york", "US"), ("los angeles", "US"), ("آمریکا", "US"),
        ("united kingdom", "GB"), ("london", "GB"), ("uk", "GB"), ("انگلستان", "GB"),
        ("france", "FR"), ("paris", "FR"), ("فرانسه", "FR"),
        ("finland", "FI"), ("helsinki", "FI"), ("فنلاند", "FI"),
        ("sweden", "SE"), ("stockholm", "SE"), ("سوئد", "SE"),
        ("switzerland", "CH"), ("zurich", "CH"), ("سوئیس", "CH"),
        ("turkey", "TR"), ("istanbul", "TR"), ("ترکیه", "TR"),
        ("canada", "CA"), ("toronto", "CA"), ("کانادا", "CA"),
        ("japan", "JP"), ("tokyo", "JP"), ("ژاپن", "JP"),
        ("singapore", "SG"), ("سنگاپور", "SG"),
        ("austria", "AT"), ("vienna", "AT"), ("اتریش", "AT"),
        ("poland", "PL"), ("warsaw", "PL"), ("لهستان", "PL"),
        ("italy", "IT"), ("milan", "IT"), ("ایتالیا", "IT"),
        ("spain", "ES"), ("madrid", "ES"), ("اسپانیا", "ES"),
        ("uae", "AE"), ("dubai", "AE"), ("امارات", "AE"),
        ("iran", "IR"), ("ایران", "IR"),
        ("russia", "RU"), ("روسیه", "RU"),
        ("hong kong", "HK"), ("هنگ کنگ", "HK"),
        ("korea", "KR"), ("seoul", "KR"), ("کره", "KR"),
        ("australia", "AU"), ("sydney", "AU"), ("استرالیا", "AU"),
        ("norway", "NO"), ("oslo", "NO"), ("نروژ", "NO"),
        ("denmark", "DK"), ("دانمارک", "DK"),
        ("romania", "RO"), ("رومانی", "RO"),
        ("ukraine", "UA"), ("اوکراین", "UA"),
        ("czech", "CZ"), ("چک", "CZ"),
        ("belgium", "BE"), ("بلژیک", "BE"),
        ("ireland", "IE"), ("ایرلند", "IE"),
    ];
    for (needle, iso) in hints {
        if lower.contains(needle) {
            return Some((*iso).to_string());
        }
    }
    None
}

/// Offline GeoIP table backed by Blackdey's bundled `assets/tor/geoip.gz` and `assets/tor/geoip6.gz`!
pub struct OfflineGeoIp {
    v4: Vec<(u32, u32, [u8; 2])>,
    v6: Vec<(u128, u128, [u8; 2])>,
}

static GEOIP: OnceLock<OfflineGeoIp> = OnceLock::new();

impl OfflineGeoIp {
    pub fn global() -> &'static Self {
        GEOIP.get_or_init(Self::load)
    }

    fn load() -> Self {
        let mut v4 = Vec::new();
        let mut v6 = Vec::new();
        if let Some(asset) = Assets::get("tor/geoip.gz") {
            let gz = GzDecoder::new(&asset.data[..]);
            for line in BufReader::new(gz).lines().flatten() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let mut parts = line.split(',');
                if let (Some(a), Some(b), Some(cc)) = (parts.next(), parts.next(), parts.next()) {
                    if let (Ok(s), Ok(e)) = (a.parse::<u32>(), b.parse::<u32>()) {
                        let cb = cc.trim().as_bytes();
                        if cb.len() >= 2 {
                            v4.push((s, e, [cb[0].to_ascii_uppercase(), cb[1].to_ascii_uppercase()]));
                        }
                    }
                }
            }
        }
        if let Some(asset) = Assets::get("tor/geoip6.gz") {
            let gz = GzDecoder::new(&asset.data[..]);
            for line in BufReader::new(gz).lines().flatten() {
                if line.starts_with('#') || line.is_empty() {
                    continue;
                }
                let mut parts = line.split(',');
                if let (Some(a), Some(b), Some(cc)) = (parts.next(), parts.next(), parts.next()) {
                    if let (Ok(s), Ok(e)) = (a.trim().parse::<Ipv6Addr>(), b.trim().parse::<Ipv6Addr>()) {
                        let cb = cc.trim().as_bytes();
                        if cb.len() >= 2 {
                            v6.push((
                                u128::from(s),
                                u128::from(e),
                                [cb[0].to_ascii_uppercase(), cb[1].to_ascii_uppercase()],
                            ));
                        }
                    }
                }
            }
        }
        v4.sort_unstable_by_key(|r| r.0);
        v6.sort_unstable_by_key(|r| r.0);
        Self { v4, v6 }
    }

    pub fn lookup(&self, ip: IpAddr) -> Option<String> {
        match ip {
            IpAddr::V4(v4) => {
                let n = u32::from(v4);
                let idx = self.v4.binary_search_by_key(&n, |r| r.0);
                let pos = match idx {
                    Ok(i) => i,
                    Err(i) if i > 0 => i - 1,
                    Err(_) => return None,
                };
                let row = self.v4[pos];
                if n >= row.0 && n <= row.1 {
                    Some(String::from_utf8_lossy(&row.2).into_owned())
                } else {
                    None
                }
            }
            IpAddr::V6(v6) => {
                let n = u128::from(v6);
                let idx = self.v6.binary_search_by_key(&n, |r| r.0);
                let pos = match idx {
                    Ok(i) => i,
                    Err(i) if i > 0 => i - 1,
                    Err(_) => return None,
                };
                let row = self.v6[pos];
                if n >= row.0 && n <= row.1 {
                    Some(String::from_utf8_lossy(&row.2).into_owned())
                } else {
                    None
                }
            }
        }
    }

    pub fn stats(&self) -> (usize, usize) {
        (self.v4.len(), self.v6.len())
    }

    pub fn is_iran(&self, ip: IpAddr) -> bool {
        self.lookup(ip).as_deref() == Some("IR")
    }

    pub fn is_private(ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v4) => {
                let o = v4.octets();
                v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_multicast()
                    || v4.is_unspecified()
                    || (o[0] == 100 && (64..=127).contains(&o[1]))
                    || v4 == Ipv4Addr::BROADCAST
            }
            IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified() || v6.is_multicast(),
        }
    }
}

pub fn country_name_fa(code: &str) -> &'static str {
    match code.to_ascii_uppercase().as_str() {
        "DE" => "آلمان",
        "NL" => "هلند",
        "US" => "آمریکا",
        "GB" => "انگلستان",
        "FR" => "فرانسه",
        "FI" => "فنلاند",
        "SE" => "سوئد",
        "CH" => "سوئیس",
        "TR" => "ترکیه",
        "CA" => "کانادا",
        "JP" => "ژاپن",
        "SG" => "سنگاپور",
        "AT" => "اتریش",
        "PL" => "لهستان",
        "IT" => "ایتالیا",
        "ES" => "اسپانیا",
        "AE" => "امارات",
        "IR" => "ایران",
        "RU" => "روسیه",
        "HK" => "هنگ کنگ",
        "KR" => "کره جنوبی",
        "AU" => "استرالیا",
        "NO" => "نروژ",
        "DK" => "دانمارک",
        "RO" => "رومانی",
        "UA" => "اوکراین",
        "CZ" => "جمهوری چک",
        "BE" => "بلژیک",
        "IE" => "ایرلند",
        "BG" => "بلغارستان",
        "HU" => "مجارستان",
        "PT" => "پرتغال",
        "GR" => "یونان",
        "IS" => "ایسلند",
        "LU" => "لوکزامبورگ",
        "EE" => "استونی",
        "LV" => "لتونی",
        "LT" => "لیتوانی",
        "MD" => "مولداوی",
        "RS" => "صربستان",
        "SK" => "اسلواکی",
        "SI" => "اسلوونی",
        "HR" => "کرواسی",
        "BR" => "برزیل",
        "AR" => "آرژانتین",
        "MX" => "مکزیک",
        "IN" => "هند",
        "TH" => "تایلند",
        "MY" => "مالزی",
        "ID" => "اندونزی",
        "VN" => "ویتنام",
        "TW" => "تایوان",
        "NZ" => "نیوزیلند",
        "ZA" => "آفریقای جنوبی",
        "IL" => "اسرائیل",
        "CY" => "قبرس",
        "AL" => "آلبانی",
        "AM" => "ارمنستان",
        "GE" => "گرجستان",
        "AZ" => "آذربایجان",
        _ => "",
    }
}

pub fn country_name_en(code: &str) -> &'static str {
    match code.to_ascii_uppercase().as_str() {
        "DE" => "Germany",
        "NL" => "Netherlands",
        "US" => "United States",
        "GB" => "United Kingdom",
        "FR" => "France",
        "FI" => "Finland",
        "SE" => "Sweden",
        "CH" => "Switzerland",
        "TR" => "Turkey",
        "CA" => "Canada",
        "JP" => "Japan",
        "SG" => "Singapore",
        "AT" => "Austria",
        "PL" => "Poland",
        "IT" => "Italy",
        "ES" => "Spain",
        "AE" => "UAE",
        "IR" => "Iran",
        "RU" => "Russia",
        "HK" => "Hong Kong",
        "KR" => "South Korea",
        "AU" => "Australia",
        "NO" => "Norway",
        "DK" => "Denmark",
        "RO" => "Romania",
        "UA" => "Ukraine",
        "CZ" => "Czechia",
        "BE" => "Belgium",
        "IE" => "Ireland",
        "BG" => "Bulgaria",
        "HU" => "Hungary",
        "PT" => "Portugal",
        "GR" => "Greece",
        "IS" => "Iceland",
        "LU" => "Luxembourg",
        "EE" => "Estonia",
        "LV" => "Latvia",
        "LT" => "Lithuania",
        "MD" => "Moldova",
        "RS" => "Serbia",
        "SK" => "Slovakia",
        "SI" => "Slovenia",
        "HR" => "Croatia",
        "BR" => "Brazil",
        "AR" => "Argentina",
        "MX" => "Mexico",
        "IN" => "India",
        "TH" => "Thailand",
        "MY" => "Malaysia",
        "ID" => "Indonesia",
        "VN" => "Vietnam",
        "TW" => "Taiwan",
        "NZ" => "New Zealand",
        "ZA" => "South Africa",
        "IL" => "Israel",
        "CY" => "Cyprus",
        "AL" => "Albania",
        "AM" => "Armenia",
        "GE" => "Georgia",
        "AZ" => "Azerbaijan",
        _ => "",
    }
}
