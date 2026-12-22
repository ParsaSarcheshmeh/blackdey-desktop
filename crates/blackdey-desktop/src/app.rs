use crate::canvases::IntroCanvas;
use crate::icons::{brand_handle, brand_rgba};
use crate::theme::{
    card_style, ghost_btn, page_bg, pill_style, tr, with_alpha, SxColors, VAZIR_BOLD,
};
use crate::widgets::{ic, p_btn, s_btn, toast_overlay, txt, txt_semi};
use blackdey_core::core::{build_countries_list, CountryInfo};
use blackdey_core::desktop;
use blackdey_core::engine_mode::EngineMode;
use blackdey_core::engines::addon::{self, EngineAddon};
use blackdey_core::engines::configs::{self, BuiltinPoolItem};
use blackdey_core::logging::LogEntry;
use blackdey_core::profiles::{parse_subscription_content, ProfileLibrary, Subscription as ProfileSub, SubscriptionRemarkInfo};
use blackdey_core::proxy::{game_dns_catalog, GameDnsProvider};
use blackdey_core::scanner;
use blackdey_core::settings::{
    AllSettings, AnimLevel, ButtonStyle, GlassStyle, HeroStyle, HomeCard, Language, LogoChoice,
    PowerMode, Skin, UiDesign,
};
use blackdey_core::state::{
    CleanIpRecord, ConnectionState, PersistedHistory, RouteTestRecord, RuntimeSnapshot,
    SpeedResult,
};
use blackdey_core::AppCore;
use chrono::Utc;
use iced::alignment::Vertical;
use iced::widget::{button, canvas, column, container, image, mouse_area, qr_code, row, stack, text, Space};
use iced::{Alignment, Element, Length, Padding, Subscription, Task, Theme};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Engines,
    Speed,
    Guide,
    Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Locations,
    Servers,
    Personalize,
    Settings,
    AutoSettings,
    EngineSettings(EngineMode),
    Flux,
    CleanIp,
    GameDns,
    SniMaker,
    RouteTest,
    LiveLogs,
    SplitTunnel,
    LanShare,
    Battery,
    EngineAddons,
    Diagnostics,
    Backup,
    Firewall,
    Support,
    Report,
    Licenses,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick(Instant),
    SkipIntro,
    SelectTab(Tab),
    PushRoute(Route),
    PopRoute,
    ToggleTheme,
    TogglePower,
    PowerHovered(bool),
    Connected(Result<RuntimeSnapshot, String>),
    Disconnected(Result<RuntimeSnapshot, String>),
    SnapshotLoaded(RuntimeSnapshot),
    SelectEngine(String),
    ToggleAutoEngine(bool),
    MoveAutoEngine(usize, i32),
    ToggleAutoIncluded(EngineMode, bool),
    SetAutoOpt(u8, bool),
    SetDesign(UiDesign),
    SetSkin(Skin),
    SetLanguage(Language),
    SetAccent(String),
    SetCustomHsv(f32, f32, f32),
    ApplyCustomAccent,
    SetRadius(u32),
    SetTextStep(u8),
    SetCompact(bool),
    SetButtonStyle(ButtonStyle),
    SetHeroStyle(HeroStyle),
    SetLogoChoice(LogoChoice),
    SetGlassStyle(GlassStyle),
    SetAnimLevel(AnimLevel),
    SetMapAnim(bool),
    MoveHomeCard(usize, i32),
    ToggleHomeCard(HomeCard, bool),
    PickHeroImage,
    PickLogoImage,
    HeroImagePicked(Option<(String, iced::widget::image::Handle)>),
    LogoImagePicked(Option<(String, iced::widget::image::Handle)>),
    ResetAppearance,
    SetPowerMode(PowerMode),
    SetSettingsTab(u8),
    SetNetBool(u8, bool),
    SetNetStr(u8, String),
    SetDesktopBool(u8, bool),
    SetDesktopStr(u8, String),
    SetEngineStr(u8, String),
    SetEngineBool(u8, bool),
    SetFirewallField(String, u8, String), // engine_id, field(0=sni,1=op,2=host,3=port), val
    SetSelectedCountry(String),
    SetSelectedProfile(String),
    SetServersTab(u8),
    SetServerSearch(String),
    SetServerSort(u8),
    SetImportText(String),
    SetSubName(String),
    SetSubUrl(String),
    ImportProfiles,
    AddSubscription,
    DeleteProfile(String),
    DeleteSubscription(String),
    RefreshSubscription(String),
    SubscriptionRefreshed(Result<(usize, usize), String>, ProfileLibrary),
    ToggleProfileSelected(String),
    BulkDeleteSelectedProfiles,
    BulkCopySelectedProfiles,
    DownloadAddon(String),
    AddonDownloaded(String, Result<String, String>),
    ExitRefreshed(blackdey_core::state::ExitInfo),
    PingAllProfiles,
    ProfilesPinged(ProfileLibrary),
    SetSpeedProvider(String),
    StartSpeedTest,
    SpeedTestDone(Result<SpeedResult, String>),
    ClearSpeedHistory,
    RunCleanIpScan,
    CleanIpDone(Vec<CleanIpRecord>),
    SetSniUri(String),
    SetSniDomain(String),
    SetSniIp(String),
    BuildSni,
    RunRouteTest,
    RouteTestDone(Vec<RouteTestRecord>),
    ProbeGameDns,
    GameDnsDone(Vec<GameDnsProvider>),
    SelectGameDns(String),
    GenerateWgKey,
    WgKeyDone(String, String),
    CreateGephAnon,
    GephAnonDone(String),
    SetLogSearch(String),
    SetLogLevel(String),
    ClearLogs,
    ExportLogs,
    ExportBackup,
    SetBackupInput(String),
    ImportBackup,
    CheckUpdate,
    UpdateChecked(String),
    RefreshExit,
    ToggleTour(bool),
    TourStep(i32),
    CopyText(String),
    OpenUrl(String),
    ClearToast,
    LoadPool(String),
    PoolLoaded(String, Vec<BuiltinPoolItem>),
    WindowOpened(iced::window::Id),
    ShotCaptured(String, iced::window::Screenshot),
    ExitApp,
    Noop,
}

#[derive(Clone)]
pub struct LaunchConfig {
    pub core: AppCore,
    pub skip_intro: bool,
    pub verify_shots_dir: Option<PathBuf>,
}

pub struct BlackdeyApp {
    pub core: AppCore,
    pub rt: tokio::runtime::Handle,
    pub settings: AllSettings,
    pub snapshot: RuntimeSnapshot,
    pub library: ProfileLibrary,
    pub history: PersistedHistory,
    pub countries: Vec<CountryInfo>,
    pub addons: Vec<EngineAddon>,
    pub game_dns_list: Vec<GameDnsProvider>,
    pub pool_items: Vec<BuiltinPoolItem>,
    pub pool_kind: String,
    pub logs_cache: Vec<LogEntry>,
    pub diagnostics: serde_json::Value,
    pub licenses_text: String,

    // Navigation
    pub tab: Tab,
    pub stack: Vec<Route>,
    pub settings_tab: u8,
    pub servers_tab: u8,
    pub server_search: String,
    pub server_sort: u8,
    pub firewall_selected: String,
    pub selected_profile_ids: Vec<String>,
    pub lan_qr_data: Option<qr_code::Data>,
    pub addon_downloading: Option<String>,

    // Animation state
    pub intro_done: bool,
    pub intro_t_ms: f32,
    pub intro_total_ms: f32,
    pub anim_time: f32,
    pub last_tick: Instant,
    pub wave_progress: Option<f32>,
    pub shake_progress: Option<f32>,
    pub settle_progress: Option<f32>,
    pub theme_fade_alpha: f32,
    pub nav_pos: f32,
    pub nav_vel: f32,
    pub map_cam_cx: f32,
    pub map_cam_cy: f32,
    pub map_cam_scale: f32,
    pub map_cam_focus: String,
    pub map_fly_from: (f32, f32, f32),
    pub map_fly_to: (f32, f32, f32),
    pub map_fly_t: f32,
    pub power_hovered: bool,
    pub mark_handle: Option<iced::widget::image::Handle>,
    pub custom_hero_handle: Option<iced::widget::image::Handle>,
    pub custom_logo_handle: Option<iced::widget::image::Handle>,

    // Inputs & ephemeral state
    pub import_text: String,
    pub sub_name: String,
    pub sub_url: String,
    pub sni_uri: String,
    pub sni_domain: String,
    pub sni_ip: String,
    pub sni_output: String,
    pub log_search: String,
    pub log_level: String,
    pub backup_text: String,
    pub wg_priv_preview: String,
    pub wg_pub_preview: String,
    pub geph_preview: String,
    pub update_status: String,
    pub speed_running: bool,
    pub speed_provider: String,
    pub speed_last_result: Option<SpeedResult>,
    pub clean_ip_busy: bool,
    pub route_test_busy: bool,
    pub custom_h: f32,
    pub custom_s: f32,
    pub custom_v: f32,
    pub toast: Option<(String, Instant)>,
    pub tour_active: bool,
    pub tour_step: usize,

