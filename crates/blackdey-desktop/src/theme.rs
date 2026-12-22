use blackdey_core::i18n::I18nDict;
use blackdey_core::settings::{ButtonStyle, ShellPrefs, Skin, UiDesign};
use blackdey_core::state::ConnectionState;
use iced::border::Radius;
use iced::font::{Family, Weight};
use iced::widget::{button, container, scrollable, slider, text_input, toggler};
use iced::{Background, Border, Color, Font, Shadow, Vector};

pub const VAZIR_REGULAR: Font = Font {
    family: Family::Name("Vazirmatn UI FD"),
    weight: Weight::Normal,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

pub const VAZIR_MEDIUM: Font = Font {
    family: Family::Name("Vazirmatn UI FD"),
    weight: Weight::Medium,
    ..VAZIR_REGULAR
};

pub const VAZIR_SEMIBOLD: Font = Font {
    family: Family::Name("Vazirmatn UI FD"),
    weight: Weight::Semibold,
    ..VAZIR_REGULAR
};

pub const VAZIR_BOLD: Font = Font {
    family: Family::Name("Vazirmatn UI FD"),
    weight: Weight::Bold,
    ..VAZIR_REGULAR
};

pub const CLASSIC_VIOLET: Color = Color::from_rgb(0x7C as f32 / 255.0, 0x6C as f32 / 255.0, 0xF2 as f32 / 255.0);
pub const CLASSIC_VIOLET_LIGHT: Color = Color::from_rgb(0x5E as f32 / 255.0, 0x4F as f32 / 255.0, 0xE0 as f32 / 255.0);
pub const EXPRESS_GREEN_DARK: Color = Color::from_rgb(0x4C as f32 / 255.0, 0xD4 as f32 / 255.0, 0xA0 as f32 / 255.0);

pub const ACCENT_PRESETS: &[(&str, &str)] = &[
    ("#1F7A5C", "فیروزه‌ای"),
    ("#4F8DF7", "آبی"),
    ("#8B6CF6", "بنفش"),
    ("#F0588A", "صورتی"),
    ("#F98D3A", "نارنجی"),
    ("#F2C14E", "زرد"),
    ("#3CC6E8", "آسمانی"),
    ("#9CCB5A", "سبز"),
];

pub fn hex_color(hex: &str) -> Color {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            return Color::from_rgb8(r, g, b);
        }
    }
    EXPRESS_GREEN_DARK
}

pub fn color_to_hex(c: Color) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * k,
        g: a.g + (b.g - a.g) * k,
        b: a.b + (b.b - a.b) * k,
        a: a.a + (b.a - a.a) * k,
    }
}

pub fn with_alpha(mut c: Color, a: f32) -> Color {
    c.a = a.clamp(0.0, 1.0);
    c
}

pub fn hsv_to_color(h: f32, s: f32, v: f32) -> Color {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color::from_rgb(r + m, g + m, b + m)
}

/// Complete palette matching `ShellTheme.kt` and `ShellDesign.kt` 1:1.
#[derive(Debug, Clone, Copy)]
pub struct SxColors {
    pub light: bool,
    pub bg: Color,
    pub surface: Color,
    pub surface_high: Color,
    pub stroke: Color,
    pub text: Color,
    pub text_dim: Color,
    pub text_faint: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    pub nav: Color,
    pub map_sea: Color,
    pub map_land: Color,
    pub map_border: Color,
    pub radius: f32,
    pub text_scale: f32,
    pub compact: bool,
    pub design: UiDesign,
    pub button: ButtonStyle,
    #[allow(dead_code)]
    pub glass: f32,
}

