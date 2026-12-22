use crate::logging::{APP_VERSION, APP_VERSION_CODE, REPO_SLUG};
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Cross-platform user data directory (`~/.local/share/blackdey` on Linux, `%APPDATA%\Blackdey` on Windows).
pub fn default_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("blackdey")
}

/// Send native desktop notification (safe no-op if desktop notification daemon isn't running).
pub fn send_notification(title: &str, body: &str) {
    #[cfg(unix)]
    {
        let t = title.to_string();
        let b = body.to_string();
        std::thread::spawn(move || {
            let _ = notify_rust::Notification::new()
                .appname("Blackdey")
                .summary(&t)
                .body(&b)
                .show();
        });
    }
    #[cfg(not(unix))]
    {
        log::info!("NOTIFICATION: {title} - {body}");
    }
}

/// Manage autostart on login (Linux XDG .desktop entry, Windows HKCU Run registry key).
/// Refuses to mutate OS state when `safe_test_mode` is true!
pub fn set_autostart(enabled: bool, safe_test_mode: bool) -> Result<()> {
    if safe_test_mode {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let dir = dirs::config_dir()
            .ok_or_else(|| anyhow!("missing XDG config dir"))?
            .join("autostart");
        let path = dir.join("blackdey-desktop.desktop");
        if enabled {
            fs::create_dir_all(&dir)?;
            let exe = std::env::current_exe()?.display().to_string();
            let desktop = format!(
                "[Desktop Entry]\nType=Application\nName=Blackdey\nComment=Blackdey Desktop VPN\nExec=\"{exe}\" --minimized\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
            );
            fs::write(&path, desktop)?;
        } else if path.exists() {
            let _ = fs::remove_file(&path);
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER,
            KEY_WRITE, REG_SZ,
        };
        let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
            .encode_utf16()
            .collect();
        let name: Vec<u16> = "Blackdey\0".encode_utf16().collect();
        let mut hkey = std::ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 {
                return Err(anyhow!("failed to open HKCU Run registry key"));
            }
            if enabled {
                let exe = format!("\"{}\" --minimized\0", std::env::current_exe()?.display());
                let wide: Vec<u16> = exe.encode_utf16().collect();
                RegSetValueExW(
                    hkey,
                    name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    (wide.len() * 2) as u32,
                );
            } else {
                RegDeleteValueW(hkey, name.as_ptr());
            }
            RegCloseKey(hkey);
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = enabled;
        Ok(())
    }
}

