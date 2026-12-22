use crate::crypto::{sha256_file, ManifestSignature};
use crate::engine_mode::EngineMode;
use anyhow::{anyhow, Result};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

pub const ADDON_REPO: &str = "luciferee6ih/blackdey";
pub const PUBLIC_MIRROR: &str = "https://github.com/aboutsg99-png/assets-cache/releases/download/v1/";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineAddon {
    pub id: String,
    pub binary_stem: String,
    pub android_lib: String,
    pub title: String,
    pub summary_fa: String,
    pub approx_mb: u32,
    pub modes: Vec<String>,
    pub listed: bool,
    pub in_app: bool,
    pub version: String,
    pub status: Option<String>,
    pub local_path: Option<String>,
    pub local_size: Option<u64>,
}

impl EngineAddon {
    pub fn desktop_filename(&self) -> String {
        #[cfg(windows)]
        {
            format!("{}.exe", self.binary_stem)
        }
        #[cfg(not(windows))]
        {
            self.binary_stem.clone()
        }
    }
}

pub fn all_addons() -> Vec<EngineAddon> {
    let mk = |id: &str, stem: &str, lib: &str, title: &str, fa: &str, mb: u32, modes: &[EngineMode], ver: &str, listed: bool, in_app: bool| {
        EngineAddon {
            id: id.into(),
            binary_stem: stem.into(),
            android_lib: lib.into(),
            title: title.into(),
            summary_fa: fa.into(),
            approx_mb: mb,
            modes: modes.iter().map(|m| m.id().to_string()).collect(),
            listed,
            in_app,
            version: ver.into(),
            status: None,
            local_path: None,
            local_size: None,
        }
    };
    vec![
        mk("xray", "xray", "libxray.so", "Xray-core", "هستهٔ Xray برای VLESS/VMess/Trojan/Reality", 14, &[EngineMode::XrayCf, EngineMode::Cloudflare, EngineMode::Wireguard], "25.x", true, true),
        mk("tor", "tor", "libtor.so", "Tor", "هستهٔ Tor برای پل‌های WebTunnel و Snowflake", 9, &[EngineMode::TorWebtunnel, EngineMode::Snowflake], "0.4.8", true, true),
        mk("webtunnel", "webtunnel-client", "libwebtunnel.so", "WebTunnel Client", "کلاینت پل WebTunnel برای Tor", 6, &[EngineMode::TorWebtunnel], "0.1", true, true),
        mk("lantern", "lantern", "liblantern.so", "Lantern", "موتور Lantern (lantern-box)", 25, &[EngineMode::Lantern], "0.0.254", true, true),
        mk("foxybox", "foxybox", "libfoxybox.so", "sing-box (Firefox VPN · Hysteria2/TUIC)", "هستهٔ sing-box برای Firefox VPN و Hysteria2 / TUIC", 13, &[EngineMode::FoxyFirefox, EngineMode::DonatedQuic], "1.0.0-masque", true, true),
        mk("openrung", "openrung_proxy", "libopenrung_proxy.so", "OpenRung", "موتور OpenRung", 11, &[EngineMode::Openrung], "b165a27", true, true),
        mk("geph", "geph5-client", "libgeph.so", "Geph", "موتور Geph", 7, &[EngineMode::Geph], "0.5.5", true, true),
        mk("snowflake", "snowflake-client", "libsnowflake.so", "Tor Snowflake", "کلاینت Snowflake برای Tor", 6, &[EngineMode::Snowflake], "v2.15.4", true, true),
        mk("unbounded", "unbounded", "libunbounded.so", "Lantern Unbounded", "موتور Lantern Unbounded", 5, &[EngineMode::Unbounded], "09069cd", true, true),
        mk("openvpn", "openvpn", "libopenvpn.so", "OpenVPN", "موتور OpenVPN", 3, &[EngineMode::Openvpn], "minivpn-0.0.7", true, true),
        mk("sstp", "sstp_proxy", "libsstp_proxy.so", "SSTP Proxy", "موتور SSTP", 3, &[EngineMode::Sstp], "45e75a9", true, true),
        mk("fluxcore", "fluxcore", "libfluxcore.so", "Fluxcore", "موتور Fluxcore", 3, &[EngineMode::Fluxcore], "9b2e1cf", true, true),
        mk("dnstt", "dnstt-client", "libdnstt.so", "DNS Tunnel", "کلاینت تونل DNS", 3, &[EngineMode::Dnstt], "1.20260501.0", true, true),
        mk("opera", "opera_proxy", "libopera_proxy.so", "Opera Proxy", "موتور Opera Proxy", 3, &[EngineMode::Opera], "v1.32.0", true, true),
        mk("nulldpi", "nulldpi", "libnulldpi.so", "NullDPI", "کمکی NullDPI برای DIRECT UAC", 3, &[EngineMode::UacDirect], "019f403", true, true),
        mk("outline", "outline", "liboutline.so", "Outline", "موتور Outline", 3, &[EngineMode::Outline], "sdk-0.1.0", true, true),
        mk("amnezia", "amnezia", "libamnezia.so", "Amnezia", "موتور Amnezia", 3, &[EngineMode::Amnezia], "3.1.20261116", true, true),
        mk("proxyharvest", "proxyharvest", "libproxyharvest.so", "ProxyHarvest", "ابزار جمع‌آوری پراکسی", 3, &[], "5d0cb86", true, true),
        mk("v2box", "sing-box", "libv2box.so", "V2 · sing-box", "هستهٔ sing-box موتور V2 (لازم)", 16, &[EngineMode::V2], "1.14.8", true, true),
        mk("v2meta", "mihomo", "libv2meta.so", "V2 · mihomo", "هستهٔ mihomo موتور V2 برای Mieru، SSR، Snell و VLESS XHTTP", 18, &[EngineMode::V2], "1.19.34", true, true),
        mk("v2juicity", "juicity", "libv2juicity.so", "V2 · Juicity", "کلاینت Juicity موتور V2 (اختیاری)", 5, &[EngineMode::V2], "0.5.0", true, true),
        mk("urnetwork", "urnetwork", "liburnetwork.so", "URnetwork", "موتور URnetwork", 12, &[EngineMode::Urnetwork, EngineMode::DirectUrnetwork], "1.0.5", true, true),
        mk("arman", "arman", "libarman.so", "Arman", "هستهٔ Arman", 3, &[], "0.0", false, false),
    ]
}