impl SxColors {
    pub fn from_prefs(p: &ShellPrefs, system_dark: bool) -> Self {
        let is_light = match p.skin {
            Skin::Light => true,
            Skin::System => !system_dark,
            Skin::Dark | Skin::Amoled | Skin::Mono => false,
        };
        let amoled = p.skin == Skin::Amoled;
        let is_default_accent = p.accent.eq_ignore_ascii_case("#1F7A5C");
        let parsed_accent = hex_color(&p.accent);
        let text_scale = [0.92, 1.0, 1.08, 1.16][p.text_step.min(3) as usize];

        let mut base = if p.skin == Skin::Mono {
            Self {
                light: false,
                bg: Color::BLACK,
                surface: Color::from_rgb8(0x0F, 0x10, 0x13),
                surface_high: Color::from_rgb8(0x1A, 0x1C, 0x21),
                stroke: Color::from_rgb8(0x25, 0x28, 0x2E),
                text: Color::from_rgb8(0xEE, 0xF3, 0xF4),
                text_dim: Color::from_rgb8(0x9A, 0xAB, 0xB2),
                text_faint: Color::from_rgb8(0x6E, 0x82, 0x8B),
                accent: Color::from_rgb8(0xED, 0xED, 0xED),
                on_accent: Color::BLACK,
                good: Color::from_rgb8(0xDA, 0xDA, 0xDA),
                warn: Color::from_rgb8(0xBD, 0xBD, 0xBD),
                bad: Color::from_rgb8(0x9E, 0x9E, 0x9E),
                nav: Color::from_rgb8(0x07, 0x08, 0x0A),
                map_sea: Color::from_rgb8(0x08, 0x09, 0x0B),
                map_land: Color::from_rgb8(0x26, 0x29, 0x2E),
                map_border: Color::from_rgb8(0x08, 0x09, 0x0B),
                radius: p.radius as f32,
                text_scale,
                compact: p.compact,
                design: p.design,
                button: p.button,
                glass: p.glass,
            }
        } else if is_light {
            Self {
                light: true,
                bg: Color::from_rgb8(0xF4, 0xF3, 0xEE),
                surface: Color::WHITE,
                surface_high: Color::from_rgb8(0xEF, 0xEE, 0xE8),
                stroke: Color::from_rgb8(0xE6, 0xE5, 0xDF),
                text: Color::from_rgb8(0x1B, 0x2B, 0x2A),
                text_dim: Color::from_rgb8(0x6B, 0x77, 0x75),
                text_faint: Color::from_rgb8(0x9A, 0xA1, 0x9F),
                accent: parsed_accent,
                on_accent: Color::WHITE,
                good: Color::from_rgb8(0x1F, 0x7A, 0x5C),
                warn: Color::from_rgb8(0xC9, 0x8A, 0x00),
                bad: Color::from_rgb8(0xC0, 0x50, 0x4D),
                nav: Color::WHITE,
                map_sea: Color::from_rgb8(0xD3, 0xE3, 0xE0),
                map_land: Color::WHITE,
                map_border: Color::from_rgb8(0xD3, 0xE3, 0xE0),
                radius: p.radius as f32,
                text_scale,
                compact: p.compact,
                design: p.design,
                button: p.button,
                glass: p.glass,
            }
        } else {
            let accent = if is_default_accent {
                EXPRESS_GREEN_DARK
            } else {
                lerp_color(parsed_accent, Color::WHITE, 0.18)
            };
            Self {
                light: false,
                bg: if amoled { Color::BLACK } else { Color::from_rgb8(0x14, 0x23, 0x2B) },
                surface: if amoled { Color::from_rgb8(0x0F, 0x10, 0x13) } else { Color::from_rgb8(0x1C, 0x2F, 0x38) },
                surface_high: if amoled { Color::from_rgb8(0x1A, 0x1C, 0x21) } else { Color::from_rgb8(0x24, 0x41, 0x4C) },
                stroke: if amoled { Color::from_rgb8(0x25, 0x28, 0x2E) } else { Color::from_rgb8(0x28, 0x40, 0x4B) },
                text: Color::from_rgb8(0xEE, 0xF3, 0xF4),
                text_dim: Color::from_rgb8(0x9A, 0xAB, 0xB2),
                text_faint: Color::from_rgb8(0x6E, 0x82, 0x8B),
                accent,
                on_accent: Color::from_rgb8(0x0E, 0x2A, 0x20),
                good: accent,
                warn: Color::from_rgb8(0xE0, 0xA1, 0x00),
                bad: Color::from_rgb8(0xE5, 0x73, 0x73),
                nav: if amoled { Color::from_rgb8(0x07, 0x08, 0x0A) } else { Color::from_rgb8(0x18, 0x2A, 0x33) },
                map_sea: if amoled { Color::from_rgb8(0x08, 0x09, 0x0B) } else { Color::from_rgb8(0x18, 0x30, 0x3A) },
                map_land: if amoled { Color::from_rgb8(0x26, 0x29, 0x2E) } else { Color::from_rgb8(0x45, 0x4B, 0x4E) },
                map_border: if amoled { Color::from_rgb8(0x08, 0x09, 0x0B) } else { Color::from_rgb8(0x18, 0x30, 0x3A) },
                radius: p.radius as f32,
                text_scale,
                compact: p.compact,
                design: p.design,
                button: p.button,
                glass: p.glass,
            }
        };

        // Design 2 (CLASSIC) overrides (ShellDesign.kt)
        if p.design == UiDesign::Classic && p.skin != Skin::Mono {
            if is_light {
                base.bg = Color::from_rgb8(0xF5, 0xF5, 0xF2);
                base.surface = Color::WHITE;
                base.surface_high = Color::from_rgb8(0xED, 0xED, 0xE8);
                base.stroke = Color::from_rgb8(0xE6, 0xE6, 0xE1);
                base.text = Color::from_rgb8(0x16, 0x19, 0x1D);
                base.text_dim = Color::from_rgb8(0x5F, 0x66, 0x70);
                base.text_faint = Color::from_rgb8(0x9A, 0xA0, 0xA8);
                base.accent = if is_default_accent { CLASSIC_VIOLET_LIGHT } else { parsed_accent };
                base.on_accent = Color::WHITE;
                base.good = Color::from_rgb8(0x0B, 0x9A, 0x74);
                base.warn = Color::from_rgb8(0xE0, 0x7B, 0x00);
                base.bad = Color::from_rgb8(0xD9, 0x3B, 0x30);
                base.nav = Color::WHITE;
                base.map_sea = Color::from_rgb8(0xE3, 0xE7, 0xEE);
                base.map_land = Color::WHITE;
                base.map_border = Color::from_rgb8(0xE3, 0xE7, 0xEE);
            } else if amoled {
                base.bg = Color::from_rgb8(0x05, 0x05, 0x05);
                base.surface = Color::from_rgb8(0x14, 0x14, 0x16);
                base.surface_high = Color::from_rgb8(0x20, 0x20, 0x24);
                base.stroke = Color::from_rgb8(0x26, 0x26, 0x2B);
                base.text = Color::from_rgb8(0xF5, 0xF5, 0xF7);
                base.text_dim = Color::from_rgb8(0x9C, 0x9C, 0xA3);
                base.text_faint = Color::from_rgb8(0x64, 0x64, 0x6B);
                base.accent = if is_default_accent { lerp_color(CLASSIC_VIOLET, Color::WHITE, 0.08) } else { parsed_accent };
                base.on_accent = Color::WHITE;
                base.good = Color::from_rgb8(0x30, 0xD1, 0x58);
                base.warn = Color::from_rgb8(0xFF, 0x9F, 0x0A);
                base.bad = Color::from_rgb8(0xFF, 0x45, 0x3A);
                base.nav = Color::from_rgb8(0x10, 0x10, 0x13);
                base.map_sea = Color::from_rgb8(0x0C, 0x0D, 0x12);
                base.map_land = Color::from_rgb8(0x26, 0x27, 0x2E);
                base.map_border = Color::from_rgb8(0x0C, 0x0D, 0x12);
            } else {
                base.bg = Color::from_rgb8(0x0B, 0x12, 0x20);
                base.surface = Color::from_rgb8(0x15, 0x1E, 0x2C);
                base.surface_high = Color::from_rgb8(0x1C, 0x27, 0x38);
                base.stroke = Color::from_rgb8(0x22, 0x30, 0x47);
                base.text = Color::from_rgb8(0xEE, 0xF2, 0xF7);
                base.text_dim = Color::from_rgb8(0x9A, 0xA6, 0xB8);
                base.text_faint = Color::from_rgb8(0x5F, 0x6B, 0x7E);
                base.accent = if is_default_accent { lerp_color(CLASSIC_VIOLET, Color::WHITE, 0.08) } else { parsed_accent };
                base.on_accent = Color::WHITE;
                base.good = Color::from_rgb8(0x3F, 0xD1, 0xAE);
                base.warn = Color::from_rgb8(0xFF, 0xA4, 0x3A);
                base.bad = Color::from_rgb8(0xFF, 0x6B, 0x66);
                base.nav = Color::from_rgb8(0x11, 0x1A, 0x28);
                base.map_sea = Color::from_rgb8(0x0E, 0x16, 0x26);
                base.map_land = Color::from_rgb8(0x26, 0x33, 0x49);
                base.map_border = Color::from_rgb8(0x0E, 0x16, 0x26);
            }
        }
        base
    }

