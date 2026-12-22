use crate::theme::{lerp_color, with_alpha, SxColors, CLASSIC_VIOLET, VAZIR_SEMIBOLD};
use blackdey_core::settings::{AnimLevel, ButtonStyle, HeroStyle, UiDesign};
use blackdey_core::state::{ConnectionState, SpeedResult};
use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke, Text as CanvasText};
use iced::{Color, Font, Point, Rectangle, Renderer, Size, Theme};
use std::f32::consts::PI;

// Cubic bezier easing helper (exact curves from ShellMotion.kt / BlackdeyIntro.kt)
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 { return 0.0; }
    if t >= 1.0 { return 1.0; }
    let (mut lo, mut hi, mut u) = (0.0f32, 1.0f32, t);
    for _ in 0..12 {
        u = (lo + hi) * 0.5;
        let mu = 1.0 - u;
        let bx = 3.0 * mu * mu * u * x1 + 3.0 * mu * u * u * x2 + u * u * u;
        if bx < t { lo = u; } else { hi = u; }
    }
    let mu = 1.0 - u;
    3.0 * mu * mu * u * y1 + 3.0 * mu * u * u * y2 + u * u * u
}

fn seg(t: f32, start: f32, dur: f32, ease: impl Fn(f32) -> f32) -> f32 {
    ease(((t - start) / dur).clamp(0.0, 1.0))
}
fn ease_emph(t: f32) -> f32 { cubic_bezier(0.22, 1.0, 0.36, 1.0, t) }
fn ease_decel(t: f32) -> f32 { cubic_bezier(0.20, 0.0, 0.0, 1.0, t) }
fn ease_fast_slow(t: f32) -> f32 { cubic_bezier(0.4, 0.0, 0.2, 1.0, t) }
fn ease_linear_slow(t: f32) -> f32 { cubic_bezier(0.0, 0.0, 0.2, 1.0, t) }
fn ease_fast_linear(t: f32) -> f32 { cubic_bezier(0.4, 0.0, 1.0, 1.0, t) }
fn ease_settle(t: f32) -> f32 { cubic_bezier(0.16, 1.0, 0.3, 1.0, t) }
fn lerpf(a: f32, b: f32, u: f32) -> f32 { a + (b - a) * u }

// ============================================================================
// 1. BlackdeyIntro Canvas (exact timeline from BlackdeyIntro.kt)
// ============================================================================
pub struct IntroCanvas {
    pub t_ms: f32,
    pub total_ms: f32,
    pub reduced: bool,
    pub mark: Option<iced::widget::image::Handle>,
}

