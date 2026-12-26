//! Celtic mats and Turk's heads: one cord that goes round and round, over and
//! under itself in turn, until it meets its own beginning.
//!
//! A mat's cord runs like a ball on a billiard table: slanting across, and
//! turning back at each edge. When the numbers across and along share no
//! factor, one cord fills the whole mat; otherwise it would fall into separate
//! rings, so those sizes are stepped over. A Turk's head is the same idea
//! joined up into a ring.

use std::f64::consts::{PI, TAU};

/// Most cords side by side.
pub const MAX_PASSES: usize = 6;

/// The size of a mat or a Turk's head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat {
    /// A mat's loops along its top and down its side.
    pub across: u32,
    pub along: u32,
    /// A Turk's head: cords across the band, and loops round the edge.
    pub leads: u32,
    pub bights: u32,
    /// A Turk's head worn as a bracelet, and the wrist it goes round.
    pub worn: bool,
    pub wrist_mm: f64,
}

impl Default for Mat {
    fn default() -> Self {
        Mat {
            across: 4,
            along: 5,
            leads: 4,
            bights: 9,
            worn: false,
            wrist_mm: 180.0,
        }
    }
}

pub const SIDE: (u32, u32) = (2, 12);
pub const LEADS: (u32, u32) = (3, 8);
pub const BIGHTS: (u32, u32) = (4, 40);

fn share(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        share(b, a % b)
    }
}

/// The next number from `v`, up or down, that one cord can fill with `other`.
/// Stays where it is when there isn't one.
pub fn step(v: u32, other: u32, up: bool, (lo, hi): (u32, u32)) -> u32 {
    let mut n = v;
    loop {
        n = if up { n + 1 } else { n.saturating_sub(1) };
        if n < lo || n > hi {
            return v;
        }
        if share(n, other) == 1 {
            return n;
        }
    }
}

/// `v` itself if one cord can fill it with `other`, or the nearest that can.
pub fn near(v: u32, other: u32, (lo, hi): (u32, u32)) -> u32 {
    let v = v.clamp(lo, hi);
    (0..=hi)
        .flat_map(|k| [v + k, v.saturating_sub(k)])
        .find(|&n| n >= lo && n <= hi && share(n, other) == 1)
        .unwrap_or(v)
}

/// Where a crossing comes along the cord, and whether the cord is on top.
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub at: f64,
    pub over: bool,
    /// The place in the list of the cord's other time through it.
    pub other: usize,
}

/// The middle line of the band of cords, in cord thicknesses.
pub struct Track {
    /// Points about half a thickness apart: place, and how far along (0 to `long`).
    pub pts: Vec<([f64; 2], f64)>,
    pub crossings: Vec<Crossing>,
    pub long: f64,
    /// A worn Turk's head is wrapped round a wrist this far out (its first
    /// number is then the way round, and its second the way across).
    pub round: Option<f64>,
}

/// The room a band of `k` cords takes to go under another.
fn lane(k: usize) -> f64 {
    1.04 * k as f64 + 0.8
}

impl Track {
    /// Where the cord begins: at a place it lies underneath, so that its ends
    /// don't show.
    pub fn start(&self) -> f64 {
        self.crossings.iter().find(|c| !c.over).map_or(0.0, |c| c.at)
    }

    /// What to do at each cord already lying there while laying the first
    /// pass: over (true) or under. It isn't always turn about, because some of
    /// the crossings on the way have nothing to cross yet.
    pub fn turns(&self) -> Vec<bool> {
        let start = self.start();
        let far = |i: usize| (self.crossings[i].at - start).rem_euclid(self.long);
        let mut order: Vec<usize> = (0..self.crossings.len()).collect();
        order.sort_by(|&a, &b| far(a).total_cmp(&far(b)));
        order.retain(|&i| far(self.crossings[i].other) < far(i));
        order.into_iter().map(|i| self.crossings[i].over).collect()
    }

    /// Finds which crossings are the same place, and has the cord go over and
    /// under in turn. On a flat drawing that always works out.
    fn new(pts: Vec<([f64; 2], f64)>, places: Vec<([f64; 2], f64)>, long: f64, round: Option<f64>) -> Track {
        let crossings = places
            .iter()
            .enumerate()
            .map(|(i, &(p, at))| {
                let far = |q: [f64; 2]| {
                    let mut x = (p[0] - q[0]).abs();
                    if let Some(r) = round {
                        x = x.min((x - TAU * r).abs());
                    }
                    x.hypot(p[1] - q[1])
                };
                let other = (0..places.len())
                    .filter(|j| *j != i)
                    .min_by(|&a, &b| far(places[a].0).total_cmp(&far(places[b].0)))
                    .unwrap_or(i);
                Crossing {
                    at,
                    over: i % 2 == 0,
                    other,
                }
            })
            .collect();
        Track {
            pts,
            crossings,
            long,
            round,
        }
    }