    pub fn ping_color(&self, ms: Option<u64>, failed: bool) -> Color {
        match ms {
            Some(v) if v < 120 => self.good,
            Some(v) if v < 280 => Color::from_rgb8(0x2E, 0xC4, 0xB6),
            Some(v) if v < 600 => self.warn,
            Some(_) => self.bad,
            None if failed => self.bad,
            None => self.text_faint,
        }
    }

    pub fn hero_colors(&self, state: ConnectionState) -> (Color, Color, Color, Color) {
        let h = |r, g, b| Color::from_rgb8(r, g, b);
        if self.light {
            match state {
                ConnectionState::Connected => (h(0xD9, 0xE8, 0x5A), h(0xC7, 0xDC, 0x3E), h(0xB4, 0xD1, 0x32), h(0x9E, 0xC4, 0x2A)),
                ConnectionState::Connecting | ConnectionState::Disconnecting => (h(0xEE, 0xF1, 0xDA), h(0xE5, 0xEB, 0xC4), h(0xDA, 0xE3, 0xAA), h(0xCD, 0xDA, 0x8E)),
                ConnectionState::Error => (h(0xFB, 0xE4, 0xE1), h(0xF6, 0xCF, 0xCA), h(0xF0, 0xB8, 0xB1), h(0xE8, 0x9E, 0x96)),
                ConnectionState::Disconnected => (h(0xEB, 0xE9, 0xE2), h(0xE2, 0xE0, 0xD8), h(0xD6, 0xD4, 0xCB), h(0xC9, 0xC7, 0xBE)),
            }
        } else {
            match state {
                ConnectionState::Connected => (h(0x1C, 0x3D, 0x33), h(0x23, 0x50, 0x3F), h(0x2A, 0x65, 0x50), h(0x32, 0x7B, 0x60)),
                ConnectionState::Connecting | ConnectionState::Disconnecting => (h(0x1B, 0x3A, 0x3E), h(0x21, 0x4A, 0x49), h(0x28, 0x58, 0x54), h(0x2F, 0x66, 0x5F)),
                ConnectionState::Error => (h(0x3A, 0x17, 0x1B), h(0x4D, 0x1C, 0x22), h(0x64, 0x22, 0x2A), h(0x7C, 0x29, 0x33)),
                ConnectionState::Disconnected => (h(0x1B, 0x35, 0x40), h(0x22, 0x40, 0x4C), h(0x2A, 0x4C, 0x59), h(0x33, 0x58, 0x66)),
            }
        }
    }