impl<Message> canvas::Program<Message> for IntroCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let ref_s = w.min(h).min(560.0);
        let cx = w / 2.0;
        let cy = h * 0.43;
        let ring_r = ref_s * 0.33;
        let ring_c = Point::new(cx, cy + ref_s * 0.015);

        let intro_ms = 1400.0;
        let design_intro = 949.0;
        let t = self.t_ms.clamp(0.0, self.total_ms);

        let (globe_a, globe_s, globe_p, ring_sweep, ring_a, mark_s, mark_lift, mark_a, glow_a, word_a, word_lift, exit) = if self.reduced {
            let fi = (t / 150.0).clamp(0.0, 1.0);
            let fo = ((t - (self.total_ms - 250.0)) / 250.0).clamp(0.0, 1.0);
            (0.33, 1.0, 1.4, 360.0, 0.55, 1.0, 0.0, 1.0, 0.32, 1.0, 0.0, 1.0 - fi * (1.0 - fo))
        } else {
            let tb = t.min(intro_ms) * design_intro / intro_ms;
            let hold = t >= intro_ms;
            let hold_s = (t - intro_ms) / 1000.0;
            let gw = seg(tb, 0.0, 500.0, ease_linear_slow) * (1.0 - 0.4 * seg(tb, 600.0, 400.0, ease_fast_slow));
            let breathe = if hold { 0.12 * (hold_s * 2.0 * PI / 1.6).sin() } else { 0.0 };
            let pulse = if hold { 0.10 * (0.5 - 0.5 * (hold_s * 2.0 * PI / 1.6).cos()) } else { 0.0 };
            let u = seg(tb, 180.0, 620.0, ease_emph);
            let ua = seg(tb, 180.0, 380.0, ease_linear_slow);
            let wm = seg(tb, 520.0, 400.0, ease_linear_slow);
            (
                gw * 0.55,
                lerpf(0.94, 1.0, seg(tb, 0.0, 800.0, ease_decel)),
                0.6 + (t / 1000.0) * 0.45,
                seg(tb, 60.0, 640.0, ease_fast_slow) * 360.0,
                (1.0 - 0.45 * seg(tb, 720.0, 250.0, ease_fast_slow) + breathe).clamp(0.0, 1.0),
                lerpf(1.14, 1.0, u),
                lerpf(-28.0, 0.0, u),
                ua,
                (0.35 * ua * (1.0 - 0.3 * seg(tb, 700.0, 300.0, ease_fast_slow)) + pulse).min(1.0),
                wm,
                lerpf(20.0, 0.0, wm),
                seg(t, self.total_ms - 380.0, 380.0, ease_fast_linear),
            )
        };

        let screen = (1.0 - exit).clamp(0.0, 1.0);
        if screen <= 0.002 {
            return vec![frame.into_geometry()];
        }

        // Background + soft radial lift
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), with_alpha(Color::from_rgb8(0x0B, 0x0F, 0x14), screen));
        for i in (1..=6).rev() {
            let f = i as f32 / 6.0;
            frame.fill(&Path::circle(Point::new(cx, cy), w.max(h) * 0.48 * f), with_alpha(Color::from_rgb8(0x14, 0x1A, 0x22), 0.16 * screen));
        }

        // Globe meridians & parallels
        if globe_a > 0.005 {
            let r = ring_r * globe_s;
            let ga = globe_a * screen;
            let line_w = (ref_s * 0.0022).max(1.0);
            let mer_col = with_alpha(Color::from_rgb8(0xAA, 0xBE, 0xD7), ga * 0.24);
            for k in 0..4 {
                let rx = (globe_p + k as f32 * PI / 4.0).cos().abs() * r;
                if rx > 2.0 {
                    let ellipse = Path::new(|b| {
                        for step in 0..=48 {
                            let a = step as f32 * 2.0 * PI / 48.0;
                            let p = Point::new(ring_c.x + a.cos() * rx, ring_c.y + a.sin() * r);
                            if step == 0 { b.move_to(p); } else { b.line_to(p); }
                        }
                        b.close();
                    });
                    frame.stroke(&ellipse, Stroke::default().with_color(mer_col).with_width(line_w));
                }
            }
            let par_col = with_alpha(Color::from_rgb8(0xAA, 0xBE, 0xD7), ga * 0.20);
            for lat in [-0.5f32, 0.0, 0.5] {
                let yy = ring_c.y + lat * r;
                let hw = (1.0 - lat * lat).sqrt() * r;
                let hh = hw * 0.12;
                let ellipse = Path::new(|b| {
                    for step in 0..=40 {
                        let a = step as f32 * 2.0 * PI / 40.0;
                        let p = Point::new(ring_c.x + a.cos() * hw, yy + a.sin() * hh);
                        if step == 0 { b.move_to(p); } else { b.line_to(p); }
                    }
                    b.close();
                });
                frame.stroke(&ellipse, Stroke::default().with_color(par_col).with_width(line_w));
            }
            frame.stroke(&Path::circle(ring_c, r), Stroke::default().with_color(with_alpha(Color::from_rgb8(0xAA, 0xBE, 0xD7), ga * 0.34)).with_width(line_w));
        }

        // Crimson shield ring sweep (clockwise from 12 o'clock)
        if ring_sweep > 1.0 {
            let steps = ((ring_sweep / 4.0) as usize).max(4);
            let stroke_w = (ref_s * 0.009).max(3.5);
            for i in 0..steps {
                let f0 = i as f32 / steps as f32;
                let f1 = (i + 1) as f32 / steps as f32;
                let a0 = -PI / 2.0 + (ring_sweep * f0).to_radians();
                let a1 = -PI / 2.0 + (ring_sweep * f1).to_radians();
                let col = lerp_color(
                    with_alpha(Color::from_rgb8(0x9E, 0x1B, 0x26), 0.18),
                    Color::from_rgb8(0xF0, 0x5A, 0x64),
                    f1,
                );
                let seg_path = Path::line(
                    Point::new(ring_c.x + a0.cos() * ring_r, ring_c.y + a0.sin() * ring_r),
                    Point::new(ring_c.x + a1.cos() * ring_r, ring_c.y + a1.sin() * ring_r),
                );
                frame.stroke(
                    &seg_path,
                    Stroke::default()
                        .with_color(with_alpha(col, col.a * ring_a * screen))
                        .with_width(stroke_w)
                        .with_line_cap(LineCap::Round),
                );
            }
        }

        // Crimson halo glow behind tulip mark
        if glow_a > 0.005 {
            let gr = ref_s * 0.32 * mark_s * 1.05;
            for i in (1..=7).rev() {
                let frac = i as f32 / 7.0;
                let a = (1.0 - frac * 0.85) * 0.16 * glow_a * screen;
                frame.fill(&Path::circle(Point::new(cx, cy), gr * frac), with_alpha(Color::from_rgb8(0xD9, 0x2B, 0x3A), a));
            }
        }

        // Tulip mark image drawn directly onto the native GPU Canvas!
        if mark_a > 0.005 {
            if let Some(ref handle) = self.mark {
                let side = ref_s * 0.56 * mark_s;
                let my = cy + mark_lift;
                let rect = Rectangle::new(Point::new(cx - side / 2.0, my - side / 2.0), Size::new(side, side));
                frame.draw_image(
                    rect,
                    canvas::Image::new(handle.clone()).opacity(mark_a * screen),
                );
            }
        }

        // Wordmark (drawn by native iced overlay widget on top of IntroCanvas for guaranteed crisp HarfBuzz shaping)
        let _ = (word_a, word_lift);

        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 2. HeroArcsCanvas (Design 1) & ClassicDomeCanvas (Design 2)