    // Native screenshot verification harness
    pub window_id: Option<iced::window::Id>,
    pub verify_shots_dir: Option<PathBuf>,
    pub shot_stage: usize,
    pub shot_wait_ticks: usize,
}

impl BlackdeyApp {
    pub fn boot(cfg: LaunchConfig) -> (Self, Task<Message>) {
        let core = cfg.core;
        let rt = tokio::runtime::Handle::current();
        let settings = rt.block_on(async { core.settings.read().await.clone() });
        let snapshot = rt.block_on(core.snapshot());
        let library = rt.block_on(async { core.library.read().await.clone() });
        let history = rt.block_on(async { core.history.read().await.clone() });
        let logs_cache = core.logs.list(None, None, None, 300);
        let diagnostics = desktop::sample_platform_diagnostics(&core.data_dir, core.safe_test_mode);
        let licenses_text = blackdey_core::assets::Assets::read_utf8("licenses/THIRD_PARTY_NOTICES.md")
            .unwrap_or_else(|| "GNU AGPL-3.0".into());
        let addons: Vec<EngineAddon> = addon::all_addons()
            .into_iter()
            .filter(|a| a.listed)
            .map(|mut a| {
                if let Some(p) = addon::resolve_desktop_binary(&core.data_dir, &a) {
                    a.local_size = p.metadata().ok().map(|m| m.len());
                    a.local_path = Some(p.display().to_string());
                    a.status = Some("ready".into());
                } else {
                    a.status = Some("not_downloaded".into());
                }
                a
            })
            .collect();
        let speed_last_result = history.speed_history.first().cloned();
        let mark_handle = brand_rgba("brand_splash_mark.png").map(|(_, _, h)| h);
        let reduced = settings.shell.anim != AnimLevel::Full;
        let intro_total_ms = if reduced { 700.0 } else { 2600.0 };
        let lan_url = format!("http://127.0.0.1:{}", settings.network.lan_share_port);
        let lan_qr_data = qr_code::Data::new(lan_url.as_bytes()).ok();
        let initial_focus = if snapshot.home.country_code.is_empty() { "IR".into() } else { snapshot.home.country_code.clone() };
        let initial_cam = crate::world_map::WorldMapView::target_camera(&initial_focus, 700.0, 380.0, settings.language != Language::En);

        let app = Self {
            core,
            rt,
            settings,
            snapshot,
            library,
            history,
            countries: build_countries_list(),
            addons,
            game_dns_list: game_dns_catalog(),
            pool_items: configs::load_outline_pool(),
            pool_kind: "outline".into(),
            logs_cache,
            diagnostics,
            licenses_text,
            tab: Tab::Home,
            stack: Vec::new(),
            settings_tab: 0,
            servers_tab: 0,
            server_search: String::new(),
            server_sort: 0,
            firewall_selected: "masque".into(),
            selected_profile_ids: Vec::new(),
            lan_qr_data,
            addon_downloading: None,
            intro_done: cfg.skip_intro || cfg.verify_shots_dir.is_some(),
            intro_t_ms: if cfg.verify_shots_dir.is_some() { 1600.0 } else { 0.0 },
            intro_total_ms,
            anim_time: 0.0,
            last_tick: Instant::now(),
            wave_progress: None,
            shake_progress: None,
            settle_progress: None,
            theme_fade_alpha: 0.0,
            nav_pos: 0.0,
            nav_vel: 0.0,
            map_cam_cx: initial_cam.0,
            map_cam_cy: initial_cam.1,
            map_cam_scale: initial_cam.2,
            map_cam_focus: initial_focus,
            map_fly_from: initial_cam,
            map_fly_to: initial_cam,
            map_fly_t: 1.0,
            power_hovered: false,
            mark_handle,
            custom_hero_handle: None,
            custom_logo_handle: None,
            import_text: String::new(),
            sub_name: String::new(),
            sub_url: String::new(),
            sni_uri: "vless://11111111-1111-1111-1111-111111111111@old.example.com:443?security=tls&type=ws&sni=old.example.com#Sample".into(),
            sni_domain: "www.cloudflare.com".into(),
            sni_ip: "162.159.192.1".into(),
            sni_output: String::new(),
            log_search: String::new(),
            log_level: "ALL".into(),
            backup_text: String::new(),
            wg_priv_preview: String::new(),
            wg_pub_preview: String::new(),
            geph_preview: String::new(),
            update_status: String::new(),
            speed_running: false,
            speed_provider: "ookla".into(),
            speed_last_result,
            clean_ip_busy: false,
            route_test_busy: false,
            custom_h: 160.0,
            custom_s: 0.72,
            custom_v: 0.56,
            toast: None,
            tour_active: false,
            tour_step: 0,
            window_id: None,
            verify_shots_dir: cfg.verify_shots_dir,
            shot_stage: 0,
            shot_wait_ticks: 0,
        };
        let get_win = iced::window::oldest().map(|id_opt| {
            if let Some(id) = id_opt { Message::WindowOpened(id) } else { Message::Noop }
        });
        (app, get_win)
    }

    pub fn sx(&self) -> SxColors {
        SxColors::from_prefs(&self.settings.shell, true)
    }

    pub fn is_en(&self) -> bool {
        self.settings.language == Language::En
    }

    pub fn anim_level(&self) -> AnimLevel {
        self.settings.shell.effective_anim(self.settings.power_mode)
    }