    pub fn sz(&self, base: f32) -> f32 {
        base * self.text_scale
    }
}

/// Persian <-> English translator using the bundled Blackdey dictionary.
pub fn tr(fa_text: &str, english: bool) -> String {
    if !english {
        return fa_text.to_string();
    }
    let dict = I18nDict::global();
    let looked = dict.tr(fa_text, true);
    if looked != fa_text && !looked.contains("{0}") && !looked.contains("{1}") {
        return looked;
    }
    match fa_text {
        "VPN" => "VPN",
        "موتورها" => "Engines",
        "تست سرعت" => "Speed Test",
        "راهنما" => "Guide",
        "پروفایل" => "Profile",
        "بلک دی" => "Blackdey",
        "محافظت شده" => "Protected",
        "محافظت نشده" => "Not protected",
        "در حال اتصال…" => "Connecting…",
        "در حال قطع اتصال…" => "Disconnecting…",
        "اتصال برقرار نشد" => "Connection failed",
        "مکان فعلی" => "Current location",
        "مکان انتخاب‌شده" => "Selected location",
        "سریع‌ترین مکان" => "Fastest location",
        "مکان هوشمند" => "Smart location",
        "مکان اخیر" => "Recent location",
        "تغییر" => "Change",
        "زمان محافظت" => "Protected time",
        "این هفته" => "This week",
        "مصرف داده" => "Data usage",
        "اتصال خودکار" => "Auto-connect",
        "موتور اتصال" => "Engine",
        "متصل با:" => "Connected via:",
        "انتخاب:" => "Selected:",
        "روشن" => "On",
        "خاموش" => "Off",
        "تنظیمات" => "Settings",
        "شخصی‌سازی" => "Personalize",
        "بازگشت" => "Back",
        "پینگ" => "Ping",
        "دانلود" => "Download",
        "آپلود" => "Upload",
        "جیتر" => "Jitter",
        "شروع" => "Start",
        "دوباره" => "Again",
        "سرور" => "Server",
        "مسیر" => "Route",
        "آخرین نتیجه" => "Latest result",
        "نتایج قبلی" => "Previous results",
        "پاک کردن نتایج" => "Clear results",
        "انتخاب دستی" => "Manual selection",
        "هوشمندی و ابزارها" => "Smart & Tools",
        "پیشنهادی" => "Recommended",
        "متصل" => "Connected",
        "ترتیب و گزینه‌های Auto" => "Auto order & options",
        "سرورها" => "Servers",
        "همه" => "All",
        "پرسرعت‌ها" => "Fastest",
        "شخصی" => "Private",
        "افزودن" => "Add",
        "تست پینگ" => "Ping all",
        "حذف" => "Delete",
        "ذخیره" => "Save",
        "انصراف" => "Cancel",
        "بستن" => "Close",
        "کپی" => "Copy",
        "طراحی" => "Design",
        "طراحی ۱" => "Design 1",
        "طراحی ۲" => "Design 2",
        "کامل" => "Full",
        "کم" => "Reduced",
        "سیستم" => "System",
        "تیره" => "Dark",
        "مشکی" => "Black",
        "سیاه‌وسفید" => "Mono",
        "ظاهر" => "Appearance",
        "اتصال" => "Connection",
        "امنیت" => "Security",
        "ابزارها" => "Tools",
        "اسکنر آی‌پی تمیز" => "Clean IP scanner",
        "بخش بازی" => "Game DNS",
        "لاگ زنده" => "Live log",
        "سازنده‌ی SNI" => "SNI Maker",
        "تست مسیرها" => "Route test",
        "موتورهای داخل برنامه" => "In-app engines",
        "تشخیص سیستم" => "Diagnostics",
        "پشتیبانی و درباره" => "Support & About",
        "گزارش مشکل" => "Report issue",
        "اشتراک در شبکه محلی" => "LAN Share",
        "جداسازی برنامه‌ها" => "Split tunnel",
        "مدیریت باتری" => "Power mode",
        "تور راهنما" => "App tour",
        "پیش‌نمایش زنده" => "Live preview",
        "رنگ اصلی" => "Accent color",
        "حالت فشرده" => "Compact mode",
        "بازگشت به پیش‌فرض" => "Reset defaults",
        "یافتن سریع‌ترین" => "Find fastest",
        "هنوز اتصالی نیست" => "No recent connection",
        "تنظیمات Auto" => "Auto Settings",
        "بدون تونل؛ سرعت مستقیم" => "Direct (no tunnel)",
        "تنظیمات دسکتاپ" => "Desktop settings",
        "پشتیبان‌گیری" => "Backup & Restore",
        "مجوزها" => "Licenses",
        "دامنه‌های .ir و آی‌پی‌های ایران خارج از تونل" => "Keep .ir domains and Iran IPs outside the tunnel",
        "اتصال خودکار هنگام اجرا" => "Automatically connect on launch",
        "اتصال در وای‌فای ناامن" => "Protect untrusted Wi-Fi",
        "هشدار و محافظت خودکار شبکه‌های عمومی" => "Warn and auto-protect on public networks",
        "باز کردن پراکسی برای دستگاه‌های هم‌شبکه" => "Expose HTTP/SOCKS5 proxy to devices on your LAN",
        "اجبار ترافیک به TCP/TLS در شبکه‌های محدود" => "Force TCP/TLS fallback on restricted networks",
        "اختیاری (در حالت تست ایمن اعمال نمی‌شود)" => "Optional (disabled in Safe Test Mode)",
        "تمام ظاهر و انیمیشن‌های برنامه" => "Customize designs, themes, colors & animations",
        "ظاهر، اتصال، امنیت و ابزارهای دسکتاپ" => "Appearance, connection, security & desktop tools",
        "کشورها، کانفیگ‌ها و اشتراک‌ها" => "Countries, profiles & subscriptions",
        "پراکسی HTTP/SOCKS5 همراه با QR Code" => "Local HTTP/SOCKS5 proxy with scannable QR code",
        "تنظیم SNI و آدرس سرور برای ۱۱ موتور" => "Configure SNI & fixed endpoints for 11 engines",
        "فایروال دستی" => "Manual Firewall",
        "اشتراک شبکه" => "LAN Share",
        "آزادسازی و تنظیمات دسکتاپ" => "Desktop preferences",
        _ => fa_text,
    }
    .to_string()
}