// ============================================================================
pub struct HeroCanvas {
    pub sx: SxColors,
    pub state: ConnectionState,
    pub hero: HeroStyle,
    pub anim_time: f32,
    pub anim_level: AnimLevel,
    pub custom_hero: Option<iced::widget::image::Handle>,
}

impl<Message> canvas::Program<Message> for HeroCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        if self.sx.design == UiDesign::Classic {
            let tint = match self.state {
                ConnectionState::Connected => self.sx.good,
                ConnectionState::Connecting | ConnectionState::Disconnecting => self.sx.warn,
                ConnectionState::Error => self.sx.bad,
                ConnectionState::Disconnected => if self.sx.light { Color::BLACK } else { self.sx.text },
            };
            let idle = self.state == ConnectionState::Disconnected;
            let alphas = match (self.sx.light, idle) {
                (true, true) => [0.0, 0.035, 0.075, 0.12],
                (true, false) => [0.10, 0.20, 0.32, 0.46],
                (false, true) => [0.035, 0.07, 0.11, 0.155],
                (false, false) => [0.07, 0.13, 0.20, 0.28],
            };
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), lerp_color(self.sx.bg, tint, alphas[0]));
            if let (HeroStyle::Image, Some(ref img)) = (self.hero, &self.custom_hero) {
                frame.draw_image(Rectangle::new(Point::ORIGIN, bounds.size()), canvas::Image::new(img.clone()));
                frame.fill_rectangle(Point::ORIGIN, bounds.size(), with_alpha(lerp_color(self.sx.bg, tint, alphas[3]), 0.25));
            } else {
                let c = Point::new(w / 2.0, h);
                frame.fill(&Path::circle(c, w * 0.48), lerp_color(self.sx.bg, tint, alphas[1]));
                frame.fill(&Path::circle(c, w * 0.35), lerp_color(self.sx.bg, tint, alphas[2]));
                frame.fill(&Path::circle(c, w * 0.23), lerp_color(self.sx.bg, tint, alphas[3]));
            }
            // Soft bottom fade into page bg (smooth GPU linear gradient — zero banding!)
            let grad = iced::widget::canvas::Gradient::Linear(
                iced::widget::canvas::gradient::Linear::new(Point::new(0.0, h * 0.56), Point::new(0.0, h))
                    .add_stop(0.0, with_alpha(self.sx.bg, 0.0))
                    .add_stop(1.0, self.sx.bg),
            );
            frame.fill_rectangle(Point::new(0.0, h * 0.56), Size::new(w, h * 0.44), grad);
        } else {
            let (band, outer, middle, inner) = self.sx.hero_colors(self.state);
            let c = Point::new(w / 2.0, h * 1.12);
            let r1 = (w * 0.56).max(260.0);
            let r2 = (w * 0.40).max(190.0);
            let r3 = (w * 0.27).max(125.0);
            match self.hero {
                HeroStyle::Arcs => {
                    frame.fill_rectangle(Point::ORIGIN, bounds.size(), band);
                    frame.fill(&Path::circle(c, r1), outer);
                    frame.fill(&Path::circle(c, r2), middle);
                    frame.fill(&Path::circle(c, r3), inner);
                }
                HeroStyle::Solid => {
                    frame.fill_rectangle(Point::ORIGIN, bounds.size(), middle);
                }
                HeroStyle::Minimal => {
                    frame.fill_rectangle(Point::ORIGIN, bounds.size(), band);
                    for r in [r1, r2, r3] {
                        frame.stroke(&Path::circle(c, r), Stroke::default().with_color(inner).with_width(2.0));
                    }
                }
                HeroStyle::Image => {
                    if let Some(ref img) = self.custom_hero {
                        frame.draw_image(Rectangle::new(Point::ORIGIN, bounds.size()), canvas::Image::new(img.clone()));
                        if self.state == ConnectionState::Error {
                            frame.fill_rectangle(Point::ORIGIN, bounds.size(), with_alpha(Color::from_rgb8(0xE5, 0x39, 0x35), 0.28));
                        }
                        let grad = iced::widget::canvas::Gradient::Linear(
                            iced::widget::canvas::gradient::Linear::new(Point::new(0.0, h * 0.52), Point::new(0.0, h))
                                .add_stop(0.0, with_alpha(self.sx.bg, 0.0))
                                .add_stop(1.0, self.sx.bg),
                        );
                        frame.fill_rectangle(Point::new(0.0, h * 0.52), Size::new(w, h * 0.48), grad);
                    } else {
                        frame.fill_rectangle(Point::ORIGIN, bounds.size(), band);
                    }
                }
            }
            // Connecting soft ripple ring
            if self.state == ConnectionState::Connecting && self.anim_level == AnimLevel::Full {
                let p = (self.anim_time / 1.8).fract();
                let rc = if self.sx.light { Color::WHITE } else { self.sx.accent };
                let rr = r3 + (r1 - r3) * p;
                frame.stroke(
                    &Path::circle(c, rr),
                    Stroke::default()
                        .with_color(with_alpha(rc, 0.28 * (1.0 - p)))
                        .with_width(10.0 * (1.0 - p) + 1.0),
                );
            }
        }
        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 3. PowerButtonCanvas (exact PowerMotion.kt aura/breath/wave/shake/sweep)
