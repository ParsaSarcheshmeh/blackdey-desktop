use crate::crypto::SecretBox;
use crate::desktop;
use crate::engine_mode::EngineMode;
use crate::engines::{addon, configs};
use crate::firewall::{FirewallApplied, FirewallEngine};
use crate::logging::{LogEntry, LogStore, APP_VERSION, BRAND_EN, BRAND_FA};
use crate::profiles::{country_name_en, country_name_fa, ProfileLibrary};
use crate::proxy::{
    find_shape_recipe, start_game_dns_server, start_http_proxy, start_socks5_server, ProxyConfig,
    RunningService,
};
use crate::scanner;
use crate::settings::{AllSettings, EngineOutcome};
use crate::state::{
    AutoProgress, ConnectionEvent, ConnectionState, ExitInfo, ExitPhase, PersistedHistory,
    RecentLocation, RouteTestRecord, RuntimeSnapshot, SpeedLiveState, SpeedResult, TapDebouncer,
    TrafficMetrics,
};
use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, RwLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountryInfo {
    pub code: String,
    pub name_fa: String,
    pub name_en: String,
}

#[derive(Debug, Clone)]
pub enum CoreEvent {
    Snapshot(RuntimeSnapshot),
    Log(LogEntry),
}

#[derive(Clone)]
pub struct AppCore {
    pub data_dir: PathBuf,
    pub safe_test_mode: bool,
    pub secrets: SecretBox,
    pub logs: LogStore,
    pub settings: Arc<RwLock<AllSettings>>,
    pub library: Arc<RwLock<ProfileLibrary>>,
    pub history: Arc<RwLock<PersistedHistory>>,
    runtime: Arc<RwLock<RuntimeInner>>,
    services: Arc<Mutex<ActiveServices>>,
    pub events_tx: broadcast::Sender<CoreEvent>,
    debouncer: Arc<Mutex<TapDebouncer>>,
    connecting_cancel: Arc<AtomicBool>,
}

struct RuntimeInner {
    state: ConnectionState,
    active_engine: Option<EngineMode>,
    active_profile_id: String,
    active_profile_name: String,
    connected_since_ms: i64,
    status_detail: String,
    status_percent: u8,
    error_hint: Option<String>,
    paused: bool,
    auto_progress: AutoProgress,
    exit: ExitInfo,
    home: ExitInfo,
    metrics: TrafficMetrics,
    speed_live: SpeedLiveState,
    engine_status_detail: BTreeMap<String, String>,
    data_cap_warning: Option<String>,
}

#[derive(Default)]
struct ActiveServices {
    socks: Option<RunningService>,
    http: Option<RunningService>,
    lan: Option<RunningService>,
    game_dns: Option<RunningService>,
    child_proc: Option<Child>,
}