pub fn format_bytes_short(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1_073_741_824.0 {
        format!("{:.1} GB", b / 1_073_741_824.0)
    } else if b >= 1_048_576.0 {
        format!("{:.1} MB", b / 1_048_576.0)
    } else if b >= 1024.0 {
        format!("{:.1} KB", b / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_duration_short(secs: u64, english: bool) -> String {
    if secs >= 3600 {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        if english { format!("{h}h {m}m") } else { format!("{h} ساعت {m} د") }
    } else {
        let m = secs / 60;
        if english { format!("{m} min") } else { format!("{m} دقیقه") }
    }
}

pub fn format_clock_hms(start_ms: i64, now_ms: i64) -> String {
    if start_ms <= 0 || now_ms <= start_ms {
        return "00:00:00".into();
    }
    let s = ((now_ms - start_ms) / 1000) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

// ============================================================================
// Styled iced 0.14 closures (zero WebUI, 100% GPU-rendered native controls)
// ============================================================================

pub fn page_bg(sx: SxColors) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(sx.bg)),
        text_color: Some(sx.text),
        ..Default::default()
    }
}

pub fn card_style(sx: SxColors, highlight: bool) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| {
        let bg = if highlight {
            lerp_color(sx.surface, sx.accent, 0.08)
        } else {
            sx.surface
        };
        let border = if highlight {
            Border {
                color: with_alpha(sx.accent, 0.45),
                width: 1.2,
                radius: Radius::from(sx.radius),
            }
        } else if sx.design == UiDesign::Classic {
            Border {
                color: sx.stroke,
                width: 1.0,
                radius: Radius::from(sx.radius),
            }
        } else {
            Border {
                color: with_alpha(sx.stroke, 0.55),
                width: 0.7,
                radius: Radius::from(sx.radius),
            }
        };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(sx.text),
            border,
            shadow: if sx.light {
                Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.07),
                    offset: Vector::new(0.0, 2.0),
                    blur_radius: 10.0,
                }
            } else {
                Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.22),
                    offset: Vector::new(0.0, 3.0),
                    blur_radius: 12.0,
                }
            },
            ..Default::default()
        }
    }
}

