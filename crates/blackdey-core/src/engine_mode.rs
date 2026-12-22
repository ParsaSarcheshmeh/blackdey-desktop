use serde::{Deserialize, Serialize};
use std::fmt;

/// Every Blackdey connection engine (all 26 modes, matching Android `EngineMode.kt` 1:1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineMode {
    XrayCf,
    TorWebtunnel,
    UacPow,
    UacDirect,
    FoxyFirefox,
    Wireguard,
    Geph,
    Amnezia,
    Outline,
    Openvpn,
    WarpPsiphon,
    DirectTor,
    DirectPsiphon,
    Snowflake,
    Lantern,
    Unbounded,
    DonatedQuic,
    Dnstt,
    Opera,
    Fluxcore,
    Openrung,
    Sstp,
    Cloudflare,
    V2,
    Urnetwork,
    DirectUrnetwork,
}

impl EngineMode {
    pub const ALL: &'static [EngineMode] = &[
        Self::XrayCf,
        Self::TorWebtunnel,
        Self::UacPow,
        Self::UacDirect,
        Self::FoxyFirefox,
        Self::Wireguard,
        Self::Geph,
        Self::Amnezia,
        Self::Outline,
        Self::Openvpn,
        Self::WarpPsiphon,
        Self::DirectTor,
        Self::DirectPsiphon,
        Self::Snowflake,
        Self::Lantern,
        Self::Unbounded,
        Self::DonatedQuic,
        Self::Dnstt,
        Self::Opera,
        Self::Fluxcore,
        Self::Openrung,
        Self::Sstp,
        Self::Cloudflare,
        Self::V2,
        Self::Urnetwork,
        Self::DirectUrnetwork,
    ];

    pub const SINGLE_CORE: &'static [EngineMode] = &[
        Self::Dnstt,
        Self::DonatedQuic,
        Self::Unbounded,
        Self::Lantern,
        Self::Snowflake,
        Self::V2,
        Self::Urnetwork,
    ];

    pub const DEFAULT_AUTO_ORDER: &'static [EngineMode] = &[
        Self::XrayCf,
        Self::FoxyFirefox,
        Self::Wireguard,
        Self::TorWebtunnel,
        Self::UacPow,
        Self::Geph,
        Self::UacDirect,
    ];

    pub const AUTO_OPT_IN: &'static [EngineMode] = &[
        Self::WarpPsiphon,
        Self::DirectTor,
        Self::DirectPsiphon,
        Self::Snowflake,
        Self::Lantern,
        Self::Unbounded,
        Self::DonatedQuic,
        Self::Dnstt,
        Self::Urnetwork,
        Self::DirectUrnetwork,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::XrayCf => "xray_cf",
            Self::TorWebtunnel => "tor_webtunnel",
            Self::UacPow => "warp_uac",
            Self::UacDirect => "direct_uac",
            Self::FoxyFirefox => "foxy_firefox",
            Self::Wireguard => "wireguard",
            Self::Geph => "geph",
            Self::Amnezia => "amnezia",
            Self::Outline => "outline",
            Self::Openvpn => "openvpn",
            Self::WarpPsiphon => "warp_psiphon",
            Self::DirectTor => "direct_tor",
            Self::DirectPsiphon => "direct_psiphon",
            Self::Snowflake => "tor_snowflake",
            Self::Lantern => "lantern",
            Self::Unbounded => "lantern_unbounded",
            Self::DonatedQuic => "donated_quic",
            Self::Dnstt => "dnstt",
            Self::Opera => "opera",
            Self::Fluxcore => "fluxcore",
            Self::Openrung => "openrung",
            Self::Sstp => "sstp",
            Self::Cloudflare => "cloudflare",
            Self::V2 => "v2",
            Self::Urnetwork => "urnetwork",
            Self::DirectUrnetwork => "direct_urnetwork",
        }
    }

    pub fn number(self) -> u8 {
        match self {
            Self::XrayCf => 1,
            Self::TorWebtunnel => 2,
            Self::UacPow => 3,
            Self::UacDirect => 4,
            Self::FoxyFirefox => 5,
            Self::Wireguard => 6,
            Self::Geph => 7,
            Self::Amnezia => 8,
            Self::Outline => 9,
            Self::Openvpn => 10,
            Self::WarpPsiphon => 11,
            Self::DirectTor => 12,
            Self::DirectPsiphon => 13,
            Self::Snowflake => 14,
            Self::Lantern => 15,
            Self::Unbounded => 16,
            Self::DonatedQuic => 17,
            Self::Dnstt => 18,
            Self::Opera => 19,
            Self::Fluxcore => 20,
            Self::Openrung => 21,
            Self::Sstp => 22,
            Self::Cloudflare => 23,
            Self::V2 => 24,
            Self::Urnetwork => 25,
            Self::DirectUrnetwork => 26,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::XrayCf => "Xray",
            Self::TorWebtunnel => "Tor",
            Self::UacPow => "WARP UAC",
            Self::UacDirect => "DIRECT UAC",
            Self::FoxyFirefox => "Firefox VPN",
            Self::Wireguard => "Windscribe",
            Self::Geph => "Geph",
            Self::Amnezia => "Amnezia",
            Self::Outline => "Outline",
            Self::Openvpn => "OpenVPN",
            Self::WarpPsiphon => "WARP → Psiphon",
            Self::DirectTor => "DIRECT → Tor",
            Self::DirectPsiphon => "DIRECT → Psiphon",
            Self::Snowflake => "Tor Snowflake",
            Self::Lantern => "Lantern",
            Self::Unbounded => "Lantern Unbounded",
            Self::DonatedQuic => "Hysteria2 / TUIC",
            Self::Dnstt => "DNS Tunnel",
            Self::Opera => "Opera Proxy",
            Self::Fluxcore => "Fluxcore",
            Self::Openrung => "OpenRung",
            Self::Sstp => "SSTP Proxy",
            Self::Cloudflare => "Cloudflare",
            Self::V2 => "V2",
            Self::Urnetwork => "URnetwork",
            Self::DirectUrnetwork => "DIRECT → URnetwork",
        }
    }

    pub fn log_tag(self) -> &'static str {
        match self {
            Self::XrayCf => "XRAY",
            Self::TorWebtunnel => "TOR",
            Self::UacPow => "WARP UAC",
            Self::UacDirect => "DIRECT UAC",
            Self::FoxyFirefox => "FOXY",
            Self::Wireguard => "WIREGUARD",
            Self::Geph => "GEPH",
            Self::Amnezia => "AMNEZIA",
            Self::Outline => "OUTLINE",
            Self::Openvpn => "OPENVPN",
            Self::WarpPsiphon => "WARP>PSIPHON",
            Self::DirectTor => "DIRECT>TOR",
            Self::DirectPsiphon => "DIRECT>PSIPHON",
            Self::Snowflake => "SNOWFLAKE",
            Self::Lantern => "LANTERN",
            Self::Unbounded => "UNBOUNDED",
            Self::DonatedQuic => "HY2-TUIC",
            Self::Dnstt => "DNSTT",
            Self::Opera => "OPERA",
            Self::Fluxcore => "FLUXCORE",
            Self::Openrung => "OPENRUNG",
            Self::Sstp => "SSTP",
            Self::Cloudflare => "CLOUDFLARE",
            Self::V2 => "V2",
            Self::Urnetwork => "URNET",
            Self::DirectUrnetwork => "DIRECT>URNET",
        }
    }

    pub fn numbered_label(self) -> String {
        format!("Engine {} - {}", self.number(), self.label())
    }

    pub fn display_name(self, pow_exit: &str) -> &'static str {
        if self == Self::UacPow {
            match pow_exit {
                "warp" => "WARP",
                "psiphon" => "Psiphon",
                _ => "Psiphon + WARP",
            }
        } else {
            self.label()
        }
    }

    pub fn legacy_ids(self) -> &'static [&'static str] {
        match self {
            Self::UacPow => &["uac_pow"],
            Self::UacDirect => &["uac_direct", "act_hitch"],
            _ => &[],
        }
    }

    pub fn by_id(raw: &str) -> Option<Self> {
        let key = raw.trim().to_ascii_lowercase();
        if key.is_empty() {
            return None;
        }
        Self::ALL
            .iter()
            .copied()
            .find(|m| m.id() == key)
            .or_else(|| {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|m| m.legacy_ids().iter().any(|l| *l == key))
            })
            .or_else(|| match key.as_str() {
                "xray" | "xray_cf" | "xraycf" => Some(Self::XrayCf),
                "tor" | "tor_webtunnel" | "torwebtunnel" => Some(Self::TorWebtunnel),
                "pow" | "uac_pow" | "uacpow" | "warp_uac" => Some(Self::UacPow),
                "direct" | "uac_direct" | "uacdirect" | "direct_uac" => Some(Self::UacDirect),
                "foxy" | "firefox" | "foxy_firefox" | "foxyfirefox" => Some(Self::FoxyFirefox),
                "wg" | "windscribe" | "wireguard" => Some(Self::Wireguard),
                "snowflake" | "tor_snowflake" => Some(Self::Snowflake),
                "unbounded" | "lantern_unbounded" => Some(Self::Unbounded),
                "donated_quic" | "quic" | "hy2" => Some(Self::DonatedQuic),
                _ => None,
            })
    }

    pub fn from_stored(raw: &str) -> Self {
        Self::by_id(raw).unwrap_or(Self::XrayCf)
    }

    pub fn is_legacy_id(raw: &str) -> bool {
        if let Some(m) = Self::by_id(raw) {
            !m.id().eq_ignore_ascii_case(raw.trim())
        } else {
            false
        }
    }

    pub fn is_chain(self) -> bool {
        matches!(
            self,
            Self::WarpPsiphon | Self::DirectTor | Self::DirectPsiphon | Self::DirectUrnetwork
        )
    }

    pub fn is_single_core(self) -> bool {
        Self::SINGLE_CORE.contains(&self)
    }

    pub fn on_chain_plumbing(self) -> bool {
        self.is_chain() || self.is_single_core()
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|m| *m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    /// Manual order shown in EnginesScreen (mirrors `EngineChoice.MANUAL_ORDER`).
    pub fn choice_rows() -> Vec<EngineChoiceInfo> {
        vec![
            EngineChoiceInfo::new("auto", "Auto", "انتخاب خودکار سریع‌ترین موتور سالم", None, None, false),
            EngineChoiceInfo::new("v2", "V2", "کانفیگ خودتان با هر پروتکل: Hysteria2، TUIC، WireGuard، SS، Mieru و…", Some(Self::V2), None, false),
            EngineChoiceInfo::new("xray", "Xray", "VLESS، VMess، Trojan، Reality · کانفیگ و اشتراک خودتان", Some(Self::XrayCf), None, false),
            EngineChoiceInfo::new("firefox", "Firefox VPN", "MASQUE با حساب فایرفاکس خودتان", Some(Self::FoxyFirefox), None, false),
            EngineChoiceInfo::new("wireguard", "Windscribe", "حساب رایگان Windscribe خودتان، ضد سانسور ایران", Some(Self::Wireguard), None, false),
            EngineChoiceInfo::new("warp", "WARP", "WireGuard / MASQUE روی شبکه‌ی کلودفلر", Some(Self::UacPow), Some("warp"), false),
            EngineChoiceInfo::new("psiphon", "Psiphon", "بدون کانفیگ، مقاوم در فیلترینگ سنگین", Some(Self::UacPow), Some("psiphon"), false),
            EngineChoiceInfo::new("geph", "Geph", "بدون ایمیل و فایل، حساب رایگان ناشناس داخل برنامه", Some(Self::Geph), None, false),
            EngineChoiceInfo::new("direct", "DIRECT UAC", "بدون سرور، عبور مستقیم از فیلتر (DPI)", Some(Self::UacDirect), None, false),
            EngineChoiceInfo::new("cloudflare", "Cloudflare", "ورکر VLESS خودتان یا WARP، با خروجی Psiphon یا Tor", Some(Self::Cloudflare), None, false),
            EngineChoiceInfo::new("opera", "Opera Proxy", "پراکسی رایگان Opera، بدون حساب و کانفیگ", Some(Self::Opera), None, false),
            EngineChoiceInfo::new("fluxcore", "Fluxcore", "پراکسی رایگان WireGuard / AmneziaWG / WG-TLS، بدون کانفیگ", Some(Self::Fluxcore), None, false),
            EngineChoiceInfo::new("tor", "Tor", "پل‌های WebTunnel · بیشترین ناشناسی، سرعت کمتر", Some(Self::TorWebtunnel), None, false),
            EngineChoiceInfo::new("snowflake", "Tor Snowflake", "بدون فایل: Tor از راه پراکسی‌های داوطلب WebRTC", Some(Self::Snowflake), None, false),
            EngineChoiceInfo::new("lantern", "Lantern", "کانفیگ lantern-box که گردانندهٔ سرور داده", Some(Self::Lantern), None, false),
            EngineChoiceInfo::new("openrung", "OpenRung", "شبکهٔ رله‌های OpenRung، بدون کانفیگ", Some(Self::Openrung), None, false),
            EngineChoiceInfo::new("urnetwork", "URnetwork", "شبکهٔ اشتراکی URnetwork با حساب خودتان؛ تنها یا از روی DIRECT", Some(Self::Urnetwork), None, false),
            EngineChoiceInfo::new("sstp", "SSTP Proxy", "سرورهای MS-SSTP / SoftEther / VPN Gate", Some(Self::Sstp), None, false),
            EngineChoiceInfo::new("openvpn", "OpenVPN", "سرورهای داوطلب VPN Gate بدون فایل، یا پروفایل .ovpn خودتان", Some(Self::Openvpn), None, false),
            EngineChoiceInfo::new("amnezia", "Amnezia", "سرورهای داخلی، یا کانفیگ AmneziaWG خودتان (.conf، QR یا لینک)", Some(Self::Amnezia), None, false),
            EngineChoiceInfo::new("outline", "Outline", "سرورهای داخلی، یا کلید Outline خودتان (ss://، ssconf:// یا QR)", Some(Self::Outline), None, false),
            EngineChoiceInfo::new("donated_quic", "Hysteria2 / TUIC", "سرورهای اهدایی UDP/QUIC، با هشدار", Some(Self::DonatedQuic), None, false),
            EngineChoiceInfo::new("dnstt", "DNS Tunnel", "آخرین راه: تونل DNS با سرور dnstt خودتان", Some(Self::Dnstt), None, false),
            EngineChoiceInfo::new("unbounded", "Lantern Unbounded", "پراکسی‌های داوطلب WebRTC (سرور هماهنگ‌کننده و خروجی خودتان)", Some(Self::Unbounded), None, true),
        ]
    }
}