/// Safe opt-in OS system proxy controller (NEVER invoked in safe-test-mode or when user hasn't enabled it).
pub fn apply_system_proxy(enable: bool, http_port: u16, socks_port: u16, safe_test_mode: bool) -> Result<()> {
    if safe_test_mode {
        log::info!("safe-test-mode: skipping OS system proxy mutation (enable={enable})");
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let mode = if enable { "'manual'" } else { "'none'" };
        let _ = std::process::Command::new("gsettings")
            .args(["set", "org.gnome.system.proxy", "mode", mode])
            .status();
        if enable {
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.system.proxy.http", "host", "'127.0.0.1'"])
                .status();
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.system.proxy.http", "port", &http_port.to_string()])
                .status();
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.system.proxy.https", "host", "'127.0.0.1'"])
                .status();
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.system.proxy.https", "port", &http_port.to_string()])
                .status();
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.system.proxy.socks", "host", "'127.0.0.1'"])
                .status();
            let _ = std::process::Command::new("gsettings")
                .args(["set", "org.gnome.system.proxy.socks", "port", &socks_port.to_string()])
                .status();
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER, KEY_WRITE, REG_DWORD,
            REG_SZ,
        };
        let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings\0"
            .encode_utf16()
            .collect();
        let enable_name: Vec<u16> = "ProxyEnable\0".encode_utf16().collect();
        let server_name: Vec<u16> = "ProxyServer\0".encode_utf16().collect();
        let mut hkey = std::ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 {
                return Err(anyhow!("failed to open Internet Settings registry key"));
            }
            let val: u32 = if enable { 1 } else { 0 };
            RegSetValueExW(
                hkey,
                enable_name.as_ptr(),
                0,
                REG_DWORD,
                &val as *const u32 as *const u8,
                4,
            );
            if enable {
                let server = format!("127.0.0.1:{http_port}\0");
                let wide: Vec<u16> = server.encode_utf16().collect();
                RegSetValueExW(
                    hkey,
                    server_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    (wide.len() * 2) as u32,
                );
            }
            RegCloseKey(hkey);
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (enable, http_port, socks_port);
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub current_code: u32,
    pub latest_version: String,
    pub latest_code: u32,
    pub update_available: bool,
    pub url: String,
    pub source: String,
}

pub async fn check_for_updates(offline: bool) -> UpdateCheckResult {
    let fallback = UpdateCheckResult {
        current_version: APP_VERSION.into(),
        current_code: APP_VERSION_CODE,
        latest_version: APP_VERSION.into(),
        latest_code: APP_VERSION_CODE,
        update_available: false,
        url: format!("https://github.com/{REPO_SLUG}/releases/latest"),
        source: "bundled".into(),
    };
    if offline {
        return fallback;
    }
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent("Blackdey-Desktop/1.0.5")
        .build()
    {
        Ok(c) => c,
        Err(_) => return fallback,
    };
    let url = format!("https://raw.githubusercontent.com/{REPO_SLUG}/main/version.json");
    if let Ok(resp) = client.get(&url).send().await {
        if let Ok(val) = resp.json::<serde_json::Value>().await {
            let latest_code = val
                .get("latestVersionCode")
                .and_then(|v| v.as_u64())
                .unwrap_or(APP_VERSION_CODE as u64) as u32;
            let latest_name = val
                .get("latestVersionName")
                .and_then(|v| v.as_str())
                .unwrap_or(APP_VERSION)
                .to_string();
            let dl_url = val
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback.url)
                .to_string();
            return UpdateCheckResult {
                current_version: APP_VERSION.into(),
                current_code: APP_VERSION_CODE,
                latest_version: latest_name,
                latest_code,
                update_available: latest_code > APP_VERSION_CODE,
                url: dl_url,
                source: "github".into(),
            };
        }
    }
    fallback
}

/// Detect active host network interfaces safely (read-only) for diagnostics.
pub fn sample_platform_diagnostics(data_dir: &PathBuf, safe_test_mode: bool) -> serde_json::Value {
    let (geo4, geo6) = crate::profiles::OfflineGeoIp::global().stats();
    let (i18n_exact, i18n_pat) = crate::i18n::I18nDict::global().count();
    let addons = crate::engines::addon::all_addons();
    let installed_count = addons
        .iter()
        .filter(|a| crate::engines::addon::resolve_desktop_binary(data_dir, a).is_some())
        .count();
    serde_json::json!({
        "app_version": APP_VERSION,
        "version_code": APP_VERSION_CODE,
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "platform_tag": crate::engines::addon::desktop_platform_tag(),
        "data_dir": data_dir.display().to_string(),
        "safe_test_mode": safe_test_mode,
        "pid": std::process::id(),
        "geoip_v4_ranges": geo4,
        "geoip_v6_ranges": geo6,
        "i18n_exact_entries": i18n_exact,
        "i18n_patterns": i18n_pat,
        "engines_total": crate::engine_mode::EngineMode::ALL.len(),
        "addons_total": addons.len(),
        "addons_installed": installed_count,
        "amnezia_pool_count": crate::engines::configs::load_amnezia_pool().len(),
        "outline_pool_count": crate::engines::configs::load_outline_pool().len(),
        "vpngate_pool_count": crate::engines::configs::load_vpngate_servers(500).len(),
        "webtunnel_bridges_count": crate::engines::configs::load_webtunnel_bridges().len(),
    })
}