pub fn surface_high_style(sx: SxColors, radius: f32) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(sx.surface_high)),
        text_color: Some(sx.text),
        border: Border {
            color: sx.stroke,
            width: 1.0,
            radius: Radius::from(radius),
        },
        ..Default::default()
    }
}

pub fn pill_style(bg: Color, fg: Color, radius: f32) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(fg),
        border: Border::default().rounded(radius),
        ..Default::default()
    }
}

pub fn nav_bar_style(sx: SxColors) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| {
        if sx.design == UiDesign::Classic {
            let alpha = if sx.light { 0.90 } else { 0.88 };
            container::Style {
                background: Some(Background::Color(with_alpha(sx.nav, alpha))),
                border: Border {
                    color: if sx.light {
                        with_alpha(Color::WHITE, 0.9)
                    } else {
                        with_alpha(Color::WHITE, 0.16)
                    },
                    width: 1.0,
                    radius: Radius::from(31.0),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, if sx.light { 0.16 } else { 0.48 }),
                    offset: Vector::new(0.0, 8.0),
                    blur_radius: 26.0,
                },
                ..Default::default()
            }
        } else {
            container::Style {
                background: Some(Background::Color(sx.nav)),
                border: Border {
                    color: sx.stroke,
                    width: 1.0,
                    radius: Radius::from(0.0),
                },
                ..Default::default()
            }
        }
    }
}

