# Blackdey Desktop (`blackdey-desktop`)

100% native Rust desktop port of [luciferee6ih/blackdey](https://github.com/luciferee6ih/blackdey) for **Linux** and **Windows** — rendered natively with **`iced 0.14` (`wgpu` / `tiny-skia` + `cosmic-text` HarfBuzz Persian shaping)**. No WebView, no HTML/CSS/JS, no browser wrapper.

## Layout & Architecture

- `crates/blackdey-core/`: Pure Rust core library (no GUI dependencies)
  - All 26 `EngineMode` variants, legacy ID resolution, `ChainOptions`, `AutoEngineSettings` (network memory, stats, failover/smart-race order)
  - Native SOCKS5 & HTTP CONNECT proxy servers with Iran/private/whitelist bypass, tracker blocking, upstream chaining, and **12 TLS `HelloShaper` DPI recipes (`s01`–`s12`)**
  - UDP Game DNS proxy + packet parser/builder + latency prober
  - Ed25519 manifest signature & anti-rollback verification, AES-256-GCM `SecretBox`, SHA-256, resumable verified addon downloader (`addon_bases` + Cloudflare Worker proxy rewriting)
  - 15-protocol URI & subscription remark parser (including Jalali dates, Persian/English digits, `subscription-userinfo` header), offline MaxMind-style GeoIP (`geoip.gz` / `geoip6.gz`), i18n dictionary (2,720 exact entries + 434 patterns), bidi isolator
  - X25519 WireGuard keypair generator + config builders for Xray, sing-box, Tor/WebTunnel/Snowflake, FoxyBox, WireGuard
  - Bundled offline pools: Amnezia (135), Outline (186), VPN Gate (100), WebTunnel bridges (93), Cloudflare Worker JS, clean IP seeds
  - Real sidecar process spawning + stdout/stderr log piping when optional external engine binaries are installed
  - `--safe-test-mode` keeps everything strictly loopback-only (never alters routes, TUN, OS proxy, or autostart)
- `crates/blackdey-desktop/`: Full-screen widescreen native desktop GUI
  - Launches maximized with a full-height sidebar (right-aligned in Persian RTL, left-aligned in English LTR) and fluid multi-column workspace across Home, Engines (Design 1 list & Design 2 square cubes), Speed Test, Servers/Subscriptions, Personalize, Settings, and 18 tool/engine routes
  - Natural Earth 1:50m `world50.bin` map (`236` countries) with animated camera fly, dashed route arc, and pulsing exit halo
  - Native GPU canvases: `IntroCanvas` (turning globe + crimson ring + tulip mark + `BLACKDEY` / `بلک دی` wordmark), `HeroCanvas` (Arcs/Solid/Minimal/Image + Classic Dome), `PowerButtonCanvas` (aura, breath, wave, shake, settle, 4 button styles), `SpeedGaugeCanvas`, `SpeedHistoryChartCanvas`, `WeekBarsCanvas`, `LiveFlowCanvas`, `DesignThumbCanvas`
  - Embedded `Vazirmatn UI FD` fonts (Regular, Medium, SemiBold, Bold) for Persian text + crisp Latin font for IPs, ports, URLs, and English UI; 252 country flags; native QR code generator for LAN Share
- `assets/`: Fonts, flags, brand icons (incl. `icon.ico`), `world50.bin`, i18n JSONs, GeoIP DBs, bundled server pools, licenses (AGPL-3.0)
- `dist/`: Packaged release binaries for Linux and Windows

## Running

```bash
# Safe loopback test mode (never touches active VPN, OS proxy, or autostart)
./dist/blackdey-desktop-linux-x86_64 --safe-test-mode

# Run built-in end-to-end backend self-test
./dist/blackdey-desktop-linux-x86_64 --self-test --data-dir /tmp/blackdey-selftest

# Optional explicit window size (defaults to maximized fullscreen desktop)
./dist/blackdey-desktop-linux-x86_64 --window-size 1440x900
```

## Building

```bash
./scripts/build-linux.sh    # Builds & tests Linux x86_64 release binary
./scripts/build-windows.sh  # Cross-compiles Windows x86_64 MSVC .exe via cargo-xwin
```

## Notes

- **Optional external sidecar binaries** (such as `xray`, `sing-box`, `tor`, `geph5-client`, `foxybox`, etc.) are not bundled (no Go toolchain is installed on the build host); `EngineAddons` resolves local binaries and supports Ed25519-verified mirror downloads.
- Licensed under **GNU AGPL-3.0-only**.
