//! Pulls the cords snug. Each cord is a string of points: tension smooths it
//! out, and any two cords closer than their thickness push each other apart.
//! Steps are kept well under a cord's thickness, so cords can't jump through
//! each other and the knots stay the knots they were.

use crate::build::{Bead, Pot, Ring, Strand, Use};

/// Hard things that cords go round.
#[derive(Default)]
pub struct Solids<'a> {
    pub beads: &'a [Bead],
    pub pots: &'a [Pot],
    pub rings: &'a [Ring],
    /// How firmly the cords keep near where they were laid (0: as usual).
    pub hold: f64,
}

/// Points along a cord, as a part of its thickness.
pub const STEP: f64 = 0.4;
/// Neighbours along the same cord that are allowed to be close.
const NEAR: usize = 4;

pub fn relax(strands: &mut [Strand], solids: &Solids, d: f64, rounds: usize) {
    settle(
        strands,
        solids,
        d,
        rounds,
        if solids.hold > 0.0 { solids.hold } else { 0.012 },
    );
}

/// Pulls one cord tight between its ends, without keeping it near where it was.
pub fn pull(pts: &mut Vec<[f64; 3]>, d: f64, rounds: usize) {
    let mut s = [Strand {
        pts: std::mem::take(pts),
        rgb: [0; 3],
        extra: false,
        piece: None,
        job: Use::Tie,
    }];
    settle(&mut s, &Solids::default(), d, rounds, 0.0);
    let [s] = s;
    *pts = s.pts;
}