impl fmt::Display for EngineMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineChoiceInfo {
    pub id: String,
    pub title: String,
    pub subtitle_fa: String,
    pub mode: Option<EngineMode>,
    pub mode_id: Option<String>,
    pub pow_exit: Option<String>,
    pub folded: bool,
}

impl EngineChoiceInfo {
    fn new(
        id: &str,
        title: &str,
        subtitle_fa: &str,
        mode: Option<EngineMode>,
        pow_exit: Option<&str>,
        folded: bool,
    ) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            subtitle_fa: subtitle_fa.to_string(),
            mode,
            mode_id: mode.map(|m| m.id().to_string()),
            pow_exit: pow_exit.map(|s| s.to_string()),
            folded,
        }
    }
}

/// Chain options mirroring `ChainOptions.kt`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ChainOptions {
    pub warp_under: String,       // "none" | "psiphon" | "cloudflare"
    pub psiphon_under: String,    // "none" | "warp" | "direct"
    pub tor_under: String,        // "none" | "direct" | "snowflake"
    pub direct: String,           // "none" | "psiphon" | "tor" | "urnetwork"
    pub direct_row: bool,
    pub urnetwork_under: String,  // "none" | "direct"
    pub lantern: String,          // "lantern" | "unbounded"
    pub cloudflare_via_warp: bool,
    pub exit_rotation: bool,
    pub migrated: bool,
}