// ============================================================================
pub struct PowerButtonCanvas {
    pub sx: SxColors,
    pub state: ConnectionState,
    pub anim_time: f32,
    pub anim_level: AnimLevel,
    pub wave_progress: Option<f32>,
    pub shake_progress: Option<f32>,
    pub settle_progress: Option<f32>,
    pub rtl: bool,
    pub hovered: bool,
}

impl<Message> canvas::Program<Message> for PowerButtonCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let cx = bounds.width / 2.0;
        let cy = bounds.height / 2.0;
        let full = self.anim_level == AnimLevel::Full;
        let busy = matches!(self.state, ConnectionState::Connecting | ConnectionState::Disconnecting);
        let connected = self.state == ConnectionState::Connected;

        let breath = if busy && full {
            0.5 - 0.5 * (self.anim_time * 2.0 * PI / 1.6).cos()
        } else {
            0.0
        };
        let idle = if self.state == ConnectionState::Disconnected && full {
            0.5 - 0.5 * (self.anim_time * 2.0 * PI / 4.2).cos()
        } else {
            0.0
        };
        let settle = match self.settle_progress {
            Some(p) if self.anim_level != AnimLevel::Off => {
                let s = ease_settle(p);
                0.94 + 0.06 * s + (p * PI).sin() * 0.025 * (1.0 - p)
            }
            _ => 1.0,
        };
        let shake_x = match self.shake_progress {
            Some(p) if p > 0.0 && p < 1.0 && self.anim_level != AnimLevel::Off => {
                let sw = (p * 6.0 * PI).sin() * (1.0 - p) * 6.5;
                if self.rtl { -sw } else { sw }
            }
            _ => 0.0,
        };

        let base_r = (bounds.width.min(bounds.height) * 0.34).max(40.0);
        let disc_scale = settle * (1.0 - 0.03 * breath) * (1.0 + 0.015 * idle) * if self.hovered { 1.03 } else { 1.0 };
        let r = base_r * disc_scale;
        let c = Point::new(cx + shake_x, cy);

        let state_color = match self.state {
            ConnectionState::Connected => if self.sx.design == UiDesign::Classic { self.sx.good } else { self.sx.accent },
            ConnectionState::Connecting | ConnectionState::Disconnecting => self.sx.warn,
            ConnectionState::Error => self.sx.bad,
            ConnectionState::Disconnected => {
                if self.sx.design == UiDesign::Classic {
                    self.sx.accent
                } else if self.sx.light {
                    Color::from_rgb8(0x9A, 0xA1, 0x9F)
                } else {
                    Color::from_rgb8(0xC3, 0xCC, 0xCF)
                }
            }
        };
        let aura_color = if self.state == ConnectionState::Error { self.sx.bad } else { self.sx.accent };
        let glow_lvl = match self.state {
            ConnectionState::Connected => 0.55,
            ConnectionState::Connecting => 0.45,
            ConnectionState::Error => 0.30,
            _ => 0.0,
        };
        let glow_a = glow_lvl * (0.7 + 0.3 * breath) + 0.16 * idle;

        // Soft layered aura glow
        if glow_a > 0.01 {
            let gr = r * 1.55 * (1.0 + 0.10 * breath);
            for i in (1..=6).rev() {
                let frac = i as f32 / 6.0;
                frame.fill(
                    &Path::circle(c, gr * frac),
                    with_alpha(aura_color, (1.0 - frac * 0.8) * 0.10 * glow_a),
                );
            }
        }

        // Connected wave ring
        if let Some(w) = self.wave_progress {
            if w > 0.0 && w < 1.0 && full {
                let ew = ease_settle(w);
                frame.stroke(
                    &Path::circle(c, base_r * (1.0 + 0.42 * ew)),
                    Stroke::default()
                        .with_color(with_alpha(aura_color, 0.55 * (1.0 - ew)))
                        .with_width(3.0 * (1.0 - ew) + 1.0),
                );
            }
        }

        // Busy spinning ring (Design 1 breathing arc, Design 2 ClassicSweep gradient)
        if busy {
            let ring_r = base_r + 9.0;
            let spin = if self.anim_level == AnimLevel::Off {
                0.0
            } else {
                self.anim_time * if self.sx.design == UiDesign::Classic { 5.4 } else { 3.5 }
            };
            let arc_col = if self.state == ConnectionState::Disconnecting { self.sx.warn } else { self.sx.accent };
            frame.stroke(&Path::circle(c, ring_r), Stroke::default().with_color(with_alpha(arc_col, 0.18)).with_width(3.5));
            let sweep = if self.sx.design == UiDesign::Classic {
                300.0f32.to_radians()
            } else {
                let b = 0.5 - 0.5 * (self.anim_time * 2.0 * PI / 1.4).cos();
                (55.0 + 195.0 * b).to_radians()
            };
            let steps = 40usize;
            for i in 0..steps {
                let f0 = i as f32 / steps as f32;
                let f1 = (i + 1) as f32 / steps as f32;
                let a0 = spin - PI / 2.0 + sweep * f0;
                let a1 = spin - PI / 2.0 + sweep * f1;
                let alpha = if self.sx.design == UiDesign::Classic { f1 } else { 1.0 };
                frame.stroke(
                    &Path::line(
                        Point::new(c.x + a0.cos() * ring_r, c.y + a0.sin() * ring_r),
                        Point::new(c.x + a1.cos() * ring_r, c.y + a1.sin() * ring_r),
                    ),
                    Stroke::default().with_color(with_alpha(arc_col, alpha)).with_width(3.5).with_line_cap(LineCap::Round),
                );
            }
        }

        // Disc shadow + face
        let style = self.sx.button;
        let soft_face = if self.sx.light { Color::WHITE } else if self.sx.design == UiDesign::Classic { lerp_color(self.sx.bg, Color::WHITE, 0.08) } else { Color::from_rgb8(0x24, 0x41, 0x4C) };
        if matches!(style, ButtonStyle::Soft | ButtonStyle::Filled) {
            frame.fill(&Path::circle(Point::new(c.x, c.y + 4.0), r + 1.5), Color::from_rgba(0.0, 0.0, 0.0, if self.sx.light { 0.14 } else { 0.34 }));
        }
        match style {
            ButtonStyle::Soft => {
                frame.fill(&Path::circle(c, r), soft_face);
                if connected && self.sx.design == UiDesign::Classic {
                    frame.stroke(&Path::circle(c, r - 6.0), Stroke::default().with_color(with_alpha(state_color, 0.6)).with_width(2.0));
                }
            }
            ButtonStyle::Filled => {
                let face = if connected || self.sx.design == UiDesign::Classic { state_color } else { soft_face };
                frame.fill(&Path::circle(c, r), face);
            }
            ButtonStyle::Ring => {
                frame.fill(&Path::circle(c, r), self.sx.bg);
                frame.stroke(&Path::circle(c, r - 1.5), Stroke::default().with_color(state_color).with_width(3.5));
            }
            ButtonStyle::Plain => {
                frame.fill(&Path::circle(c, r), if self.sx.design == UiDesign::Classic { Color::TRANSPARENT } else { soft_face });
                frame.stroke(&Path::circle(c, r - 1.0), Stroke::default().with_color(with_alpha(state_color, 0.55)).with_width(2.0));
            }
        }

        // Power glyph drawn natively with crisp rounded caps
        let glyph = if style == ButtonStyle::Filled && (connected || self.sx.design == UiDesign::Classic) {
            self.sx.on_accent
        } else {
            state_color
        };
        let gr = r * 0.36;
        let arc_path = Path::new(|b| {
            let start = (-52.0f32).to_radians();
            let end = (232.0f32).to_radians();
            let n = 36;
            for i in 0..=n {
                let a = lerpf(start, end, i as f32 / n as f32);
                let p = Point::new(c.x + a.cos() * gr, c.y + a.sin() * gr + 2.0);
                if i == 0 { b.move_to(p); } else { b.line_to(p); }
            }
        });
        let stroke = Stroke::default().with_color(glyph).with_width(5.2).with_line_cap(LineCap::Round);
        frame.stroke(&arc_path, stroke);
        frame.stroke(&Path::line(Point::new(c.x, c.y - gr * 1.15), Point::new(c.x, c.y - gr * 0.1)), stroke);

        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 4. SpeedGaugeCanvas (exact log scale 0..1000 Mbps)