pub fn ghost_btn(sx: SxColors, radius: f32) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => Some(Background::Color(with_alpha(sx.accent, 0.12))),
            button::Status::Pressed => Some(Background::Color(with_alpha(sx.accent, 0.20))),
            _ => Some(Background::Color(Color::TRANSPARENT)),
        };
        button::Style {
            background: bg,
            text_color: sx.text,
            border: Border::default().rounded(radius),
            ..Default::default()
        }
    }
}

pub fn card_btn(sx: SxColors, highlight: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let base = if highlight {
            lerp_color(sx.surface, sx.accent, 0.08)
        } else {
            sx.surface
        };
        let bg = match status {
            button::Status::Hovered => lerp_color(base, sx.accent, 0.05),
            button::Status::Pressed => lerp_color(base, sx.accent, 0.10),
            _ => base,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: sx.text,
            border: Border {
                color: if highlight { with_alpha(sx.accent, 0.5) } else { sx.stroke },
                width: if highlight { 1.2 } else { 0.8 },
                radius: Radius::from(sx.radius),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, if sx.light { 0.06 } else { 0.20 }),
                offset: Vector::new(0.0, 2.0),
                blur_radius: 8.0,
            },
            ..Default::default()
        }
    }
}

pub fn primary_btn(sx: SxColors) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => lerp_color(sx.accent, Color::WHITE, 0.10),
            button::Status::Pressed => lerp_color(sx.accent, Color::BLACK, 0.12),
            button::Status::Disabled => with_alpha(sx.accent, 0.35),
            _ => sx.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: sx.on_accent,
            border: Border::default().rounded(12.0),
            ..Default::default()
        }
    }
}

pub fn secondary_btn(sx: SxColors) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => lerp_color(sx.surface_high, sx.accent, 0.08),
            button::Status::Pressed => lerp_color(sx.surface_high, sx.accent, 0.16),
            _ => sx.surface_high,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: sx.text,
            border: Border {
                color: sx.stroke,
                width: 1.0,
                radius: Radius::from(12.0),
            },
            ..Default::default()
        }
    }
}

