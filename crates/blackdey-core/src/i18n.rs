use crate::assets::Assets;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternRule {
    pub re: String,
    pub rep: String,
}

pub struct I18nDict {
    exact: HashMap<String, String>,
    patterns: Vec<(Regex, String)>,
}

static DICT: OnceLock<I18nDict> = OnceLock::new();

impl I18nDict {
    pub fn global() -> &'static Self {
        DICT.get_or_init(Self::load_from_assets)
    }

    pub fn load_from_assets() -> Self {
        let mut exact = HashMap::new();
        let mut patterns = Vec::new();
        let files = [
            "i18n/en.json",
            "i18n/en-ui.json",
            "i18n/en-engines.json",
            "i18n/en-firewall.json",
            "i18n/en-servers.json",
            "i18n/en-v2.json",
            "i18n/en-p8.json",
            "i18n/en-p9.json",
            "i18n/en-p11.json",
        ];
        for f in files {
            if let Some(asset) = Assets::get(f) {
                if let Ok(text) = std::str::from_utf8(&asset.data) {
                    if let Ok(val) = serde_json::from_str::<Value>(text) {
                        if let Some(map) = val.get("exact").and_then(|v| v.as_object()) {
                            for (k, v) in map {
                                if let Some(s) = v.as_str() {
                                    exact.insert(k.clone(), s.to_string());
                                }
                            }
                        }
                        if let Some(arr) = val.get("patterns").and_then(|v| v.as_array()) {
                            for item in arr {
                                if let (Some(pat), Some(rep)) = (
                                    item.get("re").or_else(|| item.get(0)).and_then(|v| v.as_str()),
                                    item.get("rep").or_else(|| item.get(1)).and_then(|v| v.as_str()),
                                ) {
                                    if let Ok(re) = Regex::new(pat) {
                                        patterns.push((re, rep.to_string()));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Self { exact, patterns }
    }

    pub fn exact_map(&self) -> &HashMap<String, String> {
        &self.exact
    }

    pub fn tr(&self, text: &str, english: bool) -> String {
        if !english {
            return text.to_string();
        }
        if let Some(v) = self.exact.get(text) {
            return v.clone();
        }
        let mut out = text.to_string();
        for (re, rep) in &self.patterns {
            if re.is_match(&out) {
                out = re.replace_all(&out, rep.as_str()).to_string();
            }
        }
        out
    }

    pub fn count(&self) -> (usize, usize) {
        (self.exact.len(), self.patterns.len())
    }
}

/// Normalize Persian/Arabic digits to ASCII digits.
pub fn normalize_digits(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '۰'..='۹' => out.push((b'0' + (c as u32 - '۰' as u32) as u8) as char),
            '٠'..='٩' => out.push((b'0' + (c as u32 - '٠' as u32) as u8) as char),
            '٫' => out.push('.'),
            _ => out.push(c),
        }
    }
    out
}

/// Jalali (Solar Hijri) to Gregorian calendar conversion (matches `SubscriptionRemarkInfo.kt`).
pub fn jalali_to_gregorian(jy0: i32, jm: i32, jd: i32) -> (i32, i32, i32) {
    let jy = jy0 + 1595;
    let mut days = -355668
        + 365 * jy
        + (jy / 33) * 8
        + ((jy % 33) + 3) / 4
        + jd
        + if jm < 7 {
            (jm - 1) * 31
        } else {
            (jm - 7) * 30 + 186
        };
    let mut gy = 400 * (days / 146097);
    days %= 146097;
    if days > 36524 {
        days -= 1;
        gy += 100 * (days / 36524);
        days %= 36524;
        if days >= 365 {
            days += 1;
        }
    }
    gy += 4 * (days / 1461);
    days %= 1461;
    if days > 365 {
        gy += (days - 1) / 365;
        days = (days - 1) % 365;
    }
    let mut gd = days + 1;
    let leap = (gy % 4 == 0 && gy % 100 != 0) || gy % 400 == 0;
    let month_days = [0, 31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut gm = 1usize;
    while gm <= 12 && gd > month_days[gm] {
        gd -= month_days[gm];
        gm += 1;
    }
    (gy, gm as i32, gd)
}

/// Gregorian to Jalali conversion.
pub fn gregorian_to_jalali(gy: i32, gm: i32, gd: i32) -> (i32, i32, i32) {
    let g_d_m = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let gy2 = if gm > 2 { gy + 1 } else { gy };
    let mut days = 355666 + (365 * gy) + ((gy2 + 3) / 4) - ((gy2 + 99) / 100) + ((gy2 + 399) / 400)
        + gd
        + g_d_m[(gm - 1).clamp(0, 11) as usize];
    let mut jy = -1595 + (33 * (days / 12053));
    days %= 12053;
    jy += 4 * (days / 1461);
    days %= 1461;
    if days > 365 {
        jy += (days - 1) / 365;
        days = (days - 1) % 365;
    }
    let (jm, jd) = if days < 186 {
        (1 + (days / 31), 1 + (days % 31))
    } else {
        (7 + ((days - 186) / 30), 1 + ((days - 186) % 30))
    };
    (jy, jm, jd)
}

/// Isolate punctuated Latin tokens inside Persian RTL text (matches `ShellBidi.kt`).
pub fn isolate_punctuated_latin(text: &str) -> String {
    let has_rtl = text.chars().any(|c| {
        matches!(c, '\u{0600}'..='\u{06FF}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
    });
    if !has_rtl || text.chars().any(|c| matches!(c, '\u{2066}'..='\u{2069}')) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let is_tok = |c: char| {
        c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '/' | ':' | '+')
    };
    let mut out = String::with_capacity(text.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        if !is_tok(chars[i]) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && is_tok(chars[i]) {
            i += 1;
        }
        let mut end = i;
        while end > start && !chars[end - 1].is_alphanumeric() {
            end -= 1;
        }
        let has_latin = chars[start..end].iter().any(|c| c.is_ascii_alphabetic());
        if has_latin && start < end && !chars[start].is_alphanumeric() {
            out.push('\u{2066}');
            for c in &chars[start..end] {
                out.push(*c);
            }
            out.push('\u{2069}');
            for c in &chars[end..i] {
                out.push(*c);
            }
        } else {
            for c in &chars[start..i] {
                out.push(*c);
            }
        }
    }
    out
}