    /// A mat `a` loops by `b`, for `k` cords side by side.
    pub fn mat(a: u32, b: u32, k: usize) -> Track {
        // A square of the pattern, and the cord's length across one.
        let side = 2f64.sqrt() * lane(k);
        let (fa, fb) = (a as f64, b as f64);
        let fold = |u: f64, l: f64| l - (u.rem_euclid(2.0 * l) - l).abs();
        let raw = |t: f64| [(fold(t + 0.5, fa) - fa / 2.0) * side, fold(t, fb) * side];
        let total = 2 * a as i64 * b as i64; // whole steps, each across one square
        let turns = |h: i64| {
            // Half steps: whole ones meet the top or bottom, odd ones a side.
            if h.rem_euclid(2) == 0 {
                (h / 2).rem_euclid(b as i64) == 0
            } else {
                ((h + 1) / 2).rem_euclid(a as i64) == 0
            }
        };
        let half = side / 2f64.sqrt();
        // Turns are round. Where two come together, at a corner, they share the room.
        let bend = |h: i64| {
            if turns(h - 1) || turns(h + 1) {
                0.5 * half
            } else {
                0.74 * half
            }
        };
        let place = |t: f64| -> [f64; 2] {
            let h = (2.0 * t).round() as i64;
            if turns(h) {
                let (r, s) = (bend(h), (t - h as f64 / 2.0) * 2.0 * half);
                if s.abs() < r {
                    let p = raw(h as f64 / 2.0);
                    let e = 1e-4;
                    let dir = |a: [f64; 2], b: [f64; 2]| {
                        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
                    };
                    let (i, o) = (dir(raw(h as f64 / 2.0 - e), p), dir(p, raw(h as f64 / 2.0 + e)));
                    let (sn, cn) = ((s + r) / (2.0 * r) * PI / 2.0).sin_cos();
                    return [0, 1].map(|q| p[q] - i[q] * r + i[q] * r * sn + o[q] * r * (1.0 - cn));
                }
            }
            raw(t)
        };
        let steps = (total as f64 * 2.0 * half / 0.45).ceil() as usize;
        let scale = 2.0 * half;
        let pts = (0..=steps)
            .map(|i| {
                let t = total as f64 * i as f64 / steps as f64;
                (place(t), t * scale)
            })
            .collect();
        let places = (0..2 * total)
            .filter(|&h| !turns(h))
            .map(|h| (raw(h as f64 / 2.0), h as f64 / 2.0 * scale))
            .collect();
        Track::new(pts, places, total as f64 * scale, None)
    }

