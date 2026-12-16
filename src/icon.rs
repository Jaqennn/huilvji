/// Pure-Rust vector icon rasterizer shared between `build.rs` (for `.ico` embedding)
/// and runtime (`ViewportBuilder::with_icon`).
///
/// Renders a crisp, modern Fluent-style rounded-square blue badge with a white
/// currency symbol (`¥`) and subtle exchange arrows using 4x4 supersampling.

pub fn render_icon_rgba(size: u32) -> Vec<u8> {
    let s = size as usize;
    let mut out = vec![0u8; s * s * 4];
    let inv_s = 1.0 / (size as f32);

    // 4x4 supersampling offsets for smooth anti-aliasing at 16px..128px
    const SAMPLES: [f32; 4] = [0.125, 0.375, 0.625, 0.875];

    for y in 0..s {
        for x in 0..s {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;

            for &sy in &SAMPLES {
                for &sx in &SAMPLES {
                    let u = (x as f32 + sx) * inv_s; // 0..1
                    let v = (y as f32 + sy) * inv_s; // 0..1
                    let (r, g, b, a) = sample_pixel(u, v);
                    acc_r += r * a;
                    acc_g += g * a;
                    acc_b += b * a;
                    acc_a += a;
                }
            }

            let avg_a = acc_a / 16.0;
            let idx = (y * s + x) * 4;
            if avg_a > 1e-4 {
                let r = (acc_r / acc_a).clamp(0.0, 1.0);
                let g = (acc_g / acc_a).clamp(0.0, 1.0);
                let b = (acc_b / acc_a).clamp(0.0, 1.0);
                out[idx] = (r * 255.0 + 0.5) as u8;
                out[idx + 1] = (g * 255.0 + 0.5) as u8;
                out[idx + 2] = (b * 255.0 + 0.5) as u8;
                out[idx + 3] = (avg_a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }

    out
}

fn sample_pixel(u: f32, v: f32) -> (f32, f32, f32, f32) {
    // Centered coordinates in [-1, 1]
    let px = u * 2.0 - 1.0;
    let py = v * 2.0 - 1.0;

    // Rounded square badge SDF: half-extent 0.90, corner radius 0.34
    let badge_sdf = sd_rounded_box(px, py, 0.90, 0.90, 0.34);
    if badge_sdf > 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }

    // Modern Windows Fluent blue gradient (top-left bright azure -> bottom-right deep cobalt)
    let t = (u * 0.45 + v * 0.55).clamp(0.0, 1.0);
    let mut r = lerp(0.145, 0.047, t); // #257AF4 -> #0C4FA6
    let mut g = lerp(0.478, 0.310, t);
    let mut b = lerp(0.957, 0.651, t);

    // Subtle soft top-left sheen
    let sheen = (1.0 - ((u - 0.25).powi(2) + (v - 0.18).powi(2)).sqrt() * 1.15).clamp(0.0, 1.0);
    r = (r + sheen * 0.08).min(1.0);
    g = (g + sheen * 0.09).min(1.0);
    b = (b + sheen * 0.06).min(1.0);

    // Crisp subtle inner rim highlight
    if badge_sdf > -0.045 {
        r = lerp(r, 0.52, 0.22);
        g = lerp(g, 0.78, 0.22);
        b = lerp(b, 1.0, 0.22);
    }

    // Foreground symbol: bold clean white `¥` + two sleek exchange chevron bars on the sides
    let stroke_r = 0.078;

    // Top V of `¥`
    let d_left_arm = sd_segment(px, py, -0.34, -0.46, 0.0, -0.02) - stroke_r;
    let d_right_arm = sd_segment(px, py, 0.34, -0.46, 0.0, -0.02) - stroke_r;
    // Vertical stem of `¥`
    let d_stem = sd_segment(px, py, 0.0, -0.02, 0.0, 0.50) - stroke_r;
    // Two horizontal bars of `¥`
    let d_bar1 = sd_segment(px, py, -0.30, 0.06, 0.30, 0.06) - (stroke_r * 0.78);
    let d_bar2 = sd_segment(px, py, -0.26, 0.28, 0.26, 0.28) - (stroke_r * 0.78);

    let d_yen = d_left_arm
        .min(d_right_arm)
        .min(d_stem)
        .min(d_bar1)
        .min(d_bar2);

    // Subtle directional accent arcs (top-right and bottom-left exchange cue)
    let accent_r = 0.042;
    let d_arrow_tr1 = sd_segment(px, py, 0.44, -0.54, 0.56, -0.42) - accent_r;
    let d_arrow_tr2 = sd_segment(px, py, 0.56, -0.42, 0.44, -0.30) - accent_r;
    let d_arrow_bl1 = sd_segment(px, py, -0.44, 0.54, -0.56, 0.42) - accent_r;
    let d_arrow_bl2 = sd_segment(px, py, -0.56, 0.42, -0.44, 0.30) - accent_r;
    let d_accent = d_arrow_tr1
        .min(d_arrow_tr2)
        .min(d_arrow_bl1)
        .min(d_arrow_bl2);

    if d_yen <= 0.0 {
        return (1.0, 1.0, 1.0, 1.0);
    }

    if d_accent <= 0.0 {
        // Soft luminous ice-blue/white accent chevrons
        return (lerp(r, 1.0, 0.78), lerp(g, 1.0, 0.84), lerp(b, 1.0, 0.94), 1.0);
    }

    (r, g, b, 1.0)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, radius: f32) -> f32 {
    let qx = px.abs() - bx + radius;
    let qy = py.abs() - by + radius;
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - radius
}

#[inline]
fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = bax * bax + bay * bay;
    let h = if denom > 1e-6 {
        ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt()
}
