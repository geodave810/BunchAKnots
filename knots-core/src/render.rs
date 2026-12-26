//! Draws the cords. Every pixel keeps its depth, so cords go over and under
//! each other correctly from any side, and shows the cord's own twist.

use crate::build::{Model, Pot};
use crate::design::CordLook;

/// A plain RGBA picture (8 bits per channel).
#[derive(Clone, Debug)]
pub struct Rgba {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Rgba {
    pub fn filled(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        Rgba {
            width,
            height,
            pixels: rgba.repeat((width * height) as usize),
        }
    }
    /// The color at a place (0 to 1 across and down), blended between pixels.
    fn sample(&self, x: f64, y: f64) -> [f32; 4] {
        let (w, h) = (self.width as usize, self.height as usize);
        let x = (x * w as f64 - 0.5).clamp(0.0, w as f64 - 1.0);
        let y = (y * h as f64 - 0.5).clamp(0.0, h as f64 - 1.0);
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = ((x - i as f64) as f32, (y - j as f64) as f32);
        let mut out = [0.0f32; 4];
        for (a, b, k) in [
            (i, j, (1.0 - fx) * (1.0 - fy)),
            (i + 1, j, fx * (1.0 - fy)),
            (i, j + 1, (1.0 - fx) * fy),
            (i + 1, j + 1, fx * fy),
        ] {
            let o = (b.min(h - 1) * w + a.min(w - 1)) * 4;
            let alpha = self.pixels[o + 3] as f32 / 255.0 * k;
            (0..3).for_each(|c| out[c] += self.pixels[o + c] as f32 / 255.0 * alpha);
            out[3] += alpha;
        }
        if out[3] > 0.0 {
            (0..3).for_each(|c| out[c] /= out[3]);
        }
        out
    }
}

/// How the piece is turned (radians), the size (pixels per mm), and where the
/// middle of the picture is on it (mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub yaw: f64,
    pub pitch: f64,
    pub scale: f64,
    pub centre: [f64; 2],
}

impl View {
    /// Shows the whole piece.
    pub fn fit(m: &Model, w: f64, h: f64, yaw: f64, pitch: f64) -> View {
        let (c, e) = m.extent();
        let hw = e[0] * yaw.cos().abs() + e[2] * yaw.sin().abs();
        let hh = e[1] * pitch.cos().abs() + e[2].max(e[0] * yaw.sin().abs()) * pitch.sin().abs();
        let scale = (w / (2.0 * hw)).min(h / (2.0 * hh)) * 0.92;
        View {
            yaw,
            pitch,
            scale,
            centre: [0.0, c[1] * pitch.cos()],
        }
    }
}

struct Canvas {
    w: usize,
    h: usize,
    z: Vec<f32>,
    rgb: Vec<[f32; 3]>,
}

/// A short straight piece of cord in the picture.
struct Seg {
    a: [f32; 3],
    to: [f32; 3],
    r: f32,
    /// The very end of a cord, which is round.
    end: bool,
    /// How far along the cord it starts, and its length, in thicknesses.
    along: f32,
    long: f32,
    rgb: [f32; 3],
}