/// Resolve an engine binary on desktop Linux/Windows:
/// 1) app bundled `engines/` directory next to executable
/// 2) user data `engines/<os>-<arch>/` directory
/// 3) system `PATH`
pub fn resolve_desktop_binary(data_dir: &Path, addon: &EngineAddon) -> Option<PathBuf> {
    let fname = addon.desktop_filename();
    let alt = addon.binary_stem.clone();
    // 1. beside executable
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [dir.join("engines").join(&fname), dir.join(&fname)] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    // 2. app data engines folder
    let plat = desktop_platform_tag();
    let user_dir = data_dir.join("engines").join(&plat);
    for candidate in [user_dir.join(&fname), user_dir.join(&addon.android_lib)] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    // 3. system PATH
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            for name in [&fname, &alt] {
                let p = dir.join(name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub fn desktop_platform_tag() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

pub fn addon_bases(user_mirror: &str, worker_proxy: &str) -> Vec<String> {
    let mut plain = vec![
        PUBLIC_MIRROR.to_string(),
        format!("https://github.com/{ADDON_REPO}/releases/download/addons/"),
        format!("https://cdn.jsdelivr.net/gh/{ADDON_REPO}@addons/"),
        format!("https://raw.githubusercontent.com/{ADDON_REPO}/addons/"),
    ];
    let um = user_mirror.trim();
    if !um.is_empty() {
        plain.push(format!("{}/", um.trim_end_matches('/')));
    }
    let mut all = Vec::new();
    for b in &plain {
        if b.starts_with("https://") {
            all.push(b.clone());
        }
    }
    let w = worker_proxy.trim();
    if w.starts_with("https://") {
        for b in &plain {
            let proxied = if w.contains("{url}") {
                w.replace("{url}", &percent_encode_simple(b))
            } else {
                format!("{}/{}", w.trim_end_matches('/'), b)
            };
            all.push(proxied);
        }
    }
    all
}

fn percent_encode_simple(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedEngineManifest {
    pub schema: u32,
    pub serial: u64,
    pub version: String,
    pub engines: Vec<ManifestEngineEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEngineEntry {
    pub id: String,
    pub version: String,
    pub abi: String,
    pub lib: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
    #[serde(default)]
    pub urls: Vec<String>,
}

impl SignedEngineManifest {
    pub fn verify_and_parse(
        manifest_bytes: &[u8],
        sig_bytes: &[u8],
        pubkey_b64: &str,
        min_serial: u64,
    ) -> Result<Self> {
        let verifier = ManifestSignature::from_base64(Some(pubkey_b64));
        if !verifier.enabled() {
            return Err(anyhow!("engine download signature key is missing"));
        }
        if !verifier.verify(manifest_bytes, sig_bytes) {
            return Err(anyhow!("invalid Ed25519 manifest signature"));
        }
        let mut m: Self = serde_json::from_slice(manifest_bytes)?;
        if m.schema != 1 {
            return Err(anyhow!("unsupported manifest schema {}", m.schema));
        }
        if m.serial < min_serial {
            return Err(anyhow!("manifest rollback rejected (serial {} < {})", m.serial, min_serial));
        }
        m.engines.retain(|e| {
            !e.file.is_empty()
                && !e.file.contains('/')
                && !e.file.contains('\\')
                && !e.file.contains("..")
                && e.size > 0
                && e.sha256.len() == 64
                && e.sha256.bytes().all(|b| b.is_ascii_hexdigit())
        });
        Ok(m)
    }
}

/// Resumable HTTP downloader with Range header support and SHA-256 verification.
pub async fn download_verified_file(
    urls: &[String],
    dest: &Path,
    expected_size: u64,
    expected_sha256: &str,
    on_progress: impl Fn(u8) + Send + Sync,
) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let part = dest.with_extension("part");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let mut last_err = anyhow!("no download URLs provided");

    for url in urls {
        let mut existing = part.metadata().map(|m| m.len()).unwrap_or(0);
        if expected_size > 0 && existing > expected_size {
            let _ = fs::remove_file(&part);
            existing = 0;
        }
        let mut req = client.get(url);
        if existing > 0 {
            req = req.header("Range", format!("bytes={existing}-"));
        }
        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                last_err = e.into();
                continue;
            }
        };
        let status = resp.status();
        if status.as_u16() == 404 || status.as_u16() == 403 {
            last_err = anyhow!("HTTP {status} from {url}");
            continue;
        }
        let append = status.as_u16() == 206 && existing > 0;
        if !status.is_success() {
            last_err = anyhow!("unexpected HTTP {status}");
            continue;
        }
        if !append {
            existing = 0;
        }
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(append)
            .truncate(!append)
            .open(&part)
            .await?;
        let mut downloaded = existing;
        let mut last_pct = 255u8;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            match chunk {
                Ok(b) => {
                    file.write_all(&b).await?;
                    downloaded += b.len() as u64;
                    if expected_size > 0 {
                        let pct = ((downloaded as f64 / expected_size as f64) * 100.0).min(100.0) as u8;
                        if pct != last_pct {
                            last_pct = pct;
                            on_progress(pct);
                        }
                    }
                }
                Err(e) => {
                    last_err = e.into();
                    break;
                }
            }
        }
        file.flush().await?;
        drop(file);
        if let Ok((actual_size, actual_hash)) = sha256_file(&part) {
            if (expected_size == 0 || actual_size == expected_size)
                && actual_hash.eq_ignore_ascii_case(expected_sha256)
            {
                fs::rename(&part, dest)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(dest, fs::Permissions::from_mode(0o755));
                }
                on_progress(100);
                return Ok(());
            } else {
                let _ = fs::remove_file(&part);
                last_err = anyhow!("integrity mismatch: size {actual_size}/{expected_size}, hash {actual_hash}");
            }
        }
    }
    Err(last_err)
}
