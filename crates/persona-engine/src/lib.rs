//! Zen Pulse Stage 3A: Zero-dependency TOML Persona & Theme Engine.
//!
//! Loads pluggable micro-copy personas (`egyptian-zen`, `kyoto-calm`, `pure-data`)
//! and minimal Zen palettes (`washi-dark`, `cairo-sand`) from `packs/` on disk,
//! with embedded compile-time fallbacks so a single-file binary always works.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

const EMBED_EGYPTIAN_ZEN: &str = include_str!("../../../packs/personas/egyptian-zen.toml");
const EMBED_KYOTO_CALM: &str = include_str!("../../../packs/personas/kyoto-calm.toml");
const EMBED_PURE_DATA: &str = include_str!("../../../packs/personas/pure-data.toml");
const EMBED_NILE_DUSK: &str = include_str!("../../../packs/themes/nile-dusk.toml");
const EMBED_SIWA_LINEN: &str = include_str!("../../../packs/themes/siwa-linen.toml");
const EMBED_WASHI_DARK: &str = include_str!("../../../packs/themes/washi-dark.toml");
const EMBED_CAIRO_SAND: &str = include_str!("../../../packs/themes/cairo-sand.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Win32 `COLORREF` format (`0x00BBGGRR`).
    pub const fn to_colorref(self) -> u32 {
        (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16)
    }

    pub fn parse_hex(s: &str) -> Option<Self> {
        let hex = s.trim().strip_prefix('#').unwrap_or(s.trim());
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    /// WCAG 2.1 relative luminance (`0.0` black .. `1.0` white).
    pub fn relative_luminance(self) -> f32 {
        let lin = |c: u8| {
            let s = c as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG 2.1 contrast ratio against another RGB color (`1.0` .. `21.0`).
    pub fn contrast_ratio(self, other: Rgb) -> f32 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Modular charm & tile visibility configuration (add/eliminate items freely).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutConfig {
    pub charm_top: String,     // "cairo-cat" | "none"
    pub charm_left: String,    // "audio-wave" | "none"
    pub charm_right: String,   // "focus-bean" | "none"
    pub charm_hanging: String, // "fanoos" | "none"
    pub show_cpu_tile: bool,
    pub show_ram_tile: bool,
    pub show_storage: bool,
    pub show_devices: bool,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            charm_top: "cairo-cat".to_string(),
            charm_left: "audio-wave".to_string(),
            charm_right: "focus-bean".to_string(),
            charm_hanging: "fanoos".to_string(),
            show_cpu_tile: true,
            show_ram_tile: true,
            show_storage: true,
            show_devices: true,
        }
    }
}

impl LayoutConfig {
    pub fn minimalist() -> Self {
        Self {
            charm_top: "none".to_string(),
            charm_left: "none".to_string(),
            charm_right: "none".to_string(),
            charm_hanging: "none".to_string(),
            show_cpu_tile: true,
            show_ram_tile: true,
            show_storage: false,
            show_devices: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthState {
    Calm,
    Steady,
    HighRam,
    HighCpu,
    HighTemp,
    StorageLow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonaPack {
    pub id: String,
    pub name: String,
    pub locale: String,
    pub rtl: bool,
    pub calm: String,
    pub steady: String,
    pub high_ram: String,
    pub high_cpu: String,
    pub high_temp: String,
    pub storage_low: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemePack {
    pub id: String,
    pub name: String,
    pub background: Rgb,
    pub surface: Rgb,
    pub border: Rgb,
    pub text_primary: Rgb,
    pub text_muted: Rgb,
    pub accent_calm: Rgb,
    pub accent_warn: Rgb,
    pub accent_alert: Rgb,
    pub opacity: u8,
}

/// Minimal zero-dependency flat/section TOML parser supporting `[section]` and `key = "value"`.
pub fn parse_simple_toml(input: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut section = String::new();

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = strip_quotes(v.trim());
            let full_key = if section.is_empty() {
                key.to_string()
            } else {
                format!("{section}.{key}")
            };
            map.insert(full_key, val);
        }
    }
    map
}

fn strip_quotes(s: &str) -> String {
    let trimmed = s.trim();
    let is_quoted = trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')));
    if is_quoted {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

impl PersonaPack {
    pub fn from_toml(input: &str) -> Self {
        let m = parse_simple_toml(input);
        let get = |k: &str, d: &str| m.get(k).cloned().unwrap_or_else(|| d.to_string());
        Self {
            id: get("meta.id", "custom"),
            name: get("meta.name", "Custom"),
            locale: get("meta.locale", "en"),
            rtl: get("meta.rtl", "false").eq_ignore_ascii_case("true"),
            calm: get("copy.calm", "calm"),
            steady: get("copy.steady", "steady"),
            high_ram: get("copy.high_ram", "high ram"),
            high_cpu: get("copy.high_cpu", "high cpu"),
            high_temp: get("copy.high_temp", "high temp"),
            storage_low: get("copy.storage_low", "storage low"),
        }
    }

    pub fn load_by_id(id: &str, packs_root: Option<&Path>) -> Self {
        if let Some(root) = packs_root {
            let path = root.join("personas").join(format!("{id}.toml"));
            if let Ok(content) = fs::read_to_string(path) {
                return Self::from_toml(&content);
            }
        }
        match id {
            "egyptian-zen" => Self::from_toml(EMBED_EGYPTIAN_ZEN),
            "pure-data" => Self::from_toml(EMBED_PURE_DATA),
            _ => Self::from_toml(EMBED_KYOTO_CALM),
        }
    }

    /// Resolve system health state & persona micro-copy from live smoothed metrics.
    pub fn resolve(
        &self,
        cpu_pct: f32,
        ram_pct: f32,
        temp_c: Option<f32>,
        low_storage: bool,
    ) -> (HealthState, &str) {
        if temp_c.is_some_and(|t| t >= 82.0) {
            return (HealthState::HighTemp, &self.high_temp);
        }
        if ram_pct >= 88.0 {
            return (HealthState::HighRam, &self.high_ram);
        }
        if cpu_pct >= 85.0 {
            return (HealthState::HighCpu, &self.high_cpu);
        }
        if low_storage {
            return (HealthState::StorageLow, &self.storage_low);
        }
        if cpu_pct <= 25.0 && ram_pct <= 70.0 {
            (HealthState::Calm, &self.calm)
        } else {
            (HealthState::Steady, &self.steady)
        }
    }
}

impl ThemePack {
    pub fn from_toml(input: &str) -> Self {
        let m = parse_simple_toml(input);
        let color = |k: &str, def: Rgb| {
            m.get(k)
                .and_then(|s| Rgb::parse_hex(s))
                .unwrap_or(def)
        };
        let opacity = m
            .get("palette.opacity")
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(235);
        Self {
            id: m
                .get("meta.id")
                .cloned()
                .unwrap_or_else(|| "washi-dark".to_string()),
            name: m
                .get("meta.name")
                .cloned()
                .unwrap_or_else(|| "Washi Dark".to_string()),
            background: color("palette.background", Rgb::new(0x18, 0x17, 0x15)),
            surface: color("palette.surface", Rgb::new(0x22, 0x20, 0x1D)),
            border: color("palette.border", Rgb::new(0x35, 0x31, 0x2C)),
            text_primary: color("palette.text_primary", Rgb::new(0xEA, 0xE4, 0xDA)),
            text_muted: color("palette.text_muted", Rgb::new(0x9B, 0x93, 0x87)),
            accent_calm: color("palette.accent_calm", Rgb::new(0x7E, 0xA8, 0x8C)),
            accent_warn: color("palette.accent_warn", Rgb::new(0xD4, 0x9B, 0x54)),
            accent_alert: color("palette.accent_alert", Rgb::new(0xC8, 0x64, 0x4B)),
            opacity,
        }
    }

    pub fn load_by_id(id: &str, packs_root: Option<&Path>) -> Self {
        if let Some(root) = packs_root {
            let path = root.join("themes").join(format!("{id}.toml"));
            if let Ok(content) = fs::read_to_string(path) {
                return Self::from_toml(&content);
            }
        }
        match id {
            "siwa-linen" => Self::from_toml(EMBED_SIWA_LINEN),
            "washi-dark" => Self::from_toml(EMBED_WASHI_DARK),
            "cairo-sand" => Self::from_toml(EMBED_CAIRO_SAND),
            _ => Self::from_toml(EMBED_NILE_DUSK),
        }
    }

    /// Returns `(text_contrast, muted_contrast, passes_wcag_aa)`.
    pub fn wcag_audit(&self) -> (f32, f32, bool) {
        let primary = self.background.contrast_ratio(self.text_primary);
        let muted = self.background.contrast_ratio(self.text_muted);
        (primary, muted, primary >= 7.0 && muted >= 4.5)
    }

    pub const fn accent_for(&self, state: HealthState) -> Rgb {
        match state {
            HealthState::Calm | HealthState::Steady => self.accent_calm,
            HealthState::HighCpu | HealthState::StorageLow => self.accent_warn,
            HealthState::HighRam | HealthState::HighTemp => self.accent_alert,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_egyptian_zen_arabic_utf8() {
        let p = PersonaPack::load_by_id("egyptian-zen", None);
        assert!(p.rtl);
        assert_eq!(p.resolve(12.0, 50.0, None, false), (HealthState::Calm, "الدنيا رايقة"));
        assert_eq!(p.resolve(40.0, 60.0, None, false), (HealthState::Steady, "في السليم"));
        assert_eq!(
            p.resolve(20.0, 92.0, None, false),
            (HealthState::HighRam, "الجهاز بياخد نفسه بالعافية")
        );
        assert_eq!(
            p.resolve(20.0, 40.0, Some(88.0), false),
            (HealthState::HighTemp, "اهدا شوية عليه")
        );
    }

    #[test]
    fn loads_kyoto_and_pure_data() {
        let kyoto = PersonaPack::load_by_id("kyoto-calm", None);
        assert!(!kyoto.rtl);
        assert_eq!(kyoto.resolve(10.0, 40.0, None, false).1, "still water");

        let pure = PersonaPack::load_by_id("pure-data", None);
        assert_eq!(pure.resolve(10.0, 40.0, None, false).1, "");
        assert_eq!(pure.resolve(90.0, 40.0, None, false).1, "CPU");
    }

    #[test]
    fn parses_washi_and_cairo_themes() {
        let washi = ThemePack::load_by_id("washi-dark", None);
        assert_eq!(washi.background, Rgb::new(0x18, 0x17, 0x15));
        assert_eq!(washi.background.to_colorref(), 0x0015_1718);

        let cairo = ThemePack::load_by_id("cairo-sand", None);
        assert_eq!(cairo.id, "cairo-sand");
        assert_eq!(cairo.opacity, 238);

        for id in ["nile-dusk", "siwa-linen", "washi-dark", "cairo-sand"] {
            let t = ThemePack::load_by_id(id, None);
            let (primary, muted, ok) = t.wcag_audit();
            assert!(ok, "theme {id} failed WCAG: primary={primary:.2} muted={muted:.2}");
        }
    }
}