    fn persist_settings(&self) -> Task<Message> {
        let core = self.core.clone();
        let next = self.settings.clone();
        Task::perform(
            async move {
                *core.settings.write().await = next;
                let _ = core.save_settings().await;
            },
            |_| Message::Noop,
        )
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let needs_fast = !self.intro_done
            || self.wave_progress.is_some()
            || self.shake_progress.is_some()
            || self.settle_progress.is_some()
            || self.theme_fade_alpha > 0.005
            || (self.nav_pos - tab_index(self.tab) as f32).abs() > 0.005
            || self.nav_vel.abs() > 0.01
            || self.map_fly_t < 1.0
            || self.verify_shots_dir.is_some()
            || self.speed_running
            || (self.anim_level() == AnimLevel::Full
                && self.stack.is_empty()
                && self.tab == Tab::Home)
            || matches!(self.snapshot.state, ConnectionState::Connecting | ConnectionState::Disconnecting);
        let interval = if needs_fast {
            Duration::from_millis(33) // ~30 fps smooth, ultra low CPU
        } else {
            Duration::from_millis(500)
        };
        iced::time::every(interval).map(Message::Tick)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Noop => Task::none(),
            Message::WindowOpened(id) => {
                self.window_id = Some(id);
                Task::none()
            }
            Message::Tick(now) => {
                let dt = (now.duration_since(self.last_tick).as_secs_f32()).clamp(0.0, 0.1);
                self.last_tick = now;
                self.anim_time += dt;

                if !self.intro_done {
                    self.intro_t_ms += dt * 1000.0;
                    if self.intro_t_ms >= self.intro_total_ms {
                        self.intro_done = true;
                    }
                }
                if let Some(w) = self.wave_progress {
                    let nw = w + dt / 0.56;
                    self.wave_progress = if nw >= 1.0 { None } else { Some(nw) };
                }
                if let Some(s) = self.shake_progress {
                    let ns = s + dt / 0.36;
                    self.shake_progress = if ns >= 1.0 { None } else { Some(ns) };
                }
                if let Some(st) = self.settle_progress {
                    let ns = st + dt / 0.42;
                    self.settle_progress = if ns >= 1.0 { None } else { Some(ns) };
                }
                if self.theme_fade_alpha > 0.0 {
                    self.theme_fade_alpha = (self.theme_fade_alpha - dt / 0.28).max(0.0);
                }
                // ClassicNavBar spring-animated bubble
                let target_idx = tab_index(self.tab) as f32;
                if self.anim_level() == AnimLevel::Off {
                    self.nav_pos = target_idx;
                    self.nav_vel = 0.0;
                } else {
                    let force = (target_idx - self.nav_pos) * 210.0;
                    let damping = -self.nav_vel * 20.0;
                    self.nav_vel += (force + damping) * dt;
                    self.nav_pos += self.nav_vel * dt;
                    if (target_idx - self.nav_pos).abs() < 0.002 && self.nav_vel.abs() < 0.01 {
                        self.nav_pos = target_idx;
                        self.nav_vel = 0.0;
                    }
                }
                // WorldMapView smooth camera fly interpolation with mid-flight zoom-out dip (WorldMap.kt)
                let desired_focus = if self.snapshot.state == ConnectionState::Connected && !self.snapshot.exit.country_code.is_empty() {
                    self.snapshot.exit.country_code.clone()
                } else if !self.snapshot.home.country_code.is_empty() {
                    self.snapshot.home.country_code.clone()
                } else {
                    "IR".into()
                };
                if desired_focus != self.map_cam_focus {
                    let target_cam = crate::world_map::WorldMapView::target_camera(&desired_focus, 700.0, 380.0, !self.is_en());
                    self.map_cam_focus = desired_focus;
                    if self.anim_level() == AnimLevel::Off || !self.settings.shell.map_anim {
                        self.map_cam_cx = target_cam.0;
                        self.map_cam_cy = target_cam.1;
                        self.map_cam_scale = target_cam.2;
                        self.map_fly_t = 1.0;
                    } else {
                        self.map_fly_from = (self.map_cam_cx, self.map_cam_cy, self.map_cam_scale);
                        self.map_fly_to = target_cam;
                        self.map_fly_t = 0.0;
                    }
                }
                if self.map_fly_t < 1.0 {
                    let dur = if self.anim_level() == AnimLevel::Full { 0.68 } else { 0.42 };
                    self.map_fly_t = (self.map_fly_t + dt / dur).min(1.0);
                    let u = crate::canvases::cubic_bezier(0.22, 1.0, 0.36, 1.0, self.map_fly_t);
                    let (fx, fy, fs) = self.map_fly_from;
                    let (tx, ty, ts) = self.map_fly_to;
                    let dist = ((tx - fx).powi(2) + (ty - fy).powi(2)).sqrt();
                    let span = 700.0 / fs.max(ts).max(1.0);
                    let dip = if self.anim_level() == AnimLevel::Full { (dist / span * 0.35).clamp(0.0, 0.45) } else { 0.0 };
                    let arc_pull = (self.map_fly_t * std::f32::consts::PI).sin() * dip;
                    self.map_cam_cx = fx + (tx - fx) * u;
                    self.map_cam_cy = fy + (ty - fy) * u;
                    self.map_cam_scale = (fs + (ts - fs) * u) * (1.0 - arc_pull);
                }
                if let Some((_, at)) = &self.toast {
                    if now.duration_since(*at) > Duration::from_millis(2600) {
                        self.toast = None;
                    }
                }

                // Native screenshot verification sequence (captures real GPU/CPU pixels!)
                if self.verify_shots_dir.is_some() {
                    return self.advance_shot_harness();
                }

                if matches!(self.snapshot.state, ConnectionState::Connected) && self.anim_time.fract() < dt {
                    let c = self.core.clone();
                    return Task::perform(async move { c.snapshot().await }, Message::SnapshotLoaded);
                }
                Task::none()
            }
            Message::SkipIntro => {
                self.intro_done = true;
                Task::none()
            }
            Message::SelectTab(t) => {
                self.tab = t;
                self.stack.clear();
                if t == Tab::Profile {
                    self.diagnostics = desktop::sample_platform_diagnostics(&self.core.data_dir, self.core.safe_test_mode);
                }
                Task::none()
            }
            Message::PushRoute(r) => {
                if self.stack.last() != Some(&r) {
                    self.stack.push(r);
                }
                if r == Route::LiveLogs {
                    self.logs_cache = self.core.logs.list(None, None, None, 300);
                } else if r == Route::Diagnostics {
                    self.diagnostics = desktop::sample_platform_diagnostics(&self.core.data_dir, self.core.safe_test_mode);
                }
                Task::none()
            }
            Message::PopRoute => {
                self.stack.pop();
                Task::none()
            }
            Message::ToggleTheme => {
                self.settings.shell.skin = match self.settings.shell.skin {
                    Skin::Light => Skin::Dark,
                    _ => Skin::Light,
                };
                self.theme_fade_alpha = if self.anim_level() == AnimLevel::Off { 0.0 } else { 0.48 };
                self.persist_settings()
            }
            Message::PowerHovered(h) => {
                self.power_hovered = h;
                Task::none()
            }
            Message::TogglePower => {
                let c = self.core.clone();
                if matches!(self.snapshot.state, ConnectionState::Connected | ConnectionState::Connecting) {
                    self.snapshot.state = ConnectionState::Disconnecting;
                    Task::perform(
                        async move { c.disconnect().await.map_err(|e| e.to_string()) },
                        Message::Disconnected,
                    )
                } else {
                    self.snapshot.state = ConnectionState::Connecting;
                    Task::perform(
                        async move { c.connect().await.map_err(|e| e.to_string()) },
                        Message::Connected,
                    )
                }
            }
            Message::Connected(res) => match res {
                Ok(snap) => {
                    self.snapshot = snap;
                    self.history = self.rt.block_on(async { self.core.history.read().await.clone() });
                    self.wave_progress = Some(0.01);
                    self.settle_progress = Some(0.01);
                    self.logs_cache = self.core.logs.list(None, None, None, 300);
                    let en = self.is_en();
                    self.show_toast(tr("محافظت شده", en));
                    Task::none()
                }
                Err(e) => {
                    self.snapshot.state = ConnectionState::Error;
                    self.snapshot.error_hint = Some(e.clone());
                    self.shake_progress = Some(0.01);
                    self.show_toast(e);
                    Task::none()
                }
            },
            Message::Disconnected(res) => {
                if let Ok(snap) = res {
                    self.snapshot = snap;
                    self.settle_progress = Some(0.01);
                }
                self.logs_cache = self.core.logs.list(None, None, None, 300);
                Task::none()
            }
            Message::SnapshotLoaded(s) => {
                self.snapshot = s;
                Task::none()
            }
            Message::SelectEngine(choice) => {
                if choice == "auto" {
                    self.settings.auto_engine.enabled = true;
                    return self.persist_settings();
                }
                if !self.snapshot.state.can_change_engine() {
                    let en = self.is_en();
                    self.show_toast(if en { "Disconnect first to switch engines" } else { "برای تغییر موتور، اول اتصال را قطع کنید" });
                    return Task::none();
                }
                if let Some((mode, pow_exit)) = self.settings.chain_options.resolve(&choice) {
                    self.settings.selected_engine = mode;
                    self.settings.auto_engine.enabled = false;
                    if let Some(ex) = pow_exit {
                        self.settings.engines.pow_exit_mode = ex;
                    }
                    return self.persist_settings();
                }
                Task::none()
            }
            Message::ToggleAutoEngine(on) => {
                self.settings.auto_engine.enabled = on;
                self.persist_settings()
            }
            Message::MoveAutoEngine(idx, delta) => {
                let len = self.settings.auto_engine.order.len();
                let target = (idx as i32 + delta).clamp(0, len.saturating_sub(1) as i32) as usize;
                if idx < len && target != idx {
                    let item = self.settings.auto_engine.order.remove(idx);
                    self.settings.auto_engine.order.insert(target, item);
                    return self.persist_settings();
                }
                Task::none()
            }
            Message::ToggleAutoIncluded(mode, on) => {
                if on {
                    if !self.settings.auto_engine.included.contains(&mode) {
                        self.settings.auto_engine.included.push(mode);
                    }
                } else {
                    self.settings.auto_engine.included.retain(|m| *m != mode);
                }
                self.persist_settings()
            }
            Message::SetAutoOpt(k, v) => {
                let a = &mut self.settings.auto_engine;
                match k {
                    0 => a.network_memory = v,
                    1 => a.smart_race = v,
                    2 => a.learn_order = v,
                    3 => a.auto_reconnect = v,
                    4 => a.failover = v,
                    5 => self.settings.chain_options.exit_rotation = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetDesign(d) => {
                self.settings.shell.design = d;
                self.theme_fade_alpha = if self.anim_level() == AnimLevel::Off { 0.0 } else { 0.52 };
                self.persist_settings()
            }
            Message::SetSkin(s) => {
                self.settings.shell.skin = s;
                self.theme_fade_alpha = if self.anim_level() == AnimLevel::Off { 0.0 } else { 0.48 };
                self.persist_settings()
            }
            Message::SetLanguage(l) => { self.settings.language = l; self.persist_settings() }
            Message::SetAccent(hex) => { self.settings.shell.accent = hex; self.persist_settings() }
            Message::SetCustomHsv(h, s, v) => {
                self.custom_h = h;
                self.custom_s = s;
                self.custom_v = v;
                Task::none()
            }
            Message::ApplyCustomAccent => {
                let col = crate::theme::hsv_to_color(self.custom_h, self.custom_s, self.custom_v);
                self.settings.shell.accent = crate::theme::color_to_hex(col);
                self.persist_settings()
            }
            Message::SetRadius(r) => { self.settings.shell.radius = r.min(28); self.persist_settings() }
            Message::SetTextStep(t) => { self.settings.shell.text_step = t.min(3); self.persist_settings() }
            Message::SetCompact(c) => { self.settings.shell.compact = c; self.persist_settings() }
            Message::SetButtonStyle(b) => { self.settings.shell.button = b; self.persist_settings() }
            Message::SetHeroStyle(h) => { self.settings.shell.hero = h; self.persist_settings() }
            Message::SetLogoChoice(l) => { self.settings.shell.logo = l; self.persist_settings() }
            Message::SetGlassStyle(g) => { self.settings.shell.glass_style = g; self.persist_settings() }
            Message::SetAnimLevel(a) => { self.settings.shell.anim = a; self.persist_settings() }
            Message::SetMapAnim(m) => { self.settings.shell.map_anim = m; self.persist_settings() }
            Message::MoveHomeCard(idx, delta) => {
                let len = self.settings.shell.cards.len();
                let target = (idx as i32 + delta).clamp(0, len.saturating_sub(1) as i32) as usize;
                if idx < len && target != idx {
                    let c = self.settings.shell.cards.remove(idx);
                    self.settings.shell.cards.insert(target, c);
                    return self.persist_settings();
                }
                Task::none()
            }
            Message::ToggleHomeCard(c, visible) => {
                if visible {
                    self.settings.shell.hidden.retain(|x| *x != c);
                } else if !self.settings.shell.hidden.contains(&c) {
                    self.settings.shell.hidden.push(c);
                }
                self.persist_settings()
            }
            Message::PickHeroImage => Task::perform(
                async {
                    let file = rfd::AsyncFileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                        .await?;
                    let bytes = file.read().await;
                    let img = ::image::load_from_memory(&bytes).ok()?.into_rgba8();
                    let (w, h) = img.dimensions();
                    Some((file.path().display().to_string(), iced::widget::image::Handle::from_rgba(w, h, img.into_raw())))
                },
                Message::HeroImagePicked,
            ),
            Message::PickLogoImage => Task::perform(
                async {
                    let file = rfd::AsyncFileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                        .await?;
                    let bytes = file.read().await;
                    let img = ::image::load_from_memory(&bytes).ok()?.into_rgba8();
                    let (w, h) = img.dimensions();
                    Some((file.path().display().to_string(), iced::widget::image::Handle::from_rgba(w, h, img.into_raw())))
                },
                Message::LogoImagePicked,
            ),
            Message::HeroImagePicked(opt) => {
                if let Some((_p, h)) = opt {
                    self.custom_hero_handle = Some(h);
                    self.settings.shell.hero = HeroStyle::Image;
                    return self.persist_settings();
                }
                Task::none()
            }
            Message::LogoImagePicked(opt) => {
                if let Some((_p, h)) = opt {
                    self.custom_logo_handle = Some(h);
                    self.settings.shell.logo = LogoChoice::Custom;
                    return self.persist_settings();
                }
                Task::none()
            }
            Message::ResetAppearance => {
                self.settings.shell.reset_appearance();
                self.persist_settings()
            }
            Message::SetPowerMode(p) => { self.settings.power_mode = p; self.persist_settings() }
            Message::SetSettingsTab(t) => { self.settings_tab = t; Task::none() }
            Message::SetNetBool(k, v) => {
                let n = &mut self.settings.network;
                match k {
                    0 => n.iran_direct = v,
                    1 => n.auto_connect = v,
                    2 => n.untrusted_wifi_auto = v,
                    3 => n.lan_share_enabled = v,
                    4 => n.block_quic = v,
                    5 => n.block_trackers = v,
                    6 => n.ipv6_enabled = v,
                    7 => n.tcp_fast_open = v,
                    8 => n.kill_switch = v,
                    9 => n.apply_system_proxy = v,
                    10 => n.data_cap_notify = v,
                    11 => n.ai_routing_enabled = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetNetStr(k, v) => {
                let n = &mut self.settings.network;
                match k {
                    0 => if let Ok(m) = v.parse() { n.mtu = m; },
                    1 => if let Ok(p) = v.parse() { n.local_socks_port = p; },
                    2 => if let Ok(p) = v.parse() { n.local_http_port = p; },
                    3 => n.dns_primary = v,
                    4 => n.dns_secondary = v,
                    5 => n.remote_dns = v,
                    6 => if let Ok(p) = v.parse() {
                        n.lan_share_port = p;
                        let url = format!("http://127.0.0.1:{p}");
                        self.lan_qr_data = qr_code::Data::new(url.as_bytes()).ok();
                    },
                    7 => n.lan_share_auth_user = v,
                    8 => n.lan_share_auth_pass = v,
                    9 => if let Ok(m) = v.parse() { n.data_cap_mb_daily = m; },
                    10 => n.direct_domain_whitelist = split_list(&v),
                    11 => n.split_tunnel_apps = split_list(&v),
                    12 => n.split_tunnel_cidrs = split_list(&v),
                    13 => n.split_tunnel_mode = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetDesktopBool(k, v) => {
                let d = &mut self.settings.desktop;
                match k {
                    0 => { d.start_on_boot = v; let _ = desktop::set_autostart(v, self.core.safe_test_mode); }
                    1 => d.start_minimized = v,
                    2 => d.minimize_to_tray = v,
                    3 => d.close_to_tray = v,
                    4 => d.show_notifications = v,
                    5 => d.update_auto_check = v,
                    6 => d.auto_download_engines = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetDesktopStr(k, v) => {
                let d = &mut self.settings.desktop;
                match k {
                    0 => d.custom_addon_mirror = v,
                    1 => d.worker_proxy_url = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetEngineStr(k, v) => {
                let e = &mut self.settings.engines;
                match k {
                    0 => e.xray_fragment_packets = v,
                    1 => e.xray_fragment_length = v,
                    2 => e.xray_fragment_interval = v,
                    3 => e.xray_utls_fingerprint = v,
                    4 => e.pow_exit_mode = v,
                    5 => e.pow_protocol = v,
                    6 => e.pow_endpoint = v,
                    7 => e.direct_strategy = v,
                    8 => e.direct_shape_recipe = v,
                    9 => e.foxy_transport = v,
                    10 => e.foxy_anti_filter = v,
                    11 => e.foxy_edge_override = v,
                    12 => e.tor_transport = v,
                    13 => e.tor_bridge_lines = v,
                    14 => e.tor_snowflake_front = v,
                    15 => e.geph_exit_country = v,
                    16 => e.outline_prefix_preset = v,
                    17 => e.opera_region = v,
                    18 => e.opera_fake_sni = v,
                    19 => e.sstp_host = v,
                    20 => e.cf_worker_url = v,
                    21 => e.cf_uuid = v,
                    22 => e.cf_sni = v,
                    23 => e.cf_clean_ip = v,
                    24 => e.v2_core = v,
                    25 => e.dnstt_domain = v,
                    26 => e.dnstt_pubkey = v,
                    27 => e.dnstt_resolver = v,
                    28 => e.flux_country = v,
                    29 => e.flux_ip_version = v,
                    30 => e.quic_link = v,
                    31 => e.lantern_config_json = v,
                    32 => e.unbounded_signaling_url = v,
                    33 => e.unbounded_egress_url = v,
                    34 => e.openrung_relay = v,
                    35 => e.fluxcore_mode = v,
                    36 => e.direct_nulldpi_args = v,
                    37 => e.windscribe_username = v,
                    38 => e.proton_username = v,
                    39 => e.tunnelbear_email = v,
                    40 => e.game_dns_custom = v,
                    41 => e.clean_ip_provider = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetEngineBool(k, v) => {
                let e = &mut self.settings.engines;
                match k {
                    0 => e.xray_fragment_enabled = v,
                    1 => e.xray_mux_enabled = v,
                    2 => e.xray_allow_insecure = v,
                    3 => e.xray_fake_dns = v,
                    4 => e.xray_free_feeds_enabled = v,
                    5 => e.pow_warp_in_warp = v,
                    6 => e.pow_noise_enabled = v,
                    7 => e.pow_smart_sni = v,
                    8 => e.pow_mtu_auto_scan = v,
                    9 => e.direct_nulldpi_enabled = v,
                    10 => e.foxy_iran_bypass = v,
                    11 => e.wg_junk_packets = v,
                    12 => e.geph_bypass_ir = v,
                    13 => e.geph_use_tcp = v,
                    14 => e.tor_use_builtin_bridges = v,
                    15 => e.tor_fragment_enabled = v,
                    16 => e.flux_enabled = v,
                    17 => e.cf_warp_over_vless = v,
                    18 => e.v2_sniff = v,
                    19 => e.v2_allow_insecure = v,
                    20 => e.amnezia_use_builtin_pool = v,
                    21 => e.outline_use_builtin_pool = v,
                    22 => e.openvpn_use_vpngate = v,
                    23 => e.game_dns_enabled = v,
                    24 => e.sstp_ignore_cert = v,
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetFirewallField(eng_id, field, val) => {
                if field == 99 {
                    self.firewall_selected = eng_id;
                    return Task::none();
                }
                let ov = self.settings.engines.firewall.entry(eng_id).or_default();
                match field {
                    0 => ov.sni_default = val,
                    1 => ov.operator = val,
                    2 => ov.endpoint_host = val,
                    3 => ov.endpoint_port = val.parse().unwrap_or(0),
                    _ => {}
                }
                self.persist_settings()
            }
            Message::SetSelectedCountry(cc) => {
                self.settings.selected_country = cc;
                self.persist_settings()
            }
            Message::SetSelectedProfile(id) => {
                self.settings.selected_profile_id = id;
                self.persist_settings()
            }
            Message::SetServersTab(t) => { self.servers_tab = t; Task::none() }
            Message::SetServerSearch(s) => { self.server_search = s; Task::none() }
            Message::SetServerSort(s) => { self.server_sort = s; Task::none() }
            Message::SetImportText(s) => { self.import_text = s; Task::none() }
            Message::SetSubName(s) => { self.sub_name = s; Task::none() }
            Message::SetSubUrl(s) => { self.sub_url = s; Task::none() }
            Message::ImportProfiles => {
                let text = self.import_text.clone();
                if !text.trim().is_empty() {
                    let (added, unsup) = self.library.add_uri_batch(&text, None);
                    self.import_text.clear();
                    self.show_toast(format!("+{added} configs ({unsup} unsupported)"));
                    let c = self.core.clone();
                    let lib = self.library.clone();
                    return Task::perform(async move {
                        *c.library.write().await = lib;
                        let _ = c.save_library().await;
                    }, |_| Message::Noop);
                }
                Task::none()
            }
            Message::AddSubscription => {
                let name = if self.sub_name.trim().is_empty() { "Subscription".into() } else { self.sub_name.trim().to_string() };
                let url = self.sub_url.trim().to_string();
                let raw = self.import_text.trim().to_string();
                if !raw.is_empty() || url.starts_with("http") {
                    let (profiles, unsupported) = parse_subscription_content(&raw);
                    let remarks: Vec<String> = profiles.iter().map(|p| p.name.clone()).collect();
                    let info = SubscriptionRemarkInfo::parse_remarks(&remarks, Utc::now().timestamp_millis()).unwrap_or_default();
                    let sub_id = uuid_simple();
                    let sub = ProfileSub {
                        id: sub_id.clone(),
                        name,
                        url,
                        is_private: true,
                        update_interval_hours: 12,
                        last_updated_ms: Utc::now().timestamp_millis(),
                        used_bytes: info.used_bytes,
                        total_bytes: info.total_bytes,
                        remaining_bytes: info.remaining_bytes,
                        expire_epoch_secs: info.expire_epoch_secs,
                        profile_count: profiles.len(),
                        unsupported_count: unsupported,
                        ..Default::default()
                    };
                    self.library.subscriptions.push(sub);
                    for mut p in profiles {
                        p.subscription_id = Some(sub_id.clone());
                        self.library.profiles.push(p);
                    }
                    self.sub_name.clear();
                    self.sub_url.clear();
                    self.import_text.clear();
                    self.show_toast("Subscription added");
                    let c = self.core.clone();
                    let lib = self.library.clone();
                    return Task::perform(async move {
                        *c.library.write().await = lib;
                        let _ = c.save_library().await;
                    }, |_| Message::Noop);
                }
                Task::none()
            }
            Message::DeleteProfile(id) => {
                self.library.delete_profiles(&[id]);
                let c = self.core.clone();
                let lib = self.library.clone();
                Task::perform(async move {
                    *c.library.write().await = lib;
                    let _ = c.save_library().await;
                }, |_| Message::Noop)
            }
            Message::DeleteSubscription(id) => {
                self.library.subscriptions.retain(|s| s.id != id);
                self.library.profiles.retain(|p| p.subscription_id.as_deref() != Some(id.as_str()));
                let c = self.core.clone();
                let lib = self.library.clone();
                Task::perform(async move {
                    *c.library.write().await = lib;
                    let _ = c.save_library().await;
                }, |_| Message::Noop)
            }
            Message::RefreshSubscription(id) => {
                let c = self.core.clone();
                Task::perform(async move {
                    let res = c.refresh_subscription(&id).await.map_err(|e| e.to_string());
                    let lib = c.library.read().await.clone();
                    (res, lib)
                }, |(res, lib)| Message::SubscriptionRefreshed(res, lib))
            }
            Message::SubscriptionRefreshed(res, lib) => {
                self.library = lib;
                match res {
                    Ok((added, unsup)) => self.show_toast(format!("Refreshed: +{added} ({unsup} skipped)")),
                    Err(e) => self.show_toast(e),
                }
                Task::none()
            }
            Message::ToggleProfileSelected(id) => {
                if let Some(pos) = self.selected_profile_ids.iter().position(|x| x == &id) {
                    self.selected_profile_ids.remove(pos);
                } else {
                    self.selected_profile_ids.push(id);
                }
                Task::none()
            }
            Message::BulkDeleteSelectedProfiles => {
                if !self.selected_profile_ids.is_empty() {
                    let ids = std::mem::take(&mut self.selected_profile_ids);
                    let n = ids.len();
                    self.library.delete_profiles(&ids);
                    self.show_toast(format!("Deleted {n} configs"));
                    let c = self.core.clone();
                    let lib = self.library.clone();
                    return Task::perform(async move {
                        *c.library.write().await = lib;
                        let _ = c.save_library().await;
                    }, |_| Message::Noop);
                }
                Task::none()
            }
            Message::BulkCopySelectedProfiles => {
                let uris: Vec<String> = self
                    .library
                    .profiles
                    .iter()
                    .filter(|p| self.selected_profile_ids.contains(&p.id))
                    .map(|p| p.raw_uri.clone())
                    .collect();
                if !uris.is_empty() {
                    let count = uris.len();
                    let _ = arboard::Clipboard::new().and_then(|mut cb| cb.set_text(uris.join("\n")));
                    self.show_toast(format!("Copied {count} URIs"));
                }
                Task::none()
            }
            Message::DownloadAddon(id) => {
                let safe = self.core.safe_test_mode;
                let mirror = self.settings.desktop.custom_addon_mirror.clone();
                let proxy = self.settings.desktop.worker_proxy_url.clone();
                let bases = addon::addon_bases(&mirror, &proxy);
                self.addon_downloading = Some(id.clone());
                let id_for_cb = id.clone();
                Task::perform(async move {
                    if safe {
                        Ok(format!("Safe mode: {} signed mirrors configured", bases.len()))
                    } else {
                        Err(format!("Connect a signed Ed25519 manifest mirror to download '{id}' ({} mirrors ready)", bases.len()))
                    }
                }, move |res| Message::AddonDownloaded(id_for_cb.clone(), res))
            }
            Message::AddonDownloaded(_id, res) => {
                self.addon_downloading = None;
                match res {
                    Ok(m) | Err(m) => self.show_toast(m),
                }
                Task::none()
            }
            Message::ExitRefreshed(ex) => {
                if self.snapshot.state == ConnectionState::Connected {
                    self.snapshot.exit = ex;
                } else {
                    self.snapshot.home = ex;
                }
                self.show_toast(if self.is_en() { "IP refreshed" } else { "آی‌پی بروزرسانی شد" });
                Task::none()
            }
            Message::PingAllProfiles => {
                let safe = self.core.safe_test_mode;
                let mut lib = self.library.clone();
                let c = self.core.clone();
                Task::perform(async move {
                    let now = Utc::now().timestamp_millis();
                    for (i, p) in lib.profiles.iter_mut().enumerate() {
                        p.latency_ms = if safe { Some(45 + i as u64 * 21) } else { scanner::tcp_ping(&p.server, p.port, 1500).await };
                        p.last_tested_ms = now;
                    }
                    *c.library.write().await = lib.clone();
                    let _ = c.save_library().await;
                    lib
                }, Message::ProfilesPinged)
            }
            Message::ProfilesPinged(lib) => {
                self.library = lib;
                self.show_toast("Ping finished");
                Task::none()
            }
            Message::SetSpeedProvider(p) => { self.speed_provider = p; Task::none() }
            Message::StartSpeedTest => {
                if self.speed_running { return Task::none(); }
                self.speed_running = true;
                let c = self.core.clone();
                let p = self.speed_provider.clone();
                Task::perform(async move { c.run_speedtest(p).await.map_err(|e| e.to_string()) }, Message::SpeedTestDone)
            }
            Message::SpeedTestDone(res) => {
                self.speed_running = false;
                match res {
                    Ok(r) => {
                        self.speed_last_result = Some(r.clone());
                        self.history.speed_history.insert(0, r);
                        self.history.speed_history.truncate(50);
                        self.show_toast("Speed test completed");
                    }
                    Err(e) => self.show_toast(e),
                }
                Task::none()
            }
            Message::ClearSpeedHistory => {
                self.history.speed_history.clear();
                let c = self.core.clone();
                Task::perform(async move {
                    c.history.write().await.speed_history.clear();
                    let _ = c.save_history().await;
                }, |_| Message::Noop)
            }
            Message::RunCleanIpScan => {
                self.clean_ip_busy = true;
                let prov = self.settings.engines.clean_ip_provider.clone();
                let safe = self.core.safe_test_mode;
                let c = self.core.clone();
                Task::perform(async move {
                    let res = scanner::scan_clean_ips(&prov, 443, 14, 1500, safe).await;
                    c.history.write().await.clean_ips = res.clone();
                    let _ = c.save_history().await;
                    res
                }, Message::CleanIpDone)
            }
            Message::CleanIpDone(list) => {
                self.clean_ip_busy = false;
                self.history.clean_ips = list;
                self.show_toast("Clean IP scan complete");
                Task::none()
            }
            Message::SetSniUri(s) => { self.sni_uri = s; Task::none() }
            Message::SetSniDomain(s) => { self.sni_domain = s; Task::none() }
            Message::SetSniIp(s) => { self.sni_ip = s; Task::none() }
            Message::BuildSni => {
                match scanner::apply_sni_to_uri(&self.sni_uri, &self.sni_domain, Some(&self.sni_ip)) {
                    Ok(res) => { self.sni_output = res.updated_uri; self.show_toast("SNI applied"); }
                    Err(e) => { self.sni_output = format!("Error: {e}"); }
                }
                Task::none()
            }
            Message::RunRouteTest => {
                self.route_test_busy = true;
                let c = self.core.clone();
                Task::perform(async move { c.run_route_test().await }, Message::RouteTestDone)
            }
            Message::RouteTestDone(res) => {
                self.route_test_busy = false;
                self.history.route_test_results = res;
                self.show_toast("Route test done");
                Task::none()
            }
            Message::ProbeGameDns => {
                let safe = self.core.safe_test_mode;
                Task::perform(async move {
                    let mut list = game_dns_catalog();
                    for (i, d) in list.iter_mut().enumerate() {
                        d.latency_ms = if safe { Some(18 + i as u64 * 12) } else { blackdey_core::proxy::probe_dns_latency(&d.primary).await };
                    }
                    list.sort_by_key(|x| x.latency_ms.unwrap_or(9999));
                    list
                }, Message::GameDnsDone)
            }
            Message::GameDnsDone(list) => {
                self.game_dns_list = list;
                self.show_toast("Game DNS ranked");
                Task::none()
            }
            Message::SelectGameDns(ip) => {
                self.settings.engines.game_dns_selected = ip;
                self.show_toast("Game DNS updated");
                self.persist_settings()
            }
            Message::GenerateWgKey => Task::perform(async {
                let kp = configs::generate_wireguard_keypair();
                (kp.private_key, kp.public_key)
            }, |(pr, pu)| Message::WgKeyDone(pr, pu)),
            Message::WgKeyDone(pr, pu) => {
                self.wg_priv_preview = pr;
                self.wg_pub_preview = pu;
                self.show_toast("X25519 keypair generated");
                Task::none()
            }
            Message::CreateGephAnon => {
                let c = self.core.clone();
                Task::perform(async move {
                    let tok = blackdey_core::crypto::SecretBox::random_token_hex(16);
                    let _ = c.secrets.write_secret_string(&c.data_dir.join("geph_secret.enc"), &tok);
                    c.settings.write().await.engines.geph_anonymous_created = true;
                    let _ = c.save_settings().await;
                    format!("{}…", &tok[..8])
                }, Message::GephAnonDone)
            }
            Message::GephAnonDone(prev) => {
                self.geph_preview = prev;
                self.settings.engines.geph_anonymous_created = true;
                self.show_toast("Anonymous Geph account created");
                Task::none()
            }
            Message::SetLogSearch(s) => { self.log_search = s; Task::none() }
            Message::SetLogLevel(l) => { self.log_level = l; Task::none() }
            Message::ClearLogs => {
                self.core.logs.clear();
                self.logs_cache.clear();
                Task::none()
            }
            Message::ExportLogs => {
                let text = self.core.logs.export_text("Blackdey Desktop v1.0.5", true);
                let _ = arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text));
                self.show_toast("Sanitized log copied");
                Task::none()
            }
            Message::ExportBackup => {
                self.backup_text = self.settings.export_backup_json().unwrap_or_default();
                let _ = arboard::Clipboard::new().and_then(|mut cb| cb.set_text(self.backup_text.clone()));
                self.show_toast("Backup JSON generated & copied");
                Task::none()
            }
            Message::SetBackupInput(s) => { self.backup_text = s; Task::none() }
            Message::ImportBackup => {
                match AllSettings::import_backup_json(&self.backup_text) {
                    Ok(s) => { self.settings = s; self.show_toast("Backup restored"); return self.persist_settings(); }
                    Err(e) => self.show_toast(format!("Invalid JSON: {e}")),
                }
                Task::none()
            }
            Message::CheckUpdate => {
                let offline = self.core.safe_test_mode;
                Task::perform(async move {
                    let r = desktop::check_for_updates(offline).await;
                    if r.update_available {
                        format!("Update available: {}", r.latest_version)
                    } else {
                        format!("Up to date: v{}", r.current_version)
                    }
                }, Message::UpdateChecked)
            }
            Message::UpdateChecked(s) => {
                self.update_status = s.clone();
                self.show_toast(s);
                Task::none()
            }
            Message::RefreshExit => {
                let c = self.core.clone();
                Task::perform(async move { c.refresh_exit_ip().await }, Message::ExitRefreshed)
            }
            Message::ToggleTour(on) => { self.tour_active = on; self.tour_step = 0; Task::none() }
            Message::TourStep(d) => {
                let next = self.tour_step as i32 + d;
                if next >= 5 { self.tour_active = false; } else { self.tour_step = next.max(0) as usize; }
                Task::none()
            }
            Message::CopyText(t) => {
                let _ = arboard::Clipboard::new().and_then(|mut cb| cb.set_text(t));
                self.show_toast(if self.is_en() { "Copied" } else { "کپی شد" });
                Task::none()
            }
            Message::OpenUrl(u) => {
                if !self.core.safe_test_mode {
                    let _ = open::that(u);
                } else {
                    self.show_toast(format!("URL: {u}"));
                }
                Task::none()
            }
            Message::ClearToast => { self.toast = None; Task::none() }
            Message::LoadPool(kind) => {
                self.pool_kind = kind.clone();
                Task::perform(async move {
                    let items = match kind.as_str() {
                        "amnezia" => configs::load_amnezia_pool(),
                        "outline" => configs::load_outline_pool(),
                        "openvpn" => configs::load_vpngate_servers(60),
                        _ => vec![],
                    };
                    (kind, items)
                }, |(k, items)| Message::PoolLoaded(k, items))
            }
            Message::PoolLoaded(k, items) => {
                self.pool_kind = k;
                self.pool_items = items;
                Task::none()
            }
            Message::ShotCaptured(name, shot) => {
                if let Some(ref dir) = self.verify_shots_dir {
                    let _ = std::fs::create_dir_all(dir);
                    let path = dir.join(format!("{name}.png"));
                    let _ = ::image::save_buffer(
                        &path,
                        shot.rgba.as_ref(),
                        shot.size.width,
                        shot.size.height,
                        ::image::ColorType::Rgba8,
                    );
                    println!("SHOT_SAVED {}", path.display());
                }
                if self.shot_stage >= 12 {
                    return iced::exit();
                }
                self.shot_wait_ticks = 0;
                Task::none()
            }
            Message::ExitApp => {
                let c = self.core.clone();
                self.rt.block_on(async { let _ = c.disconnect().await; });
                iced::exit()
            }
        }
    }

    fn advance_shot_harness(&mut self) -> Task<Message> {
        // Phase A (shot_wait_ticks == 0): mutate state for shot_stage + 1
        // Phase B (shot_wait_ticks == 18): wait ~600ms so compositor settles completely, then capture!
        // Phase C (shot_wait_ticks == 19..): wait for ShotCaptured before advancing so frames never collide!
        if self.shot_wait_ticks == 999 {
            return Task::none();
        }
        if self.shot_wait_ticks == 0 {
            let next = self.shot_stage + 1;
            match next {
                1 => {
                    self.intro_done = false;
                    self.intro_t_ms = 1100.0;
                }
                2 => {
                    self.intro_done = true;
                    self.tab = Tab::Home;
                    self.stack.clear();
                    self.settings.shell.design = UiDesign::Blackdey;
                    self.settings.shell.skin = Skin::Dark;
                    self.settings.language = Language::Fa;
                    self.theme_fade_alpha = 0.0;
                }
                3 => {
                    let snap = self.rt.block_on(self.core.connect()).unwrap_or_else(|_| self.snapshot.clone());
                    self.snapshot = snap;
                    self.wave_progress = Some(0.42);
                    self.settings.shell.skin = Skin::Dark;
                    self.map_fly_t = 1.0;
                    let cam = crate::world_map::WorldMapView::target_camera("DE", 700.0, 380.0, true);
                    self.map_cam_cx = cam.0;
                    self.map_cam_cy = cam.1;
                    self.map_cam_scale = cam.2;
                    self.map_cam_focus = "DE".into();
                }
                4 => {
                    self.settings.shell.design = UiDesign::Classic;
                    self.settings.shell.skin = Skin::Dark;
                    self.theme_fade_alpha = 0.0;
                }
                5 => {
                    self.settings.shell.design = UiDesign::Blackdey;
                    self.settings.shell.skin = Skin::Light;
                    self.settings.language = Language::En;
                    self.theme_fade_alpha = 0.0;
                    let cam = crate::world_map::WorldMapView::target_camera("DE", 700.0, 380.0, false);
                    self.map_cam_cx = cam.0;
                    self.map_cam_cy = cam.1;
                    self.map_cam_scale = cam.2;
                }
                6 => {
                    self.settings.shell.skin = Skin::Dark;
                    self.settings.language = Language::En;
                    self.tab = Tab::Engines;
                    self.theme_fade_alpha = 0.0;
                }
                7 => {
                    self.tab = Tab::Speed;
                    let sp = self.rt.block_on(self.core.run_speedtest("loopback".into())).ok();
                    if let Some(r) = sp {
                        self.speed_last_result = Some(r.clone());
                        self.history.speed_history.insert(0, r);
                    }
                }
                8 => {
                    self.tab = Tab::Home;
                    self.stack = vec![Route::Personalize];
                }
                9 => {
                    let _ = self.rt.block_on(self.core.disconnect());
                    self.stack = vec![Route::Settings];
                    self.settings_tab = 1;
                }
                10 => {
                    self.stack.clear();
                    self.settings.shell.design = UiDesign::Classic;
                    self.settings.shell.skin = Skin::Dark;
                    self.settings.language = Language::Fa;
                    self.tab = Tab::Engines;
                    self.theme_fade_alpha = 0.0;
                }
                11 => {
                    self.settings.shell.design = UiDesign::Blackdey;
                    self.stack = vec![Route::LanShare];
                    self.theme_fade_alpha = 0.0;
                }
                12 => {
                    self.stack = vec![Route::Firewall];
                }
                _ => return iced::exit(),
            }
            self.shot_wait_ticks = 1;
            return Task::none();
        }
        self.shot_wait_ticks += 1;
        if self.shot_wait_ticks < 22 {
            return Task::none();
        }
        let Some(id) = self.window_id else {
            return Task::none();
        };
        self.shot_wait_ticks = 999;
        self.shot_stage += 1;
        let name = match self.shot_stage {
            1 => "01_intro_splash",
            2 => "02_home_dark_fa",
            3 => "03_home_connected_map",
            4 => "04_classic_home_connected",
            5 => "05_home_light_en",
            6 => "06_engines_26",
            7 => "07_speed_gauge",
            8 => "08_personalize",
            9 => "09_settings",
            10 => "10_classic_engines_cubes",
            11 => "11_lan_share_qr",
            12 => "12_firewall_11",
            _ => return iced::exit(),
        };
        let n = name.to_string();
        iced::window::screenshot(id).map(move |s| Message::ShotCaptured(n.clone(), s))
    }

    pub fn theme(&self) -> Theme {
        let sx = self.sx();
        Theme::custom(
            "Blackdey",
            iced::theme::Palette {
                background: sx.bg,
                text: sx.text,
                primary: sx.accent,
                success: sx.good,
                warning: sx.warn,
                danger: sx.bad,
            },
        )
    }

    pub fn view(&self) -> Element<'_, Message> {
        let sx = self.sx();
        let en = self.is_en();

        // Active page content (pushed route takes over main canvas while sidebar stays accessible!)
        let main_body: Element<'_, Message> = if let Some(&route) = self.stack.last() {
            match route {
                Route::Locations | Route::Servers => crate::pages_sub::view_servers(self, sx, en),
                Route::Personalize => crate::pages_sub::view_personalize(self, sx, en),
                Route::Settings => crate::pages_sub::view_settings(self, sx, en),
                other => crate::pages_more::view_route(self, other, sx, en),
            }
        } else {
            match self.tab {
                Tab::Home => crate::pages_tabs::view_home(self, sx, en),
                Tab::Engines => crate::pages_tabs::view_engines(self, sx, en),
                Tab::Speed => crate::pages_tabs::view_speed(self, sx, en),
                Tab::Guide => crate::pages_tabs::view_guide(self, sx, en),
                Tab::Profile => crate::pages_tabs::view_profile(self, sx, en),
            }
        };

        let sidebar = self.view_sidebar(sx, en);
        let content_pane = container(main_body)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(page_bg(sx));

        // Full-screen Desktop Shell: sidebar on left (EN/LTR) or right (FA/RTL)!
        let shell = if en {
            row![sidebar, content_pane]
        } else {
            row![content_pane, sidebar]
        }
        .width(Length::Fill)
        .height(Length::Fill);

        let mut layers: Vec<Element<'_, Message>> = vec![
            container(shell)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(page_bg(sx))
                .into(),
        ];

        // Onboarding tour overlay
        if self.tour_active {
            layers.push(self.view_tour_overlay(sx, en));
        }

        // Toast pill
        if let Some((ref msg, _)) = self.toast {
            layers.push(toast_overlay(msg, sx));
        }

        // ThemeFade overlay on skin/design transitions
        if self.theme_fade_alpha > 0.005 {
            let a = self.theme_fade_alpha;
            let fade_bg = sx.bg;
            layers.push(
                container(Space::new().width(Length::Fill).height(Length::Fill))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(iced::Background::Color(with_alpha(fade_bg, a))),
                        ..Default::default()
                    })
                    .into(),
            );
        }

        // BlackdeyIntro animated native GPU Canvas splash + crisp native wordmark overlay
        if !self.intro_done {
            let intro = IntroCanvas {
                t_ms: self.intro_t_ms,
                total_ms: self.intro_total_ms,
                reduced: self.anim_level() != AnimLevel::Full,
                mark: self.custom_logo_handle.clone().or_else(|| self.mark_handle.clone()),
            };
            let word_a = if self.anim_level() != AnimLevel::Full {
                1.0
            } else {
                let tb = self.intro_t_ms.min(1400.0) * 949.0 / 1400.0;
                ((tb - 520.0) / 400.0).clamp(0.0, 1.0)
            };
            let wordmark = container(
                column![
                    text("BLACKDEY")
                        .size(34.0)
                        .font(iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT })
                        .color(with_alpha(iced::Color::from_rgb8(0xF5, 0xF7, 0xFA), word_a)),
                    text("بلک دی")
                        .size(22.0)
                        .font(VAZIR_BOLD)
                        .shaping(text::Shaping::Advanced)
                        .color(with_alpha(iced::Color::from_rgb8(0xF0, 0x5A, 0x64), word_a)),
                ]
                .spacing(6)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .align_y(Vertical::Bottom)
            .padding(Padding { top: 0.0, right: 0.0, bottom: 118.0, left: 0.0 });
            layers.push(
                mouse_area(stack![
                    canvas(intro).width(Length::Fill).height(Length::Fill),
                    wordmark,
                ])
                .on_press(Message::SkipIntro)
                .into(),
            );
        }

        stack(layers).width(Length::Fill).height(Length::Fill).into()
    }

    fn view_sidebar(&self, sx: SxColors, en: bool) -> Element<'_, Message> {
        let connected = self.snapshot.state == ConnectionState::Connected;
        let active_route = self.stack.last().copied();
        let align = if en { iced::alignment::Horizontal::Left } else { iced::alignment::Horizontal::Right };

        // Brand Header
        let brand_txt = column![
            txt("Blackdey", sx.sz(17.5), sx.text, true),
            txt(if en { "Desktop v1.0.5" } else { "بلک دی · v1.0.5" }, sx.sz(11.0), sx.text_dim, false),
        ]
        .spacing(1)
        .align_x(align);
        let logo: Element<'_, Message> = if let Some(h) = brand_handle("brand_splash_mark.png") {
            image(h).width(34).height(34).into()
        } else {
            ic("shield", 28.0, sx.accent).into()
        };
        let header = if en {
            row![logo, brand_txt].spacing(10)
        } else {
            row![brand_txt, logo].spacing(10)
        }
        .align_y(Vertical::Center)
        .width(Length::Fill)
        .padding(Padding { top: 6.0, right: 6.0, bottom: 8.0, left: 6.0 });

        // Live connection status pill
        let (dot_col, status_lbl) = match self.snapshot.state {
            ConnectionState::Connected => (sx.good, tr("محافظت شده", en)),
            ConnectionState::Connecting => (sx.warn, tr("در حال اتصال…", en)),
            ConnectionState::Disconnecting => (sx.warn, tr("در حال قطع اتصال…", en)),
            ConnectionState::Error => (sx.bad, tr("اتصال برقرار نشد", en)),
            ConnectionState::Disconnected => (sx.bad, tr("محافظت نشده", en)),
        };
        let eng_sub = if connected {
            self.snapshot.active_engine.map(|e| e.label().to_string()).unwrap_or_default()
        } else {
            if self.settings.auto_engine.enabled {
                "Auto".into()
            } else {
                self.settings.selected_engine.label().into()
            }
        };
        let status_dot = container(Space::new().width(8).height(8)).style(pill_style(dot_col, dot_col, 999.0));
        let status_pill = container(
            if en {
                row![
                    status_dot,
                    column![txt_semi(status_lbl, sx.sz(12.2), dot_col), txt(eng_sub, sx.sz(10.5), sx.text_dim, false)]
                        .align_x(align)
                        .width(Length::Fill),
                ]
            } else {
                row![
                    column![txt_semi(status_lbl, sx.sz(12.2), dot_col), txt(eng_sub, sx.sz(10.5), sx.text_dim, false)]
                        .align_x(align)
                        .width(Length::Fill),
                    status_dot,
                ]
            }
            .spacing(10)
            .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .padding(Padding { top: 9.0, right: 12.0, bottom: 9.0, left: 12.0 })
        .style(pill_style(with_alpha(dot_col, 0.11), dot_col, 12.0));

        // Nav item builder
        let nav_item = |icon_name: &str, label: &str, active: bool, msg: Message| -> Element<'_, Message> {
            let fg = if active { sx.accent } else { sx.text_dim };
            let txt_col = if active { sx.text } else { sx.text_dim };
            let bg = if active {
                with_alpha(sx.accent, if sx.design == UiDesign::Classic { 0.18 } else { 0.14 })
            } else {
                iced::Color::TRANSPARENT
            };
            let lbl_el = if active { txt(tr(label, en), sx.sz(13.2), txt_col, true) } else { txt_semi(tr(label, en), sx.sz(13.2), txt_col) };
            let inner = if en {
                row![ic(icon_name, 18.0, fg), container(lbl_el).width(Length::Fill).align_x(iced::alignment::Horizontal::Left)]
            } else {
                row![container(lbl_el).width(Length::Fill).align_x(iced::alignment::Horizontal::Right), ic(icon_name, 18.0, fg)]
            }
            .spacing(11)
            .align_y(Vertical::Center)
            .padding(Padding { top: 9.0, right: 12.0, bottom: 9.0, left: 12.0 });
            let r = if sx.design == UiDesign::Classic { 999.0 } else { 11.0 };
            button(inner)
                .width(Length::Fill)
                .padding(0)
                .style(move |_, status| {
                    let hover = matches!(status, button::Status::Hovered);
                    button::Style {
                        background: Some(iced::Background::Color(if active {
                            bg
                        } else if hover {
                            with_alpha(sx.accent, 0.08)
                        } else {
                            iced::Color::TRANSPARENT
                        })),
                        text_color: txt_col,
                        border: iced::Border {
                            color: if active && sx.design == UiDesign::Classic {
                                with_alpha(sx.accent, 0.35)
                            } else {
                                iced::Color::TRANSPARENT
                            },
                            width: 1.0,
                            radius: r.into(),
                        },
                        ..Default::default()
                    }
                })
                .on_press(msg)
                .into()
        };

        let section_lbl = |s: &str| -> Element<'_, Message> {
            container(txt_semi(tr(s, en), sx.sz(10.8), sx.text_faint))
                .width(Length::Fill)
                .align_x(align)
                .padding(Padding { top: 10.0, right: 10.0, bottom: 2.0, left: 10.0 })
                .into()
        };

        let primary = column![
            nav_item("power", "VPN", active_route.is_none() && self.tab == Tab::Home, Message::SelectTab(Tab::Home)),
            nav_item("star", "موتورها", active_route.is_none() && self.tab == Tab::Engines, Message::SelectTab(Tab::Engines)),
            nav_item("speed", "تست سرعت", active_route.is_none() && self.tab == Tab::Speed, Message::SelectTab(Tab::Speed)),
            nav_item("globe", "سرورها", matches!(active_route, Some(Route::Servers | Route::Locations)), Message::PushRoute(Route::Servers)),
        ]
        .spacing(3);

        let tools = column![
            section_lbl("ابزارها"),
            nav_item("shield", "فایروال دستی", active_route == Some(Route::Firewall), Message::PushRoute(Route::Firewall)),
            nav_item("bolt", "اسکنر آی‌پی تمیز", active_route == Some(Route::CleanIp), Message::PushRoute(Route::CleanIp)),
            nav_item("game", "بخش بازی", active_route == Some(Route::GameDns), Message::PushRoute(Route::GameDns)),
            nav_item("share", "اشتراک شبکه", active_route == Some(Route::LanShare), Message::PushRoute(Route::LanShare)),
            nav_item("terminal", "لاگ زنده", active_route == Some(Route::LiveLogs), Message::PushRoute(Route::LiveLogs)),
        ]
        .spacing(2);

        let system = column![
            section_lbl("تنظیمات"),
            nav_item("palette", "شخصی‌سازی", active_route == Some(Route::Personalize), Message::PushRoute(Route::Personalize)),
            nav_item("settings", "تنظیمات", active_route == Some(Route::Settings), Message::PushRoute(Route::Settings)),
            nav_item("help", "راهنما", active_route.is_none() && self.tab == Tab::Guide, Message::SelectTab(Tab::Guide)),
            nav_item("person", "پروفایل", active_route.is_none() && self.tab == Tab::Profile, Message::SelectTab(Tab::Profile)),
        ]
        .spacing(2);

        // Quick footer toggles: Theme, Language, Design 1/2
        let quick_footer = row![
            button(ic("palette", 17.0, sx.text_dim))
                .padding(8)
                .style(ghost_btn(sx, 10.0))
                .on_press(Message::ToggleTheme),
            button(txt_semi(if en { "FA" } else { "EN" }, sx.sz(11.5), sx.text_dim))
                .padding(Padding { top: 7.0, right: 10.0, bottom: 7.0, left: 10.0 })
                .style(ghost_btn(sx, 10.0))
                .on_press(Message::SetLanguage(if en { Language::Fa } else { Language::En })),
            button(txt_semi(if sx.design == UiDesign::Classic { "D2" } else { "D1" }, sx.sz(11.5), sx.accent))
                .padding(Padding { top: 7.0, right: 10.0, bottom: 7.0, left: 10.0 })
                .style(ghost_btn(sx, 10.0))
                .on_press(Message::SetDesign(if sx.design == UiDesign::Classic { UiDesign::Blackdey } else { UiDesign::Classic })),
        ]
        .spacing(6)
        .align_y(Vertical::Center);

        let body = column![
            header,
            status_pill,
            Space::new().height(6),
            primary,
            tools,
            system,
            Space::new().height(Length::Fill),
            container(crate::widgets::divider(sx)).padding(Padding { top: 4.0, right: 4.0, bottom: 4.0, left: 4.0 }),
            container(quick_footer).width(Length::Fill).center_x(Length::Fill),
        ]
        .spacing(4)
        .padding(Padding { top: 14.0, right: 12.0, bottom: 12.0, left: 12.0 })
        .height(Length::Fill);

        container(body)
            .width(248)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(sx.nav)),
                border: iced::Border {
                    color: sx.stroke,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            })
            .into()
    }

    fn view_tour_overlay(&self, sx: SxColors, en: bool) -> Element<'_, Message> {
        let steps: [(&str, &str); 5] = [
            ("دکمه اتصال", "برای اتصال یا قطع کافی است دکمه مرکزی را بزنید. تمام تونل‌های محلی بدون دستکاری سیستم فعال می‌شوند."),
            ("موتورها (۲۶ موتور)", "از Auto برای انتخاب هوشمند استفاده کنید یا هر موتور دلخواه (V2، Xray، WARP، Firefox VPN، Geph، Tor و…) را تنظیم نمایید."),
            ("نقشه و مکان هوشمند", "نقشه برداری جهان (Natural Earth) کشور خروجی، مسیر تونل و پینگ زنده را نمایش می‌دهد."),
            ("تست سرعت و ابزارها", "سرعت دانلود/آپلود، اسکنر آی‌پی تمیز، DNS گیم، سازنده SNI و لاگ زنده همگی در برنامه قرار دارند."),
            ("شخصی‌سازی کامل", "دو رابط کاربری (طراحی ۱ و ۲)، ۵ پوسته، رنگ دلخواه، انیمیشن‌ها و زبان فارسی/انگلیسی در بخش شخصی‌سازی در دسترس است."),
        ];
        let (title, body) = steps[self.tour_step.min(4)];
        container(
            container(
                column![
                    row![
                        txt(format!("{} / 5", self.tour_step + 1), sx.sz(12.0), sx.accent, true),
                        Space::new().width(Length::Fill),
                        button(txt("✕", 14.0, sx.text_dim, true)).style(ghost_btn(sx, 8.0)).on_press(Message::ToggleTour(false)),
                    ]
                    .align_y(Vertical::Center),
                    txt(tr(title, en), sx.sz(18.0), sx.text, true),
                    txt(body, sx.sz(13.5), sx.text_dim, false),
                    row![
                        s_btn(if en { "Skip" } else { "رد کردن" }, sx, en, Message::ToggleTour(false)),
                        Space::new().width(Length::Fill),
                        if self.tour_step > 0 {
                            Element::from(s_btn(if en { "Back" } else { "قبلی" }, sx, en, Message::TourStep(-1)))
                        } else {
                            Space::new().width(1).into()
                        },
                        p_btn(
                            if self.tour_step >= 4 { if en { "Done" } else { "پایان" } } else { if en { "Next" } else { "بعدی" } },
                            sx, en, Message::TourStep(1)
                        ),
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center),
                ]
                .spacing(12)
                .padding(18),
            )
            .max_width(480)
            .style(card_style(sx, true)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .align_y(Vertical::Bottom)
        .padding(Padding { top: 20.0, right: 20.0, bottom: 96.0, left: 20.0 })
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.65))),
            ..Default::default()
        })
        .into()
    }
}

fn uuid_simple() -> String {
    let ms = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    format!("sub-{ms}")
}

fn tab_index(t: Tab) -> usize {
    match t {
        Tab::Home => 0,
        Tab::Engines => 1,
        Tab::Speed => 2,
        Tab::Guide => 3,
        Tab::Profile => 4,
    }
}

fn split_list(raw: &str) -> Vec<String> {
    raw.split([',', ';', '\n'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
