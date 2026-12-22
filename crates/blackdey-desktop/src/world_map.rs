use crate::theme::{lerp_color, with_alpha, SxColors};
use blackdey_core::assets::Assets;
use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineDash, LineJoin, Path, Stroke};
use iced::{Point, Rectangle, Renderer, Size, Theme};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::OnceLock;

/// Exact native Rust port of Blackdey's `WorldMap.kt` (`SMAP` binary Natural Earth 1:50m map).
#[derive(Debug, Clone)]
pub struct MapCountry {
    pub iso: String,
    pub rings: Vec<Vec<(f32, f32)>>,
    pub bounds: (f32, f32, f32, f32), // min_x, min_y, max_x, max_y
    pub home: (f32, f32, f32, f32),
    pub label: (f32, f32),
}

pub struct WorldMapData {
    pub countries: HashMap<String, MapCountry>,
    pub list: Vec<MapCountry>,
}

fn merc_x(lon: f64) -> f32 {
    (lon * std::f64::consts::PI / 180.0) as f32
}

fn merc_y(lat: f64) -> f32 {
    let c = lat.clamp(-85.0, 85.0);
    ((std::f64::consts::PI / 4.0 + c * std::f64::consts::PI / 360.0).tan().ln()) as f32
}

impl WorldMapData {
    pub fn global() -> &'static Self {
        static MAP: OnceLock<WorldMapData> = OnceLock::new();
        MAP.get_or_init(Self::load)
    }

    fn load() -> Self {
        let Some(asset) = Assets::get("map/world50.bin") else {
            return Self { countries: HashMap::new(), list: vec![] };
        };
        let bytes = &asset.data;
        if bytes.len() < 7 || &bytes[0..4] != b"SMAP" {
            return Self { countries: HashMap::new(), list: vec![] };
        }
        let mut off = 5usize;
        let count = u16::from_le_bytes([bytes[off], bytes[off + 1]]) as usize;
        off += 2;

        let read_i32 = |off: &mut usize| -> i32 {
            let v = i32::from_le_bytes([bytes[*off], bytes[*off + 1], bytes[*off + 2], bytes[*off + 3]]);
            *off += 4;
            v
        };
        let read_varint = |off: &mut usize| -> u32 {
            let mut res = 0u32;
            let mut shift = 0u32;
            loop {
                let b = bytes[*off];
                *off += 1;
                res |= ((b & 0x7F) as u32) << shift;
                if b & 0x80 == 0 {
                    return res;
                }
                shift += 7;
            }
        };
        let unzig = |v: u32| -> i32 { ((v >> 1) as i32) ^ -((v & 1) as i32) };

        let mut countries: HashMap<String, MapCountry> = HashMap::with_capacity(count);
        for _ in 0..count {
            if off + 26 > bytes.len() {
                break;
            }
            let iso = String::from_utf8_lossy(&bytes[off..off + 2]).to_ascii_uppercase();
            off += 2;
            let lx = read_i32(&mut off) as f64 / 100.0;
            let ly = read_i32(&mut off) as f64 / 100.0;
            let b0 = read_i32(&mut off) as f64 / 100.0;
            let b1 = read_i32(&mut off) as f64 / 100.0;
            let b2 = read_i32(&mut off) as f64 / 100.0;
            let b3 = read_i32(&mut off) as f64 / 100.0;
            let ring_count = read_varint(&mut off) as usize;

            let home = (merc_x(b0), -merc_y(b3), merc_x(b2), -merc_y(b1));
            let label = (merc_x(lx), -merc_y(ly));
            let entry = countries.entry(iso.clone()).or_insert_with(|| MapCountry {
                iso,
                rings: Vec::new(),
                bounds: (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
                home,
                label,
            });
            for _ in 0..ring_count {
                let n = read_varint(&mut off) as usize;
                let mut x = 0i32;
                let mut y = 0i32;
                let mut pts = Vec::with_capacity(n);
                for _ in 0..n {
                    x += unzig(read_varint(&mut off));
                    y += unzig(read_varint(&mut off));
                    let px = merc_x(x as f64 / 100.0);
                    let py = -merc_y(y as f64 / 100.0);
                    if px < entry.bounds.0 { entry.bounds.0 = px; }
                    if py < entry.bounds.1 { entry.bounds.1 = py; }
                    if px > entry.bounds.2 { entry.bounds.2 = px; }
                    if py > entry.bounds.3 { entry.bounds.3 = py; }
                    pts.push((px, py));
                }
                if pts.len() >= 3 {
                    entry.rings.push(pts);
                }
            }
        }
        let mut list: Vec<MapCountry> = countries.values().cloned().collect();
        list.sort_by(|a, b| a.iso.cmp(&b.iso));
        Self { countries, list }
    }
}

pub struct WorldMapView {
    pub sx: SxColors,
    pub focus: String,
    pub home: String,
    pub connected: bool,
    pub pulse_phase: f32,
    pub rtl: bool,
    pub cam_cx: f32,
    pub cam_cy: f32,
    pub cam_scale: f32,
}

