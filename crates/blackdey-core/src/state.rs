use crate::engine_mode::EngineMode;
use chrono::{TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
    Error,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self::Disconnected
    }
}

impl ConnectionState {
    pub fn can_change_engine(self) -> bool {
        matches!(self, Self::Disconnected | Self::Error)
    }

    pub fn transition(self, event: ConnectionEvent) -> Self {
        match (self, event) {
            (Self::Disconnected | Self::Error, ConnectionEvent::StartConnect) => Self::Connecting,
            (Self::Connecting, ConnectionEvent::Connected) => Self::Connected,
            (Self::Connecting, ConnectionEvent::Cancel | ConnectionEvent::DisconnectRequested) => {
                Self::Disconnecting
            }
            (Self::Connecting, ConnectionEvent::Failed) => Self::Error,
            (Self::Connected, ConnectionEvent::DisconnectRequested) => Self::Disconnecting,
            (Self::Connected, ConnectionEvent::Lost) => Self::Error,
            (Self::Connected, ConnectionEvent::Reconnect) => Self::Connecting,
            (Self::Disconnecting, ConnectionEvent::Disconnected) => Self::Disconnected,
            (Self::Disconnecting, ConnectionEvent::Failed) => Self::Error,
            (_, ConnectionEvent::ForceDisconnected) => Self::Disconnected,
            _ => self,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionEvent {
    StartConnect,
    Connected,
    Cancel,
    DisconnectRequested,
    Disconnected,
    Lost,
    Reconnect,
    Failed,
    ForceDisconnected,
}

/// Tap debouncer matching `PowerControl.kt` / `TapDebouncer`.
pub struct TapDebouncer {
    last_ms: i64,
    window_ms: i64,
}

impl TapDebouncer {
    pub fn new(window_ms: i64) -> Self {
        Self {
            last_ms: 0,
            window_ms,
        }
    }

    pub fn allow(&mut self, now_ms: i64) -> bool {
        if now_ms - self.last_ms < self.window_ms {
            return false;
        }
        self.last_ms = now_ms;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ExitPhase {
    Idle,
    Checking,
    Known,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ExitInfo {
    pub phase: ExitPhase,
    pub ip: String,
    pub country_code: String,
    pub city: String,
    pub isp: String,
    pub via_tunnel: bool,
    pub checked_at_ms: i64,
}

impl Default for ExitInfo {
    fn default() -> Self {
        Self {
            phase: ExitPhase::Idle,
            ip: String::new(),
            country_code: String::new(),
            city: String::new(),
            isp: String::new(),
            via_tunnel: false,
            checked_at_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AutoProgress {
    pub active: bool,
    pub engine: Option<EngineMode>,
    pub index: usize,
    pub total: usize,
    pub detail: String,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TrafficMetrics {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_bps: u64,
    pub tx_bps: u64,
    pub latency_ms: Option<u64>,
    pub is_measuring_latency: bool,
    pub active_connections: u32,
    pub active_socks_port: Option<u16>,
    pub active_http_port: Option<u16>,
    pub active_lan_port: Option<u16>,
    pub active_dns_port: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentLocation {
    pub engine: EngineMode,
    pub selected_code: String,
    pub country_code: String,
    pub profile_id: String,
    pub profile_name: String,
    pub at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SpeedResult {
    pub id: String,
    pub provider: String, // "ookla" | "shatel" | "loopback"
    pub server: String,
    pub server_host: String,
    pub ping_ms: f64,
    pub jitter_ms: f64,
    pub down_mbps: f64,
    pub up_mbps: f64,
    pub via_tunnel: bool,
    pub engine_id: Option<String>,
    pub at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SpeedLiveState {
    pub phase: String, // "IDLE" | "FINDING" | "PING" | "DOWNLOAD" | "UPLOAD" | "DONE" | "FAILED"
    pub provider: String,
    pub server_label: String,
    pub server_latency_ms: Option<u64>,
    pub live_mbps: f64,
    pub down_mbps: Option<f64>,
    pub up_mbps: Option<f64>,
    pub ping_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub via_tunnel: bool,
    pub engine_id: Option<String>,
    pub error: String,
    pub progress: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DailyEntry {
    pub day: String, // YYYY-MM-DD
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub protected_seconds: u64,
}

/// Persisted telemetry/usage/history state (separate from settings so traffic writes stay small).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PersistedHistory {
    pub recent_locations: Vec<RecentLocation>,
    pub speed_history: Vec<SpeedResult>,
    pub daily: BTreeMap<String, DailyEntry>,
    pub clean_ips: Vec<CleanIpRecord>,
    pub sni_history: Vec<String>,
    pub route_test_results: Vec<RouteTestRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanIpRecord {
    pub ip: String,
    pub port: u16,
    pub latency_ms: u64,
    pub provider: String,
    pub ok: bool,
    pub tested_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteTestRecord {
    pub id: String,
    pub name: String,
    pub engine_id: String,
    pub latency_ms: Option<u64>,
    pub down_mbps: Option<f64>,
    pub ok: bool,
    pub note: String,
    pub tested_at_ms: i64,
}

impl PersistedHistory {
    pub fn load_or_default(path: &Path) -> Self {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(h) = serde_json::from_str::<Self>(&text) {
                return h;
            }
        }
        Self::default()
    }

    pub fn save_atomic(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn today_key() -> String {
        Utc::now().format("%Y-%m-%d").to_string()
    }

    pub fn record_traffic(&mut self, rx_delta: u64, tx_delta: u64) {
        let key = Self::today_key();
        let entry = self.daily.entry(key.clone()).or_insert_with(|| DailyEntry {
            day: key,
            ..Default::default()
        });
        entry.rx_bytes = entry.rx_bytes.saturating_add(rx_delta);
        entry.tx_bytes = entry.tx_bytes.saturating_add(tx_delta);
    }

    pub fn record_protected_seconds(&mut self, secs: u64) {
        let key = Self::today_key();
        let entry = self.daily.entry(key.clone()).or_insert_with(|| DailyEntry {
            day: key,
            ..Default::default()
        });
        entry.protected_seconds = entry.protected_seconds.saturating_add(secs);
    }

    pub fn last_7_days(&self) -> Vec<DailyEntry> {
        let now = Utc::now();
        (0..7)
            .rev()
            .map(|back| {
                let d = now - chrono::Duration::days(back);
                let key = d.format("%Y-%m-%d").to_string();
                self.daily.get(&key).cloned().unwrap_or(DailyEntry {
                    day: key,
                    ..Default::default()
                })
            })
            .collect()
    }

    pub fn push_recent(&mut self, loc: RecentLocation) {
        self.recent_locations.retain(|r| {
            !(r.engine == loc.engine
                && r.selected_code == loc.selected_code
                && r.profile_id == loc.profile_id)
        });
        self.recent_locations.insert(0, loc);
        self.recent_locations.truncate(20);
    }

    pub fn today_total_bytes(&self) -> u64 {
        let key = Self::today_key();
        self.daily
            .get(&key)
            .map(|e| e.rx_bytes.saturating_add(e.tx_bytes))
            .unwrap_or(0)
    }

    pub fn month_total_bytes(&self) -> u64 {
        let prefix = Utc::now().format("%Y-%m-").to_string();
        self.daily
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(_, e)| e.rx_bytes.saturating_add(e.tx_bytes))
            .sum()
    }

    pub fn week_protected_seconds(&self, active_session_start_ms: i64) -> u64 {
        let mut total: u64 = self.last_7_days().iter().map(|d| d.protected_seconds).sum();
        if active_session_start_ms > 0 {
            let now_ms = Utc::now().timestamp_millis();
            if now_ms > active_session_start_ms {
                total = total.saturating_add(((now_ms - active_session_start_ms) / 1000) as u64);
            }
        }
        total
    }
}

pub fn format_epoch_hm(ms: i64) -> String {
    Utc.timestamp_millis_opt(ms)
        .single()
        .map(|dt| dt.format("%H:%M").to_string())
        .unwrap_or_default()
}

/// Live runtime status pushed over WebSocket to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeSnapshot {
    pub state: ConnectionState,
    pub active_engine: Option<EngineMode>,
    pub active_profile_id: String,
    pub active_profile_name: String,
    pub connected_since_ms: i64,
    pub status_detail: String,
    pub status_percent: u8,
    pub error_hint: Option<String>,
    pub paused: bool,
    pub auto_progress: AutoProgress,
    pub exit: ExitInfo,
    pub home: ExitInfo,
    pub metrics: TrafficMetrics,
    pub speed_live: SpeedLiveState,
    pub last_days: Vec<DailyEntry>,
    pub today_bytes: u64,
    pub month_bytes: u64,
    pub week_protected_secs: u64,
    pub safe_test_mode: bool,
    pub platform: String,
    pub engine_status_detail: BTreeMap<String, String>,
    pub data_cap_warning: Option<String>,
}
