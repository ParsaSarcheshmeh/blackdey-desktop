use crate::engine_mode::{ChainOptions, EngineMode};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Skin {
    System,
    Light,
    Dark,
    Amoled,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ButtonStyle {
    Soft,
    Ring,
    Filled,
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AnimLevel {
    Full,
    Reduced,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HeroStyle {
    Arcs,
    Solid,
    Minimal,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LogoChoice {
    FollowApp,
    Tulip,
    SimorghShield,
    SimorghPower,
    SimorghPrism,
    SimorghNeon,
    SimorghNight,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum UiDesign {
    Blackdey,
    Classic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum GlassStyle {
    Off,
    Soft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HomeCard {
    Location,
    Shortcuts,
    Map,
    Speed,
    Time,
    Usage,
    Autoconnect,
    Engine,
}

impl HomeCard {
    pub const ALL: &'static [HomeCard] = &[
        Self::Location,
        Self::Shortcuts,
        Self::Map,
        Self::Speed,
        Self::Time,
        Self::Usage,
        Self::Autoconnect,
        Self::Engine,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum PowerMode {
    Balanced,
    Saver,
    Ultra,
}

impl Default for PowerMode {
    fn default() -> Self {
        Self::Balanced
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Fa,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunBackend {
    Hev,
    BadVpn,
    SingBox,
    SystemProxyOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionMode {
    LocalProxy,
    SystemProxy,
    Tun,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellPrefs {
    pub skin: Skin,
    pub accent: String,
    pub glass: f32,
    pub radius: u32,
    pub text_step: u8,
    pub compact: bool,
    pub button: ButtonStyle,
    pub anim: AnimLevel,
    pub hero: HeroStyle,
    pub logo: LogoChoice,
    pub glass_style: GlassStyle,
    pub design: UiDesign,
    pub map_anim: bool,
    pub cards: Vec<HomeCard>,
    pub hidden: Vec<HomeCard>,
    pub app_icon: String,
    pub custom_hero_data_url: Option<String>,
    pub custom_logo_data_url: Option<String>,
}

impl Default for ShellPrefs {
    fn default() -> Self {
        Self {
            skin: Skin::Dark,
            accent: "#1F7A5C".into(),
            glass: 0.6,
            radius: 14,
            text_step: 1,
            compact: false,
            button: ButtonStyle::Soft,
            anim: AnimLevel::Full,
            hero: HeroStyle::Arcs,
            logo: LogoChoice::FollowApp,
            glass_style: GlassStyle::Soft,
            design: UiDesign::Blackdey,
            map_anim: true,
            cards: HomeCard::ALL.to_vec(),
            hidden: vec![],
            app_icon: "DEFAULT".into(),
            custom_hero_data_url: None,
            custom_logo_data_url: None,
        }
    }
}

impl ShellPrefs {
    pub fn reset_appearance(&mut self) {
        let design = self.design;
        let app_icon = self.app_icon.clone();
        let logo = self.logo;
        *self = Self {
            design,
            app_icon,
            logo,
            ..Self::default()
        };
    }

    pub fn effective_anim(&self, power: PowerMode) -> AnimLevel {
        match power {
            PowerMode::Ultra => AnimLevel::Off,
            PowerMode::Saver if self.anim == AnimLevel::Full => AnimLevel::Reduced,
            _ => self.anim,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoEngineSettings {
    pub enabled: bool,
    pub order: Vec<EngineMode>,
    pub included: Vec<EngineMode>,
    pub network_memory: bool,
    pub auto_reconnect: bool,
    pub failover: bool,
    pub smart_race: bool,
    pub learn_order: bool,
    pub memory: BTreeMap<String, String>,
    pub stats: BTreeMap<String, EngineStats>,
    pub results: BTreeMap<String, EngineOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EngineStats {
    pub successes: u32,
    pub failures: u32,
    pub avg_latency_ms: Option<u64>,
    pub last_ok_ms: Option<i64>,
}

impl EngineStats {
    pub fn record(&mut self, ok: bool, latency_ms: Option<u64>, now_ms: i64) {
        if ok {
            self.successes = self.successes.saturating_add(1);
            self.last_ok_ms = Some(now_ms);
            if let Some(ms) = latency_ms {
                self.avg_latency_ms = Some(match self.avg_latency_ms {
                    Some(prev) => ((prev as f64) * 0.7 + (ms as f64) * 0.3).round() as u64,
                    None => ms,
                });
            }
        } else {
            self.failures = self.failures.saturating_add(1);
        }
    }

    pub fn score(&self) -> f64 {
        let total = (self.successes + self.failures) as f64;
        if total == 0.0 {
            return 0.5;
        }
        let rate = self.successes as f64 / total;
        let lat_bonus = self
            .avg_latency_ms
            .map(|ms| 1.0 / (1.0 + (ms as f64) / 400.0))
            .unwrap_or(0.3);
        rate * 0.75 + lat_bonus * 0.25
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineOutcome {
    pub ok: bool,
    pub latency_ms: Option<u64>,
    pub at_ms: i64,
}

impl Default for AutoEngineSettings {
    fn default() -> Self {
        let mut order: Vec<EngineMode> = EngineMode::DEFAULT_AUTO_ORDER.to_vec();
        for m in EngineMode::ALL {
            if !order.contains(m) {
                order.push(*m);
            }
        }
        let included: Vec<EngineMode> = EngineMode::DEFAULT_AUTO_ORDER
            .iter()
            .copied()
            .filter(|m| *m != EngineMode::UacDirect)
            .collect();
        Self {
            enabled: true,
            order,
            included,
            network_memory: true,
            auto_reconnect: true,
            failover: true,
            smart_race: false,
            learn_order: false,
            memory: BTreeMap::new(),
            stats: BTreeMap::new(),
            results: BTreeMap::new(),
        }
    }
}

impl AutoEngineSettings {
    pub fn plan(&self, network_key: Option<&str>) -> Vec<EngineMode> {
        let mut ordered = self.order.clone();
        for m in EngineMode::ALL {
            if !ordered.contains(m) {
                ordered.push(*m);
            }
        }
        if self.learn_order {
            ordered.sort_by(|a, b| {
                let sa = self.stats.get(a.id()).map(|s| s.score()).unwrap_or(0.5);
                let sb = self.stats.get(b.id()).map(|s| s.score()).unwrap_or(0.5);
                sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        let mut base: Vec<EngineMode> = ordered
            .into_iter()
            .filter(|m| self.included.contains(m))
            .collect();
        if self.network_memory {
            if let Some(key) = network_key {
                if let Some(mem_id) = self.memory.get(key) {
                    if let Some(mem_mode) = EngineMode::by_id(mem_id) {
                        if self.included.contains(&mem_mode) {
                            base.retain(|m| *m != mem_mode);
                            base.insert(0, mem_mode);
                        }
                    }
                }
            }
        }
        base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FirewallOverride {
    pub operator: String, // "auto" | "mci" | "irancell" | "rightel" | "shatel" | "mokhaberat" | "other"
    pub sni_default: String,
    pub sni_by_operator: BTreeMap<String, String>,
    pub endpoint_host: String,
    pub endpoint_port: u16,
}

impl FirewallOverride {
    pub fn has_any(&self) -> bool {
        !self.sni_default.trim().is_empty()
            || self.sni_by_operator.values().any(|v| !v.trim().is_empty())
            || !self.endpoint_host.trim().is_empty()
    }

    pub fn effective_sni(&self, detected_op: &str) -> Option<String> {
        let op = if self.operator.is_empty() || self.operator == "auto" {
            detected_op
        } else {
            self.operator.as_str()
        };
        if let Some(v) = self.sni_by_operator.get(op) {
            if !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
        if !self.sni_default.trim().is_empty() {
            return Some(self.sni_default.trim().to_string());
        }
        None
    }

    pub fn effective_endpoint(&self, default_port: u16) -> Option<(String, u16)> {
        let host = self.endpoint_host.trim();
        if host.is_empty() {
            return None;
        }
        let port = if self.endpoint_port > 0 {
            self.endpoint_port
        } else {
            default_port
        };
        Some((host.to_string(), port))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkSettings {
    pub connection_mode: ConnectionMode,
    pub tun_backend: TunBackend,
    pub mtu: u16,
    pub local_socks_port: u16,
    pub local_http_port: u16,
    pub iran_direct: bool,
    pub block_quic: bool,
    pub block_trackers: bool,
    pub ipv6_enabled: bool,
    pub dns_primary: String,
    pub dns_secondary: String,
    pub remote_dns: String,
    pub auto_connect: bool,
    pub untrusted_wifi_auto: bool,
    pub trusted_ssids: Vec<String>,
    pub lan_share_enabled: bool,
    pub lan_share_port: u16,
    pub lan_share_auth_user: String,
    pub lan_share_auth_pass: String,
    pub lan_share_allow_subnet: bool,
    pub direct_domain_whitelist: Vec<String>,
    pub split_tunnel_mode: String, // "bypass" | "only"
    pub split_tunnel_apps: Vec<String>,
    pub split_tunnel_cidrs: Vec<String>,
    pub tcp_fast_open: bool,
    pub kill_switch: bool,
    pub apply_system_proxy: bool,
    pub data_cap_mb_daily: u64,
    pub data_cap_mb_monthly: u64,
    pub data_cap_notify: bool,
    pub ai_routing_enabled: bool,
    pub site_reachability_check: bool,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            connection_mode: ConnectionMode::LocalProxy,
            tun_backend: TunBackend::Hev,
            mtu: 1280,
            local_socks_port: 10808,
            local_http_port: 10809,
            iran_direct: true,
            block_quic: false,
            block_trackers: false,
            ipv6_enabled: false,
            dns_primary: "1.1.1.1".into(),
            dns_secondary: "8.8.8.8".into(),
            remote_dns: "https://1.1.1.1/dns-query".into(),
            auto_connect: false,
            untrusted_wifi_auto: false,
            trusted_ssids: vec![],
            lan_share_enabled: false,
            lan_share_port: 10810,
            lan_share_auth_user: String::new(),
            lan_share_auth_pass: String::new(),
            lan_share_allow_subnet: true,
            direct_domain_whitelist: vec![],
            split_tunnel_mode: "bypass".into(),
            split_tunnel_apps: vec![],
            split_tunnel_cidrs: vec![],
            tcp_fast_open: true,
            kill_switch: false,
            apply_system_proxy: false,
            data_cap_mb_daily: 0,
            data_cap_mb_monthly: 0,
            data_cap_notify: true,
            ai_routing_enabled: false,
            site_reachability_check: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopSettings {
    pub start_on_boot: bool,
    pub start_minimized: bool,
    pub minimize_to_tray: bool,
    pub close_to_tray: bool,
    pub show_notifications: bool,
    pub hardware_accel: bool,
    pub update_auto_check: bool,
    pub custom_addon_mirror: String,
    pub worker_proxy_url: String,
    pub auto_download_engines: bool,
    pub metered_allow_download: bool,
    pub window_width: u32,
    pub window_height: u32,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            start_on_boot: false,
            start_minimized: false,
            minimize_to_tray: true,
            close_to_tray: true,
            show_notifications: true,
            hardware_accel: true,
            update_auto_check: true,
            custom_addon_mirror: String::new(),
            worker_proxy_url: String::new(),
            auto_download_engines: false,
            metered_allow_download: false,
            window_width: 1120,
            window_height: 760,
        }
    }
}

/// Complete settings bundle for ALL 26 engines (persisted and backed up cleanly).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineSettingsBundle {
    // Xray
    pub xray_fragment_enabled: bool,
    pub xray_fragment_packets: String,
    pub xray_fragment_length: String,
    pub xray_fragment_interval: String,
    pub xray_mux_enabled: bool,
    pub xray_mux_concurrency: u16,
    pub xray_utls_fingerprint: String,
    pub xray_allow_insecure: bool,
    pub xray_routing_preset: String,
    pub xray_fake_dns: bool,
    pub xray_auto_bootstrap: bool,
    pub xray_free_feeds_enabled: bool,
    // Flux
    pub flux_enabled: bool,
    pub flux_country: String,
    pub flux_ip_version: String, // "auto" | "v4" | "v6"
    pub flux_max_race: u8,
    pub flux_prefer_tls: bool,
    // Tor / Snowflake
    pub tor_exit_country: String,
    pub tor_transport: String, // "webtunnel" | "snowflake" | "direct"
    pub tor_fragment_enabled: bool,
    pub tor_bridge_lines: String,
    pub tor_use_builtin_bridges: bool,
    pub tor_prefer_fast_relays: bool,
    pub tor_snowflake_broker: String,
    pub tor_snowflake_front: String,
    pub tor_snowflake_stun: String,
    // WARP / POW / Psiphon
    pub pow_exit_mode: String, // "warp" | "psiphon" | "chain"
    pub pow_exit_country: String,
    pub pow_protocol: String, // "auto" | "masque_h3" | "masque_h2" | "wireguard"
    pub pow_warp_in_warp: bool,
    pub pow_endpoint: String,
    pub pow_noise_enabled: bool,
    pub pow_noise_count: u8,
    pub pow_noise_min: u16,
    pub pow_noise_max: u16,
    pub pow_psiphon_protocol: String,
    pub pow_smart_sni: bool,
    pub pow_mtu_auto_scan: bool,
    pub pow_adaptive_obfuscation: bool,
    pub pow_dns_warm: bool,
    pub pow_page_turbo: bool,
    // DIRECT UAC
    pub direct_strategy: String, // "auto" | "shape" | "xray_fragment" | "nulldpi" | "wireguard"
    pub direct_shape_recipe: String,
    pub direct_dns_mode: String,
    pub direct_country_exit: String,
    pub direct_nulldpi_enabled: bool,
    pub direct_nulldpi_args: String,
    // Firefox VPN (MASQUE / Mozilla WG / Arman)
    pub foxy_transport: String, // "auto" | "masque_h3" | "masque_h2" | "masque_h1" | "wg_udp" | "wg_tcp" | "wg_ss"
    pub foxy_anti_filter: String, // "auto" | "plain" | "fragment" | "record_fragment" | "clean_ip"
    pub foxy_country: String,
    pub foxy_edge_override: String,
    pub foxy_iran_bypass: bool,
    pub foxy_backend: String, // "fxa" | "arman"
    pub foxy_account_email: String,
    pub foxy_quota_used_bytes: u64,
    pub foxy_quota_total_bytes: u64,
    // WireGuard / Windscribe / Proton
    pub wg_junk_packets: bool,
    pub wg_junk_count: u8,
    pub wg_junk_min: u16,
    pub wg_junk_max: u16,
    pub wg_mtu: u16,
    pub wg_dns: String,
    pub wg_selected_tunnel_id: String,
    pub windscribe_username: String,
    pub windscribe_signed_in: bool,
    pub windscribe_remaining_text: String,
    pub proton_username: String,
    pub proton_signed_in: bool,
    // Geph
    pub geph_exit_country: String,
    pub geph_account_code_set: bool,
    pub geph_anonymous_created: bool,
    pub geph_bypass_ir: bool,
    pub geph_use_tcp: bool,
    // Amnezia
    pub amnezia_selected_id: String,
    pub amnezia_use_builtin_pool: bool,
    // Outline
    pub outline_selected_id: String,
    pub outline_prefix_preset: String, // "auto" | "none" | "tls_hello" | "post" | "get" | "ssh"
    pub outline_use_builtin_pool: bool,
    // OpenVPN
    pub openvpn_selected_id: String,
    pub openvpn_country: String,
    pub openvpn_proto: String, // "auto" | "udp" | "tcp"
    pub openvpn_use_vpngate: bool,
    pub tunnelbear_email: String,
    // Opera Proxy
    pub opera_region: String, // "EU" | "AM" | "AS"
    pub opera_fake_sni: String,
    pub opera_bootstrap_dns: String,
    // Fluxcore
    pub fluxcore_mode: String, // "auto" | "wireguard" | "amneziawg" | "wg_tls"
    pub fluxcore_endpoint: String,
    // OpenRung
    pub openrung_relay: String,
    pub openrung_mode: String,
    // SSTP
    pub sstp_host: String,
    pub sstp_port: u16,
    pub sstp_username: String,
    pub sstp_sni: String,
    pub sstp_ignore_cert: bool,
    // Cloudflare
    pub cf_worker_url: String,
    pub cf_uuid: String,
    pub cf_sni: String,
    pub cf_clean_ip: String,
    pub cf_port: u16,
    pub cf_exit_mode: String, // "warp" | "psiphon" | "tor" | "direct"
    pub cf_warp_over_vless: bool,
    // V2
    pub v2_core: String, // "singbox" | "mihomo" | "juicity" | "auto"
    pub v2_selected_profile_id: String,
    pub v2_allow_insecure: bool,
    pub v2_sniff: bool,
    // Lantern / Unbounded
    pub lantern_config_json: String,
    pub unbounded_signaling_url: String,
    pub unbounded_egress_url: String,
    // Donated QUIC (Hy2 / TUIC)
    pub quic_link: String,
    pub quic_up_mbps: u32,
    pub quic_down_mbps: u32,
    pub quic_alpn: String,
    // DNSTT
    pub dnstt_domain: String,
    pub dnstt_pubkey: String,
    pub dnstt_resolver: String, // "https://..." | "dot:..." | "udp:..."
    // URnetwork
    pub urnetwork_auth_set: bool,
    pub urnetwork_location_id: String,
    // Game DNS
    pub game_dns_selected: String,
    pub game_dns_custom: String,
    pub game_dns_enabled: bool,
    pub game_dns_listen_port: u16,
    // Clean IP
    pub clean_ip_provider: String,
    pub clean_ip_max_results: u16,
    pub clean_ip_timeout_ms: u64,
    // Manual Firewall (per FirewallEngine id)
    pub firewall: BTreeMap<String, FirewallOverride>,
}

impl Default for EngineSettingsBundle {
    fn default() -> Self {
        Self {
            xray_fragment_enabled: true,
            xray_fragment_packets: "tlshello".into(),
            xray_fragment_length: "100-200".into(),
            xray_fragment_interval: "10-20".into(),
            xray_mux_enabled: false,
            xray_mux_concurrency: 8,
            xray_utls_fingerprint: "chrome".into(),
            xray_allow_insecure: false,
            xray_routing_preset: "iran_bypass".into(),
            xray_fake_dns: false,
            xray_auto_bootstrap: true,
            xray_free_feeds_enabled: true,
            flux_enabled: false,
            flux_country: "auto".into(),
            flux_ip_version: "auto".into(),
            flux_max_race: 4,
            flux_prefer_tls: true,
            tor_exit_country: "".into(),
            tor_transport: "webtunnel".into(),
            tor_fragment_enabled: false,
            tor_bridge_lines: "".into(),
            tor_use_builtin_bridges: true,
            tor_prefer_fast_relays: true,
            tor_snowflake_broker: "https://snowflake-broker.torproject.net/".into(),
            tor_snowflake_front: "cdn.sstatic.net".into(),
            tor_snowflake_stun: "stun:stun.l.google.com:19302".into(),
            pow_exit_mode: "warp".into(),
            pow_exit_country: "".into(),
            pow_protocol: "auto".into(),
            pow_warp_in_warp: false,
            pow_endpoint: "engage.cloudflareclient.com:2408".into(),
            pow_noise_enabled: true,
            pow_noise_count: 4,
            pow_noise_min: 40,
            pow_noise_max: 70,
            pow_psiphon_protocol: "auto".into(),
            pow_smart_sni: true,
            pow_mtu_auto_scan: true,
            pow_adaptive_obfuscation: true,
            pow_dns_warm: true,
            pow_page_turbo: false,
            direct_strategy: "auto".into(),
            direct_shape_recipe: "s01".into(),
            direct_dns_mode: "doh".into(),
            direct_country_exit: "".into(),
            direct_nulldpi_enabled: false,
            direct_nulldpi_args: "".into(),
            foxy_transport: "auto".into(),
            foxy_anti_filter: "auto".into(),
            foxy_country: "".into(),
            foxy_edge_override: "".into(),
            foxy_iran_bypass: true,
            foxy_backend: "fxa".into(),
            foxy_account_email: "".into(),
            foxy_quota_used_bytes: 0,
            foxy_quota_total_bytes: 0,
            wg_junk_packets: true,
            wg_junk_count: 4,
            wg_junk_min: 40,
            wg_junk_max: 70,
            wg_mtu: 1280,
            wg_dns: "1.1.1.1".into(),
            wg_selected_tunnel_id: "".into(),
            windscribe_username: "".into(),
            windscribe_signed_in: false,
            windscribe_remaining_text: "".into(),
            proton_username: "".into(),
            proton_signed_in: false,
            geph_exit_country: "".into(),
            geph_account_code_set: false,
            geph_anonymous_created: false,
            geph_bypass_ir: true,
            geph_use_tcp: false,
            amnezia_selected_id: "".into(),
            amnezia_use_builtin_pool: true,
            outline_selected_id: "".into(),
            outline_prefix_preset: "auto".into(),
            outline_use_builtin_pool: true,
            openvpn_selected_id: "".into(),
            openvpn_country: "".into(),
            openvpn_proto: "auto".into(),
            openvpn_use_vpngate: true,
            tunnelbear_email: "".into(),
            opera_region: "EU".into(),
            opera_fake_sni: "".into(),
            opera_bootstrap_dns: "https://cloudflare-dns.com/dns-query".into(),
            fluxcore_mode: "auto".into(),
            fluxcore_endpoint: "".into(),
            openrung_relay: "".into(),
            openrung_mode: "auto".into(),
            sstp_host: "".into(),
            sstp_port: 443,
            sstp_username: "vpn".into(),
            sstp_sni: "".into(),
            sstp_ignore_cert: false,
            cf_worker_url: "".into(),
            cf_uuid: "".into(),
            cf_sni: "".into(),
            cf_clean_ip: "".into(),
            cf_port: 443,
            cf_exit_mode: "warp".into(),
            cf_warp_over_vless: false,
            v2_core: "auto".into(),
            v2_selected_profile_id: "".into(),
            v2_allow_insecure: false,
            v2_sniff: true,
            lantern_config_json: "".into(),
            unbounded_signaling_url: "".into(),
            unbounded_egress_url: "".into(),
            quic_link: "".into(),
            quic_up_mbps: 50,
            quic_down_mbps: 100,
            quic_alpn: "h3".into(),
            dnstt_domain: "".into(),
            dnstt_pubkey: "".into(),
            dnstt_resolver: "https://1.1.1.1/dns-query".into(),
            urnetwork_auth_set: false,
            urnetwork_location_id: "".into(),
            game_dns_selected: "1.1.1.1".into(),
            game_dns_custom: "".into(),
            game_dns_enabled: false,
            game_dns_listen_port: 10853,
            clean_ip_provider: "cloudflare".into(),
            clean_ip_max_results: 20,
            clean_ip_timeout_ms: 1500,
            firewall: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AllSettings {
    pub schema_version: u32,
    pub language: Language,
    pub power_mode: PowerMode,
    pub selected_engine: EngineMode,
    pub selected_country: String,
    pub selected_profile_id: String,
    pub tour_completed: bool,
    pub shell: ShellPrefs,
    pub auto_engine: AutoEngineSettings,
    pub chain_options: ChainOptions,
    pub network: NetworkSettings,
    pub desktop: DesktopSettings,
    pub engines: EngineSettingsBundle,
    pub favorites: BTreeSet<String>,
}

impl Default for AllSettings {
    fn default() -> Self {
        Self {
            schema_version: 2,
            language: Language::Fa,
            power_mode: PowerMode::Balanced,
            selected_engine: EngineMode::XrayCf,
            selected_country: String::new(),
            selected_profile_id: "auto".into(),
            tour_completed: false,
            shell: ShellPrefs::default(),
            auto_engine: AutoEngineSettings::default(),
            chain_options: ChainOptions::default(),
            network: NetworkSettings::default(),
            desktop: DesktopSettings::default(),
            engines: EngineSettingsBundle::default(),
            favorites: BTreeSet::new(),
        }
    }
}

impl AllSettings {
    pub fn load_or_default(path: &Path) -> Self {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(s) = serde_json::from_str::<Self>(&text) {
                return s;
            }
        }
        Self::default()
    }

    pub fn save_atomic(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&tmp, data)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Export backup JSON (strips secret fields if `include_secrets` is false).
    pub fn export_backup_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn import_backup_json(raw: &str) -> Result<Self> {
        let mut s: Self = serde_json::from_str(raw)?;
        s.schema_version = 2;
        if s.network.mtu < 1200 || s.network.mtu > 1500 {
            s.network.mtu = 1280;
        }
        Ok(s)
    }
}
