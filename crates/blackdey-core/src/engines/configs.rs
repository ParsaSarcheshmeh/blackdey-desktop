use crate::assets::Assets;
use crate::crypto::encode_base64;
use crate::firewall::{inject_singbox_outbound, FirewallApplied, FirewallEngine};
use crate::profiles::{detect_country_from_text, ProxyProfile, ProxyProtocol};
use crate::settings::{AllSettings, EngineSettingsBundle};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use x25519_dalek::{PublicKey, StaticSecret};

// ============================================================================
// WireGuard X25519 Keypair Generator (real crypto via x25519-dalek)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WgKeyPair {
    pub private_key: String,
    pub public_key: String,
}

pub fn generate_wireguard_keypair() -> WgKeyPair {
    let mut raw = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut raw);
    let secret = StaticSecret::from(raw);
    let public = PublicKey::from(&secret);
    WgKeyPair {
        private_key: encode_base64(&secret.to_bytes()),
        public_key: encode_base64(public.as_bytes()),
    }
}

// ============================================================================
// Bundled Engine Pools (loaded directly from Blackdey assets!)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltinPoolItem {
    pub id: String,
    pub name: String,
    pub country: String,
    pub host: String,
    pub port: u16,
    pub kind: String,
    #[serde(default)]
    pub extra: Value,
}