impl Seg {
    /// Marks the pixels where this is in front, as number `id`. They're colored
    /// afterwards, once it's known what shows.
    fn mark(&self, cv: &mut Canvas, ids: &mut [u32], id: u32) {
        let ([ax, ay, az], [dx, dy, dz], r) = (self.a, self.to, self.r);
        let (w, h) = (cv.w as f32, cv.h as f32);
        let (y0, y1) = ((ay.min(ay + dy) - r).floor(), (ay.max(ay + dy) + r).ceil());
        let (x0, x1) = ((ax.min(ax + dx) - r).floor(), (ax.max(ax + dx) + r).ceil());
        if y1 < 0.0 || x1 < 0.0 || y0 >= h || x0 >= w {
            return;
        }
        let l2 = dx * dx + dy * dy;
        let l = l2.sqrt();
        // The next piece covers what's past the ends, but for a little at a
        // bend, or more if it points at you.
        let past = if self.end || l < 0.5 {
            r
        } else {
            r * (0.3 + 1.4 * dz.abs() / (l2 + dz * dz).sqrt()).min(1.0)
        };
        for y in y0.max(0.0) as usize..=(y1.min(h - 1.0)) as usize {
            let py = y as f32 + 0.5 - ay;
            // Where this row is inside the piece's sides and ends.
            let (mut lo, mut hi) = (x0 - ax, x1 - ax + 1.0);
            let mut within = |k: f32, from: f32, to: f32| {
                if k.abs() > 1e-4 {
                    let (p, q) = (from / k, to / k);
                    lo = lo.max(p.min(q));
                    hi = hi.min(p.max(q));
                }
            };
            if l > 0.5 {
                within(dy, py * dx - r * l, py * dx + r * l);
                within(dx, -past * l - py * dy, l2 + past * l - py * dy);
            }
            let from = (lo + ax - 1.0).floor().max(x0).max(0.0) as usize;
            let to = (hi + ax + 1.0).ceil().min(x1).min(w - 1.0);
            if to < from as f32 {
                continue;
            }
            for x in from..=to as usize {
                let px = x as f32 + 0.5 - ax;
                let t = if l2 > 1e-6 {
                    ((px * dx + py * dy) / l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (qx, qy) = (px - dx * t, py - dy * t);
                let up2 = r * r - qx * qx - qy * qy;
                if up2 <= 0.0 {
                    continue;
                }
                let i = y * cv.w + x;
                let flat = az + dz * t;
                if flat + r <= cv.z[i] {
                    continue;
                }
                let z = flat + up2.sqrt();
                if z > cv.z[i] {
                    cv.z[i] = z;
                    ids[i] = id;
                }
            }
        }
    }

    /// The color at a pixel.
    fn color(&self, x: usize, y: usize, look: CordLook, shine: f32) -> [f32; 3] {
        let ([dx, dy, _], r) = (self.to, self.r);
        let (px, py) = (x as f32 + 0.5 - self.a[0], y as f32 + 0.5 - self.a[1]);
        let l2 = dx * dx + dy * dy;
        let l = l2.sqrt().max(1e-6);
        let along = if l2 > 1e-6 { (px * dx + py * dy) / l2 } else { 0.0 };
        // The pattern carries on past the ends, so short pieces of a leaning
        // cord join without steps. Along the cord the light only depends on how
        // far across it is; the very ends are round.
        let across = (px * dy - py * dx) / (l * r);
        let n = if self.end {
            let t = along.clamp(0.0, 1.0);
            let (qx, qy) = (px - dx * t, py - dy * t);
            [qx / r, qy / r, (r * r - qx * qx - qy * qy).max(0.0).sqrt() / r]
        } else {
            [
                across * dy / l,
                -across * dx / l,
                (1.0 - across * across).max(0.0).sqrt(),
            ]
        };
        let v = lit(n) * texture(look, self.along + self.long * along.clamp(-8.0, 9.0), across);
        let g = gloss(n, shine, 14);
        self.rgb.map(|c| c * v + g)
    }
}

/// A bright spot, halfway between the light and the eye.
fn gloss(n: [f32; 3], amount: f32, tight: i32) -> f32 {
    amount * (-0.227 * n[0] - 0.302 * n[1] + 0.926 * n[2]).max(0.0).powi(tight)
}

const LIGHT: [f32; 3] = [-0.42, -0.56, 0.714];

/// Light on a surface facing `n`: soft, for cord and wood.
fn lit(n: [f32; 3]) -> f32 {
    let l = (n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]).max(0.0);
    0.46 + 0.64 * l
}

impl Canvas {
    /// Calls `paint` for each pixel of a round tube from `a` to `b` that is in
    /// front of what's there: (across -1..1, along 0..1, normal) to a colour.
    fn tube(&mut self, a: [f64; 3], b: [f64; 3], r: f64, end: bool, paint: impl Fn(f32, f32, [f32; 3]) -> [f32; 3]) {
        let x0 = (a[0].min(b[0]) - r).floor().max(0.0) as usize;
        let y0 = (a[1].min(b[1]) - r).floor().max(0.0) as usize;
        let x1 = (a[0].max(b[0]) + r).ceil().min(self.w as f64 - 1.0);
        let y1 = (a[1].max(b[1]) + r).ceil().min(self.h as f64 - 1.0);
        if x1 < x0 as f64 || y1 < y0 as f64 {
            return;
        }
        let (a, dx, dy, dz) = (
            a.map(|v| v as f32),
            (b[0] - a[0]) as f32,
            (b[1] - a[1]) as f32,
            (b[2] - a[2]) as f32,
        );
        let r = r as f32;
        let l2 = dx * dx + dy * dy;
        let l = l2.sqrt().max(1e-6);
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                let (px, py) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]);
                let along = if l2 > 1e-6 { (px * dx + py * dy) / l2 } else { 0.0 };
                let t = along.clamp(0.0, 1.0);
                let (qx, qy) = (px - dx * t, py - dy * t);
                let q2 = qx * qx + qy * qy;
                if q2 >= r * r {
                    continue;
                }
                let up = (r * r - q2).sqrt();
                let z = a[2] + dz * t + up;
                let i = y * self.w + x;
                if z > self.z[i] {
                    self.z[i] = z;
                    let across = (px * dy - py * dx) / (l * r);
                    // The pattern carries on past the rounded ends, so
                    // short pieces of a leaning cord join without steps.
                    // Along the cord the light only depends on how far across
                    // it is; the very ends are round.
                    let n = if end {
                        [qx / r, qy / r, up / r]
                    } else {
                        [
                            across * dy / l,
                            -across * dx / l,
                            (1.0 - across * across).max(0.0).sqrt(),
                        ]
                    };
                    self.rgb[i] = paint(across, along.clamp(-8.0, 9.0), n);
                }
            }
        }
    }
}

