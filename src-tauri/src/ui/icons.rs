use crate::gpu::renderer::GpuCore;
use crate::gpu::typography::{FontRole, HAlign, VAlign};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED,
};
use windows_numerics::Vector2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Home,
    Book,
    Search,
    Calendar,
    Pen,
    Clock,
    Settings,
    Fullscreen,
    Play,
    Pause,
    PrevTrack,
    NextTrack,
    SeekBack10,
    SeekFwd10,
    Repeat,
    RepeatOne,
    RepeatOff,
    Radio,
    Leaf,
    Moon,
    Download,
    UnsLogo,
    Volume,
    Mute,
    Heart,
    Close,
    Pin,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    Check,
    Book3d,
    Help,
    Adhkar,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct IconAnim {
    pub hover: f32,
    pub impulse: f32,
    pub active: bool,
    pub time: f32,
}

#[inline]
fn rot(cx: f32, cy: f32, dx: f32, dy: f32, ang: f32) -> (f32, f32) {
    let c = ang.cos();
    let sn = ang.sin();
    (cx + dx * c - dy * sn, cy + dx * sn + dy * c)
}

#[inline]
fn draw_rot_line(
    gpu: &mut GpuCore,
    cx: f32,
    cy: f32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    ang: f32,
    sw: f32,
    col: [f32; 4],
) {
    let (ax, ay) = rot(cx, cy, x0, y0, ang);
    let (bx, by) = rot(cx, cy, x1, y1, ang);
    gpu.draw_line(ax, ay, bx, by, sw, col);
}

pub fn draw_icon(gpu: &mut GpuCore, kind: IconKind, cx: f32, cy: f32, size: f32, col: [f32; 4]) {
    draw_icon_animated(gpu, kind, cx, cy, size, col, IconAnim::default());
}