pub fn load_amnezia_pool() -> Vec<BuiltinPoolItem> {
    let Some(raw) = Assets::read_utf8("amnezia_pool.json") else {
        return vec![];
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return vec![];
    };
    let arr = val
        .as_array()
        .or_else(|| val.get("servers").and_then(|v| v.as_array()))
        .or_else(|| val.get("items").and_then(|v| v.as_array()));
    arr.into_iter()
        .flatten()
        .enumerate()
        .map(|(i, item)| {
            let name = item
                .get("name")
                .or_else(|| item.get("label"))
                .and_then(|v| v.as_str())
                .unwrap_or("Amnezia Server")
                .to_string();
            let country = item
                .get("country")
                .or_else(|| item.get("countryCode"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_ascii_uppercase())
                .or_else(|| detect_country_from_text(&name))
                .unwrap_or_default();
            let host = item
                .get("host")
                .or_else(|| item.get("endpoint"))
                .or_else(|| item.get("server"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let port = item
                .get("port")
                .and_then(|v| v.as_u64())
                .unwrap_or(51820) as u16;
            BuiltinPoolItem {
                id: item
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("amz-{i}")),
                name,
                country,
                host,
                port,
                kind: "amnezia".into(),
                extra: item.clone(),
            }
        })
        .collect()
}

pub fn load_outline_pool() -> Vec<BuiltinPoolItem> {
    let Some(raw) = Assets::read_utf8("outline_pool.json") else {
        return vec![];
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return vec![];
    };
    let arr = val
        .as_array()
        .or_else(|| val.get("keys").and_then(|v| v.as_array()))
        .or_else(|| val.get("servers").and_then(|v| v.as_array()));
    arr.into_iter()
        .flatten()
        .enumerate()
        .map(|(i, item)| {
            let s = item.as_str().unwrap_or("");
            let name = if !s.is_empty() {
                s.split('#').nth(1).map(crate::profiles::percent_decode).unwrap_or_else(|| format!("Outline #{i}"))
            } else {
                item.get("name")
                    .or_else(|| item.get("label"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Outline Server")
                    .to_string()
            };
            let country = item
                .get("country")
                .or_else(|| item.get("countryCode"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_ascii_uppercase())
                .or_else(|| detect_country_from_text(&name))
                .unwrap_or_default();
            let host = item
                .get("host")
                .or_else(|| item.get("server"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let port = item.get("port").and_then(|v| v.as_u64()).unwrap_or(443) as u16;
            BuiltinPoolItem {
                id: item
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("out-{i}")),
                name,
                country,
                host,
                port,
                kind: "outline".into(),
                extra: item.clone(),
            }
        })
        .collect()
}

pub fn load_vpngate_servers(limit: usize) -> Vec<BuiltinPoolItem> {
    let Some(csv) = Assets::read_utf8("vpngate/servers.csv") else {
        return vec![];
    };
    let mut out = Vec::new();
    for line in csv.lines() {
        if line.starts_with('*') || line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split(',').collect();
        if cols.len() < 15 {
            continue;
        }
        let host = cols[1].trim();
        if host.is_empty() || host == "IP" {
            continue;
        }
        let cc = cols[6].trim().to_ascii_uppercase();
        let country_long = cols[5].trim();
        let score = cols[2].trim().parse::<u64>().unwrap_or(0);
        let speed = cols[4].trim().parse::<u64>().unwrap_or(0);
        out.push(BuiltinPoolItem {
            id: format!("vpngate-{}", cols[0].trim()),
            name: format!("{} · {}", country_long, cols[0].trim()),
            country: cc,
            host: host.to_string(),
            port: 443,
            kind: "openvpn".into(),
            extra: json!({
                "hostname": cols[0].trim(),
                "score": score,
                "ping": cols[3].trim(),
                "speed_bps": speed,
                "sessions": cols[7].trim(),
                "has_ovpn": !cols[14].trim().is_empty(),
            }),
        });
        if out.len() >= limit {
            break;
        }
    }
    out
}

pub fn load_webtunnel_bridges() -> Vec<String> {
    Assets::read_utf8("tor/bridges-webtunnel.txt")
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

pub fn load_clean_ip_seeds() -> Value {
    Assets::read_utf8("clean_ips/seed.json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}))
}

pub fn load_cloudflare_worker_js() -> String {
    Assets::read_utf8("cloudflare/worker.js").unwrap_or_default()
}

pub fn load_free_feed_sources() -> Value {
    Assets::read_utf8("v2free/sources.json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!([]))
}

pub fn load_pool_sources() -> Value {
    Assets::read_utf8("pools/sources.json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!([]))
}

// ============================================================================
// Outline Prefix Presets (`OutlinePrefix.kt`)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlinePrefixPreset {
    pub id: String,
    pub label: String,
    pub bytes_hex: String,
}

pub fn outline_prefix_presets() -> Vec<OutlinePrefixPreset> {
    vec![
        OutlinePrefixPreset { id: "none".into(), label: "بدون prefix".into(), bytes_hex: "".into() },
        OutlinePrefixPreset { id: "tls_hello".into(), label: "TLS ClientHello".into(), bytes_hex: "16030100a80101".into() },
        OutlinePrefixPreset { id: "post".into(), label: "HTTP POST".into(), bytes_hex: hex::encode("POST ") },
        OutlinePrefixPreset { id: "get".into(), label: "HTTP GET".into(), bytes_hex: hex::encode("GET ") },
        OutlinePrefixPreset { id: "ssh".into(), label: "SSH-2.0".into(), bytes_hex: hex::encode("SSH-2.0-") },
    ]
}

// ============================================================================
// Config Builders: Xray, sing-box (V2 / FoxyBox / Hy2 / TUIC), Tor, WARP, WireGuard
// ============================================================================

pub fn build_xray_config(
    profile: &ProxyProfile,
    settings: &AllSettings,
    socks_port: u16,
    http_port: u16,
) -> Value {
    let eng = &settings.engines;
    let stream_security = match profile.security.as_str() {
        "reality" => "reality",
        "tls" => "tls",
        _ => "none",
    };
    let mut stream = json!({
        "network": profile.network,
        "security": stream_security,
    });
    if stream_security == "tls" {
        stream["tlsSettings"] = json!({
            "serverName": if !profile.sni.is_empty() { &profile.sni } else { &profile.server },
            "allowInsecure": profile.allow_insecure || eng.xray_allow_insecure,
            "fingerprint": if profile.fingerprint.is_empty() { &eng.xray_utls_fingerprint } else { &profile.fingerprint },
            "alpn": if profile.alpn.is_empty() { json!(["h2", "http/1.1"]) } else { json!(profile.alpn.split(',').collect::<Vec<_>>()) },
        });
    } else if stream_security == "reality" {
        stream["realitySettings"] = json!({
            "serverName": &profile.sni,
            "fingerprint": &profile.fingerprint,
            "publicKey": &profile.public_key,
            "shortId": &profile.short_id,
            "spiderX": "/",
        });
    }
    match profile.network.as_str() {
        "ws" => {
            stream["wsSettings"] = json!({
                "path": if profile.path.is_empty() { "/" } else { &profile.path },
                "headers": if profile.host.is_empty() { json!({}) } else { json!({"Host": &profile.host}) },
            });
        }
        "grpc" => {
            stream["grpcSettings"] = json!({
                "serviceName": &profile.service_name,
                "multiMode": true,
            });
        }
        "httpupgrade" => {
            stream["httpupgradeSettings"] = json!({
                "path": if profile.path.is_empty() { "/" } else { &profile.path },
                "host": &profile.host,
            });
        }
        _ => {}
    }

    let mut proxy_outbound = match profile.protocol {
        ProxyProtocol::Vless => json!({
            "tag": "proxy",
            "protocol": "vless",
            "settings": {
                "vnext": [{
                    "address": profile.server,
                    "port": profile.port,
                    "users": [{
                        "id": profile.uuid_or_password,
                        "encryption": "none",
                        "flow": profile.flow,
                    }]
                }]
            },
            "streamSettings": stream,
            "mux": { "enabled": eng.xray_mux_enabled, "concurrency": eng.xray_mux_concurrency }
        }),
        ProxyProtocol::Vmess => json!({
            "tag": "proxy",
            "protocol": "vmess",
            "settings": {
                "vnext": [{
                    "address": profile.server,
                    "port": profile.port,
                    "users": [{
                        "id": profile.uuid_or_password,
                        "security": if profile.method.is_empty() { "auto" } else { &profile.method },
                    }]
                }]
            },
            "streamSettings": stream,
        }),
        ProxyProtocol::Trojan => json!({
            "tag": "proxy",
            "protocol": "trojan",
            "settings": {
                "servers": [{
                    "address": profile.server,
                    "port": profile.port,
                    "password": profile.uuid_or_password,
                }]
            },
            "streamSettings": stream,
        }),
        ProxyProtocol::Shadowsocks => json!({
            "tag": "proxy",
            "protocol": "shadowsocks",
            "settings": {
                "servers": [{
                    "address": profile.server,
                    "port": profile.port,
                    "method": profile.method,
                    "password": profile.uuid_or_password,
                }]
            }
        }),
        _ => json!({
            "tag": "proxy",
            "protocol": "socks",
            "settings": {
                "servers": [{
                    "address": profile.server,
                    "port": profile.port,
                }]
            }
        }),
    };

    let mut outbounds = Vec::new();
    if eng.xray_fragment_enabled {
        proxy_outbound["streamSettings"]["sockopt"] = json!({ "dialerProxy": "fragment" });
        outbounds.push(proxy_outbound);
        outbounds.push(json!({
            "tag": "fragment",
            "protocol": "freedom",
            "settings": {
                "fragment": {
                    "packets": eng.xray_fragment_packets,
                    "length": eng.xray_fragment_length,
                    "interval": eng.xray_fragment_interval,
                }
            }
        }));
    } else {
        outbounds.push(proxy_outbound);
    }
    outbounds.push(json!({ "tag": "direct", "protocol": "freedom" }));
    outbounds.push(json!({ "tag": "block", "protocol": "blackhole" }));

    let mut rules = vec![
        json!({ "type": "field", "ip": ["geoip:private"], "outboundTag": "direct" }),
    ];
    if settings.network.iran_direct {
        rules.push(json!({ "type": "field", "domain": ["domain:ir", "geosite:ir"], "outboundTag": "direct" }));
        rules.push(json!({ "type": "field", "ip": ["geoip:ir"], "outboundTag": "direct" }));
    }
    if settings.network.block_quic {
        rules.push(json!({ "type": "field", "network": "udp", "port": 443, "outboundTag": "block" }));
    }
    if settings.network.block_trackers {
        rules.push(json!({ "type": "field", "domain": ["geosite:category-ads-all"], "outboundTag": "block" }));
    }

    json!({
        "log": { "loglevel": "warning" },
        "dns": {
            "servers": [
                settings.network.dns_primary,
                settings.network.dns_secondary,
            ]
        },
        "inbounds": [
            { "tag": "socks-in", "listen": "127.0.0.1", "port": socks_port, "protocol": "socks", "settings": { "udp": true } },
            { "tag": "http-in", "listen": "127.0.0.1", "port": http_port, "protocol": "http" }
        ],
        "outbounds": outbounds,
        "routing": { "domainStrategy": "IPIfNonMatch", "rules": rules }
    })
}

pub fn build_singbox_config(
    profile: &ProxyProfile,
    settings: &AllSettings,
    socks_port: u16,
    fw: Option<&FirewallApplied>,
) -> Value {
    let mut outbound = match profile.protocol {
        ProxyProtocol::Hysteria2 => json!({
            "type": "hysteria2",
            "tag": "proxy",
            "server": profile.server,
            "server_port": profile.port,
            "password": profile.uuid_or_password,
            "up_mbps": settings.engines.quic_up_mbps,
            "down_mbps": settings.engines.quic_down_mbps,
            "tls": {
                "enabled": true,
                "server_name": if profile.sni.is_empty() { &profile.server } else { &profile.sni },
                "insecure": profile.allow_insecure || settings.engines.v2_allow_insecure,
                "alpn": ["h3"]
            }
        }),
        ProxyProtocol::Tuic => json!({
            "type": "tuic",
            "tag": "proxy",
            "server": profile.server,
            "server_port": profile.port,
            "uuid": profile.uuid_or_password,
            "congestion_control": "bbr",
            "tls": {
                "enabled": true,
                "server_name": if profile.sni.is_empty() { &profile.server } else { &profile.sni },
                "insecure": profile.allow_insecure || settings.engines.v2_allow_insecure,
                "alpn": ["h3"]
            }
        }),
        ProxyProtocol::Vless => json!({
            "type": "vless",
            "tag": "proxy",
            "server": profile.server,
            "server_port": profile.port,
            "uuid": profile.uuid_or_password,
            "tls": {
                "enabled": profile.security == "tls" || profile.security == "reality",
                "server_name": profile.sni,
                "utls": { "enabled": true, "fingerprint": profile.fingerprint },
                "reality": {
                    "enabled": profile.security == "reality",
                    "public_key": profile.public_key,
                    "short_id": profile.short_id,
                }
            }
        }),
        ProxyProtocol::Shadowsocks => json!({
            "type": "shadowsocks",
            "tag": "proxy",
            "server": profile.server,
            "server_port": profile.port,
            "method": profile.method,
            "password": profile.uuid_or_password,
        }),
        _ => json!({
            "type": "trojan",
            "tag": "proxy",
            "server": profile.server,
            "server_port": profile.port,
            "password": profile.uuid_or_password,
            "tls": {
                "enabled": true,
                "server_name": if profile.sni.is_empty() { &profile.server } else { &profile.sni }
            }
        }),
    };
    if let Some(applied) = fw {
        outbound = inject_singbox_outbound(&outbound, applied);
    }
    json!({
        "log": { "level": "warn" },
        "inbounds": [
            { "type": "mixed", "tag": "mixed-in", "listen": "127.0.0.1", "listen_port": socks_port, "sniff": settings.engines.v2_sniff }
        ],
        "outbounds": [
            outbound,
            { "type": "direct", "tag": "direct" },
            { "type": "block", "tag": "block" }
        ],
        "route": {
            "auto_detect_interface": true,
            "final": "proxy"
        }
    })
}

pub fn build_torrc(eng: &EngineSettingsBundle, socks_port: u16, control_port: u16, data_dir: &str) -> String {
    let mut lines = vec![
        format!("SocksPort 127.0.0.1:{socks_port}"),
        format!("ControlPort 127.0.0.1:{control_port}"),
        "CookieAuthentication 1".into(),
        format!("DataDirectory {data_dir}"),
        "ClientOnly 1".into(),
        "UseBridges 1".into(),
    ];
    if !eng.tor_exit_country.trim().is_empty() {
        lines.push(format!("ExitNodes {{{}}}", eng.tor_exit_country.trim().to_ascii_lowercase()));
        lines.push("StrictNodes 1".into());
    }
    if eng.tor_transport == "snowflake" {
        lines.push(format!(
            "Bridge snowflake 192.0.2.3:80 2B280B23E1107BB62ABFC40DDCC8824814F80A72 url={} fronts={} ice={}",
            eng.tor_snowflake_broker, eng.tor_snowflake_front, eng.tor_snowflake_stun
        ));
    } else {
        let user_bridges: Vec<&str> = eng
            .tor_bridge_lines
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if !user_bridges.is_empty() {
            for b in user_bridges {
                lines.push(format!("Bridge {b}"));
            }
        } else if eng.tor_use_builtin_bridges {
            for b in load_webtunnel_bridges().into_iter().take(6) {
                lines.push(format!("Bridge {b}"));
            }
        }
    }
    lines.join("\n") + "\n"
}

pub fn build_foxybox_config(eng: &EngineSettingsBundle, socks_port: u16) -> Value {
    let mut tls = json!({
        "enabled": true,
        "server_name": if eng.foxy_edge_override.is_empty() { "m1.fastly-masque.net" } else { &eng.foxy_edge_override },
        "utls": { "enabled": true, "fingerprint": "chrome" }
    });
    match eng.foxy_anti_filter.as_str() {
        "fragment" => {
            tls["fragment"] = json!(true);
            tls["fragment_fallback_delay"] = json!("500ms");
        }
        "record_fragment" => {
            tls["record_fragment"] = json!(true);
        }
        _ => {}
    }
    json!({
        "log": { "level": "warn" },
        "inbounds": [{ "type": "socks", "listen": "127.0.0.1", "listen_port": socks_port }],
        "outbounds": [{
            "type": "http",
            "tag": "firefox-masque",
            "server": if eng.foxy_edge_override.is_empty() { "23.235.42.1" } else { &eng.foxy_edge_override },
            "server_port": 2499,
            "tls": tls,
            "transport_mode": eng.foxy_transport,
            "country": eng.foxy_country,
        }]
    })
}

pub fn build_wg_xray_config(eng: &EngineSettingsBundle, server: &str, port: u16, pubkey: &str, privkey: &str, socks_port: u16) -> Value {
    let mut outbounds = vec![json!({
        "tag": "wireguard",
        "protocol": "wireguard",
        "settings": {
            "secretKey": privkey,
            "address": ["172.16.0.2/32"],
            "mtu": eng.wg_mtu.clamp(1280, 1420),
            "peers": [{
                "publicKey": pubkey,
                "endpoint": format!("{server}:{port}")
            }]
        },
        "streamSettings": if eng.wg_junk_packets {
            json!({ "sockopt": { "dialerProxy": "wg-junk" } })
        } else {
            json!({})
        }
    })];
    if eng.wg_junk_packets {
        outbounds.push(json!({
            "tag": "wg-junk",
            "protocol": "freedom",
            "settings": {
                "noises": [{
                    "type": "rand",
                    "packet": format!("{}-{}", eng.wg_junk_min, eng.wg_junk_max),
                    "delay": "10-20"
                }]
            }
        }));
    }
    json!({
        "inbounds": [{ "tag": "socks-in", "listen": "127.0.0.1", "port": socks_port, "protocol": "socks" }],
        "outbounds": outbounds
    })
}

/// Smart SNI candidate pool matching `SmartSniCandidates.kt`.
pub fn smart_sni_candidates() -> Vec<&'static str> {
    vec![
        "www.google.com",
        "www.cloudflare.com",
        "www.microsoft.com",
        "www.apple.com",
        "cdn.jsdelivr.net",
        "ajax.googleapis.com",
        "fonts.googleapis.com",
        "www.wikipedia.org",
        "github.com",
        "developer.mozilla.org",
        "www.fastly.com",
        "www.akamai.com",
        "assets.msn.com",
        "dl.google.com",
        "unpkg.com",
        "cdnjs.cloudflare.com",
    ]
}

/// Summarize firewall support across all 11 engines.
pub fn firewall_engine_catalog() -> Vec<Value> {
    FirewallEngine::ALL
        .iter()
        .map(|e| {
            json!({
                "id": e.id(),
                "label": e.label(),
                "sni": e.supports_sni(),
                "endpoint": e.supports_endpoint(),
                "default_port": e.default_port(),
            })
        })
        .collect()
}