impl Canvas {
    /// A bead's photo, `r` across and `h` along its hole (half sizes, in
    /// pixels), turned so that the hole runs up and down.
    fn photo(&mut self, q: [f64; 3], r: f64, h: f64, im: &Rgba) {
        let (x0, y0) = ((q[0] - r).max(0.0) as usize, (q[1] - h).max(0.0) as usize);
        let (x1, y1) = ((q[0] + r).min(self.w as f64 - 1.0), (q[1] + h).min(self.h as f64 - 1.0));
        if x1 < 0.0 || y1 < 0.0 {
            return;
        }
        // A round bead looks the same either way, and keeps its light on top.
        let turned = (im.width as f64 / im.height as f64 - 1.0).abs() > 0.06;
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                let (u, v) = ((x as f64 + 0.5 - q[0]) / r, (y as f64 + 0.5 - q[1]) / h);
                if u.abs() >= 1.0 || v.abs() >= 1.0 {
                    continue;
                }
                let (a, b) = if turned { (v, -u) } else { (u, v) };
                let c = im.sample((a + 1.0) / 2.0, (b + 1.0) / 2.0);
                if c[3] < 0.5 {
                    continue;
                }
                let z = (q[2] + r * (1.0 - u * u).sqrt() * (1.0 - v.powi(4)).max(0.05).sqrt()) as f32;
                let i = y * self.w + x;
                if z > self.z[i] {
                    self.z[i] = z;
                    self.rgb[i] = [c[0], c[1], c[2]];
                }
            }
        }
    }

    /// A flat-shaded or smooth three-cornered piece: corners in the picture,
    /// and which way the surface faces at each.
    fn corner3(&mut self, p: [[f64; 3]; 3], n: [[f32; 3]; 3], c: [f32; 3]) {
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
        if area.abs() < 1e-9 {
            return;
        }
        let (lo, hi) = (
            [0, 1].map(|k| p.iter().map(|q| q[k]).fold(f64::MAX, f64::min)),
            [0, 1].map(|k| p.iter().map(|q| q[k]).fold(f64::MIN, f64::max)),
        );
        if hi[0] < 0.0 || hi[1] < 0.0 {
            return;
        }
        for y in lo[1].max(0.0) as usize..=(hi[1].min(self.h as f64 - 1.0)) as usize {
            for x in lo[0].max(0.0) as usize..=(hi[0].min(self.w as f64 - 1.0)) as usize {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w1 = ((px - p[0][0]) * (p[2][1] - p[0][1]) - (py - p[0][1]) * (p[2][0] - p[0][0])) / area;
                let w2 = ((p[1][0] - p[0][0]) * (py - p[0][1]) - (p[1][1] - p[0][1]) * (px - p[0][0])) / area;
                let w = [1.0 - w1 - w2, w1, w2];
                if y >= self.h || x >= self.w || w.iter().any(|v| *v < -1e-6) {
                    continue;
                }
                let z = (w[0] * p[0][2] + w[1] * p[1][2] + w[2] * p[2][2]) as f32;
                let i = y * self.w + x;
                if z > self.z[i] {
                    let m = [0, 1, 2].map(|k| (0..3).map(|j| n[j][k] * w[j] as f32).sum::<f32>());
                    // Seen from inside, it faces the other way.
                    let m = if m[2] < 0.0 { m.map(|v| -v) } else { m };
                    let v = lit(m);
                    self.z[i] = z;
                    self.rgb[i] = c.map(|x| x * v);
                }
            }
        }
    }

    /// A flat button with a raised rim and four holes, turned with the view.
    /// `r` is its radius and `d` the cord's thickness, in pixels.
    fn button(&mut self, q: [f64; 3], r: f64, d: f64, view: View, c: [f32; 3]) {
        let (sy, cy) = view.yaw.sin_cos();
        let (sp, cp) = view.pitch.sin_cos();
        // From the view back to the button's own directions.
        let own = |x: f64, y: f64, z: f64| -> [f64; 3] {
            let z1 = z * cp - y * sp;
            [x * cy - z1 * sy, y * cp + z * sp, x * sy + z1 * cy]
        };
        let turn = |n: [f64; 3]| -> [f32; 3] {
            let (x1, z1) = (n[0] * cy + n[2] * sy, -n[0] * sy + n[2] * cy);
            [x1 as f32, (n[1] * cp - z1 * sp) as f32, (n[1] * sp + z1 * cp) as f32]
        };
        let thick = 0.42 * d;
        let hole = (0.3 * r).max(0.75 * d);
        let reach = r + thick;
        let (x0, y0) = ((q[0] - reach).max(0.0) as usize, (q[1] - reach).max(0.0) as usize);
        let x1 = (q[0] + reach).min(self.w as f64 - 1.0);
        let y1 = (q[1] + reach).min(self.h as f64 - 1.0);
        if x1 < 0.0 || y1 < 0.0 {
            return;
        }
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                // The line of sight, as a stretch inside the button's two
                // faces and inside its round edge.
                let o = own(x as f64 + 0.5 - q[0], y as f64 + 0.5 - q[1], 0.0);
                let v = own(0.0, 0.0, 1.0);
                let (f0, f1) = if v[2].abs() > 1e-9 {
                    let (a, b) = ((-thick - o[2]) / v[2], (thick - o[2]) / v[2]);
                    (a.min(b), a.max(b))
                } else if o[2].abs() < thick {
                    (f64::MIN, f64::MAX)
                } else {
                    continue;
                };
                let (a, b, e) = (
                    v[0] * v[0] + v[1] * v[1],
                    o[0] * v[0] + o[1] * v[1],
                    o[0] * o[0] + o[1] * o[1] - r * r,
                );
                let (e0, e1) = if a > 1e-12 {
                    let h = b * b - a * e;
                    if h < 0.0 {
                        continue;
                    }
                    ((-b - h.sqrt()) / a, (-b + h.sqrt()) / a)
                } else if e < 0.0 {
                    (f64::MIN, f64::MAX)
                } else {
                    continue;
                };
                let near = f1.min(e1);
                if near < f0.max(e0) {
                    continue;
                }
                let i = y * self.w + x;
                let z = (q[2] + near) as f32;
                if z <= self.z[i] {
                    continue;
                }
                let p = [o[0] + v[0] * near, o[1] + v[1] * near];
                let face = f1 <= e1;
                let far = p[0].hypot(p[1]) / r;
                let n = if face {
                    // The rim rolls up and over.
                    let tilt = if far > 0.76 { ((far - 0.88) / 0.12) * 0.7 } else { 0.0 };
                    let s = v[2].signum();
                    let l = (1.0 + tilt * tilt).sqrt();
                    [
                        p[0] / r / far.max(1e-6) * tilt / l,
                        p[1] / r / far.max(1e-6) * tilt / l,
                        s / l,
                    ]
                } else {
                    [p[0] / r, p[1] / r, 0.0]
                };
                let n = turn(n);
                let mut shade = lit(n);
                let in_hole = face && ((p[0].abs() - hole).powi(2) + (p[1].abs() - hole).powi(2)).sqrt() < 0.5 * d;
                if in_hole {
                    shade *= 0.25;
                }
                let g = 0.35
                    * (-0.227 * n[0] - 0.302 * n[1] + 0.926 * n[2]).max(0.0).powi(30)
                    * if in_hole { 0.0 } else { 1.0 };
                self.z[i] = z;
                self.rgb[i] = c.map(|v| v * shade + g);
            }
        }
    }
}