impl WorldMapView {
    pub fn target_camera(focus: &str, w: f32, h: f32, rtl: bool) -> (f32, f32, f32) {
        let map = WorldMapData::global();
        let fc = map.countries.get(&focus.to_ascii_uppercase());
        let rect = fc.map(|c| c.home).unwrap_or((0.20, -1.10, 1.15, -0.45));
        let rw = (rect.2 - rect.0).max(0.05);
        let rh = (rect.3 - rect.1).max(0.05);
        let min_span = 0.62;
        let span_x = (rw * 1.9).max(min_span);
        let span_y = (rh * 1.9).max(min_span * 0.50);
        let scale = (w / span_x).min(h / span_y).max(20.0);
        let anchor = fc.map(|c| c.label).unwrap_or(((rect.0 + rect.2) / 2.0, (rect.1 + rect.3) / 2.0));
        let shift_x = if rtl { w * 0.16 } else { -w * 0.16 };
        (anchor.0 + shift_x / scale, anchor.1 + (h * 0.02) / scale, scale)
    }
}

impl<Message> canvas::Program<Message> for WorldMapView {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        frame.fill_rectangle(Point::ORIGIN, Size::new(w, h), self.sx.map_sea);

        let map = WorldMapData::global();
        if map.list.is_empty() {
            // Subtle lat/lon grid fallback
            let faint = with_alpha(self.sx.map_border, 0.35);
            for i in 1..5 {
                let y = h * i as f32 / 5.0;
                frame.stroke(&Path::line(Point::new(0.0, y), Point::new(w, y)), Stroke::default().with_color(faint).with_width(1.0));
            }
            return vec![frame.into_geometry()];
        }

        let (cx, cy, s) = if self.cam_scale > 1.0 {
            (self.cam_cx, self.cam_cy, self.cam_scale)
        } else {
            Self::target_camera(&self.focus, w, h, self.rtl)
        };
        let ox = w / 2.0 - cx * s;
        let oy = h / 2.0 - cy * s;
        let vis_l = -ox / s;
        let vis_t = -oy / s;
        let vis_r = (w - ox) / s;
        let vis_b = (h - oy) / s;

        let border_stroke = Stroke::default()
            .with_color(self.sx.map_border)
            .with_width(1.2)
            .with_line_join(LineJoin::Round);

        let focus_up = self.focus.to_ascii_uppercase();
        let highlight = if self.connected {
            lerp_color(self.sx.map_land, self.sx.accent, if self.sx.light { 0.45 } else { 0.58 })
        } else {
            lerp_color(self.sx.map_land, self.sx.bad, if self.sx.light { 0.25 } else { 0.38 })
        };

        let draw_country = |frame: &mut Frame, c: &MapCountry, color: iced::Color| {
            let path = Path::new(|b| {
                for ring in &c.rings {
                    if let Some(&(x0, y0)) = ring.first() {
                        b.move_to(Point::new(x0 * s + ox, y0 * s + oy));
                        for &(px, py) in &ring[1..] {
                            b.line_to(Point::new(px * s + ox, py * s + oy));
                        }
                        b.close();
                    }
                }
            });
            frame.fill(&path, color);
            frame.stroke(&path, border_stroke);
        };

        for c in &map.list {
            if c.bounds.2 < vis_l || c.bounds.0 > vis_r || c.bounds.3 < vis_t || c.bounds.1 > vis_b {
                continue;
            }
            if c.iso == focus_up {
                continue;
            }
            draw_country(&mut frame, c, self.sx.map_land);
        }
        if let Some(fc) = map.countries.get(&focus_up) {
            draw_country(&mut frame, fc, highlight);
            let sv = Point::new(fc.label.0 * s + ox, fc.label.1 * s + oy);

            if self.connected {
                let home_up = self.home.to_ascii_uppercase();
                if let Some(hc) = map.countries.get(&home_up).filter(|c| c.iso != fc.iso) {
                    let mv = Point::new(hc.label.0 * s + ox, hc.label.1 * s + oy);
                    let mid = Point::new(
                        (sv.x + mv.x) / 2.0,
                        sv.y.min(mv.y) - (sv.x - mv.x).abs() * 0.25 - 18.0,
                    );
                    let arc = Path::new(|b| {
                        b.move_to(mv);
                        b.quadratic_curve_to(mid, sv);
                    });
                    frame.stroke(
                        &arc,
                        Stroke {
                            width: 2.3,
                            line_cap: LineCap::Round,
                            line_dash: LineDash { segments: &[7.0, 6.0], offset: 0 },
                            ..Stroke::default().with_color(with_alpha(self.sx.accent, 0.80))
                        },
                    );
                    frame.fill(&Path::circle(mv, 4.5), self.sx.accent);
                }

                // Pulsing halo ring
                let p = self.pulse_phase.fract();
                let r = 13.0;
                frame.fill(&Path::circle(sv, r * (1.0 + 1.3 * p)), with_alpha(self.sx.accent, 0.28 * (1.0 - p)));
                frame.fill(&Path::circle(sv, r * 0.62), with_alpha(self.sx.accent, 0.45));
                frame.fill(&Path::circle(sv, r * 0.36), self.sx.accent);
            } else {
                // Unprotected marker
                let p = self.pulse_phase.fract();
                frame.fill(&Path::circle(sv, 11.0 * (0.8 + 0.7 * p)), with_alpha(self.sx.bad, 0.20 * (1.0 - p)));
                frame.fill(&Path::circle(sv, 4.8), self.sx.bad);
            }
        }
        let _ = PI;
        vec![frame.into_geometry()]
    }
}