impl Default for ChainOptions {
    fn default() -> Self {
        Self {
            warp_under: "none".into(),
            psiphon_under: "none".into(),
            tor_under: "none".into(),
            direct: "none".into(),
            direct_row: false,
            urnetwork_under: "none".into(),
            lantern: "lantern".into(),
            cloudflare_via_warp: false,
            exit_rotation: false,
            migrated: true,
        }
    }
}

impl ChainOptions {
    pub fn resolve(&self, choice_id: &str) -> Option<(EngineMode, Option<String>)> {
        match choice_id {
            "v2" => Some((EngineMode::V2, None)),
            "xray" => Some((EngineMode::XrayCf, None)),
            "firefox" => Some((EngineMode::FoxyFirefox, None)),
            "wireguard" => Some((EngineMode::Wireguard, None)),
            "geph" => Some((EngineMode::Geph, None)),
            "opera" => Some((EngineMode::Opera, None)),
            "fluxcore" => Some((EngineMode::Fluxcore, None)),
            "openrung" => Some((EngineMode::Openrung, None)),
            "sstp" => Some((EngineMode::Sstp, None)),
            "amnezia" => Some((EngineMode::Amnezia, None)),
            "outline" => Some((EngineMode::Outline, None)),
            "openvpn" => Some((EngineMode::Openvpn, None)),
            "donated_quic" => Some((EngineMode::DonatedQuic, None)),
            "dnstt" => Some((EngineMode::Dnstt, None)),
            "snowflake" => Some((EngineMode::Snowflake, None)),
            "cloudflare" => Some((EngineMode::Cloudflare, None)),
            "unbounded" => Some((EngineMode::Unbounded, None)),
            "lantern" => {
                if self.lantern == "unbounded" {
                    Some((EngineMode::Unbounded, None))
                } else {
                    Some((EngineMode::Lantern, None))
                }
            }
            "warp" => match self.warp_under.as_str() {
                "psiphon" => Some((EngineMode::WarpPsiphon, Some("warp".into()))),
                "cloudflare" => Some((EngineMode::Cloudflare, None)),
                _ => Some((EngineMode::UacPow, Some("warp".into()))),
            },
            "psiphon" => match self.psiphon_under.as_str() {
                "warp" => Some((EngineMode::UacPow, Some("chain".into()))),
                "direct" => Some((EngineMode::DirectPsiphon, Some("psiphon".into()))),
                _ => Some((EngineMode::UacPow, Some("psiphon".into()))),
            },
            "tor" => match self.tor_under.as_str() {
                "direct" => Some((EngineMode::DirectTor, None)),
                "snowflake" => Some((EngineMode::Snowflake, None)),
                _ => Some((EngineMode::TorWebtunnel, None)),
            },
            "direct" => match self.direct.as_str() {
                "psiphon" => Some((EngineMode::DirectPsiphon, None)),
                "tor" => Some((EngineMode::DirectTor, None)),
                "urnetwork" => Some((EngineMode::DirectUrnetwork, None)),
                _ => Some((EngineMode::UacDirect, None)),
            },
            "urnetwork" => {
                if self.urnetwork_under == "direct" {
                    Some((EngineMode::DirectUrnetwork, None))
                } else {
                    Some((EngineMode::Urnetwork, None))
                }
            }
            _ => None,
        }
    }
}