// ============================================================================
pub fn gauge_fraction(mbps: f64) -> f32 {
    if mbps <= 0.0 { return 0.0; }
    ((1.0 + mbps.min(1000.0)).log10() / 1001.0f64.log10()) as f32
}

pub struct SpeedGaugeCanvas {
    pub sx: SxColors,
    pub mbps: f64,
    pub phase: String,
}

impl<Message> canvas::Program<Message> for SpeedGaugeCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let cx = bounds.width / 2.0;
        let cy = bounds.height * 0.72;
        let r = (bounds.width * 0.36).min(bounds.height * 0.62).max(70.0);
        let stroke_w = 16.0;
        let frac = gauge_fraction(self.mbps);
        let color = if self.phase == "UPLOAD" { Color::from_rgb8(0x6A, 0xA8, 0xFF) } else { self.sx.accent };

        // Track
        let track_path = Path::new(|b| {
            for i in 0..=60 {
                let a = PI + PI * i as f32 / 60.0;
                let p = Point::new(cx + a.cos() * r, cy + a.sin() * r);
                if i == 0 { b.move_to(p); } else { b.line_to(p); }
            }
        });
        frame.stroke(&track_path, Stroke::default().with_color(self.sx.surface_high).with_width(stroke_w).with_line_cap(LineCap::Round));

        // Active arc
        if frac > 0.002 {
            let steps = ((frac * 60.0) as usize).max(2);
            for i in 0..steps {
                let f0 = i as f32 / steps as f32;
                let f1 = (i + 1) as f32 / steps as f32;
                let a0 = PI + PI * frac * f0;
                let a1 = PI + PI * frac * f1;
                frame.stroke(
                    &Path::line(
                        Point::new(cx + a0.cos() * r, cy + a0.sin() * r),
                        Point::new(cx + a1.cos() * r, cy + a1.sin() * r),
                    ),
                    Stroke::default().with_color(with_alpha(color, 0.55 + 0.45 * f1)).with_width(stroke_w).with_line_cap(LineCap::Round),
                );
            }
        }
        let end_a = PI + PI * frac;
        frame.fill(&Path::circle(Point::new(cx + end_a.cos() * r, cy + end_a.sin() * r), stroke_w * 0.52), color);

        // Ticks
        for i in 0..=60 {
            let a = PI + PI * i as f32 / 60.0;
            let r1 = r - stroke_w * 1.1;
            let r2 = r1 - if i % 5 == 0 { 10.0 } else { 5.0 };
            frame.stroke(
                &Path::line(
                    Point::new(cx + a.cos() * r1, cy + a.sin() * r1),
                    Point::new(cx + a.cos() * r2, cy + a.sin() * r2),
                ),
                Stroke::default().with_color(with_alpha(self.sx.text_faint, if i % 5 == 0 { 0.72 } else { 0.35 })).with_width(1.5),
            );
        }

        // Tick labels
        for t in [0, 1, 5, 10, 50, 100, 250, 500, 1000] {
            let a = PI + PI * gauge_fraction(t as f64);
            let lr = r - 40.0;
            frame.fill_text(CanvasText {
                content: t.to_string(),
                position: Point::new(cx + a.cos() * lr, cy + a.sin() * lr),
                color: self.sx.text_dim,
                size: 10.5.into(),
                max_width: 60.0,
                align_x: iced::widget::text::Alignment::Center,
                align_y: iced::alignment::Vertical::Center,
                ..CanvasText::default()
            });
        }

        // Center readout
        frame.fill_text(CanvasText {
            content: if self.mbps > 0.0 { format!("{:.1}", self.mbps) } else { "—".into() },
            position: Point::new(cx, cy - 22.0),
            color: self.sx.text,
            size: 32.0.into(),
            max_width: bounds.width,
            font: Font { weight: iced::font::Weight::Bold, ..Font::DEFAULT },
            align_x: iced::widget::text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            ..CanvasText::default()
        });
        frame.fill_text(CanvasText {
            content: "Mbps".into(),
            position: Point::new(cx, cy + 8.0),
            color: self.sx.text_dim,
            size: 12.0.into(),
            max_width: bounds.width,
            align_x: iced::widget::text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            ..CanvasText::default()
        });

        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 5. SpeedHistoryChartCanvas