/// How light the cord is at a place on it: `s` along it in thicknesses, `u`
/// across it from -1 to 1.
fn texture(look: CordLook, s: f32, u: f32) -> f32 {
    use std::f32::consts::PI;
    let a = u.clamp(-1.0, 1.0).asin() / PI; // -0.5 to 0.5 over the half you see
    match look {
        CordLook::Twisted => {
            // Three plies, with fine fibres along each.
            let ply = s / 1.05 + a * 1.5;
            let v = (ply.fract() + 1.0).fract();
            let groove = (PI * v).sin().max(0.0).powf(0.45);
            let fibre = ((ply * 6.0 + s * 0.4) * 2.0 * PI).sin();
            0.66 + 0.36 * groove + 0.035 * fibre
        }
        CordLook::Braided => {
            let (p, q) = (s * 1.5 + a * 3.0, s * 1.5 - a * 3.0);
            let (fp, fq) = ((p.fract() + 1.0).fract(), (q.fract() + 1.0).fract());
            let top = (p.floor() + q.floor()).rem_euclid(2.0) < 1.0;
            let v = if top { fp } else { fq };
            0.78 + 0.24 * (PI * v).sin().max(0.0).sqrt() - if top { 0.0 } else { 0.05 }
        }
        CordLook::Smooth => 1.0 + 0.02 * ((s * 0.9 + a * 4.0) * 2.0 * PI).sin(),
    }
}