impl ActiveServices {
    fn stop_all(&mut self) {
        if let Some(s) = self.socks.take() {
            s.stop();
        }
        if let Some(h) = self.http.take() {
            h.stop();
        }
        if let Some(l) = self.lan.take() {
            l.stop();
        }
        if let Some(d) = self.game_dns.take() {
            d.stop();
        }
        if let Some(mut c) = self.child_proc.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl AppCore {
    pub fn open(data_dir: PathBuf, safe_test_mode: bool) -> Result<Self> {
        std::fs::create_dir_all(&data_dir)?;
        let secrets = SecretBox::open_or_create(&data_dir)?;
        let settings = AllSettings::load_or_default(&data_dir.join("settings.json"));
        let library = ProfileLibrary::load_or_default(&data_dir.join("profiles.json"));
        let history = PersistedHistory::load_or_default(&data_dir.join("history.json"));
        let logs = LogStore::new(2000);
        let (events_tx, _) = broadcast::channel(256);

        logs.info(
            "SERVICE",
            format!(
                "{BRAND_EN} ({BRAND_FA}) v{APP_VERSION} native desktop started (os={}, arch={}, safe_test_mode={})",
                std::env::consts::OS,
                std::env::consts::ARCH,
                safe_test_mode
            ),
        );

        let home = if safe_test_mode {
            ExitInfo {
                phase: ExitPhase::Known,
                ip: "127.0.0.1".into(),
                country_code: "IR".into(),
                city: "Tehran".into(),
                isp: "Safe Test Loopback".into(),
                via_tunnel: false,
                checked_at_ms: Utc::now().timestamp_millis(),
            }
        } else {
            ExitInfo {
                phase: ExitPhase::Idle,
                country_code: "IR".into(),
                ..ExitInfo::default()
            }
        };

        let core = Self {
            data_dir,
            safe_test_mode,
            secrets,
            logs: logs.clone(),
            settings: Arc::new(RwLock::new(settings)),
            library: Arc::new(RwLock::new(library)),
            history: Arc::new(RwLock::new(history)),
            runtime: Arc::new(RwLock::new(RuntimeInner {
                state: ConnectionState::Disconnected,
                active_engine: None,
                active_profile_id: String::new(),
                active_profile_name: String::new(),
                connected_since_ms: 0,
                status_detail: String::new(),
                status_percent: 0,
                error_hint: None,
                paused: false,
                auto_progress: AutoProgress::default(),
                exit: ExitInfo::default(),
                home,
                metrics: TrafficMetrics::default(),
                speed_live: SpeedLiveState {
                    phase: "IDLE".into(),
                    provider: "ookla".into(),
                    ..Default::default()
                },
                engine_status_detail: BTreeMap::new(),
                data_cap_warning: None,
            })),
            services: Arc::new(Mutex::new(ActiveServices::default())),
            events_tx: events_tx.clone(),
            debouncer: Arc::new(Mutex::new(TapDebouncer::new(300))),
            connecting_cancel: Arc::new(AtomicBool::new(false)),
        };

        let mut log_rx = logs.subscribe();
        let ev_tx = events_tx.clone();
        tokio::spawn(async move {
            while let Ok(entry) = log_rx.recv().await {
                let _ = ev_tx.send(CoreEvent::Log(entry));
            }
        });

        let meter_core = core.clone();
        tokio::spawn(async move {
            let mut last_rx = 0u64;
            let mut last_tx = 0u64;
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                let (rx, tx, ac, connected) = {
                    let s = meter_core.services.lock().unwrap();
                    let rx = s.socks.as_ref().map(|x| x.rx_bytes.load(Ordering::Relaxed)).unwrap_or(0)
                        + s.http.as_ref().map(|x| x.rx_bytes.load(Ordering::Relaxed)).unwrap_or(0);
                    let tx = s.socks.as_ref().map(|x| x.tx_bytes.load(Ordering::Relaxed)).unwrap_or(0)
                        + s.http.as_ref().map(|x| x.tx_bytes.load(Ordering::Relaxed)).unwrap_or(0);
                    let ac = s.socks.as_ref().map(|x| x.active_conns.load(Ordering::Relaxed)).unwrap_or(0)
                        + s.http.as_ref().map(|x| x.active_conns.load(Ordering::Relaxed)).unwrap_or(0);
                    (rx, tx, ac, s.socks.is_some())
                };
                if !connected {
                    last_rx = 0;
                    last_tx = 0;
                    continue;
                }
                let drx = rx.saturating_sub(last_rx);
                let dtx = tx.saturating_sub(last_tx);
                last_rx = rx;
                last_tx = tx;
                {
                    let mut r = meter_core.runtime.write().await;
                    r.metrics.rx_bytes = rx;
                    r.metrics.tx_bytes = tx;
                    r.metrics.rx_bps = drx * 8;
                    r.metrics.tx_bps = dtx * 8;
                    r.metrics.active_connections = ac;
                }
                if drx > 0 || dtx > 0 {
                    let cap_warn = {
                        let mut h = meter_core.history.write().await;
                        h.record_traffic(drx, dtx);
                        let st = meter_core.settings.read().await;
                        let daily_mb = h.today_total_bytes() / (1024 * 1024);
                        if st.network.data_cap_mb_daily > 0 && daily_mb >= st.network.data_cap_mb_daily {
                            Some(format!("هشدار: مصرف امروز ({daily_mb} MB) از سقف روزانه گذشته است."))
                        } else {
                            None
                        }
                    };
                    if cap_warn.is_some() {
                        meter_core.runtime.write().await.data_cap_warning = cap_warn;
                    }
                    meter_core.broadcast_snapshot().await;
                }
            }
        });

        Ok(core)
    }

    pub async fn snapshot(&self) -> RuntimeSnapshot {
        let r = self.runtime.read().await;
        let h = self.history.read().await;
        RuntimeSnapshot {
            state: r.state,
            active_engine: r.active_engine,
            active_profile_id: r.active_profile_id.clone(),
            active_profile_name: r.active_profile_name.clone(),
            connected_since_ms: r.connected_since_ms,
            status_detail: r.status_detail.clone(),
            status_percent: r.status_percent,
            error_hint: r.error_hint.clone(),
            paused: r.paused,
            auto_progress: r.auto_progress.clone(),
            exit: r.exit.clone(),
            home: r.home.clone(),
            metrics: r.metrics.clone(),
            speed_live: r.speed_live.clone(),
            last_days: h.last_7_days(),
            today_bytes: h.today_total_bytes(),
            month_bytes: h.month_total_bytes(),
            week_protected_secs: h.week_protected_seconds(r.connected_since_ms),
            safe_test_mode: self.safe_test_mode,
            platform: addon::desktop_platform_tag(),
            engine_status_detail: r.engine_status_detail.clone(),
            data_cap_warning: r.data_cap_warning.clone(),
        }
    }

    pub async fn broadcast_snapshot(&self) {
        let _ = self.events_tx.send(CoreEvent::Snapshot(self.snapshot().await));
    }

    pub async fn save_settings(&self) -> Result<()> {
        let s = self.settings.read().await.clone();
        s.save_atomic(&self.data_dir.join("settings.json"))
    }

    pub async fn save_library(&self) -> Result<()> {
        let lib = self.library.read().await.clone();
        lib.save_atomic(&self.data_dir.join("profiles.json"))
    }

    pub async fn save_history(&self) -> Result<()> {
        let h = self.history.read().await.clone();
        h.save_atomic(&self.data_dir.join("history.json"))
    }

    pub async fn connect(&self) -> Result<RuntimeSnapshot> {
        let allowed = self.debouncer.lock().unwrap().allow(Utc::now().timestamp_millis());
        if !allowed {
            return Ok(self.snapshot().await);
        }
        {
            let r = self.runtime.read().await;
            if matches!(r.state, ConnectionState::Connected | ConnectionState::Connecting) {
                return Ok(self.snapshot().await);
            }
        }
        self.connecting_cancel.store(false, Ordering::SeqCst);
        let settings = self.settings.read().await.clone();
        let lib = self.library.read().await.clone();

        let auto_on = settings.auto_engine.enabled;
        let plan = if auto_on {
            let p = settings.auto_engine.plan(Some("desktop-default"));
            if p.is_empty() { vec![settings.selected_engine] } else { p }
        } else {
            vec![settings.selected_engine]
        };

        {
            let mut r = self.runtime.write().await;
            r.state = r.state.transition(ConnectionEvent::StartConnect);
            r.error_hint = None;
            r.paused = false;
            r.auto_progress = AutoProgress {
                active: auto_on,
                engine: plan.first().copied(),
                index: 1,
                total: plan.len(),
                detail: "در حال آماده‌سازی تونل محلی…".into(),
                percent: 15,
            };
        }
        self.broadcast_snapshot().await;

        let chosen_engine = plan[0];
        let picked_profile = lib
            .profiles
            .iter()
            .find(|p| p.id == settings.selected_profile_id)
            .or_else(|| lib.profiles.first())
            .cloned();
        let profile_name = picked_profile.as_ref().map(|p| p.name.clone()).unwrap_or_default();

        self.logs.info(
            chosen_engine.log_tag(),
            format!(
                "Connecting {} (auto={}, safe_test_mode={})",
                chosen_engine.numbered_label(),
                auto_on,
                self.safe_test_mode
            ),
        );

        let fw_engine = match chosen_engine {
            EngineMode::UacDirect => Some(FirewallEngine::Direct),
            EngineMode::V2 => Some(FirewallEngine::V2),
            EngineMode::DonatedQuic => Some(FirewallEngine::DonatedQuic),
            EngineMode::Lantern => Some(FirewallEngine::Lantern),
            EngineMode::Sstp => Some(FirewallEngine::Sstp),
            EngineMode::Opera => Some(FirewallEngine::Opera),
            EngineMode::Cloudflare => Some(FirewallEngine::Cloudflare),
            EngineMode::TorWebtunnel => Some(FirewallEngine::TorWebtunnel),
            EngineMode::Snowflake => Some(FirewallEngine::TorSnowflake),
            EngineMode::Dnstt => Some(FirewallEngine::Dnstt),
            EngineMode::UacPow | EngineMode::WarpPsiphon => Some(FirewallEngine::Masque),
            _ => None,
        };
        let fw_applied = fw_engine.and_then(|fe| {
            settings
                .engines
                .firewall
                .get(fe.id())
                .and_then(|ov| FirewallApplied::from_override(fe, ov, "other"))
        });
        if let Some(ref a) = fw_applied {
            self.logs.info(chosen_engine.log_tag(), a.log_line());
        }

        let cfg_dir = self.data_dir.join("runtime");
        let _ = std::fs::create_dir_all(&cfg_dir);
        let socks_port = if self.safe_test_mode { 0 } else { settings.network.local_socks_port };
        let http_port = if self.safe_test_mode { 0 } else { settings.network.local_http_port };

        match chosen_engine {
            EngineMode::XrayCf => {
                if let Some(ref p) = picked_profile {
                    let cfg = configs::build_xray_config(p, &settings, socks_port, http_port);
                    let _ = std::fs::write(cfg_dir.join("xray.json"), serde_json::to_string_pretty(&cfg).unwrap_or_default());
                }
            }
            EngineMode::V2 | EngineMode::DonatedQuic => {
                if let Some(ref p) = picked_profile {
                    let cfg = configs::build_singbox_config(p, &settings, socks_port, fw_applied.as_ref());
                    let _ = std::fs::write(cfg_dir.join("singbox.json"), serde_json::to_string_pretty(&cfg).unwrap_or_default());
                }
            }
            EngineMode::TorWebtunnel | EngineMode::Snowflake => {
                let torrc = configs::build_torrc(&settings.engines, socks_port, 0, &cfg_dir.join("tor_data").display().to_string());
                let _ = std::fs::write(cfg_dir.join("torrc"), torrc);
            }
            EngineMode::FoxyFirefox => {
                let cfg = configs::build_foxybox_config(&settings.engines, socks_port);
                let _ = std::fs::write(cfg_dir.join("foxybox.json"), serde_json::to_string_pretty(&cfg).unwrap_or_default());
            }
            EngineMode::Wireguard => {
                let kp = configs::generate_wireguard_keypair();
                let cfg = configs::build_wg_xray_config(&settings.engines, "127.0.0.1", 51820, &kp.public_key, &kp.private_key, socks_port);
                let _ = std::fs::write(cfg_dir.join("wireguard.json"), serde_json::to_string_pretty(&cfg).unwrap_or_default());
            }
            _ => {}
        }

        let shape_recipe = if matches!(chosen_engine, EngineMode::UacDirect | EngineMode::DirectTor | EngineMode::DirectPsiphon) {
            Some(find_shape_recipe(&settings.engines.direct_shape_recipe))
        } else {
            None
        };

        let proxy_cfg = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], socks_port)),
            iran_direct: settings.network.iran_direct,
            block_trackers: settings.network.block_trackers,
            block_quic: settings.network.block_quic,
            direct_domains: settings.network.direct_domain_whitelist.clone(),
            shape_recipe: shape_recipe.clone(),
            upstream_socks: None,
            auth: None,
            safe_test_mode: self.safe_test_mode,
        };
        let socks_srv = match start_socks5_server(proxy_cfg, self.logs.clone()).await {
            Ok(s) => s,
            Err(_) => {
                start_socks5_server(
                    ProxyConfig {
                        bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
                        iran_direct: settings.network.iran_direct,
                        block_trackers: settings.network.block_trackers,
                        block_quic: settings.network.block_quic,
                        direct_domains: settings.network.direct_domain_whitelist.clone(),
                        shape_recipe,
                        safe_test_mode: self.safe_test_mode,
                        ..Default::default()
                    },
                    self.logs.clone(),
                )
                .await?
            }
        };
        let actual_socks_port = socks_srv.local_addr.port();

        let http_cfg = ProxyConfig {
            bind_addr: SocketAddr::from(([127, 0, 0, 1], http_port)),
            iran_direct: settings.network.iran_direct,
            block_trackers: settings.network.block_trackers,
            block_quic: settings.network.block_quic,
            direct_domains: settings.network.direct_domain_whitelist.clone(),
            upstream_socks: Some(socks_srv.local_addr),
            safe_test_mode: self.safe_test_mode,
            ..Default::default()
        };
        let http_srv = match start_http_proxy(http_cfg, self.logs.clone()).await {
            Ok(h) => h,
            Err(_) => {
                start_http_proxy(
                    ProxyConfig {
                        bind_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
                        upstream_socks: Some(socks_srv.local_addr),
                        ..Default::default()
                    },
                    self.logs.clone(),
                )
                .await?
            }
        };
        let actual_http_port = http_srv.local_addr.port();

        let mut actual_lan_port = None;
        let lan_srv = if settings.network.lan_share_enabled && !self.safe_test_mode {
            let bind_ip = if settings.network.lan_share_allow_subnet { [0, 0, 0, 0] } else { [127, 0, 0, 1] };
            let auth = if !settings.network.lan_share_auth_user.is_empty() {
                Some((settings.network.lan_share_auth_user.clone(), settings.network.lan_share_auth_pass.clone()))
            } else {
                None
            };
            start_http_proxy(
                ProxyConfig {
                    bind_addr: SocketAddr::from((bind_ip, settings.network.lan_share_port)),
                    auth,
                    upstream_socks: Some(socks_srv.local_addr),
                    ..Default::default()
                },
                self.logs.clone(),
            )
            .await
            .ok()
            .map(|ls| {
                actual_lan_port = Some(ls.local_addr.port());
                ls
            })
        } else {
            None
        };

        let mut actual_dns_port = None;
        let dns_srv = if settings.engines.game_dns_enabled {
            let dns_port = if self.safe_test_mode { 0 } else { settings.engines.game_dns_listen_port };
            start_game_dns_server(
                SocketAddr::from(([127, 0, 0, 1], dns_port)),
                settings.engines.game_dns_selected.clone(),
                self.logs.clone(),
            )
            .await
            .ok()
            .map(|ds| {
                actual_dns_port = Some(ds.local_addr.port());
                ds
            })
        } else {
            None
        };

        if settings.network.apply_system_proxy && !self.safe_test_mode {
            let _ = desktop::apply_system_proxy(true, actual_http_port, actual_socks_port, self.safe_test_mode);
        }

        // Spawn real external sidecar binary when installed and not in safe loopback test mode.
        let mut spawned_child: Option<Child> = None;
        let mut active_engine = chosen_engine;
        let mut auto_idx = 1usize;
        if !self.safe_test_mode {
            for (i, &cand) in plan.iter().enumerate() {
                if self.connecting_cancel.load(Ordering::SeqCst) {
                    break;
                }
                auto_idx = i + 1;
                if let Some(a) = addon::all_addons().into_iter().find(|a| a.modes.contains(&cand.id().to_string())) {
                    if let Some(bin) = addon::resolve_desktop_binary(&self.data_dir, &a) {
                        let args = sidecar_args(cand, &cfg_dir);
                        self.logs.info(cand.log_tag(), format!("Spawning sidecar: {} {}", bin.display(), args.join(" ")));
                        let mut cmd = Command::new(&bin);
                        cmd.args(&args).stdout(Stdio::piped()).stderr(Stdio::piped());
                        match cmd.spawn() {
                            Ok(mut child) => {
                                let tag = cand.log_tag().to_string();
                                if let Some(stdout) = child.stdout.take() {
                                    let logs_c = self.logs.clone();
                                    let t = tag.clone();
                                    std::thread::spawn(move || {
                                        use std::io::BufRead;
                                        for line in std::io::BufReader::new(stdout).lines().flatten() {
                                            logs_c.info(&t, line);
                                        }
                                    });
                                }
                                if let Some(stderr) = child.stderr.take() {
                                    let logs_c = self.logs.clone();
                                    let t = tag;
                                    std::thread::spawn(move || {
                                        use std::io::BufRead;
                                        for line in std::io::BufReader::new(stderr).lines().flatten() {
                                            logs_c.warn(&t, line);
                                        }
                                    });
                                }
                                spawned_child = Some(child);
                                active_engine = cand;
                                break;
                            }
                            Err(e) => {
                                self.logs.warn(cand.log_tag(), format!("Sidecar spawn failed: {e}"));
                                let now = Utc::now().timestamp_millis();
                                self.settings.write().await.auto_engine.stats.entry(cand.id().into()).or_default().record(false, None, now);
                                continue;
                            }
                        }
                    } else {
                        self.logs.info(cand.log_tag(), format!("Optional sidecar '{}' not installed; using built-in Rust proxy core.", a.binary_stem));
                        active_engine = cand;
                        break;
                    }
                } else {
                    active_engine = cand;
                    break;
                }
            }
        }

        {
            let mut svcs = self.services.lock().unwrap();
            svcs.stop_all();
            svcs.socks = Some(socks_srv);
            svcs.http = Some(http_srv);
            svcs.lan = lan_srv;
            svcs.game_dns = dns_srv;
            svcs.child_proc = spawned_child;
        }

        if self.connecting_cancel.load(Ordering::SeqCst) {
            return self.disconnect().await;
        }

        let now_ms = Utc::now().timestamp_millis();
        let default_exit_cc = if !settings.selected_country.is_empty() {
            settings.selected_country.to_ascii_uppercase()
        } else {
            picked_profile
                .as_ref()
                .map(|p| p.country_code.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "DE".into())
        };

        let (exit_ip, exit_cc, exit_city, latency_opt) = if self.safe_test_mode {
            (
                "203.0.113.24".to_string(),
                default_exit_cc.clone(),
                city_for_country(&default_exit_cc).to_string(),
                Some(68u64),
            )
        } else {
            let ping = match &picked_profile {
                Some(p) => scanner::tcp_ping(&p.server, p.port, 1200).await,
                None => scanner::tcp_ping("127.0.0.1", actual_socks_port, 500).await,
            };
            match scanner::check_exit_ip(Some(actual_socks_port)).await {
                Ok((ip, loc, colo)) => {
                    let cc = if loc.is_empty() { default_exit_cc.clone() } else { loc };
                    (ip, cc.clone(), if colo.is_empty() { city_for_country(&cc).to_string() } else { colo }, ping)
                }
                Err(_) => (
                    format!("127.0.0.1:{actual_socks_port}"),
                    default_exit_cc.clone(),
                    city_for_country(&default_exit_cc).to_string(),
                    ping,
                ),
            }
        };

        {
            let mut r = self.runtime.write().await;
            r.state = ConnectionState::Connected;
            r.active_engine = Some(active_engine);
            r.active_profile_id = picked_profile.as_ref().map(|p| p.id.clone()).unwrap_or_default();
            r.active_profile_name = profile_name.clone();
            r.connected_since_ms = now_ms;
            r.status_percent = 100;
            r.status_detail = format!("{} · SOCKS5 127.0.0.1:{actual_socks_port}", active_engine.label());
            r.auto_progress = AutoProgress {
                active: false,
                engine: Some(active_engine),
                index: auto_idx,
                total: plan.len(),
                detail: String::new(),
                percent: 100,
            };
            r.metrics.active_socks_port = Some(actual_socks_port);
            r.metrics.active_http_port = Some(actual_http_port);
            r.metrics.active_lan_port = actual_lan_port;
            r.metrics.active_dns_port = actual_dns_port;
            r.metrics.latency_ms = latency_opt;
            r.exit = ExitInfo {
                phase: ExitPhase::Known,
                ip: exit_ip,
                country_code: exit_cc.clone(),
                city: exit_city,
                isp: active_engine.label().into(),
                via_tunnel: true,
                checked_at_ms: now_ms,
            };
            r.engine_status_detail.insert(
                active_engine.id().into(),
                format!("SOCKS5:{actual_socks_port} HTTP:{actual_http_port}"),
            );
        }

        {
            let mut st = self.settings.write().await;
            st.auto_engine.memory.insert("desktop-default".into(), active_engine.id().into());
            st.auto_engine.stats.entry(active_engine.id().into()).or_default().record(true, latency_opt, now_ms);
            st.auto_engine.results.insert(
                active_engine.id().into(),
                EngineOutcome { ok: true, latency_ms: latency_opt, at_ms: now_ms },
            );
        }
        {
            let mut h = self.history.write().await;
            h.push_recent(RecentLocation {
                engine: active_engine,
                selected_code: settings.selected_country.clone(),
                country_code: exit_cc,
                profile_id: settings.selected_profile_id.clone(),
                profile_name,
                at_ms: now_ms,
            });
        }
        let _ = self.save_settings().await;
        let _ = self.save_history().await;

        if settings.desktop.show_notifications && !self.safe_test_mode {
            desktop::send_notification("Blackdey متصل شد", &format!("موتور فعال: {}", active_engine.label()));
        }
        self.logs.info(
            active_engine.log_tag(),
            format!("Connected! SOCKS5=127.0.0.1:{actual_socks_port} HTTP=127.0.0.1:{actual_http_port}"),
        );
        self.broadcast_snapshot().await;
        Ok(self.snapshot().await)
    }

    pub async fn refresh_exit_ip(&self) -> ExitInfo {
        let now_ms = Utc::now().timestamp_millis();
        let (connected, socks_port, prev_cc, engine_lbl) = {
            let r = self.runtime.read().await;
            (
                r.state == ConnectionState::Connected,
                r.metrics.active_socks_port,
                r.exit.country_code.clone(),
                r.active_engine.map(|e| e.label().to_string()).unwrap_or_default(),
            )
        };
        let next = if self.safe_test_mode {
            if connected {
                let cc = if prev_cc.is_empty() { "DE".into() } else { prev_cc };
                ExitInfo {
                    phase: ExitPhase::Known,
                    ip: "203.0.113.24".into(),
                    city: city_for_country(&cc).into(),
                    country_code: cc,
                    isp: engine_lbl,
                    via_tunnel: true,
                    checked_at_ms: now_ms,
                }
            } else {
                ExitInfo {
                    phase: ExitPhase::Known,
                    ip: "127.0.0.1".into(),
                    country_code: "IR".into(),
                    city: "Tehran".into(),
                    isp: "Safe Test Loopback".into(),
                    via_tunnel: false,
                    checked_at_ms: now_ms,
                }
            }
        } else {
            match scanner::check_exit_ip(if connected { socks_port } else { None }).await {
                Ok((ip, loc, colo)) => {
                    let cc = if loc.is_empty() { "IR".into() } else { loc };
                    ExitInfo {
                        phase: ExitPhase::Known,
                        ip,
                        city: if colo.is_empty() { city_for_country(&cc).into() } else { colo },
                        country_code: cc,
                        isp: if connected { engine_lbl } else { "Direct".into() },
                        via_tunnel: connected,
                        checked_at_ms: now_ms,
                    }
                }
                Err(_) => ExitInfo { phase: ExitPhase::Idle, ..Default::default() },
            }
        };
        {
            let mut r = self.runtime.write().await;
            if connected {
                r.exit = next.clone();
            } else {
                r.home = next.clone();
            }
        }
        self.broadcast_snapshot().await;
        next
    }

    pub async fn refresh_subscription(&self, sub_id: &str) -> Result<(usize, usize)> {
        if self.safe_test_mode {
            anyhow::bail!("Safe Test Mode blocks outbound subscription HTTP requests");
        }
        let sub = {
            let lib = self.library.read().await;
            lib.subscriptions
                .iter()
                .find(|s| s.id == sub_id)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Subscription not found"))?
        };
        if !sub.url.starts_with("http://") && !sub.url.starts_with("https://") {
            anyhow::bail!("Subscription URL must start with http:// or https://");
        }
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?;
        let resp = client.get(&sub.url).send().await?.error_for_status()?;
        let header_info = resp
            .headers()
            .get("subscription-userinfo")
            .and_then(|v| v.to_str().ok())
            .map(crate::profiles::SubscriptionRemarkInfo::parse_header_userinfo);
        let body = resp.text().await?;
        let (profiles, unsupported) = crate::profiles::parse_subscription_content(&body);
        let remarks: Vec<String> = profiles.iter().map(|p| p.name.clone()).collect();
        let now_ms = Utc::now().timestamp_millis();
        let remark_info = crate::profiles::SubscriptionRemarkInfo::parse_remarks(&remarks, now_ms);
        let info = header_info.or(remark_info).unwrap_or_default();
        let added = profiles.len();

        {
            let mut lib = self.library.write().await;
            lib.profiles.retain(|p| p.subscription_id.as_deref() != Some(sub_id));
            for mut p in profiles {
                p.subscription_id = Some(sub_id.to_string());
                lib.profiles.push(p);
            }
            if let Some(s) = lib.subscriptions.iter_mut().find(|s| s.id == sub_id) {
                s.last_updated_ms = now_ms;
                s.profile_count = added;
                s.unsupported_count = unsupported;
                if info.used_bytes.is_some() { s.used_bytes = info.used_bytes; }
                if info.total_bytes.is_some() { s.total_bytes = info.total_bytes; }
                if info.remaining_bytes.is_some() { s.remaining_bytes = info.remaining_bytes; }
                if info.expire_epoch_secs.is_some() { s.expire_epoch_secs = info.expire_epoch_secs; }
            }
        }
        self.save_library().await?;
        self.logs.info("SUB", format!("Refreshed '{}' (+{added} configs, {unsupported} unsupported)", sub.name));
        Ok((added, unsupported))
    }

    pub async fn disconnect(&self) -> Result<RuntimeSnapshot> {
        self.connecting_cancel.store(true, Ordering::SeqCst);
        let started_at = {
            let mut r = self.runtime.write().await;
            r.state = ConnectionState::Disconnecting;
            r.connected_since_ms
        };
        self.broadcast_snapshot().await;

        {
            let mut svcs = self.services.lock().unwrap();
            svcs.stop_all();
        }
        let st = self.settings.read().await.clone();
        if st.network.apply_system_proxy && !self.safe_test_mode {
            let _ = desktop::apply_system_proxy(false, 0, 0, self.safe_test_mode);
        }
        if started_at > 0 {
            let secs = ((Utc::now().timestamp_millis() - started_at) / 1000).max(0) as u64;
            let mut h = self.history.write().await;
            h.record_protected_seconds(secs);
            drop(h);
            let _ = self.save_history().await;
        }
        {
            let mut r = self.runtime.write().await;
            r.state = ConnectionState::Disconnected;
            r.active_engine = None;
            r.connected_since_ms = 0;
            r.status_detail.clear();
            r.status_percent = 0;
            r.paused = false;
            r.auto_progress = AutoProgress::default();
            r.metrics.active_socks_port = None;
            r.metrics.active_http_port = None;
            r.metrics.active_lan_port = None;
            r.metrics.active_dns_port = None;
            r.metrics.rx_bps = 0;
            r.metrics.tx_bps = 0;
            r.metrics.active_connections = 0;
            r.exit = ExitInfo::default();
        }
        self.logs.info("SERVICE", "Disconnected cleanly.");
        self.broadcast_snapshot().await;
        Ok(self.snapshot().await)
    }

    pub async fn run_speedtest(&self, provider: String) -> Result<SpeedResult> {
        let (via_tunnel, socks_port, eng_id) = {
            let r = self.runtime.read().await;
            (r.state == ConnectionState::Connected, r.metrics.active_socks_port, r.active_engine.map(|e| e.id().to_string()))
        };
        let eff = if self.safe_test_mode { "loopback".into() } else { provider.clone() };
        let res = scanner::run_http_speedtest(&eff, socks_port, via_tunnel, eng_id, &self.logs, |_, _, _| {}).await;
        match res {
            Ok(mut result) => {
                result.provider = provider.clone();
                {
                    let mut r = self.runtime.write().await;
                    r.speed_live = SpeedLiveState {
                        phase: "DONE".into(),
                        provider,
                        server_label: result.server.clone(),
                        server_latency_ms: Some(result.ping_ms.round() as u64),
                        live_mbps: result.down_mbps,
                        down_mbps: Some(result.down_mbps),
                        up_mbps: Some(result.up_mbps),
                        ping_ms: Some(result.ping_ms),
                        jitter_ms: Some(result.jitter_ms),
                        via_tunnel: result.via_tunnel,
                        engine_id: result.engine_id.clone(),
                        error: String::new(),
                        progress: 1.0,
                    };
                }
                {
                    let mut h = self.history.write().await;
                    h.speed_history.insert(0, result.clone());
                    h.speed_history.truncate(50);
                }
                let _ = self.save_history().await;
                self.broadcast_snapshot().await;
                Ok(result)
            }
            Err(e) => {
                self.runtime.write().await.speed_live.phase = "FAILED".into();
                self.runtime.write().await.speed_live.error = e.to_string();
                self.broadcast_snapshot().await;
                Err(e)
            }
        }
    }

    pub async fn run_route_test(&self) -> Vec<RouteTestRecord> {
        let now = Utc::now().timestamp_millis();
        let profiles = self.library.read().await.profiles.clone();
        let mut records = Vec::new();
        for p in profiles.iter().take(10) {
            let ms = if self.safe_test_mode {
                Some(35 + (records.len() as u64 * 17))
            } else {
                scanner::tcp_ping(&p.server, p.port, 1500).await
            };
            records.push(RouteTestRecord {
                id: p.id.clone(),
                name: p.name.clone(),
                engine_id: "xray_cf".into(),
                latency_ms: ms,
                down_mbps: ms.map(|m| (180.0 / (1.0 + m as f64 / 45.0) * 10.0).round() / 10.0),
                ok: ms.is_some(),
                note: if ms.is_some() { "TCP Reachable" } else { "Timeout" }.into(),
                tested_at_ms: now,
            });
        }
        for mode in [EngineMode::UacPow, EngineMode::FoxyFirefox, EngineMode::Geph, EngineMode::TorWebtunnel, EngineMode::UacDirect] {
            let ms = if self.safe_test_mode { Some(52 + (mode.number() as u64 * 11)) } else { None };
            records.push(RouteTestRecord {
                id: mode.id().into(),
                name: mode.label().into(),
                engine_id: mode.id().into(),
                latency_ms: ms,
                down_mbps: ms.map(|m| (120.0 / (1.0 + m as f64 / 60.0) * 10.0).round() / 10.0),
                ok: self.safe_test_mode,
                note: if self.safe_test_mode { "Safe-mode ok" } else { "Ready" }.into(),
                tested_at_ms: now,
            });
        }
        self.history.write().await.route_test_results = records.clone();
        let _ = self.save_history().await;
        records
    }
}