// ============================================================================
pub struct SpeedHistoryChartCanvas {
    pub sx: SxColors,
    pub points: Vec<SpeedResult>,
}

impl<Message> canvas::Program<Message> for SpeedHistoryChartCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if self.points.is_empty() {
            return vec![frame.into_geometry()];
        }
        let w = bounds.width;
        let h = bounds.height;
        for g in 1..=3 {
            let y = h * g as f32 / 4.0;
            frame.stroke(&Path::line(Point::new(0.0, y), Point::new(w, y)), Stroke::default().with_color(self.sx.stroke).with_width(1.0));
        }
        let max_v = self.points.iter().fold(1.0f64, |acc, p| acc.max(p.down_mbps).max(p.up_mbps));
        let n = self.points.len();
        let draw_series = |frame: &mut Frame, vals: Vec<f64>, col: Color| {
            let pts: Vec<Point> = vals
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let x = if n == 1 { w / 2.0 } else { 10.0 + (i as f32 / (n - 1) as f32) * (w - 20.0) };
                    let y = h - 10.0 - (*v / max_v) as f32 * (h - 24.0);
                    Point::new(x, y)
                })
                .collect();
            if pts.len() >= 2 {
                let p = Path::new(|b| {
                    b.move_to(pts[0]);
                    for pt in &pts[1..] { b.line_to(*pt); }
                });
                frame.stroke(&p, Stroke::default().with_color(col).with_width(2.6).with_line_cap(LineCap::Round));
            }
            if let Some(last) = pts.last() {
                frame.fill(&Path::circle(*last, 4.0), col);
            }
        };
        draw_series(&mut frame, self.points.iter().map(|p| p.down_mbps).collect(), self.sx.accent);
        draw_series(&mut frame, self.points.iter().map(|p| p.up_mbps).collect(), Color::from_rgb8(0x6A, 0xA8, 0xFF));
        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 6. WeekBarsCanvas (7-day protected time & usage bars)