    /// A Turk's head of `l` cords across and `b` loops round. `wrist` makes it
    /// a bracelet with at least that inside radius (in thicknesses).
    pub fn turks_head(l: u32, b: u32, k: usize, wrist: Option<f64>) -> Track {
        let (fl, fb) = (l as f64, b as f64);
        // Loops this far apart leave each cord room to go under the next.
        let apart = 1.36 * lane(k);
        let mut r = apart * fb / TAU;
        let wide = 0.5 * fl * apart;
        if let Some(w) = wrist {
            r = r.max(w + 1.1);
        } else {
            // Flat, the inside loops are the crowded ones, and the middle
            // must stay open.
            r = (r + 0.62 * wide).max(0.5 * wide + 0.6 * k as f64 + 1.2);
        }
        let place = |u: f64| -> [f64; 2] {
            // `u` counts trips across the band.
            let a = PI * fl * u / fb;
            let c = ((PI * u).cos() + 0.07 * (3.0 * PI * u).cos()) / 1.07;
            if wrist.is_some() {
                [r * a, 0.5 * wide * (1.0 + c)]
            } else {
                [(r + 0.5 * wide * c) * a.sin(), -(r + 0.5 * wide * c) * a.cos()]
            }
        };
        let trips = 2.0 * fb;
        // How long it is, then points evenly along it.
        let fine = (trips as usize) * 60;
        let mut far = vec![0.0f64];
        let mut last = place(0.0);
        for i in 1..=fine {
            let p = place(trips * i as f64 / fine as f64);
            far.push(far[i - 1] + (p[0] - last[0]).hypot(p[1] - last[1]));
            last = p;
        }
        let long = far[fine];
        let along = |u: f64| {
            let f = u / trips * fine as f64;
            let i = (f as usize).min(fine - 1);
            far[i] + (far[i + 1] - far[i]) * (f - i as f64)
        };
        let steps = (long / 0.45).ceil() as usize;
        let mut i = 0;
        let mut pts = Vec::with_capacity(steps + 1);
        for q in 0..=steps {
            let want = long * q as f64 / steps as f64;
            while i + 1 < fine && far[i + 1] < want {
                i += 1;
            }
            let f = i as f64 + ((want - far[i]) / (far[i + 1] - far[i]).max(1e-12)).clamp(0.0, 1.0);
            pts.push((place(trips * f / fine as f64), want));
        }
        let round = wrist.map(|_| r);
        let places = (0..(2 * b * l) as usize)
            .filter(|i| i % l as usize != 0)
            .map(|i| {
                let u = i as f64 / fl;
                let mut p = place(u);
                if let Some(r) = round {
                    p[0] = p[0].rem_euclid(TAU * r);
                }
                (p, along(u))
            })
            .collect();
        Track::new(pts, places, long, round)
    }

    /// How high the cord is, from -1 (under) to 1 (over), `s` along it.
    pub fn height(&self, s: f64, k: usize) -> f64 {
        let s = s.rem_euclid(self.long);
        let n = self.crossings.len();
        let i = self.crossings.partition_point(|c| c.at <= s);
        let (a, b) = (&self.crossings[(i + n - 1) % n], &self.crossings[i % n]);
        let from = if i == 0 { a.at - self.long } else { a.at };
        let to = if i == n { b.at + self.long } else { b.at };
        // Level while it's over or under the band, and changing in between.
        let flat = 0.36 * k as f64;
        let f = ((s - from - flat) / (to - from - 2.0 * flat).max(0.3)).clamp(0.0, 1.0);
        let f = f * f * (3.0 - 2.0 * f);
        let up = |o: bool| if o { 1.0 } else { -1.0 };
        up(a.over) + (up(b.over) - up(a.over)) * f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every crossing is met twice, once over and once under.
    #[test]
    fn over_and_under_everywhere() {
        let mut all = Vec::new();
        for a in SIDE.0..=7 {
            for b in SIDE.0..=9 {
                if share(a, b) == 1 {
                    all.push((format!("mat {a}x{b}"), Track::mat(a, b, 1), 2 * a * b - a - b));
                }
            }
        }
        for l in LEADS.0..=7 {
            for b in BIGHTS.0..=16 {
                if share(l, b) == 1 {
                    all.push((format!("ring {l}x{b}"), Track::turks_head(l, b, 1, None), b * (l - 1)));
                    all.push((
                        format!("worn {l}x{b}"),
                        Track::turks_head(l, b, 1, Some(20.0)),
                        b * (l - 1),
                    ));
                }
            }
        }
        for (name, t, count) in all {
            assert_eq!(t.crossings.len() as u32, 2 * count, "{name}");
            for (i, c) in t.crossings.iter().enumerate() {
                assert_eq!(t.crossings[c.other].other, i, "{name}: crossing {i}");
                assert_ne!(t.crossings[c.other].over, c.over, "{name}: crossing {i}");
            }
        }
    }

    #[test]
    fn sizes_step_over_the_ones_that_fall_apart() {
        assert_eq!(step(5, 4, true, SIDE), 7);
        assert_eq!(step(7, 4, false, SIDE), 5);
        assert_eq!(step(2, 5, false, SIDE), 2);
        assert_eq!((near(6, 4, SIDE), near(5, 4, SIDE)), (7, 5));
    }

    #[test]
    fn turns_match_the_crossings() {
        // Each crossing is met once with cord already there.
        let t = Track::mat(4, 7, 1);
        assert_eq!(t.turns().len() * 2, t.crossings.len());
        let s: String = Track::mat(3, 4, 1)
            .turns()
            .iter()
            .map(|&o| if o { 'O' } else { 'U' })
            .collect();
        assert_eq!(s, "OUOUOUOUOUOUOUOUO");
    }
}