pub fn draw_icon_animated(
    gpu: &mut GpuCore,
    kind: IconKind,
    cx: f32,
    cy: f32,
    size: f32,
    col: [f32; 4],
    anim: IconAnim,
) {
    let s = size * 0.5;
    let sw = (size * 0.095).max(1.4);
    match kind {
        IconKind::Home => {
            let lift = s * (0.09 * anim.hover + 0.14 * anim.impulse);
            gpu.draw_line(cx, cy - s * 0.82 - lift, cx - s * 0.80, cy - s * 0.12 - lift * 0.5, sw, col);
            gpu.draw_line(cx, cy - s * 0.82 - lift, cx + s * 0.80, cy - s * 0.12 - lift * 0.5, sw, col);
            gpu.draw_line(cx - s * 0.60, cy - s * 0.25, cx - s * 0.60, cy + s * 0.76, sw, col);
            gpu.draw_line(cx + s * 0.60, cy - s * 0.25, cx + s * 0.60, cy + s * 0.76, sw, col);
            gpu.draw_line(cx - s * 0.60, cy + s * 0.76, cx + s * 0.60, cy + s * 0.76, sw, col);
            let door_top = cy + s * 0.22 - lift * 0.45;
            gpu.draw_line(cx - s * 0.22, cy + s * 0.76, cx - s * 0.22, door_top, sw, col);
            gpu.draw_line(cx + s * 0.22, cy + s * 0.76, cx + s * 0.22, door_top, sw, col);
            gpu.draw_line(cx - s * 0.22, door_top, cx + s * 0.22, door_top, sw, col);
        }
        IconKind::Book => {
            let spread = 1.0 + 0.08 * anim.hover + 0.08 * anim.impulse.abs();
            let slide = s * (0.08 * anim.hover + 0.10 * anim.impulse);
            gpu.stroke_rounded(cx - s * 0.68 * spread, cy - s * 0.80, s * 1.36 * spread, s * 1.60, s * 0.18, sw, col);
            gpu.draw_line(cx - s * 0.35 * spread, cy - s * 0.78, cx - s * 0.35 * spread, cy + s * 0.78, sw, col);
            gpu.draw_line(cx - s * 0.08 + slide, cy - s * 0.26, cx + s * 0.38 * spread, cy - s * 0.26, sw, col);
            gpu.draw_line(cx - s * 0.08 + slide * 0.6, cy + s * 0.16, cx + s * 0.38 * spread, cy + s * 0.16, sw, col);
        }
        IconKind::Search => {
            let ang = 0.22 * anim.hover + 0.36 * anim.impulse + if anim.active { (anim.time * 3.0).sin() * 0.08 } else { 0.0 };
            let (lx, ly) = rot(cx, cy, -s * 0.15, -s * 0.15, ang);
            gpu.stroke_circle(lx, ly, s * 0.56 * (1.0 + 0.06 * anim.hover), sw, col);
            draw_rot_line(gpu, cx, cy, s * 0.26, s * 0.26, s * 0.76, s * 0.76, ang, sw * 1.15, col);
        }
        IconKind::Calendar => {
            let pop = s * (0.08 * anim.hover + 0.14 * anim.impulse);
            gpu.stroke_rounded(cx - s * 0.72, cy - s * 0.58 + pop * 0.2, s * 1.44, s * 1.28, s * 0.22, sw, col);
            gpu.draw_line(cx - s * 0.34, cy - s * 0.82 - pop, cx - s * 0.34, cy - s * 0.42 - pop * 0.4, sw, col);
            gpu.draw_line(cx + s * 0.34, cy - s * 0.82 - pop, cx + s * 0.34, cy - s * 0.42 - pop * 0.4, sw, col);
            gpu.draw_line(cx - s * 0.70, cy - s * 0.16, cx + s * 0.70, cy - s * 0.16, sw, col);
            if anim.active || anim.hover > 0.06 {
                let pr = s * (0.14 + 0.05 * (anim.time * 4.0).sin().max(0.0));
                let mut dot_c = col;
                dot_c[3] *= anim.hover.max(if anim.active { 0.85 } else { 0.0 });
                gpu.fill_circle(cx, cy + s * 0.26, pr, dot_c);
            }
        }
        IconKind::Pen => {
            let ang = -0.20 * anim.hover - 0.32 * anim.impulse;
            draw_rot_line(gpu, cx, cy, -s * 0.58, s * 0.58, s * 0.56, -s * 0.56, ang, sw * 1.1, col);
            draw_rot_line(gpu, cx, cy, s * 0.24, -s * 0.62, s * 0.62, -s * 0.24, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.72, s * 0.74, -s * 0.58, s * 0.30, ang, sw, col);
            let ink_ext = s * (0.26 + 0.30 * anim.hover.max(if anim.active { 0.7 } else { 0.0 }));
            gpu.draw_line(cx - s * 0.72, cy + s * 0.74, cx - s * 0.72 + ink_ext, cy + s * 0.74, sw, col);
        }
        IconKind::Clock => {
            gpu.stroke_circle(cx, cy, s * 0.76, sw, col);
            let ang_m = anim.hover * 1.35 + anim.impulse * std::f32::consts::PI + if anim.active { anim.time * 0.65 } else { 0.0 };
            let ang_h = ang_m * 0.25;
            draw_rot_line(gpu, cx, cy, 0.0, 0.0, 0.0, -s * 0.44, ang_m, sw, col);
            draw_rot_line(gpu, cx, cy, 0.0, 0.0, s * 0.36, s * 0.16, ang_h, sw, col);
        }
        IconKind::Settings => {
            let ang = anim.hover * 0.65 + anim.impulse * 1.25 + if anim.active { anim.time * 0.70 } else { 0.0 };
            gpu.stroke_circle(cx, cy, s * 0.34, sw, col);
            gpu.stroke_circle(cx, cy, s * 0.68, sw * 0.85, [col[0], col[1], col[2], col[3] * 0.55]);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4 + ang;
                gpu.draw_line(
                    cx + a.cos() * s * 0.54,
                    cy + a.sin() * s * 0.54,
                    cx + a.cos() * s * 0.84,
                    cy + a.sin() * s * 0.84,
                    sw * 1.1,
                    col,
                );
            }
        }
        IconKind::Fullscreen => {
            let b = s * (0.68 + 0.15 * anim.hover + 0.16 * anim.impulse);
            let k = s * 0.32;
            gpu.draw_line(cx - b, cy - b, cx - b + k, cy - b, sw, col);
            gpu.draw_line(cx - b, cy - b, cx - b, cy - b + k, sw, col);
            gpu.draw_line(cx + b, cy - b, cx + b - k, cy - b, sw, col);
            gpu.draw_line(cx + b, cy - b, cx + b, cy - b + k, sw, col);
            gpu.draw_line(cx - b, cy + b, cx - b + k, cy + b, sw, col);
            gpu.draw_line(cx - b, cy + b, cx - b, cy + b - k, sw, col);
            gpu.draw_line(cx + b, cy + b, cx + b - k, cy + b, sw, col);
            gpu.draw_line(cx + b, cy + b, cx + b, cy + b - k, sw, col);
        }
        IconKind::Play => {
            let nudge = s * (0.08 * anim.hover + 0.12 * anim.impulse);
            let pop = 1.0 + 0.08 * anim.impulse.abs();
            let ox = cx - s * 0.24 + nudge;
            let tx = cx + s * 0.52 + nudge;
            let hh = s * 0.58 * pop;
            for i in 0..=8 {
                let t = i as f32 / 8.0;
                let lx = ox + (tx - ox) * t;
                let ly = hh * (1.0 - t);
                gpu.draw_line(lx, cy - ly, lx, cy + ly, (tx - ox) * 0.19, col);
            }
        }
        IconKind::Pause => {
            let gap = s * (0.08 * anim.hover + 0.06 * anim.impulse.abs());
            let bh = s * 1.04 * (1.0 + 0.10 * anim.impulse);
            let bw = (s * 0.24).max(2.6);
            gpu.fill_rounded(cx - s * 0.40 - gap, cy - bh * 0.5, bw, bh, 1.5, col);
            gpu.fill_rounded(cx + s * 0.16 + gap, cy - bh * 0.5, bw, bh, 1.5, col);
        }
        IconKind::PrevTrack => {
            let nudge = s * (0.13 * anim.hover + 0.20 * anim.impulse);
            let bar_h = s * (0.46 + 0.08 * anim.hover);
            gpu.draw_line(cx + s * 0.54, cy - bar_h, cx + s * 0.54, cy + bar_h, sw * 1.15, col);
            gpu.draw_line(cx + s * 0.24 - nudge, cy - s * 0.44, cx - s * 0.46 - nudge, cy, sw * 1.25, col);
            gpu.draw_line(cx + s * 0.24 - nudge, cy + s * 0.44, cx - s * 0.46 - nudge, cy, sw * 1.25, col);
        }
        IconKind::NextTrack => {
            let nudge = s * (0.13 * anim.hover + 0.20 * anim.impulse);
            let bar_h = s * (0.46 + 0.08 * anim.hover);
            gpu.draw_line(cx - s * 0.54, cy - bar_h, cx - s * 0.54, cy + bar_h, sw * 1.15, col);
            gpu.draw_line(cx - s * 0.24 + nudge, cy - s * 0.44, cx + s * 0.46 + nudge, cy, sw * 1.25, col);
            gpu.draw_line(cx - s * 0.24 + nudge, cy + s * 0.44, cx + s * 0.46 + nudge, cy, sw * 1.25, col);
        }
        IconKind::SeekBack10 => {
            let r = s * 0.86;
            let ang_deg = -26.0 * anim.hover - 48.0 * anim.impulse;
            let start_deg = -55.0 + ang_deg;
            gpu.draw_arc(cx, cy, r, start_deg, 275.0, sw, col);
            let rad = (start_deg - 90.0).to_radians();
            let rx = rad.cos();
            let ry = rad.sin();
            let px = cx + r * rx;
            let py = cy + r * ry;
            // Clockwise backward wing offsets (counter-clockwise tip)
            let tx = -ry;
            let ty = rx;
            let back = s * 0.32;
            gpu.draw_line(px, py, px + tx * back + rx * s * 0.24, py + ty * back + ry * s * 0.24, sw, col);
            gpu.draw_line(px, py, px + tx * back - rx * s * 0.20, py + ty * back - ry * s * 0.20, sw, col);
            let font_sz = (size * 0.39).clamp(7.4, 10.2);
            gpu.draw_text("10", cx - s * 0.62, cy - s * 0.46, s * 1.24, s * 0.94, FontRole::CairoBold, font_sz, col, HAlign::Center, VAlign::Center, false, false);
        }
        IconKind::SeekFwd10 => {
            let r = s * 0.86;
            let ang_deg = 26.0 * anim.hover + 48.0 * anim.impulse;
            let start_deg = 55.0 + ang_deg;
            gpu.draw_arc(cx, cy, r, start_deg, -275.0, sw, col);
            let rad = (start_deg - 90.0).to_radians();
            let rx = rad.cos();
            let ry = rad.sin();
            let px = cx + r * rx;
            let py = cy + r * ry;
            // Counter-clockwise backward wing offsets (clockwise tip)
            let tx = ry;
            let ty = -rx;
            let back = s * 0.32;
            gpu.draw_line(px, py, px + tx * back + rx * s * 0.24, py + ty * back + ry * s * 0.24, sw, col);
            gpu.draw_line(px, py, px + tx * back - rx * s * 0.20, py + ty * back - ry * s * 0.20, sw, col);
            let font_sz = (size * 0.39).clamp(7.4, 10.2);
            gpu.draw_text("10", cx - s * 0.62, cy - s * 0.46, s * 1.24, s * 0.94, FontRole::CairoBold, font_sz, col, HAlign::Center, VAlign::Center, false, false);
        }
        IconKind::Repeat => {
            let ang = anim.hover * 0.42 + anim.impulse * std::f32::consts::PI;
            draw_rot_line(gpu, cx, cy, -s * 0.56, -s * 0.36, s * 0.56, -s * 0.36, ang, sw, col);
            draw_rot_line(gpu, cx, cy, s * 0.30, -s * 0.62, s * 0.62, -s * 0.36, ang, sw, col);
            draw_rot_line(gpu, cx, cy, s * 0.30, -s * 0.10, s * 0.62, -s * 0.36, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.56, s * 0.36, s * 0.56, s * 0.36, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.30, s * 0.10, -s * 0.62, s * 0.36, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.30, s * 0.62, -s * 0.62, s * 0.36, ang, sw, col);
        }
        IconKind::RepeatOne => {
            let pop = 1.0 + 0.08 * anim.hover + 0.14 * anim.impulse.abs();
            let ang = anim.hover * 0.18 + anim.impulse * 0.45;
            draw_rot_line(gpu, cx, cy, -s * 0.62, -s * 0.56, s * 0.58, -s * 0.56, ang, sw, col);
            draw_rot_line(gpu, cx, cy, s * 0.34, -s * 0.78, s * 0.62, -s * 0.56, ang, sw, col);
            draw_rot_line(gpu, cx, cy, s * 0.34, -s * 0.34, s * 0.62, -s * 0.56, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.58, s * 0.56, s * 0.62, s * 0.56, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.34, s * 0.34, -s * 0.62, s * 0.56, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.34, s * 0.78, -s * 0.62, s * 0.56, ang, sw, col);
            // Razor-sharp vector numeral "1" centered inside the loop
            let w1 = (sw * 1.15).max(1.7);
            let h1 = s * 0.32 * pop;
            gpu.draw_line(cx + s * 0.03, cy - h1, cx + s * 0.03, cy + h1, w1, col);
            gpu.draw_line(cx - s * 0.17, cy - h1 * 0.42, cx + s * 0.03, cy - h1, w1 * 0.92, col);
            gpu.draw_line(cx - s * 0.18, cy + h1, cx + s * 0.24, cy + h1, w1 * 0.92, col);
        }
        IconKind::RepeatOff => {
            let shake = (anim.impulse * 7.0).sin() * 0.10;
            let dim_col = [col[0], col[1], col[2], col[3] * 0.62];
            draw_rot_line(gpu, cx, cy, -s * 0.56, -s * 0.36, s * 0.56, -s * 0.36, shake, sw, dim_col);
            draw_rot_line(gpu, cx, cy, s * 0.30, -s * 0.62, s * 0.62, -s * 0.36, shake, sw, dim_col);
            draw_rot_line(gpu, cx, cy, s * 0.30, -s * 0.10, s * 0.62, -s * 0.36, shake, sw, dim_col);
            draw_rot_line(gpu, cx, cy, -s * 0.56, s * 0.36, s * 0.56, s * 0.36, shake, sw, dim_col);
            draw_rot_line(gpu, cx, cy, -s * 0.30, s * 0.10, -s * 0.62, s * 0.36, shake, sw, dim_col);
            draw_rot_line(gpu, cx, cy, -s * 0.30, s * 0.62, -s * 0.62, s * 0.36, shake, sw, dim_col);
            let k = s * (0.68 + 0.08 * anim.hover);
            gpu.draw_line(cx - k, cy + k, cx + k, cy - k, sw * 2.1, [0.06, 0.10, 0.16, 0.92]);
            gpu.draw_line(cx - k, cy + k, cx + k, cy - k, sw * 1.18, col);
        }
        IconKind::Radio => {
            let live = anim.active || anim.hover > 0.08;
            let wave = if live { (anim.time * 3.4).sin() * 0.5 + 0.5 } else { 0.0 };
            let pulse = 1.0 + 0.22 * wave + 0.24 * anim.impulse;
            gpu.fill_circle(cx, cy, s * 0.22 * pulse, col);
            let r1 = s * (0.54 + if live { wave * 0.12 } else { 0.0 });
            let r2 = s * (0.86 + if live { (1.0 - wave) * 0.12 } else { 0.0 });
            let c2 = [col[0], col[1], col[2], col[3] * if live { 0.55 + 0.45 * wave } else { 0.90 }];
            gpu.draw_arc(cx, cy, r1, 42.0, 96.0, sw, col);
            gpu.draw_arc(cx, cy, r1, 222.0, 96.0, sw, col);
            gpu.draw_arc(cx, cy, r2, 48.0, 84.0, sw * 0.85, c2);
            gpu.draw_arc(cx, cy, r2, 228.0, 84.0, sw * 0.85, c2);
        }
        IconKind::Leaf => {
            let sway = if anim.active || anim.hover > 0.05 {
                (anim.time * 2.5).sin() * 0.14 * anim.hover.max(if anim.active { 0.75 } else { 0.0 })
            } else {
                0.0
            };
            let ang = sway + 0.22 * anim.impulse;
            let (acx, acy) = rot(cx, cy, s * 0.10, -s * 0.05, ang);
            gpu.draw_arc(acx, acy, s * 0.72, -10.0 + ang.to_degrees(), 175.0, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.65, s * 0.65, s * 0.58, -s * 0.58, ang, sw, col);
            draw_rot_line(gpu, cx, cy, -s * 0.10, s * 0.10, -s * 0.26, -s * 0.36, ang, sw * 0.85, col);
            draw_rot_line(gpu, cx, cy, s * 0.16, -s * 0.16, s * 0.50, -s * 0.06, ang, sw * 0.85, col);
        }
        IconKind::Moon => {
            let sway = if anim.active || anim.hover > 0.08 {
                (anim.time * 2.1).sin() * 6.0 * anim.hover.max(if anim.active { 0.7 } else { 0.0 })
            } else {
                0.0
            };
            let rot_deg = -10.0 * anim.hover + 16.0 * anim.impulse + sway;
            gpu.draw_arc(cx, cy, s * 0.70, 32.0 + rot_deg, 235.0, sw * 1.1, col);
            let (ix, iy) = rot(cx, cy, s * 0.28, -s * 0.22, rot_deg.to_radians());
            gpu.draw_arc(ix, iy, s * 0.52, 48.0 + rot_deg, 165.0, sw * 0.95, col);
            if anim.active || anim.hover > 0.10 {
                let twinkle = 0.55 + 0.45 * (anim.time * 4.5).sin();
                let mut sc = col;
                sc[3] *= twinkle * anim.hover.max(if anim.active { 0.9 } else { 0.0 });
                gpu.fill_circle(cx + s * 0.44, cy - s * 0.44, s * 0.12 * (0.7 + 0.4 * twinkle), sc);
            }
        }
        IconKind::Download => {
            let bob = if anim.hover > 0.05 || anim.active {
                ((anim.time * 4.2).sin() * 0.5 + 0.5) * 0.18 * anim.hover.max(if anim.active { 0.75 } else { 0.0 })
            } else {
                0.0
            };
            let dy = s * (bob + 0.22 * anim.impulse);
            gpu.draw_line(cx, cy - s * 0.66 + dy, cx, cy + s * 0.36 + dy, sw, col);
            gpu.draw_line(cx - s * 0.40, cy - s * 0.04 + dy, cx, cy + s * 0.38 + dy, sw, col);
            gpu.draw_line(cx + s * 0.40, cy - s * 0.04 + dy, cx, cy + s * 0.38 + dy, sw, col);
            gpu.draw_line(cx - s * 0.62, cy + s * 0.68, cx + s * 0.62, cy + s * 0.68, sw, col);
        }
        IconKind::Volume => {
            let live = anim.active || anim.hover > 0.08;
            let phase = if live { (anim.time * 4.4).sin() * 0.5 + 0.5 } else { 0.0 };
            let boost = 0.18 * anim.impulse;
            gpu.draw_line(cx - s * 0.62, cy - s * 0.22, cx - s * 0.62, cy + s * 0.22, sw * 1.2, col);
            gpu.draw_line(cx - s * 0.36, cy - s * 0.22, cx + s * 0.06, cy - s * 0.56, sw, col);
            gpu.draw_line(cx - s * 0.36, cy + s * 0.22, cx + s * 0.06, cy + s * 0.56, sw, col);
            gpu.draw_line(cx + s * 0.06, cy - s * 0.56, cx + s * 0.06, cy + s * 0.56, sw, col);
            let r1 = s * (0.42 + if live { phase * 0.08 } else { 0.0 } + boost);
            let r2 = s * (0.72 + if live { (1.0 - phase) * 0.10 } else { 0.0 } + boost);
            let c2 = [col[0], col[1], col[2], col[3] * if live { 0.50 + 0.50 * phase } else { 0.88 }];
            gpu.draw_arc(cx + s * 0.14, cy, r1, 48.0, 84.0, sw, col);
            gpu.draw_arc(cx + s * 0.14, cy, r2, 48.0, 84.0, sw * 0.88, c2);
        }
        IconKind::Mute => {
            let shake = (anim.impulse * 8.0).sin() * s * 0.16;
            let xscale = 1.0 + 0.15 * anim.hover;
            gpu.draw_line(cx - s * 0.58, cy - s * 0.22, cx - s * 0.58, cy + s * 0.22, sw * 1.2, col);
            gpu.draw_line(cx - s * 0.32, cy - s * 0.22, cx + s * 0.08, cy - s * 0.54, sw, col);
            gpu.draw_line(cx - s * 0.32, cy + s * 0.22, cx + s * 0.08, cy + s * 0.54, sw, col);
            gpu.draw_line(cx + s * 0.08, cy - s * 0.54, cx + s * 0.08, cy + s * 0.54, sw, col);
            let xc = cx + s * 0.54 + shake;
            let xd = s * 0.20 * xscale;
            gpu.draw_line(xc - xd, cy - xd * 1.25, xc + xd, cy + xd * 1.25, sw, col);
            gpu.draw_line(xc + xd, cy - xd * 1.25, xc - xd, cy + xd * 1.25, sw, col);
        }
        IconKind::Heart => {
            let beat = if anim.hover > 0.15 {
                ((anim.time * 7.5).sin().max(0.0)) * 0.09
            } else {
                0.0
            };
            let hs = s * (1.0 + 0.16 * anim.hover + 0.26 * anim.impulse + beat);
            if anim.active {
                let mut fill_c = col;
                fill_c[3] = (fill_c[3] * 0.82).min(0.92);
                gpu.fill_circle(cx - hs * 0.31, cy - hs * 0.14, hs * 0.34, fill_c);
                gpu.fill_circle(cx + hs * 0.31, cy - hs * 0.14, hs * 0.34, fill_c);
                gpu.fill_circle(cx, cy + hs * 0.12, hs * 0.30, fill_c);
            }
            gpu.draw_arc(cx - hs * 0.32, cy - hs * 0.18, hs * 0.34, 210.0, 210.0, sw, col);
            gpu.draw_arc(cx + hs * 0.32, cy - hs * 0.18, hs * 0.34, -60.0, 210.0, sw, col);
            gpu.draw_line(cx - hs * 0.62, cy + hs * 0.02, cx, cy + hs * 0.68, sw, col);
            gpu.draw_line(cx + hs * 0.62, cy + hs * 0.02, cx, cy + hs * 0.68, sw, col);
        }
        IconKind::Close => {
            let ang = std::f32::consts::FRAC_PI_2 * anim.hover + 0.55 * anim.impulse;
            draw_rot_line(gpu, cx, cy, -s * 0.54, -s * 0.54, s * 0.54, s * 0.54, ang, sw * 1.1, col);
            draw_rot_line(gpu, cx, cy, s * 0.54, -s * 0.54, -s * 0.54, s * 0.54, ang, sw * 1.1, col);
        }
        IconKind::Pin => {
            let ang = if anim.active { 0.0 } else { 0.24 * (1.0 - anim.hover) };
            let press = s * (0.12 * if anim.active { 1.0 } else { anim.hover } + 0.18 * anim.impulse);
            draw_rot_line(gpu, cx, cy + press, 0.0, s * 0.22, 0.0, s * 0.78, ang, sw, col);
            draw_rot_line(gpu, cx, cy + press, -s * 0.36, -s * 0.58, s * 0.36, -s * 0.58, ang, sw, col);
            draw_rot_line(gpu, cx, cy + press, -s * 0.36, -s * 0.58, -s * 0.36, s * 0.20, ang, sw, col);
            draw_rot_line(gpu, cx, cy + press, s * 0.36, -s * 0.58, s * 0.36, s * 0.20, ang, sw, col);
            draw_rot_line(gpu, cx, cy + press, -s * 0.54, s * 0.20, s * 0.54, s * 0.20, ang, sw, col);
        }
        IconKind::ChevronLeft => {
            let dx = -(s * 0.18 * anim.hover + s * 0.26 * anim.impulse);
            gpu.draw_line(cx + s * 0.24 + dx, cy - s * 0.50, cx - s * 0.28 + dx, cy, sw * 1.1, col);
            gpu.draw_line(cx - s * 0.28 + dx, cy, cx + s * 0.24 + dx, cy + s * 0.50, sw * 1.1, col);
        }
        IconKind::ChevronRight => {
            let dx = s * 0.18 * anim.hover + s * 0.26 * anim.impulse;
            gpu.draw_line(cx - s * 0.24 + dx, cy - s * 0.50, cx + s * 0.28 + dx, cy, sw * 1.1, col);
            gpu.draw_line(cx + s * 0.28 + dx, cy, cx - s * 0.24 + dx, cy + s * 0.50, sw * 1.1, col);
        }
        IconKind::ChevronUp => {
            let dy = -(s * 0.18 * anim.hover + s * 0.26 * anim.impulse);
            gpu.draw_line(cx - s * 0.44, cy + s * 0.22 + dy, cx, cy - s * 0.26 + dy, sw, col);
            gpu.draw_line(cx, cy - s * 0.26 + dy, cx + s * 0.44, cy + s * 0.22 + dy, sw, col);
        }
        IconKind::ChevronDown => {
            let dy = s * 0.18 * anim.hover + s * 0.26 * anim.impulse;
            gpu.draw_line(cx - s * 0.44, cy - s * 0.22 + dy, cx, cy + s * 0.26 + dy, sw, col);
            gpu.draw_line(cx, cy + s * 0.26 + dy, cx + s * 0.44, cy - s * 0.22 + dy, sw, col);
        }
        IconKind::Check => {
            let cs = s * (1.0 + 0.16 * anim.hover + 0.24 * anim.impulse);
            gpu.draw_line(cx - cs * 0.48, cy + cs * 0.04, cx - cs * 0.12, cy + cs * 0.42, sw * 1.15, col);
            gpu.draw_line(cx - cs * 0.12, cy + cs * 0.42, cx + cs * 0.52, cy - cs * 0.36, sw * 1.15, col);
        }
        IconKind::UnsLogo => {
            let pulse = 1.0 + 0.06 * anim.hover + 0.10 * anim.impulse;
            let ks = s * pulse;
            let scale = ks / 86.0;
            let pt = |sx: f32, sy: f32| -> Vector2 {
                Vector2 {
                    X: cx + (sx - 128.0) * scale,
                    Y: cy + (sy - 128.0) * scale,
                }
            };
            let wing_col = col;
            let gold = [0.97, 0.78, 0.35, (col[3] * 0.95).clamp(0.0, 1.0)];
            let noor_core = [1.0, 0.98, 0.90, (col[3] * 0.94).clamp(0.0, 1.0)];

            // 1. Curved Mihrab-Mushaf left & right wings (matching icon.ico / logo.svg)
            if let Ok(wings_geo) = unsafe { gpu.d2d_factory.CreatePathGeometry() } {
                if let Ok(sink) = unsafe { wings_geo.Open() } {
                    unsafe {
                        // Left wing
                        sink.BeginFigure(pt(122.0, 190.0), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(103.0, 175.0),
                            point2: pt(72.0, 172.0),
                            point3: pt(48.0, 179.0),
                        });
                        sink.AddLine(pt(48.0, 118.0));
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(48.0, 80.0),
                            point2: pt(82.0, 62.0),
                            point3: pt(121.0, 82.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(100.0, 84.0),
                            point2: pt(83.0, 99.0),
                            point3: pt(83.0, 124.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(83.0, 142.0),
                            point2: pt(86.0, 150.0),
                            point3: pt(98.0, 153.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(108.0, 156.0),
                            point2: pt(117.0, 162.0),
                            point3: pt(122.0, 170.0),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);

                        // Right mirrored wing
                        sink.BeginFigure(pt(134.0, 190.0), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(153.0, 175.0),
                            point2: pt(184.0, 172.0),
                            point3: pt(208.0, 179.0),
                        });
                        sink.AddLine(pt(208.0, 118.0));
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(208.0, 80.0),
                            point2: pt(174.0, 62.0),
                            point3: pt(135.0, 82.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(156.0, 84.0),
                            point2: pt(173.0, 99.0),
                            point3: pt(173.0, 124.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(173.0, 142.0),
                            point2: pt(170.0, 150.0),
                            point3: pt(158.0, 153.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(148.0, 156.0),
                            point2: pt(139.0, 162.0),
                            point3: pt(134.0, 170.0),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    if let Some(wb) = gpu.brush(wing_col) {
                        unsafe {
                            gpu.d2d_rt.FillGeometry(&wings_geo, &wb, None);
                        }
                    }
                }
            }

            // 2. Golden Noor teardrop at Mihrab apex + crescent cradle below
            if let Ok(gold_geo) = unsafe { gpu.d2d_factory.CreatePathGeometry() } {
                if let Ok(sink) = unsafe { gold_geo.Open() } {
                    unsafe {
                        // Noor teardrop
                        sink.BeginFigure(pt(128.0, 46.0), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(143.0, 62.0),
                            point2: pt(148.0, 75.0),
                            point3: pt(148.0, 87.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(148.0, 98.046),
                            point2: pt(139.046, 107.0),
                            point3: pt(128.0, 107.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(116.954, 107.0),
                            point2: pt(108.0, 98.046),
                            point3: pt(108.0, 87.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(108.0, 75.0),
                            point2: pt(113.0, 62.0),
                            point3: pt(128.0, 46.0),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);

                        // Crescent cradle below
                        sink.BeginFigure(pt(52.0, 178.0), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(80.0, 205.0),
                            point2: pt(176.0, 205.0),
                            point3: pt(204.0, 178.0),
                        });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: pt(178.0, 218.0),
                            point2: pt(78.0, 218.0),
                            point3: pt(52.0, 178.0),
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                    }
                    if let Some(gb) = gpu.brush(gold) {
                        unsafe {
                            gpu.d2d_rt.FillGeometry(&gold_geo, &gb, None);
                        }
                    }
                }
            }
            let inner = pt(128.0, 86.0);
            gpu.fill_circle(inner.X, inner.Y, (6.5 * scale).max(1.2), noor_core);
        }
        IconKind::Book3d => {
            let spread = 1.0 + 0.08 * anim.hover + 0.10 * anim.impulse.abs();
            // Open dual-page 3D vintage leather book silhouette
            gpu.draw_line(cx, cy - s * 0.56, cx, cy + s * 0.64, sw * 1.15, col);
            // Left angled wing
            gpu.draw_line(cx, cy - s * 0.56, cx - s * 0.82 * spread, cy - s * 0.72, sw, col);
            gpu.draw_line(cx - s * 0.82 * spread, cy - s * 0.72, cx - s * 0.82 * spread, cy + s * 0.48, sw, col);
            gpu.draw_line(cx - s * 0.82 * spread, cy + s * 0.48, cx, cy + s * 0.64, sw, col);
            // Right angled wing
            gpu.draw_line(cx, cy - s * 0.56, cx + s * 0.82 * spread, cy - s * 0.72, sw, col);
            gpu.draw_line(cx + s * 0.82 * spread, cy - s * 0.72, cx + s * 0.82 * spread, cy + s * 0.48, sw, col);
            gpu.draw_line(cx + s * 0.82 * spread, cy + s * 0.48, cx, cy + s * 0.64, sw, col);
            // Subtle script lines on each parchment leaf
            gpu.draw_line(cx - s * 0.60 * spread, cy - s * 0.24, cx - s * 0.18, cy - s * 0.16, sw * 0.78, col);
            gpu.draw_line(cx + s * 0.18, cy - s * 0.16, cx + s * 0.60 * spread, cy - s * 0.24, sw * 0.78, col);
        }
        IconKind::Help => {
            let pop = 1.0 + 0.08 * anim.hover + 0.12 * anim.impulse;
            gpu.stroke_circle(cx, cy, s * 0.84 * pop, sw, col);
            gpu.draw_text("؟", cx - s * 0.7, cy - s * 0.85, s * 1.4, s * 1.65, FontRole::CairoBold, (size * 0.66).max(10.0), col, HAlign::Center, VAlign::Center, false, true);
        }
        IconKind::Adhkar => {
            // Distinct Prayer Beads (Tasbih) ring with hanging tassel — unmistakably Adhkar, never confused with Settings gear!
            let ang = anim.hover * 0.25 + anim.impulse * 0.45 + if anim.active { anim.time * 0.35 } else { 0.0 };
            let ring_r = s * 0.56;
            let cy_ring = cy - s * 0.08;
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4 + ang;
                let bx = cx + ring_r * a.cos();
                let by = cy_ring + ring_r * a.sin();
                gpu.fill_circle(bx, by, (s * 0.14).max(1.2), col);
            }
            // Bottom imam bead & tassel tail
            gpu.draw_line(cx, cy_ring + ring_r, cx, cy + s * 0.80, sw * 1.1, col);
            gpu.fill_circle(cx, cy + s * 0.82, (s * 0.11).max(1.0), col);
        }
    }
}
