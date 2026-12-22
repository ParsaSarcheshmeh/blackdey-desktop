use crate::settings::FirewallOverride;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Every engine that supports manual firewall overrides (`ManualFirewall.kt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FirewallEngine {
    Masque,
    Direct,
    V2,
    DonatedQuic,
    Lantern,
    Sstp,
    Opera,
    Cloudflare,
    TorWebtunnel,
    TorSnowflake,
    Dnstt,
}

impl FirewallEngine {
    pub const ALL: &'static [FirewallEngine] = &[
        Self::Masque,
        Self::Direct,
        Self::V2,
        Self::DonatedQuic,
        Self::Lantern,
        Self::Sstp,
        Self::Opera,
        Self::Cloudflare,
        Self::TorWebtunnel,
        Self::TorSnowflake,
        Self::Dnstt,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Masque => "masque",
            Self::Direct => "direct",
            Self::V2 => "v2",
            Self::DonatedQuic => "donated_quic",
            Self::Lantern => "lantern",
            Self::Sstp => "sstp",
            Self::Opera => "opera",
            Self::Cloudflare => "cloudflare",
            Self::TorWebtunnel => "tor_webtunnel",
            Self::TorSnowflake => "tor_snowflake",
            Self::Dnstt => "dnstt",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Masque => "WARP MASQUE",
            Self::Direct => "DIRECT",
            Self::V2 => "V2",
            Self::DonatedQuic => "Hysteria2/TUIC",
            Self::Lantern => "Lantern",
            Self::Sstp => "SSTP",
            Self::Opera => "Opera Proxy",
            Self::Cloudflare => "Cloudflare",
            Self::TorWebtunnel => "Tor WebTunnel",
            Self::TorSnowflake => "Snowflake",
            Self::Dnstt => "DNS tunnel",
        }
    }

    pub fn supports_sni(self) -> bool {
        self != Self::Dnstt
    }

    pub fn supports_endpoint(self) -> bool {
        !matches!(self, Self::Direct | Self::TorWebtunnel | Self::TorSnowflake)
    }

    pub fn default_port(self) -> u16 {
        match self {
            Self::Masque => 443,
            Self::Opera => 443,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallApplied {
    pub engine: String,
    pub operator: String,
    pub sni: Option<String>,
    pub host: Option<String>,
    pub port: u16,
}

impl FirewallApplied {
    pub fn from_override(engine: FirewallEngine, ov: &FirewallOverride, detected_op: &str) -> Option<Self> {
        let sni = if engine.supports_sni() {
            ov.effective_sni(detected_op)
        } else {
            None
        };
        let ep = if engine.supports_endpoint() {
            ov.effective_endpoint(engine.default_port())
        } else {
            None
        };
        if sni.is_none() && ep.is_none() {
            return None;
        }
        let (host, port) = match ep {
            Some((h, p)) => (Some(h), p),
            None => (None, 0),
        };
        Some(Self {
            engine: engine.id().into(),
            operator: if ov.operator.is_empty() {
                detected_op.to_string()
            } else {
                ov.operator.clone()
            },
            sni,
            host,
            port,
        })
    }

    pub fn host_port(&self, fallback_port: u16) -> String {
        let Some(ref h) = self.host else {
            return String::new();
        };
        let p = if self.port > 0 { self.port } else { fallback_port };
        if h.contains(':') && !h.starts_with('[') {
            format!("[{h}]:{p}")
        } else {
            format!("{h}:{p}")
        }
    }

    pub fn log_line(&self) -> String {
        let mut s = format!(
            "[FW] {}: firewall domain {} ({})",
            self.engine,
            self.sni.as_deref().unwrap_or("default"),
            self.operator
        );
        if self.host.is_some() {
            s.push_str(", custom server address");
        }
        s
    }
}

/// Pure config injections matching `ManualFirewallInject`.
pub fn inject_singbox_outbound(outbound: &Value, a: &FirewallApplied) -> Value {
    let mut out = outbound.clone();
    if let Some(obj) = out.as_object_mut() {
        if let Some(ref sni) = a.sni {
            if let Some(tls) = obj.get_mut("tls").and_then(|v| v.as_object_mut()) {
                let enabled = tls.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                let reality = tls
                    .get("reality")
                    .and_then(|r| r.get("enabled"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if enabled && !reality {
                    tls.insert("server_name".into(), Value::String(sni.clone()));
                }
            }
        }
        if let Some(ref host) = a.host {
            if obj.contains_key("server") {
                obj.insert("server".into(), Value::String(host.clone()));
                if a.port > 0 {
                    obj.insert("server_port".into(), Value::Number(a.port.into()));
                }
            }
        }
    }
    out
}

pub fn inject_webtunnel_line(line: &str, sni: &str) -> String {
    set_bridge_arg(line, "servername", sni, &[])
}

pub fn inject_snowflake_line(line: &str, front: &str) -> String {
    set_bridge_arg(line, "fronts", front, &["front"])
}

fn set_bridge_arg(line: &str, key: &str, value: &str, drop_keys: &[&str]) -> String {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let mut out = Vec::with_capacity(parts.len() + 1);
    let mut replaced = false;
    for (i, part) in parts.iter().enumerate() {
        if i < 2 {
            out.push((*part).to_string());
            continue;
        }
        let k = part.split('=').next().unwrap_or("").to_ascii_lowercase();
        if k == key {
            if !replaced {
                out.push(format!("{key}={value}"));
                replaced = true;
            }
        } else if !drop_keys.contains(&k.as_str()) {
            out.push((*part).to_string());
        }
    }
    if !replaced {
        out.push(format!("{key}={value}"));
    }
    out.join(" ")
}

pub fn inject_dnstt_resolver(resolver: &str, a: &FirewallApplied) -> String {
    let Some(ref host) = a.host else {
        return resolver.to_string();
    };
    let r = resolver.trim();
    if let Some(rest) = r.strip_prefix("https://") {
        let path = rest.find('/').map(|i| &rest[i..]).unwrap_or("/dns-query");
        let auth = if a.port > 0 {
            a.host_port(443)
        } else if host.contains(':') {
            format!("[{host}]")
        } else {
            host.clone()
        };
        format!("https://{auth}{path}")
    } else if r.starts_with("dot:") {
        format!("dot:{}", a.host_port(853))
    } else {
        format!("udp:{}", a.host_port(53))
    }
}

pub fn inject_opera_args(args: &[String], a: &FirewallApplied) -> Vec<String> {
    let mut out = args.to_vec();
    if let Some(ref sni) = a.sni {
        set_flag(&mut out, "-fake-SNI", sni);
    }
    if a.host.is_some() {
        set_flag(&mut out, "-override-proxy-address", &a.host_port(443));
    }
    out
}

pub fn inject_direct_json(json: &Value, a: &FirewallApplied) -> Value {
    let mut out = json.clone();
    if let Some(ref sni) = a.sni {
        let trimmed = sni.trim();
        if !trimmed.is_empty() {
            if let Some(obj) = out.as_object_mut() {
                obj.insert("connect_sni".into(), Value::String(trimmed.to_string()));
            }
        }
    }
    out
}

fn set_flag(args: &mut Vec<String>, flag: &str, value: &str) {
    if let Some(i) = args.iter().position(|x| x == flag) {
        if i + 1 < args.len() {
            args[i + 1] = value.to_string();
            return;
        }
    }
    args.push(flag.to_string());
    args.push(value.to_string());
}