/// How sharply the line bends from `a` to `b` to `c`, in radians, near enough.
fn bend(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let (u, v) = ([0, 1, 2].map(|q| b[q] - a[q]), [0, 1, 2].map(|q| c[q] - b[q]));
    let l = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let (lu, lv) = (l(u), l(v));
    if lu < 1e-9 || lv < 1e-9 {
        return 0.0;
    }
    l([0, 1, 2].map(|q| u[q] / lu - v[q] / lv))
}

/// The points to draw `p` through: more of them round bends, so they don't show
/// facets, and fewer where it runs nearly straight, to be quick. No piece turns
/// more than `turn` radians, or is split into more than `most`.
fn finer(p: &[[f64; 3]], most: usize, turn: f64) -> Vec<[f64; 3]> {
    let n = p.len();
    let mut out: Vec<[f64; 3]> = Vec::with_capacity(n);
    let bends: Vec<f64> = (0..n)
        .map(|i| {
            if i == 0 || i + 1 >= n {
                0.0
            } else {
                bend(p[i - 1], p[i], p[i + 1])
            }
        })
        .collect();
    // How much it has turned, and how many points have been left out.
    let (mut turned, mut left) = (0.0, 0);
    for i in 0..n.saturating_sub(1) {
        turned += bends[i];
        if i > 1 && i + 2 < n && turned < turn && left < 3 {
            left += 1;
        } else {
            out.push(p[i]);
            (turned, left) = (0.0, 0);
        }
        let k = ((bends[i].max(bends[i + 1]) / turn).ceil() as usize).clamp(1, most);
        if k == 1 {
            continue;
        }
        let (b, c) = (p[i], p[i + 1]);
        let (a, d) = (p[i.saturating_sub(1)], p[(i + 2).min(n - 1)]);
        for j in 1..k {
            let t = j as f64 / k as f64;
            out.push([0, 1, 2].map(|q| {
                let (m, n) = ((c[q] - a[q]) / 2.0, (d[q] - b[q]) / 2.0);
                b[q] + t * (m + t * (3.0 * (c[q] - b[q]) - 2.0 * m - n + t * (2.0 * (b[q] - c[q]) + m + n)))
            }));
        }
        (turned, left) = (turn, 0);
    }
    out.extend(p.last());
    out
}