pub fn danger_btn(sx: SxColors) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let a = match status {
            button::Status::Hovered => 0.26,
            button::Status::Pressed => 0.34,
            _ => 0.16,
        };
        button::Style {
            background: Some(Background::Color(with_alpha(sx.bad, a))),
            text_color: sx.bad,
            border: Border {
                color: with_alpha(sx.bad, 0.3),
                width: 1.0,
                radius: Radius::from(12.0),
            },
            ..Default::default()
        }
    }
}

pub fn chip_btn(sx: SxColors, selected: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if selected {
            with_alpha(sx.accent, match status { button::Status::Hovered => 0.26, _ => 0.18 })
        } else {
            match status {
                button::Status::Hovered => lerp_color(sx.surface_high, sx.accent, 0.06),
                _ => sx.surface_high,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if selected { sx.accent } else { sx.text_dim },
            border: Border {
                color: if selected { with_alpha(sx.accent, 0.45) } else { Color::TRANSPARENT },
                width: 1.0,
                radius: Radius::from(12.0),
            },
            ..Default::default()
        }
    }
}

pub fn input_style(sx: SxColors) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_col = match status {
            text_input::Status::Focused { .. } => sx.accent,
            text_input::Status::Hovered => lerp_color(sx.stroke, sx.accent, 0.4),
            _ => sx.stroke,
        };
        text_input::Style {
            background: Background::Color(sx.surface_high),
            border: Border {
                color: border_col,
                width: 1.0,
                radius: Radius::from(10.0),
            },
            icon: sx.text_dim,
            placeholder: sx.text_faint,
            value: sx.text,
            selection: with_alpha(sx.accent, 0.35),
        }
    }
}

pub fn toggle_style(sx: SxColors) -> impl Fn(&iced::Theme, toggler::Status) -> toggler::Style {
    move |_, status| {
        let active = matches!(
            status,
            toggler::Status::Active { is_toggled: true } | toggler::Status::Hovered { is_toggled: true }
        );
        toggler::Style {
            background: Background::Color(if active { sx.accent } else { sx.surface_high }),
            background_border_width: 1.0,
            background_border_color: if active { sx.accent } else { sx.stroke },
            foreground: Background::Color(if active { Color::WHITE } else { sx.text_dim }),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            border_radius: Some(Radius::from(999.0)),
            padding_ratio: 0.14,
            text_color: Some(sx.text),
        }
    }
}

pub fn slider_style(sx: SxColors) -> impl Fn(&iced::Theme, slider::Status) -> slider::Style {
    move |_, _| slider::Style {
        rail: slider::Rail {
            backgrounds: (Background::Color(sx.accent), Background::Color(sx.surface_high)),
            width: 5.0,
            border: Border::default().rounded(4.0),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 8.0 },
            background: Background::Color(sx.accent),
            border_width: 2.0,
            border_color: Color::WHITE,
        },
    }
}

pub fn scroll_style(sx: SxColors) -> impl Fn(&iced::Theme, scrollable::Status) -> scrollable::Style {
    move |_, status| {
        let hovered = matches!(status, scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. });
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: scrollable::Rail {
                background: None,
                border: Border::default(),
                scroller: scrollable::Scroller {
                    background: Background::Color(if hovered {
                        with_alpha(sx.accent, 0.45)
                    } else {
                        with_alpha(sx.stroke, 0.45)
                    }),
                    border: Border::default().rounded(4.0),
                },
            },
            horizontal_rail: scrollable::Rail {
                background: None,
                border: Border::default(),
                scroller: scrollable::Scroller {
                    background: Background::Color(with_alpha(sx.stroke, 0.4)),
                    border: Border::default().rounded(4.0),
                },
            },
            gap: None,
            auto_scroll: scrollable::AutoScroll {
                background: Background::Color(sx.surface),
                border: Border::default().rounded(8.0),
                shadow: Shadow::default(),
                icon: sx.text,
            },
        }
    }
}