// ============================================================================
pub struct WeekBarsCanvas {
    pub sx: SxColors,
    pub values: Vec<f32>,
}

impl<Message> canvas::Program<Message> for WeekBarsCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let n = self.values.len().max(1);
        let gap = 3.0;
        let bw = ((bounds.width - gap * (n - 1) as f32) / n as f32).max(2.0);
        for (i, &v) in self.values.iter().enumerate() {
            let h = if v <= 0.0 {
                bounds.height
            } else {
                (v.clamp(0.0, 1.0) * bounds.height).max(6.0)
            };
            let p = Path::rounded_rectangle(
                Point::new(i as f32 * (bw + gap), bounds.height - h),
                Size::new(bw, h),
                2.0.into(),
            );
            frame.fill(&p, if v > 0.0 { self.sx.accent } else { self.sx.stroke });
        }
        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 7. DesignThumbCanvas (Personalize live mini mockups of Design 1 & Design 2)
// ============================================================================
pub struct DesignThumbCanvas {
    pub sx: SxColors,
    pub design: UiDesign,
}

impl<Message> canvas::Program<Message> for DesignThumbCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let by = h * 0.30;
        if self.design == UiDesign::Blackdey {
            let bg = if self.sx.light { Color::from_rgb8(0xF4, 0xF3, 0xEE) } else { Color::from_rgb8(0x14, 0x23, 0x2B) };
            let card = if self.sx.light { Color::WHITE } else { Color::from_rgb8(0x1C, 0x2F, 0x38) };
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), bg);
            frame.fill_rectangle(Point::ORIGIN, Size::new(w, by), if self.sx.light { Color::from_rgb8(0xD9, 0xE8, 0x5A) } else { Color::from_rgb8(0x23, 0x50, 0x3F) });
            let c = Point::new(w / 2.0, by * 1.1);
            frame.fill(&Path::circle(c, w * 0.56), if self.sx.light { Color::from_rgb8(0xC7, 0xDC, 0x3E) } else { Color::from_rgb8(0x2A, 0x65, 0x50) });
            frame.fill(&Path::circle(c, w * 0.36), if self.sx.light { Color::from_rgb8(0xB4, 0xD1, 0x32) } else { Color::from_rgb8(0x32, 0x7B, 0x60) });
            frame.fill_rectangle(Point::new(0.0, by), Size::new(w, h - by), bg);
            frame.fill(&Path::circle(Point::new(w / 2.0, by), w * 0.16), card);
            frame.stroke(&Path::circle(Point::new(w / 2.0, by), w * 0.065), Stroke::default().with_color(self.sx.accent).with_width(1.6));
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.1, h * 0.48), Size::new(w * 0.8, h * 0.10), 4.0.into()), card);
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.1, h * 0.62), Size::new(w * 0.8, h * 0.14), 4.0.into()), card);
            frame.fill_rectangle(Point::new(0.0, h * 0.88), Size::new(w, h * 0.12), card);
        } else {
            let bg = if self.sx.light { Color::from_rgb8(0xF5, 0xF5, 0xF2) } else { Color::from_rgb8(0x0B, 0x12, 0x20) };
            let card = if self.sx.light { Color::WHITE } else { Color::from_rgb8(0x15, 0x1E, 0x2C) };
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), bg);
            let c = Point::new(w / 2.0, by * 1.25);
            frame.fill(&Path::circle(c, w * 0.72), if self.sx.light { Color::from_rgb8(0xE7, 0xE7, 0xE3) } else { Color::from_rgb8(0x16, 0x21, 0x33) });
            frame.fill(&Path::circle(c, w * 0.52), if self.sx.light { Color::from_rgb8(0xDC, 0xDC, 0xD7) } else { Color::from_rgb8(0x1C, 0x29, 0x3D) });
            frame.fill(&Path::circle(c, w * 0.34), if self.sx.light { Color::from_rgb8(0xD0, 0xD0, 0xCB) } else { Color::from_rgb8(0x23, 0x32, 0x49) });
            frame.fill_rectangle(Point::new(0.0, by * 1.25), Size::new(w, h), bg);
            frame.stroke(&Path::circle(Point::new(w / 2.0, by), w * 0.16), Stroke::default().with_color(CLASSIC_VIOLET).with_width(2.0));
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.08, h * 0.50), Size::new(w * 0.84, h * 0.10), 4.0.into()), card);
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.08, h * 0.64), Size::new(w * 0.40, h * 0.12), 4.0.into()), card);
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.52, h * 0.64), Size::new(w * 0.40, h * 0.12), 4.0.into()), card);
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.08, h * 0.84), Size::new(w * 0.84, h * 0.10), 6.0.into()), card);
            frame.fill(&Path::rounded_rectangle(Point::new(w * 0.65, h * 0.855), Size::new(w * 0.22, h * 0.07), 4.0.into()), with_alpha(CLASSIC_VIOLET, 0.4));
        }
        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 8. SxRadioCanvas (smooth dot spring indicator)