fn settle(strands: &mut [Strand], solids: &Solids, d: f64, rounds: usize, hold: f64) {
    let mut p: Vec<[f64; 3]> = Vec::new();
    let mut own: Vec<(usize, usize, bool)> = Vec::new(); // cord, place, held still
    for (c, s) in strands.iter().enumerate() {
        let n = s.pts.len();
        for (i, &q) in s.pts.iter().enumerate() {
            p.push(q);
            own.push((c, i, i == 0 || i + 1 == n));
        }
    }
    let home = p.clone();
    let mut order: Vec<usize> = (0..p.len()).collect();
    for round in 0..rounds {
        // Tension (eased off at the end, so touching cords settle).
        let pull = [0.30, 0.30, 0.30, 0.30, 0.10, 0.02][(round * 6 / rounds).min(5)];
        let old = p.clone();
        for i in 0..p.len() {
            if own[i].2 {
                continue;
            }
            for k in 0..3 {
                let mid = (old[i - 1][k] + old[i + 1][k]) / 2.0 - old[i][k];
                let back = home[i][k] - old[i][k];
                p[i][k] += (pull * mid + hold * back).clamp(-0.15 * d, 0.15 * d);
            }
        }
        // Cords push apart. They're sorted into rows one thickness high and
        // deep, and from left to right in each, so only near ones are compared.
        const DEEP: i64 = 1 << 12;
        let cell = |v: f64| (v / d).floor().clamp(-2000.0, 2000.0) as i64;
        let row: Vec<i64> = p
            .iter()
            .map(|q| (q[1] / d).floor() as i64 * DEEP + cell(q[2]))
            .collect();
        order.sort_by(|&a, &b| row[a].cmp(&row[b]).then(p[a][0].total_cmp(&p[b][0])));
        let mut push = vec![[0.0f64; 4]; p.len()];
        let mut touch = |a: usize, b: usize| {
            let (dx, dy, dz) = (p[b][0] - p[a][0], p[b][1] - p[a][1], p[b][2] - p[a][2]);
            let l2 = dx * dx + dy * dy + dz * dz;
            if l2 >= d * d || (own[a].0 == own[b].0 && own[a].1.abs_diff(own[b].1) <= NEAR) {
                return;
            }
            let l = l2.sqrt().max(1e-6);
            let f = 0.5 * (d - l) / l;
            for (j, v) in [dx, dy, dz].into_iter().enumerate() {
                push[a][j] -= f * v;
                push[b][j] += f * v;
            }
            push[a][3] += 1.0;
            push[b][3] += 1.0;
        };
        let rows: Vec<&[usize]> = order.chunk_by(|&a, &b| row[a] == row[b]).collect();
        let mut next = [0; 4];
        for (k, here) in rows.iter().enumerate() {
            for (i, &a) in here.iter().enumerate() {
                for &b in here[i + 1..].iter().take_while(|&&b| p[b][0] - p[a][0] < d) {
                    touch(a, b);
                }
            }
            // The rows after this one that touch it.
            for (at, step) in next.iter_mut().zip([1, DEEP - 1, DEEP, DEEP + 1]) {
                let want = row[here[0]] + step;
                *at = (*at).max(k);
                while *at < rows.len() && row[rows[*at][0]] < want {
                    *at += 1;
                }
                let Some(there) = rows.get(*at).filter(|r| row[r[0]] == want) else {
                    continue;
                };
                let mut from = 0;
                for &a in here.iter() {
                    while from < there.len() && p[there[from]][0] <= p[a][0] - d {
                        from += 1;
                    }
                    for &b in there[from..].iter().take_while(|&&b| p[b][0] - p[a][0] < d) {
                        touch(a, b);
                    }
                }
            }
        }
        for (i, f) in push.iter().enumerate() {
            if f[3] > 0.0 && !own[i].2 {
                let w = 1.5 / f[3].max(1.5);
                for k in 0..3 {
                    p[i][k] += (f[k] * w).clamp(-0.2 * d, 0.2 * d);
                }
            }
        }
        // Cords beside a bead stay outside it.
        for b in solids.beads.iter().filter(|b| !b.button) {
            for (i, q) in p.iter_mut().enumerate() {
                if own[i].2 || b.through.contains(&own[i].0) {
                    continue;
                }
                // A long or flat bead is measured as if squeezed into a ball.
                let k = (b.r + d / 2.0) / (b.long + d / 2.0);
                let v = [q[0] - b.c[0], (q[1] - b.c[1]) * k, q[2] - b.c[2]];
                let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
                let r = b.r + d / 2.0;
                if l < r {
                    let f = ((r - l) / l).min(0.3 * d / l);
                    (0..3).for_each(|k| q[k] += v[k] * f);
                }
            }
        }
        for (i, q) in p.iter_mut().enumerate() {
            if own[i].2 {
                continue;
            }
            for pot in solids.pots {
                let (far, need) = (q[0].hypot(q[2]).max(1e-6), pot.radius(q[1]) + d / 2.0);
                if q[1] > pot.top - d / 2.0 && q[1] < pot.top + pot.tall + d / 2.0 && far < need {
                    // Out through the side, or down from under it, whichever is nearer.
                    let down = pot.top + pot.tall + d / 2.0 - q[1];
                    if down < need - far {
                        q[1] += down.min(0.3 * d);
                    } else {
                        let f = (need - far).min(0.3 * d) / far;
                        q[0] += q[0] * f;
                        q[2] += q[2] * f;
                    }
                }
            }
            for ring in solids.rings {
                let far = q[0].hypot(q[1]).max(1e-6);
                let v = [q[0] - q[0] / far * ring.r, q[1] - q[1] / far * ring.r, q[2] - ring.z];
                let l = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-6);
                let need = ring.thick + d / 2.0;
                if l < need {
                    let f = (need - l).min(0.3 * d) / l;
                    (0..3).for_each(|k| q[k] += v[k] * f);
                }
            }
        }
    }
    let mut it = p.into_iter();
    for s in strands {
        s.pts.iter_mut().for_each(|q| *q = it.next().unwrap());
    }
}

/// The closest any two cords come, in cord thicknesses (1 is just touching).
/// Points inside beads don't count: they are squeezed together there.
pub fn closest(strands: &[Strand], beads: &[Bead], d: f64) -> f64 {
    let mut all: Vec<([f64; 3], usize, usize)> = Vec::new();
    // Thread is drawn right on the cord.
    let cords = strands.iter().filter(|s| s.job != Use::Stitch);
    for (c, s) in cords.enumerate() {
        all.extend(s.pts.iter().enumerate().map(|(i, &p)| (p, c, i)));
    }
    all.retain(|(p, ..)| {
        !beads
            .iter()
            .any(|b| (0..3).map(|k| (p[k] - b.c[k]).powi(2)).sum::<f64>() < (b.r.max(b.long) + d).powi(2))
    });
    all.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    let mut best = f64::MAX;
    for (k, a) in all.iter().enumerate() {
        for b in &all[k + 1..] {
            if b.0[1] - a.0[1] >= d {
                break;
            }
            if a.1 == b.1 && a.2.abs_diff(b.2) <= NEAR {
                continue;
            }
            best = best.min((0..3).map(|k| (a.0[k] - b.0[k]).powi(2)).sum::<f64>().sqrt() / d);
        }
    }
    best
}