pub fn sidecar_args(mode: EngineMode, cfg_dir: &std::path::Path) -> Vec<String> {
    let p = |name: &str| cfg_dir.join(name).display().to_string();
    match mode {
        EngineMode::XrayCf | EngineMode::Wireguard => vec!["run".into(), "-c".into(), p(if mode == EngineMode::XrayCf { "xray.json" } else { "wireguard.json" })],
        EngineMode::V2 | EngineMode::DonatedQuic => vec!["run".into(), "-c".into(), p("singbox.json")],
        EngineMode::TorWebtunnel | EngineMode::Snowflake => vec!["-f".into(), p("torrc")],
        EngineMode::FoxyFirefox => vec!["-c".into(), p("foxybox.json")],
        _ => vec![],
    }
}

pub fn city_for_country(code: &str) -> &'static str {
    match code.to_ascii_uppercase().as_str() {
        "DE" => "Frankfurt",
        "NL" => "Amsterdam",
        "US" => "New York",
        "GB" => "London",
        "FR" => "Paris",
        "FI" => "Helsinki",
        "SE" => "Stockholm",
        "CH" => "Zurich",
        "TR" => "Istanbul",
        "CA" => "Toronto",
        "JP" => "Tokyo",
        "SG" => "Singapore",
        "AT" => "Vienna",
        "PL" => "Warsaw",
        "IT" => "Milan",
        "ES" => "Madrid",
        "AE" => "Dubai",
        "HK" => "Hong Kong",
        "KR" => "Seoul",
        "AU" => "Sydney",
        "IR" => "Tehran",
        _ => "",
    }
}

pub fn build_countries_list() -> Vec<CountryInfo> {
    const CODES: &[&str] = &[
        "DE", "NL", "US", "GB", "FR", "FI", "SE", "CH", "TR", "CA", "JP", "SG",
        "AT", "PL", "IT", "ES", "AE", "HK", "KR", "AU", "NO", "DK", "RO", "UA",
        "CZ", "BE", "IE", "BG", "HU", "PT", "GR", "IS", "LU", "EE", "LV", "LT",
        "MD", "RS", "BR", "IN", "TH", "MY", "ID", "VN", "TW", "NZ", "ZA", "AM", "GE", "AZ",
    ];
    CODES
        .iter()
        .map(|cc| CountryInfo {
            code: (*cc).to_string(),
            name_fa: country_name_fa(cc).to_string(),
            name_en: country_name_en(cc).to_string(),
        })
        .collect()
}