// ============================================================================
pub struct SxRadioCanvas {
    pub sx: SxColors,
    pub selected: bool,
}

impl<Message> canvas::Program<Message> for SxRadioCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let c = frame.center();
        let r = bounds.width.min(bounds.height) / 2.0 - 1.5;
        frame.stroke(
            &Path::circle(c, r),
            Stroke::default().with_color(if self.selected { self.sx.accent } else { self.sx.text_faint }).with_width(2.0),
        );
        if self.selected {
            frame.fill(&Path::circle(c, r * 0.52), self.sx.accent);
        }
        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 9. LiveFlowCanvas (Xray/Tor/WARP animated packet hop visualizer)
// ============================================================================
pub struct LiveFlowCanvas {
    pub sx: SxColors,
    pub connected: bool,
    pub anim_time: f32,
    pub hops: Vec<String>,
}

impl<Message> canvas::Program<Message> for LiveFlowCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let cy = h * 0.45;
        let n = self.hops.len().max(2);
        let pad = 42.0;
        let span = (w - pad * 2.0).max(40.0);
        let col = if self.connected { self.sx.accent } else { self.sx.text_faint };

        // Connecting line
        frame.stroke(&Path::line(Point::new(pad, cy), Point::new(w - pad, cy)), Stroke::default().with_color(with_alpha(col, 0.35)).with_width(2.5));

        // Animated packet dots
        if self.connected {
            for k in 0..3 {
                let p = ((self.anim_time * 0.45) + k as f32 / 3.0).fract();
                let x = pad + span * p;
                frame.fill(&Path::circle(Point::new(x, cy), 4.0), self.sx.accent);
            }
        }

        // Hop nodes
        for (i, label) in self.hops.iter().enumerate() {
            let x = pad + span * (i as f32 / (n - 1) as f32);
            frame.fill(&Path::circle(Point::new(x, cy), 10.0), self.sx.surface);
            frame.stroke(&Path::circle(Point::new(x, cy), 10.0), Stroke::default().with_color(col).with_width(2.2));
            frame.fill_text(CanvasText {
                content: label.clone(),
                position: Point::new(x, cy + 20.0),
                color: self.sx.text_dim,
                size: 11.0.into(),
                max_width: 120.0,
                font: VAZIR_SEMIBOLD,
                shaping: iced::widget::text::Shaping::Advanced,
                align_x: iced::widget::text::Alignment::Center,
                align_y: iced::alignment::Vertical::Top,
                ..CanvasText::default()
            });
        }
        vec![frame.into_geometry()]
    }
}

// ============================================================================
// 10. ClassicNavBubbleCanvas (sliding spring pill bubble from ClassicNav.kt)
// ============================================================================
pub struct ClassicNavBubbleCanvas {
    pub sx: SxColors,
    pub pos: f32,
    pub velocity: f32,
    pub count: usize,
    pub rtl: bool,
}

impl<Message> canvas::Program<Message> for ClassicNavBubbleCanvas {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let n = self.count.max(1) as f32;
        let w = bounds.width / n;
        let stretch = 1.0 + 0.22 * (self.velocity.abs() / 8.0).min(1.0);
        let bw = (w - 8.0) * stretch;
        let bh = (bounds.height - 12.0).max(8.0);
        let c = self.pos * w + w / 2.0;
        let cx = if self.rtl { bounds.width - c } else { c };
        let left = (cx - bw / 2.0).clamp(4.0, (bounds.width - bw - 4.0).max(4.0));
        let top = 6.0;
        let br = bh / 2.0;
        let bubble = if self.sx.light {
            with_alpha(Color::from_rgb8(0xE7, 0xE9, 0xEE), 0.92)
        } else {
            with_alpha(Color::WHITE, 0.12)
        };
        let rim = if self.sx.light {
            Color::WHITE
        } else {
            with_alpha(Color::WHITE, 0.28)
        };
        let rr = Path::rounded_rectangle(Point::new(left, top), Size::new(bw, bh), br.into());
        frame.fill(&rr, bubble);
        frame.stroke(&rr, Stroke::default().with_color(rim).with_width(1.0));
        vec![frame.into_geometry()]
    }
}