/// The piece as a picture. `ss` draws it that many times bigger and averages,
/// for smooth edges (1 is quick, 2 is good, 3 is for saving).
pub fn render(m: &Model, look: CordLook, view: View, w: u32, h: u32, ss: u32, bg: [u8; 3]) -> Rgba {
    let ss = ss.clamp(1, 4) as usize;
    let (cw, ch) = (w.max(1) as usize * ss, h.max(1) as usize * ss);
    let bgf = bg.map(|v| v as f32 / 255.0);
    let mut cv = Canvas {
        w: cw,
        h: ch,
        z: vec![f32::MIN; cw * ch],
        rgb: vec![bgf; cw * ch],
    };
    let k = view.scale * ss as f64;
    let (cy, sy) = (view.yaw.cos(), view.yaw.sin());
    let (cp, sp) = (view.pitch.cos(), view.pitch.sin());
    let put = |p: [f64; 3]| -> [f64; 3] {
        let (x1, z1) = (p[0] * cy + p[2] * sy, -p[0] * sy + p[2] * cy);
        let (y2, z2) = (p[1] * cp - z1 * sp, p[1] * sp + z1 * cp);
        [
            (x1 - view.centre[0]) * k + cw as f64 / 2.0,
            (y2 - view.centre[1]) * k + ch as f64 / 2.0,
            z2 * k,
        ]
    };
    let shine = if look == CordLook::Smooth { 0.32 } else { 0.05 };
    let mut segs: Vec<Seg> = Vec::new();
    for s in &m.strands {
        // Coarser when it's quick, or the cord is thin on the screen.
        let (most, turn) = match (ss, view.scale * m.d * ss as f64 > 14.0) {
            (1, _) => (1, 0.16),
            (_, false) => (2, 0.08),
            _ => (4, 0.05),
        };
        let pts = finer(&s.pts, most, turn);
        let c = s.rgb.map(|v| (v as f32 / 255.0).max(0.045));
        let mut along = 0.0f64;
        let mut prev = pts.first().map(|&p| (p, put(p)));
        for (i, &p) in pts.iter().enumerate().skip(1) {
            let end = i == 1 || i + 1 == pts.len();
            let (p0, a) = prev.unwrap();
            let b = put(p);
            let len = (0..3).map(|i| (p[i] - p0[i]).powi(2)).sum::<f64>().sqrt() / m.d;
            segs.push(Seg {
                a: a.map(|v| v as f32),
                to: [0, 1, 2].map(|q| (b[q] - a[q]) as f32),
                r: (m.d * s.thick() / 2.0 * k) as f32,
                end,
                along: along as f32,
                long: len as f32,
                rgb: c,
            });
            along += len;
            prev = Some((p, b));
        }
    }
    // First what's in front, then its colors: working out the twist of the cord
    // is slow, so it's done once for each pixel.
    let mut ids = vec![u32::MAX; cw * ch];
    for (i, s) in segs.iter().enumerate() {
        s.mark(&mut cv, &mut ids, i as u32);
    }
    for (i, &id) in ids.iter().enumerate() {
        if id != u32::MAX {
            cv.rgb[i] = segs[id as usize].color(i % cw, i / cw, look, shine);
        }
    }
    drop(ids);
    for b in &m.beads {
        let c = b.rgb.map(|v| v as f32 / 255.0);
        let q = put(b.c);
        if b.button {
            cv.button(q, b.r * k, m.d * k, view, c);
            continue;
        }
        if let Some(p) = b.photo.as_deref().filter(|p| p.pixels.width > 0) {
            // As tall as it looks from here: its length, tipped towards you.
            let tall = ((b.long * view.pitch.cos()).powi(2) + (b.r * view.pitch.sin()).powi(2)).sqrt();
            cv.photo(q, b.r * k, tall * k, &p.pixels);
            continue;
        }
        cv.tube(q, q, b.r * k, true, |_, _, n| {
            let (v, g) = (lit(n), gloss(n, 0.75, 60));
            c.map(|x| x * v + g)
        });
    }
    for r in &m.rings {
        let bits = 72;
        for i in 0..bits {
            let at = |j: usize| {
                let (sn, cn) = (std::f64::consts::TAU * j as f64 / bits as f64).sin_cos();
                put([r.r * cn, r.r * sn, r.z])
            };
            cv.tube(at(i), at(i + 1), r.thick * k, false, |u, _, n| {
                let v = lit(n) * (0.97 + 0.04 * (u * 14.0).sin());
                [0.74, 0.56, 0.36].map(|x: f32| x * v + gloss(n, 0.1, 20))
            });
        }
    }
    for p in &m.pots {
        let clay = p.rgb.map(|v| v as f32 / 255.0);
        let (lip, base) = (p.top + Pot::LIP * p.tall, p.top + p.tall);
        let (inside, soil) = (0.9 * p.wide, p.top + 0.1 * p.tall);
        // The outline, turned round the middle: each band is (radius, height)
        // to (radius, height), and its color.
        let earth = [0.24, 0.17, 0.12];
        let bands = [
            ((0.0, soil), (inside, soil), earth),
            ((inside, soil), (inside, p.top), clay.map(|v| v * 0.8)),
            ((inside, p.top), (p.wide, p.top), clay),
            ((p.wide, p.top), (p.wide, lip), clay),
            ((p.wide, lip), (0.95 * p.wide, lip), clay),
            ((0.95 * p.wide, lip), (p.narrow, base), clay),
            ((p.narrow, base), (0.0, base), clay),
        ];
        let bits = 64;
        for ((r0, y0), (r1, y1), c) in bands {
            let l = (r1 - r0).hypot(y1 - y0).max(1e-9);
            // Across the band, out from the clay.
            let (nr, ny) = ((y1 - y0) / l, -(r1 - r0) / l);
            for i in 0..bits {
                let edge = |j: usize| {
                    let (sn, cn) = (std::f64::consts::TAU * j as f64 / bits as f64).sin_cos();
                    let zero = put([0.0; 3]);
                    let q = put([nr * cn, ny, nr * sn]);
                    let n = [0, 1, 2].map(|k2| ((q[k2] - zero[k2]) / k) as f32);
                    (put([r0 * cn, y0, r0 * sn]), put([r1 * cn, y1, r1 * sn]), n)
                };
                let ((a0, a1, an), (b0, b1, bn)) = (edge(i), edge(i + 1));
                cv.corner3([a0, a1, b1], [an, an, bn], c);
                cv.corner3([a0, b1, b0], [an, bn, bn], c);
            }
        }
    }
    if let Some((y, r, half)) = m.dowel {
        let wood = [0.72f32, 0.54, 0.35];
        let bits = 40;
        for i in 0..bits {
            let at = |j: usize| put([half * (2.0 * j as f64 / bits as f64 - 1.0), y, 0.0]);
            cv.tube(at(i), at(i + 1), r * k, true, |u, t, n| {
                let s = (i as f32 + t) * 0.35;
                let grain = 0.96 + 0.05 * ((u * 9.0 + (s * 0.9).sin() * 0.8) * 3.0).sin();
                let v = lit(n) * grain;
                wood.map(|x| x * v)
            });
        }
    }
    // Soft shadows: a place is darker when something stands above it towards the light.
    let reach = m.d * k;
    let taps: Vec<(isize, isize, f32)> = [0.25, 0.45, 0.7, 1.0]
        .iter()
        .flat_map(|&q| {
            let l = reach * q;
            [(-0.6, -0.8), (-0.95, -0.3), (-0.1, -1.0)]
                .map(|(x, y)| ((x * l) as isize, (y * l) as isize, (l * 0.9) as f32))
        })
        .collect();
    let mut out = Rgba::filled(w.max(1), h.max(1), [0, 0, 0, 255]);
    let empty = f32::MIN;
    for y in 0..h.max(1) as usize {
        for x in 0..w.max(1) as usize {
            let mut sum = [0.0f32; 3];
            for sy in 0..ss {
                for sx in 0..ss {
                    let (px, py) = (x * ss + sx, y * ss + sy);
                    let i = py * cw + px;
                    let z = cv.z[i];
                    let mut shade = 1.0;
                    if z > empty {
                        let mut dark = 0.0;
                        for &(tx, ty, rise) in &taps {
                            let (qx, qy) = (px as isize + tx, py as isize + ty);
                            if qx >= 0 && qy >= 0 && (qx as usize) < cw && (qy as usize) < ch {
                                let o = cv.z[qy as usize * cw + qx as usize];
                                if o > z {
                                    dark += ((o - z) / rise.max(1.0)).min(1.0);
                                }
                            }
                        }
                        shade = 1.0 - 0.5 * (dark / 6.0).min(1.0);
                    }
                    for c in 0..3 {
                        sum[c] += cv.rgb[i][c].min(1.0) * shade;
                    }
                }
            }
            let o = (y * w.max(1) as usize + x) * 4;
            for c in 0..3 {
                out.pixels[o + c] = (sum[c] / (ss * ss) as f32 * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}
