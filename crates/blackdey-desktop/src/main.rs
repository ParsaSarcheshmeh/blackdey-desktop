#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod canvases;
mod icons;
mod pages_more;
mod pages_sub;
mod pages_tabs;
mod theme;
mod widgets;
mod world_map;

use anyhow::Result;
use app::{BlackdeyApp, LaunchConfig};
use blackdey_core::assets::Assets;
use blackdey_core::desktop;
use blackdey_core::logging;
use blackdey_core::AppCore;
use clap::Parser;
use iced::window::Settings as WinSettings;
use iced::{Size, Theme};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "blackdey-desktop", version = logging::APP_VERSION, about = "Blackdey 100% Native Rust Desktop VPN Client (Linux & Windows)")]
struct Args {
    /// Override application data directory
    #[arg(long)]
    data_dir: Option<PathBuf>,

    /// Safe test mode: strictly loopback-only, never touches OS proxy, autostart, TUN, or active VPN
    #[arg(long)]
    safe_test_mode: bool,

    /// Run built-in end-to-end backend self-test and exit (for CI / Wine verification)
    #[arg(long)]
    self_test: bool,

    /// Skip the animated intro splash
    #[arg(long)]
    skip_intro: bool,

    /// Start minimized
    #[arg(long)]
    minimized: bool,

    /// Optional explicit window size WxH (defaults to maximized fullscreen desktop)
    #[arg(long)]
    window_size: Option<String>,

    /// Automated native screenshot verification: captures real rendered PNG frames and exits
    #[arg(long)]
    verify_shots: Option<PathBuf>,
}

fn main() -> Result<()> {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).try_init();
    let args = Args::parse();
    let data_dir = args.data_dir.unwrap_or_else(desktop::default_data_dir);

    if args.self_test {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
        return rt.block_on(run_self_test(data_dir));
    }

    let safe = args.safe_test_mode || args.verify_shots.is_some();
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    let core = rt.block_on(async { AppCore::open(data_dir.clone(), safe) })?;

    let win_icon = Assets::get("brand/icon_64.png").and_then(|f| {
        let img = ::image::load_from_memory(&f.data).ok()?.into_rgba8();
        let (w, h) = img.dimensions();
        iced::window::icon::from_rgba(img.into_raw(), w, h).ok()
    });

    let is_shots = args.verify_shots.is_some();
    let (win_w, win_h, start_maximized) = if let Some(ref sz) = args.window_size {
        let parts: Vec<f32> = sz.split('x').filter_map(|p| p.trim().parse().ok()).collect();
        if parts.len() == 2 {
            (parts[0].max(800.0), parts[1].max(560.0), false)
        } else {
            (1366.0, 840.0, !is_shots)
        }
    } else if is_shots {
        (1440.0, 900.0, false)
    } else {
        (1366.0, 840.0, true)
    };

    let cfg = LaunchConfig {
        core,
        skip_intro: args.skip_intro,
        verify_shots_dir: args.verify_shots,
    };
    let launch_cfg = std::sync::Arc::new(std::sync::Mutex::new(Some(cfg)));
    let lc = launch_cfg.clone();

    let res = iced::application(
        move || {
            let cfg = lc.lock().unwrap().take().expect("boot called once");
            BlackdeyApp::boot(cfg)
        },
        BlackdeyApp::update,
        BlackdeyApp::view,
    )
    .title(|_state: &BlackdeyApp| "Blackdey · بلک دی".to_string())
    .theme(BlackdeyApp::theme)
    .subscription(BlackdeyApp::subscription)
    .antialiasing(true)
    .font(include_bytes!("../../../assets/fonts/vazirmatn_ui_fd_regular.ttf").as_slice())
    .font(include_bytes!("../../../assets/fonts/vazirmatn_ui_fd_medium.ttf").as_slice())
    .font(include_bytes!("../../../assets/fonts/vazirmatn_ui_fd_semibold.ttf").as_slice())
    .font(include_bytes!("../../../assets/fonts/vazirmatn_ui_fd_bold.ttf").as_slice())
    .default_font(iced::Font::DEFAULT)
    .window(WinSettings {
        size: Size::new(win_w, win_h),
        min_size: Some(Size::new(900.0, 620.0)),
        maximized: start_maximized,
        visible: !args.minimized,
        icon: win_icon,
        ..WinSettings::default()
    })
    .centered()
    .run();

    let _ = Theme::Dark;
    res.map_err(|e| anyhow::anyhow!("iced error: {e}"))
}

async fn run_self_test(data_dir: PathBuf) -> Result<()> {
    let core = AppCore::open(data_dir.clone(), true)?;
    let diag = desktop::sample_platform_diagnostics(&data_dir, true);
    println!("SELF_TEST diagnostics={diag}");

    assert!(diag["geoip_v4_ranges"].as_u64().unwrap_or(0) > 1000, "geoip v4 missing");
    assert!(diag["i18n_exact_entries"].as_u64().unwrap_or(0) > 500, "i18n missing");
    assert_eq!(diag["engines_total"].as_u64().unwrap_or(0), 26, "must have all 26 engines");
    assert!(diag["amnezia_pool_count"].as_u64().unwrap_or(0) > 0, "amnezia pool missing");
    assert!(diag["outline_pool_count"].as_u64().unwrap_or(0) > 0, "outline pool missing");
    assert!(diag["vpngate_pool_count"].as_u64().unwrap_or(0) > 0, "vpngate pool missing");
    assert!(diag["webtunnel_bridges_count"].as_u64().unwrap_or(0) > 0, "webtunnel bridges missing");

    // World map binary SMAP parser check
    let map = world_map::WorldMapData::global();
    assert!(map.list.len() > 150, "world50.bin must parse 150+ countries, got {}", map.list.len());
    assert!(map.countries.contains_key("IR") && map.countries.contains_key("DE"), "map missing IR/DE");

    // Ed25519 manifest check
    let (sk, vk) = blackdey_core::crypto::generate_ed25519_keypair();
    let pub_b64 = blackdey_core::crypto::encode_base64(vk.as_bytes());
    let sample = br#"{"schema":1,"serial":1,"version":"1.0.5","engines":[]}"#;
    let sig_b64 = blackdey_core::crypto::encode_base64(&blackdey_core::crypto::sign_ed25519(&sk, sample));
    let _ = blackdey_core::engines::addon::SignedEngineManifest::verify_and_parse(
        sample,
        sig_b64.as_bytes(),
        &pub_b64,
        1,
    )?;

    // Encrypted storage check
    core.secrets.write_secret_string(&data_dir.join("selftest.enc"), "ok-123")?;
    assert_eq!(core.secrets.read_secret_string(&data_dir.join("selftest.enc"))?.as_deref(), Some("ok-123"));

    // Connect -> speedtest -> route test -> disconnect (strictly safe loopback!)
    let snap_on = core.connect().await?;
    assert_eq!(snap_on.state, blackdey_core::state::ConnectionState::Connected);
    assert!(snap_on.metrics.active_socks_port.is_some());
    assert!(snap_on.metrics.active_http_port.is_some());

    let sp = core.run_speedtest("loopback".into()).await?;
    assert!(sp.down_mbps > 0.0 && sp.up_mbps > 0.0);

    let rt = core.run_route_test().await;
    assert!(!rt.is_empty());

    let snap_off = core.disconnect().await?;
    assert_eq!(snap_off.state, blackdey_core::state::ConnectionState::Disconnected);

    println!("SELF_TEST_PASSED os={} arch={} map_countries={}", std::env::consts::OS, std::env::consts::ARCH, map.list.len());
    Ok(())
}
