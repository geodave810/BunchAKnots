//! Turns a design into the 3D path of every cord.
//!
//! The cords are followed all the way down: each section takes them in the
//! order the last one left them, and a cord can be a core cord in one knot and
//! a tying cord in the next. Everything is in millimetres: x to the right, y
//! down, z towards you.
//!
//! The over-and-under idea comes from the braided and Celtic weave cuffs in
//! Bunch-a-Beads; here it works for any number of cords.

use crate::design::Photo;
use crate::design::{Colors, Design, Dir, Kind, Section, Shape, Top};
use crate::friendship::{self, Chart};
use crate::mat::Track;
use crate::relax;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Strand {
    pub pts: Vec<[f64; 3]>,
    pub rgb: [u8; 3],
    /// A separate piece (a wrap), not one of the design's cords.
    pub extra: bool,
    /// Strands with the same number are one piece of cord. None: cord from
    /// elsewhere in the piece, drawn but not cut.
    pub piece: Option<usize>,
    pub job: Use,
}

impl Strand {
    /// How thick it is, as a part of the design's cord.
    pub fn thick(&self) -> f64 {
        if self.job == Use::Stitch {
            0.2
        } else {
            1.0
        }
    }
    pub fn length(&self) -> f64 {
        self.pts.windows(2).map(|w| dist(w[0], w[1])).sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bead {
    pub c: [f64; 3],
    pub r: f64,
    pub rgb: [u8; 3],
    /// The cords going through it.
    pub through: Vec<usize>,
    /// The step it is put on at.
    pub step: usize,
    /// A flat button facing you, not a round bead.
    pub button: bool,
    /// Half its length along the hole (`r` for a round one).
    pub long: f64,
    pub photo: Option<Arc<Photo>>,
}

/// A plant pot, standing round the middle line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pot {
    pub top: f64,
    pub tall: f64,
    /// Its radius at the top and at the bottom.
    pub wide: f64,
    pub narrow: f64,
    pub rgb: [u8; 3],
    pub step: usize,
}

impl Pot {
    /// How much of the height the thicker rim takes.
    pub const LIP: f64 = 0.17;
    /// Its radius at height `y`.
    pub fn radius(&self, y: f64) -> f64 {
        let f = ((y - self.top) / self.tall).clamp(0.0, 1.0);
        if f < Self::LIP {
            self.wide
        } else {
            self.wide * 0.95 + (self.narrow - self.wide * 0.95) * (f - Self::LIP) / (1.0 - Self::LIP)
        }
    }
}

/// What a separate cord is for, which is how it's cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// A piece of its own.
    Tie,
    /// Yarn for weaving, worked from a ball.
    Weave,
    /// One of many short pieces, in this section.
    Fringe(usize),
    /// Sewing thread, much thinner than the cord.
    Stitch,
}

/// A ring to hang from, with its middle at (0, 0, z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub r: f64,
    pub thick: f64,
    pub z: f64,
}

/// One move of one cord (or a few together), for the animation.
#[derive(Clone, Debug)]
pub struct Step {
    pub caption: String,
    pub section: usize,
    /// How far each cord has got when it's done (a place in its points).
    pub upto: Vec<usize>,
}

/// The finished piece.
#[derive(Clone, Debug)]
pub struct Model {
    pub d: f64,
    pub strands: Vec<Strand>,
    pub beads: Vec<Bead>,
    pub pots: Vec<Pot>,
    pub rings: Vec<Ring>,
    pub steps: Vec<Step>,
    /// The dowel: its middle height, radius and half its length.
    pub dowel: Option<(f64, f64, f64)>,
    /// Where each section starts and ends, down the piece.
    pub spans: Vec<(f64, f64)>,
    /// Sections left out because there are too few cords.
    pub skipped: Vec<usize>,
    /// The cords, from the left, as they come to each section.
    pub arrive: Vec<Vec<usize>>,
    /// The knots of each friendship pattern, and its section.
    pub charts: Vec<(usize, Chart)>,
    /// Where the piece ends when it's worn, if cords carry on past that
    /// (a sliding knot, or the button that goes through a loop).
    pub worn_end: Option<f64>,
    /// Basket reed stands up by itself, where cord hangs down.
    pub stiff: bool,
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// A cord tied twice round one held across it: the ends lie under the slanting
/// part at the back, and the front shows two bars.
const HITCH: [(f64, f64, f64); 13] = [
    (0.12, -1.0, -0.75),
    (-0.2, -0.1, -1.0),
    (-0.5, 0.85, -0.5),
    (-0.52, 0.55, 0.8),
    (-0.52, -0.5, 0.85),
    (-0.62, -0.95, -0.7),
    (-0.1, -0.1, -2.0),
    (0.55, 0.85, -1.0),
    (0.52, 0.6, 0.75),
    (0.52, -0.5, 0.85),
    (0.5, -0.9, -0.5),
    (0.2, 0.1, -1.0),
    (-0.12, 1.0, -0.75),
];

/// A flat place in space to tie knots on: its middle, and which way right,
/// down and out from it are.
#[derive(Clone, Copy)]
struct Frame {
    o: [f64; 3],
    right: [f64; 3],
    down: [f64; 3],
    out: [f64; 3],
}

impl Frame {
    /// At `o`, on something that faces away from the middle line at angle `a`,
    /// going `down`.
    fn facing(o: [f64; 3], a: f64, down: [f64; 3]) -> Frame {
        let l = dist(down, [0.0; 3]).max(1e-9);
        let y = down.map(|v| v / l);
        let x = [a.sin(), 0.0, -a.cos()];
        let out = [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
        ];
        Frame {
            o,
            right: x,
            down: y,
            out,
        }
    }
}

/// How far apart hanging cords are where yarn is woven through them.
pub const YARN_GAP: f64 = 2.1;

/// How far below its start a net bag's first knots are, in its radius.
pub(crate) const BAG_NECK: f64 = 0.75;

/// How big a full net bag is, from the middle out. The knots need room.
pub(crate) fn bag_radius(s: &Section, n: usize, d: f64) -> f64 {
    (s.bag.wide_mm / PI).max(n as f64 / 4.0 * 4.6 * d / TAU / 0.62)
}

/// Space for a row of twining, which is two weavers deep, in thicknesses.
const TWINE: f64 = 1.85;

/// The shape of a basket: a flat base, a rounded corner and straight sides.
/// Places on it are measured along it from the middle of the base, in mm.
#[derive(Clone, Copy)]
struct Shell {
    /// The flat part's radius, the corner's radius, and how far it bends.
    flat: f64,
    corner: f64,
    bend: f64,
    /// How far the weaving has got.
    edge: f64,
    /// Which stakes the next row goes outside.
    odd: usize,
    done: bool,
}

impl Shell {
    fn new(b: &crate::design::Basket, d: f64) -> Shell {
        let (corner, bend) = (3.0 * d, (90.0 - b.lean.clamp(0.0, 50.0)).to_radians());
        Shell {
            // Bigger than this would be too many rows to draw.
            flat: (b.wide_mm / 2.0 - corner * bend.sin()).clamp(0.0, 45.0 * d),
            corner,
            bend,
            edge: 0.0,
            odd: 0,
            done: false,
        }
    }
    /// How far out and how high a place is, and which way is out of the basket.
    fn at(&self, s: f64) -> (f64, f64, f64, f64) {
        let a = ((s - self.flat) / self.corner).clamp(0.0, self.bend);
        let (sn, cn) = a.sin_cos();
        let past = (s - self.flat - self.corner * a).max(0.0);
        let r = s.min(self.flat) + self.corner * sn + past * cn;
        (r, self.corner * (1.0 - cn) + past * sn, sn, -cn)
    }
    /// A place in space: `s` along, at angle `a`, `off` mm out from it.
    fn put(&self, s: f64, a: f64, off: f64) -> [f64; 3] {
        let (r, h, nr, nh) = self.at(s);
        let r = r + nr * off;
        [r * a.cos(), -h - nh * off, r * a.sin()]
    }
}

struct Builder {
    d: f64,
    n: usize,
    /// Control points for each cord (extra pieces after the design's cords).
    ctl: Vec<Vec<[f64; 3]>>,
    rgb: Vec<[u8; 3]>,
    /// Which cord is at each place across, from the left.
    order: Vec<usize>,
    y: f64,
    /// Caption, section, and how many control points each cord has by then.
    marks: Vec<(String, usize, Vec<usize>)>,
    beads: Vec<Bead>,
    pots: Vec<Pot>,
    /// Where knots are being tied, when it's not straight down the front.
    frame: Option<Frame>,
    /// Leaves out captions (several small moves share one).
    quiet: bool,
    /// Loose cords hang in a round bunch, not side by side.
    round: bool,
    section: usize,
    /// How far apart cords hang, in thicknesses: wider when there are
    /// half-hitch bars, so the piece keeps one width.
    hang: f64,
    net: f64,
    /// Which piece each extra cord is (after the design's cords).
    extras: Vec<Option<usize>>,
    /// Set by a sliding knot: nothing can be worked after it.
    worn_end: Option<f64>,
    charts: Vec<(usize, Chart)>,
    /// What the extra cords being added are for, and what each one was for.
    job: Use,
    jobs: Vec<Use>,
    /// The last section was woven yarn, so the next goes right up against it.
    snug: bool,
    /// Which cords the next row goes over: it changes with every row.
    shed: usize,
    /// Rows of fringe still to come, which hang under the ones above.
    fringes: usize,
    /// The basket being made.
    basket: Option<Shell>,
}

impl Builder {
    /// Adds a point to a cord, in cord thicknesses across and towards you.
    fn to(&mut self, cord: usize, x: f64, y: f64, z: f64) {
        let p = match &self.frame {
            None => [x * self.d, y, z * self.d],
            Some(f) => [0, 1, 2].map(|k| f.o[k] + f.right[k] * x * self.d + f.down[k] * y + f.out[k] * z * self.d),
        };
        self.ctl[cord].push(p);
    }
    /// A new strand that isn't one of the design's cords.
    fn extra(&mut self, rgb: [u8; 3], piece: Option<usize>) -> usize {
        self.ctl.push(vec![]);
        self.rgb.push(rgb);
        self.extras.push(piece);
        self.jobs.push(self.job);
        self.ctl.len() - 1
    }
    /// Places for `n` cords bunched together, from left to right, and the
    /// radius of the bunch, in thicknesses.
    fn bunch(n: usize) -> (Vec<(f64, f64)>, f64) {
        let mut spots: Vec<(f64, f64)> = (0..n)
            .map(|i| {
                let inner = if n == 1 || n >= 6 { 0.0 } else { 0.5 };
                let r = 0.6 * (i as f64 + inner).sqrt();
                let a = i as f64 * 2.399_963;
                (r * a.cos(), r * a.sin())
            })
            .collect();
        // Squeezed in towards the middle until they touch, as when it's pulled tight.
        for _ in 0..400 {
            spots.iter_mut().for_each(|s| *s = (s.0 * 0.985, s.1 * 0.985));
            for _ in 0..6 {
                for i in 0..n {
                    for j in i + 1..n {
                        let (x, z) = (spots[j].0 - spots[i].0, spots[j].1 - spots[i].1);
                        let l = x.hypot(z).max(1e-6);
                        if l < 1.0 {
                            let f = (1.0 - l) / l / 2.0;
                            spots[i] = (spots[i].0 - x * f, spots[i].1 - z * f);
                            spots[j] = (spots[j].0 + x * f, spots[j].1 + z * f);
                        }
                    }
                }
            }
        }
        let r = spots.iter().map(|s| s.0.hypot(s.1)).fold(0.0, f64::max) + 0.5;
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        (spots, r)
    }
    /// Puts the cords in the order that takes each to a place in the bunch on
    /// the side it's already on, so that they don't tangle on the way.
    fn gather(&mut self, spots: &[(f64, f64)]) {
        let n = spots.len();
        let mut from: Vec<(f64, f64)> = self
            .order
            .iter()
            .map(|&c| {
                self.ctl[c]
                    .last()
                    .map_or((0.0, 0.0), |p| (p[0] / self.d, p[2] / self.d))
            })
            .collect();
        // Spread out as much as the bunch is, each way, to compare them.
        let spread = |v: &mut dyn Iterator<Item = f64>| (v.map(|x| x * x).sum::<f64>() / n as f64).sqrt();
        let (sx, sz) = (
            spread(&mut from.iter().map(|p| p.0)),
            spread(&mut from.iter().map(|p| p.1)),
        );
        let (tx, tz) = (
            spread(&mut spots.iter().map(|p| p.0)),
            spread(&mut spots.iter().map(|p| p.1)),
        );
        for p in &mut from {
            *p = (p.0 * tx / sx.max(1e-6), if sz > 0.05 { p.1 * tz / sz } else { 0.0 });
        }
        let far = |i: usize, j: usize| (from[i].0 - spots[j].0).powi(2) + (from[i].1 - spots[j].1).powi(2);
        let mut who: Vec<usize> = (0..n).collect();
        who.sort_by(|&a, &b| from[a].0.total_cmp(&from[b].0));
        // Trade places while that shortens the way.
        for _ in 0..50 {
            let mut better = false;
            for a in 0..n {
                for b in a + 1..n {
                    if far(who[a], b) + far(who[b], a) + 1e-9 < far(who[a], a) + far(who[b], b) {
                        who.swap(a, b);
                        better = true;
                    }
                }
            }
            if !better {
                break;
            }
        }
        self.order = who.into_iter().map(|i| self.order[i]).collect();
    }
    fn mark(&mut self, caption: impl Into<String>) {
        if self.quiet {
            return;
        }
        let at = self.ctl.iter().map(Vec::len).collect();
        self.marks.push((caption.into(), self.section, at));
    }
    /// All the cords hanging side by side.
    fn rest(&mut self) {
        if self.round {
            let (spots, _) = Self::bunch(self.n);
            self.gather(&spots);
            for (c, (x, z)) in self.order.clone().into_iter().zip(spots) {
                self.to(c, x * 1.04, self.y, z * 1.04);
            }
            return;
        }
        let gap = self.hang;
        for (i, c) in self.order.clone().into_iter().enumerate() {
            self.to(c, (i as f64 - (self.n as f64 - 1.0) / 2.0) * gap, self.y, 0.0);
        }
    }
    /// The middles of `m` groups side by side, `w` thicknesses each, with
    /// `left` cords over at the right-hand side.
    fn centres(m: usize, w: f64) -> Vec<f64> {
        (0..m).map(|k| (k as f64 - (m as f64 - 1.0) / 2.0) * w).collect()
    }

    /// Half a square knot round a core `hw` thicknesses to each side of `cx`.
    /// `front` crosses in front from side `-s` to `s`; `back` goes over its
    /// end, behind the core and up through the loop. `turn` twists it.
    #[allow(clippy::too_many_arguments)]
    fn half_knot(&mut self, front: usize, back: usize, cx: f64, hw: f64, s: f64, p: f64, turn: f64, core: &str) {
        let (d, y) = (self.d, self.y);
        let (ct, st) = (turn.cos(), turn.sin());
        let put = |b: &mut Builder, cord: usize, x: f64, dy: f64, z: f64| {
            b.to(cord, cx + x * ct + z * st, y + dy * p * d, -x * st + z * ct);
        };
        let e = hw * 0.65;
        for (x, dy, z) in [
            (-s * (hw + 0.9), -0.06, 0.15),
            (-s * e, 0.0, 1.0),
            (s * e, 0.0, 1.0),
            (s * (hw + 0.9), 0.06, 0.15),
            (s * (hw + 1.45), 0.45, 0.0),
        ] {
            put(self, front, x, dy, z);
        }
        let side = |v: f64| if v < 0.0 { "left" } else { "right" };
        self.mark(format!("Take the {} cord across the front of the {core}.", side(-s)));
        for (x, dy, z) in [
            (s * (hw + 1.0), 0.0, 1.1),
            (s * (hw + 0.75), 0.42, 0.1),
            (s * e, 0.15, -1.0),
            (-s * e, -0.15, -1.0),
            (-s * (hw + 0.75), -0.42, 0.1),
            (-s * (hw + 1.0), 0.0, 1.1),
            (-s * (hw + 1.1), 0.45, 1.1),
        ] {
            put(self, back, x, dy, z);
        }
        self.mark(format!(
            "Take the {} cord over its end, behind the {core} and up through the loop on the {}. Pull snug.",
            side(s),
            side(-s)
        ));
    }

    /// Cords standing in the middle of a group, at the present height.
    fn cores(&mut self, cords: &[usize], cx: f64) {
        for (j, &c) in cords.iter().enumerate() {
            self.to(c, cx + j as f64 - (cords.len() as f64 - 1.0) / 2.0, self.y, 0.0);
        }
    }

    /// Cords left out of the groups hang down the right-hand side.
    fn spare(&mut self, from: usize, x: f64) {
        for (j, c) in self.order[from..].to_vec().into_iter().enumerate() {
            self.to(c, x + 0.6 + 1.2 * j as f64, self.y, 0.0);
        }
    }

    /// A run of square knots or half knots with `cords`, straight down.
    fn sennit(&mut self, cords: &mut [usize], count: usize, spiral: bool) {
        let g = cords.len();
        let hw = (g as f64 - 2.0) / 2.0;
        let halves = if spiral { count } else { 2 * count };
        for h in 0..halves {
            self.cores(&cords[1..g - 1], 0.0);
            let left = spiral || h % 2 == 0;
            let turn = if spiral { h as f64 * PI / 5.0 } else { 0.0 };
            let (front, back) = if left {
                (cords[0], cords[g - 1])
            } else {
                (cords[g - 1], cords[0])
            };
            self.half_knot(
                front,
                back,
                0.0,
                hw,
                if left { 1.0 } else { -1.0 },
                1.4,
                turn,
                "core cords",
            );
            cords.swap(0, g - 1);
            self.y += 1.4 * self.d;
        }
        if spiral && halves > 0 && ((halves - 1) as f64 * PI / 5.0).cos() < 0.0 {
            cords.swap(0, g - 1);
        }
    }

    /// A mat or a Turk's head: every cord follows the same path, side by side.
    fn mat(&mut self, s: &Section) {
        let (d, k, m) = (self.d, self.n, s.mat);
        let t = if s.kind == Kind::Mat {
            Track::mat(m.across, m.along, k)
        } else {
            Track::turks_head(m.leads, m.bights, k, m.worn.then_some(m.wrist_mm / TAU / d))
        };
        let top = t.pts.iter().map(|p| p.0[1]).fold(f64::MAX, f64::min);
        let n = t.pts.len() - 1;
        // The ends meet where the cord is underneath, so they don't show.
        let under = t.start();
        let first = t.pts.partition_point(|p| p.1 < under) % n;
        let start = t.pts[first].1;
        // The way round, and the crossings in the order they come.
        let far = |at: f64| (at - start).rem_euclid(t.long);
        let mut order: Vec<usize> = (0..t.crossings.len()).collect();
        order.sort_by(|&a, &b| far(t.crossings[a].at).total_cmp(&far(t.crossings[b].at)));
        // Captions: what to do at each crossing, once there's a cord to cross.
        let mut said: Vec<(f64, &str)> = Vec::new();
        for &i in &order {
            let c = &t.crossings[i];
            let laid = far(t.crossings[c.other].at) < far(c.at);
            let what = match (laid, c.over) {
                (true, true) => "Go over the cord you come to.",
                (true, false) => "Go under the cord you come to.",
                _ => "Lay the cord in curves like the picture, on a board you can pin it to.",
            };
            let at = far(c.at) + 0.5 * (k as f64 + 1.0);
            match said.last_mut() {
                Some(l) if !laid && l.1 == what => l.0 = at,
                _ => said.push((at, what)),
            }
        }
        for j in 0..k {
            let c = self.order[j];
            let side = (j as f64 - (k as f64 - 1.0) / 2.0) * 1.03;
            let mut next = 0;
            for i in 0..=n {
                let q = (first + i) % n;
                let along = if i == n { t.long } else { far(t.pts[q].1) };
                // The two ends stop just short of each other.
                if along < 0.3 || along > t.long - 0.3 {
                    continue;
                }
                let (a, b) = (t.pts[(q + n - 1) % n].0, t.pts[(q + 1) % n].0);
                let mut dir = [b[0] - a[0], b[1] - a[1]];
                if let Some(r) = t.round {
                    // Past the end of the way round, it's the beginning again.
                    let turn = TAU * r;
                    dir[0] -= turn * (dir[0] / turn).round();
                }
                let l = dir[0].hypot(dir[1]).max(1e-9);
                let (nx, ny) = (-dir[1] / l, dir[0] / l);
                let p = t.pts[q].0;
                let (x, y) = (p[0] + nx * side, p[1] + ny * side - top);
                let up = 0.52 * t.height(t.pts[q].1, k);
                match t.round {
                    None => self.to(c, x, y * d, up),
                    Some(r) => {
                        let (sn, cn) = (x / r).sin_cos();
                        self.to(c, (r + up) * sn, y * d, (r + up) * cn);
                    }
                }
                while j == 0 && next + 1 < said.len() && along > said[next].0 {
                    self.mark(said[next].1);
                    next += 1;
                }
                if j > 0 && i % (n / 8 + 1) == n / 8 {
                    self.mark(format!(
                        "Pass {}: follow the first one all the way round, keeping beside it.",
                        j + 1
                    ));
                }
            }
            self.mark(if j + 1 < k {
                "Come back to where you began."
            } else {
                "Work the slack out a little at a time, then sew or glue the ends together underneath."
            });
        }
        self.y = t.pts.iter().map(|p| p.0[1]).fold(f64::MIN, f64::max) * d - top * d;
    }

    /// A row of square knots in the round, each with 2 cords from one group and
    /// 2 from the next. `round` holds each group's angle and its cords from the
    /// left; the knots go at height `y` on something of this radius.
    fn net_row(
        &mut self,
        round: &[(f64, Vec<usize>)],
        radius: &dyn Fn(f64) -> f64,
        was: f64,
        y: f64,
        caption: &dyn Fn(usize) -> String,
    ) -> Vec<(f64, Vec<usize>)> {
        let d = self.d;
        let m = round.len();
        let part = TAU / m as f64;
        let on = |b: &mut Builder, c: usize, a: f64, y: f64, off: f64, right: f64| {
            let r = radius(y) + off * d;
            let a = a - right * d / r;
            b.ctl[c].push([r * a.cos(), y, r * a.sin()]);
        };
        let mut next = Vec::with_capacity(m);
        for k in 0..m {
            let (a, ref l) = round[k];
            let (_, ref r) = round[(k + m - 1) % m];
            let to = a - part / 2.0;
            let mut c = vec![l[2], l[3], r[0], r[1]];
            for (i, &q) in c.iter().enumerate() {
                let (from, side) = if i < 2 { (a, 1.0) } else { (a - part, -1.0) };
                for f in [0.3, 0.6, 0.85] {
                    on(
                        self,
                        q,
                        from - side * f * part / 2.0,
                        was + (y - was - 2.0 * d) * f,
                        0.75,
                        (i as f64 - 1.5) * f,
                    );
                }
            }
            let slope = (radius(y + 1.0) - radius(y - 1.0)) / 2.0;
            let r = radius(y) + 1.65 * d;
            self.frame = Some(Frame::facing(
                [r * to.cos(), y, r * to.sin()],
                to,
                [slope * to.cos(), 1.0, slope * to.sin()],
            ));
            self.y = -0.7 * d;
            self.quiet = true;
            self.sennit(&mut c, 1, false);
            self.quiet = false;
            self.frame = None;
            for (i, &q) in c.iter().enumerate() {
                on(self, q, to, y + 2.9 * d, 1.0, (i as f64 - 1.5) * 1.1);
            }
            self.mark(caption(k));
            next.push((to, c));
        }
        next
    }

    /// A net bag, from its handles or a gathering at the top down to a
    /// gathering at the bottom.
    fn bag(&mut self, s: &Section, count: usize) {
        let (d, n) = (self.d, self.n);
        let m = n / 4;
        let part = TAU / m as f64;
        let wide = bag_radius(s, n, d);
        let tall = s.bag.tall_mm.max(count as f64 * 7.0 * d / 0.86);
        // Four cords to a group, going round from the right-hand side.
        let mut round: Vec<(f64, Vec<usize>)> = Vec::with_capacity(m);
        let start = self.y;
        if self.section == 0 && self.marks.len() == 2 {
            let half = m / 2;
            for k in 0..m {
                let a = part * (k as f64 + 0.5);
                // The back is counted from the left too, but faces away.
                let g = if k < half { half - 1 - k } else { k };
                let mut c = self.order[4 * g..4 * g + 4].to_vec();
                if k >= half {
                    c.reverse();
                }
                round.push((a, c));
            }
        } else {
            let (spots, big) = Self::bunch(n);
            self.y += 1.0 * d;
            self.gather(&spots);
            for (i, &(x, z)) in spots.iter().enumerate() {
                let c = self.order[i];
                self.to(c, x, self.y, z);
            }
            let mut wanted = Vec::with_capacity(n);
            for k in 0..m {
                let (sn, cn) = (part * (k as f64 + 0.5)).sin_cos();
                for i in 0..4 {
                    let side = (i as f64 - 1.5) * 0.4;
                    wanted.push((0.62 * big * cn + side * sn, 0.62 * big * sn - side * cn));
                }
            }
            self.gather(&wanted);
            for k in 0..m {
                round.push((part * (k as f64 + 0.5), self.order[4 * k..4 * k + 4].to_vec()));
            }
        }
        let rim = start + BAG_NECK * wide + 4.0 * d;
        let radius = |y: f64| {
            let t = ((y - rim) / tall).clamp(0.0, 1.0);
            wide * if t < 0.35 {
                0.8 + 0.2 * (t / 0.35 * PI / 2.0).sin()
            } else {
                (1.0 - 0.93 * ((t - 0.35) / 0.65).powi(2)).sqrt()
            }
        };
        // The first knots hold the folded cords in place.
        for (k, (a, c)) in round.iter_mut().enumerate() {
            let r = radius(rim) + 0.5 * d;
            self.frame = Some(Frame::facing([r * a.cos(), rim, r * a.sin()], *a, [0.0, 1.0, 0.0]));
            self.y = -0.7 * d;
            self.quiet = true;
            self.sennit(c, 1, false);
            self.quiet = false;
            self.y = 2.9 * d;
            self.cores(c, 0.0);
            self.frame = None;
            self.mark(format!(
                "First row, knot {} of {m}: tie a square knot with the next 4 cords.",
                k + 1
            ));
        }
        let mut was = rim + 2.9 * d;
        for row in 0..count {
            let y = rim + 0.86 * tall * (row as f64 + 1.0) / count as f64;
            round = self.net_row(&round, &radius, was, y, &|k| {
                format!(
                    "Net row {} of {count}, knot {} of {m}: tie a square knot with 2 cords from one knot above and 2 from the next.",
                    row + 1,
                    k + 1
                )
            });
            was = y + 2.9 * d;
        }
        let (spots, big) = Self::bunch(n);
        self.y = (rim + tall).max(was + 4.0 * d) + big * d;
        let mut all: Vec<usize> = Vec::new();
        for (a, c) in &round {
            for (i, &c) in c.iter().enumerate() {
                let r = 0.6 * radius(was).max(1.6 * big * d);
                let a = a - (i as f64 - 1.5) * 1.05 * d / r.max(d);
                self.ctl[c].push([r * a.cos(), was + 0.6 * (self.y - was), r * a.sin()]);
                all.push(c);
            }
        }
        self.order = all;
        self.gather(&spots);
        for q in [0.0, 1.5] {
            for (i, &(x, z)) in spots.iter().enumerate() {
                let c = self.order[i];
                self.to(c, x, self.y + q * d, z);
            }
        }
        self.y += 1.5 * d;
        self.mark("Gather all the cords at the bottom of the bag.");
    }

    /// Where stake `i` is, `s` mm from the middle: its angle, its real
    /// distance and how far out of the base it lies. The spokes start as four
    /// arms and spread out evenly from there.
    fn stake(&self, i: usize, s: f64) -> (f64, f64, f64) {
        let (d, k) = (self.d, self.n / 4);
        let side = (i % k) as f64 - (k as f64 - 1.0) / 2.0;
        let mid = (i / k) as f64 * PI / 2.0;
        let t = side * 1.05 * d;
        let from = Self::arms_end(k) * d;
        let f = ((s - from) / (0.55 * k as f64 * d + 2.0 * d)).clamp(0.0, 1.0);
        let f = f * f * (3.0 - 2.0 * f);
        let a = t.atan2(s) * (1.0 - f) + side * TAU / self.n as f64 * f;
        let level = if i / k % 2 == 0 { 0.52 } else { -0.52 };
        (mid + a, s.hypot(t) * (1.0 - f) + s * f, level * (1.0 - f))
    }
    /// Where the weaving round four arms of `k` spokes stops, in thicknesses.
    fn arms_end(k: usize) -> f64 {
        0.52 * k as f64 + 1.0 + 2.0 * TWINE
    }
    fn put_stake(&mut self, i: usize, s: f64, off: f64) {
        let shell = self.basket.unwrap();
        let (a, r, level) = self.stake(i, s);
        self.ctl[i].push(shell.put(r, a, (level + off) * self.d));
    }
    /// A weaver's place beside stake `i`: `off` thicknesses outside it.
    fn put_weaver(&mut self, id: usize, i: usize, s: f64, off: f64) {
        let shell = self.basket.unwrap();
        let (a, r, level) = self.stake(i % self.n, s);
        self.ctl[id].push(shell.put(r, a, (level + off) * self.d));
    }
    /// Part of the way from stake `i` to the next.
    fn put_part_way(&mut self, id: usize, i: usize, f: f64, s: f64, off: f64) {
        let shell = self.basket.unwrap();
        let (a, r, _) = self.stake(i % self.n, s);
        let (b, q, _) = self.stake((i + 1) % self.n, s);
        let b = a + (b - a).rem_euclid(TAU);
        self.ctl[id].push(shell.put(r + (q - r) * f, a + (b - a) * f, off * self.d));
    }
    fn two_weavers(&mut self, s: &Section) -> [usize; 2] {
        self.job = Use::Weave;
        let ids = [s.rgb, s.rgb2].map(|c| self.extra(c, Some(self.ctl.len())));
        self.job = Use::Tie;
        ids
    }
    /// One round of twining, with the stakes taken `g` at a time.
    fn twine_round(&mut self, ids: [usize; 2], g: usize, row: usize, first: bool, last: bool, caption: &str) {
        let (d, n) = (self.d, self.n);
        let mut b = self.basket.unwrap();
        let s = |i: f64| b.edge + (0.5 + i / n as f64) * TWINE * d;
        // One passes above the other between the stakes, always the same way
        // round, so they twist.
        let gap = |out: bool| if out { -0.5 } else { 0.5 };
        if first {
            for (k, id) in ids.into_iter().enumerate() {
                self.put_part_way(id, n - 1, 0.7, s(-0.3) + gap(k == 1) * d, -0.9);
            }
        }
        for m in 0..n / g {
            for (k, id) in ids.into_iter().enumerate() {
                let out = (m + k + b.odd) % 2 == 0;
                let off = if out { 0.9 } else { -0.9 };
                let (from, to) = (m * g, m * g + g - 1);
                self.put_weaver(id, from, s(from as f64), off);
                if to > from {
                    self.put_weaver(id, to, s(to as f64), off);
                }
                let end = last && m + 1 == n / g;
                // The two ends go inside, clear of each other.
                let (wide, off) = if end { (1.5, -0.9) } else { (1.0, 0.0) };
                let way = if end { 0.4 } else { 0.5 };
                self.put_part_way(id, to, way, s(to as f64 + way) + gap(out) * wide * d, off);
            }
            // The first row is shown a quarter at a time.
            if row == 0 && (m + 1) % (n / g).div_ceil(4) == 0 && m + 1 < n / g {
                self.mark(caption);
            }
        }
        for i in 0..n {
            self.put_stake(i, s(i as f64), 0.0);
        }
        self.mark(caption);
        b.odd += n / g;
        b.edge += TWINE * d;
        self.basket = Some(b);
        self.y = -b.at(b.edge).1;
    }

    fn basket_base(&mut self, s: &Section) {
        let (d, n) = (self.d, self.n);
        let k = n / 4;
        let mut b = Shell::new(&s.basket, d);
        b.edge = (Self::arms_end(k) - 2.0 * TWINE) * d;
        // It must be big enough for the spokes to have spread out.
        let least = (0.36 * n as f64 + 1.0).max(Self::arms_end(k) + 0.55 * k as f64 + 2.0) * d;
        b.flat = b.flat.max(least);
        self.basket = Some(b);
        for (set, what) in [
            (0, "Lay half of the spokes side by side."),
            (
                1,
                "Lay the other half across the middle of them, so there are four arms.",
            ),
        ] {
            for i in (0..n).filter(|i| i / k % 2 == set) {
                self.put_stake(i, 0.0, 0.0);
                self.put_stake(i, 0.6 * b.edge, 0.0);
            }
            self.mark(what);
        }
        let ids = self.two_weavers(s);
        let mut row = 0;
        loop {
            let edge = self.basket.unwrap().edge;
            let (g, what) = if row < 2 {
                (k, "Twine round the four arms: one weaver goes over an arm and the other goes under it, and they cross before the next.")
            } else if edge < 0.34 * n as f64 * d {
                (2, "Spread the spokes, and twine round them two at a time.")
            } else {
                (
                    1,
                    "Now twine round the spokes one at a time, spreading them evenly like a wheel.",
                )
            };
            let last = g == 1 && edge + 1.5 * TWINE * d > b.flat;
            self.twine_round(ids, g, row, row == 0, last, what);
            row += 1;
            if last {
                break;
            }
        }
        let mut b = self.basket.unwrap();
        b.flat = b.flat.max(b.edge);
        self.basket = Some(b);
        self.mark("Wet the spokes so they don't crack, and bend them up where the base ends. Now they're the stakes for the sides.");
    }

    fn basket_twine(&mut self, s: &Section, count: usize) {
        let ids = self.two_weavers(s);
        for row in 0..count {
            self.twine_round(
                ids,
                1,
                row,
                row == 0,
                row + 1 == count,
                &format!(
                    "Row {} of {count}: one weaver goes outside a stake and the other inside, and they twist round each other before the next.",
                    row + 1
                ),
            );
        }
    }

    /// Two weavers, each climbing two rows for every time round.
    fn basket_weave(&mut self, s: &Section, count: usize) {
        let (d, n) = (self.d, self.n);
        let mut b = self.basket.unwrap();
        let ids = self.two_weavers(s);
        let at = |row: usize, i: f64| b.edge + (0.5 + row as f64 + 2.0 * i / n as f64) * d;
        for row in 0..count {
            let id = ids[row % 2];
            let what = format!(
                "Row {} of {count}: take the {} weaver outside one stake and inside the next, all the way round. Push it down.",
                row + 1,
                if row % 2 == 0 { "first" } else { "second" }
            );
            if row < 2 {
                self.put_part_way(id, n - 1, 0.7, at(row, -0.3), -0.9);
            }
            for i in 0..n {
                let out = (i + row + b.odd) % 2 == 0;
                let sg = if out { 1.0 } else { -1.0 };
                self.put_weaver(id, i, at(row, i as f64), 0.8 * sg);
                self.put_stake(i, at(row, i as f64), -0.2 * sg);
                if row == 0 && (i + 1) % (n / 4) == 0 && i + 1 < n {
                    self.mark(&*what);
                }
            }
            if row + 2 >= count {
                self.put_part_way(id, n - 1, 0.4, at(row, n as f64 - 0.6), -0.9);
            }
            self.mark(what);
        }
        b.odd += count;
        b.edge += count as f64 * d;
        self.basket = Some(b);
        self.y = -b.at(b.edge).1;
    }

    /// Every stake goes behind one, in front of one, and in.
    fn basket_border(&mut self) {
        let (d, n) = (self.d, self.n);
        let mut b = self.basket.unwrap();
        // The last row climbs as it goes round. The border follows it, and comes
        // down again just past where it ends.
        let rim = |i: f64| {
            let f = (i / n as f64).rem_euclid(1.0);
            b.edge
                + if f < 0.12 {
                    2.2 - 0.9 * f / 0.12
                } else {
                    1.3 + 0.9 * (f - 0.12) / 0.88
                } * d
        };
        for i in 0..n {
            for (on, up, off) in [
                (0.0, 0.0, 0.0),
                (0.0, 1.5, 0.0),
                (0.35, 2.2, -0.35),
                (1.0, 1.5, -1.0),
                (1.5, 1.15, 0.0),
                (2.0, 0.7, 1.0),
                (2.5, 0.3, 0.0),
                (2.85, 0.15, -0.85),
                (3.15, 0.15, -1.15),
            ] {
                let s = rim(i as f64 + on);
                let a = self.stake(i, s).0 + on * TAU / n as f64;
                self.ctl[i].push(b.put(s + up * d, a, off * d));
            }
            self.mark(format!(
                "Stake {} of {n}: fold it down behind the next one, out in front of the one after that, and in again.",
                i + 1
            ));
        }
        b.done = true;
        b.edge += 4.4 * d;
        self.basket = Some(b);
        self.y = -b.at(b.edge).1;
        self.mark("Trim the ends inside, where each one rests against a stake.");
    }
    /// Without a border, the stakes are left standing.
    fn basket_end(&mut self) {
        let b = self.basket.unwrap();
        if !b.done {
            for i in 0..self.n {
                self.put_stake(i, b.edge + 5.0 * self.d, 0.0);
            }
        }
    }

    /// Rope laid in a coil from the middle of the base, and sewn as it goes.
    fn rope_bowl(&mut self, s: &Section) {
        let (d, n) = (self.d, self.n);
        let b = Shell::new(&s.basket, d);
        let tall = (s.basket.tall_mm - d).clamp(0.0, 60.0 * d);
        let up = (tall - b.corner * (1.0 - b.bend.cos())).max(0.0) / b.bend.sin();
        let full = ((b.flat + b.corner * b.bend + up) / d).max(3.0);
        self.job = Use::Stitch;
        let thread = self.extra(s.rgb, Some(self.ctl.len()));
        self.job = Use::Tie;
        // Each turn of the coil lies one thickness further along the shape.
        let mut turn = 0.0f64;
        let mut sewn = 0.0;
        let mut said = 1.0;
        let mut cord = 0;
        let place = |t: f64, off: f64| b.put((0.35 + t) * d, t * TAU, off * d);
        while turn < full {
            let r = b.at((0.35 + turn) * d).0 / d;
            let p = place(turn, 0.0);
            self.ctl[cord].push(p);
            // The next color starts where this one ends.
            if cord + 1 < n && turn >= full * (cord + 1) as f64 / n as f64 {
                cord += 1;
                self.ctl[cord].push(p);
            }
            let step = (1.0 / (TAU * r.max(0.35))).min(1.0 / 14.0);
            if turn > 1.4 {
                sewn += step * TAU * r;
                if sewn >= 2.2 {
                    sewn = 0.0;
                    let lean = 0.5 / (TAU * r);
                    for (along, on, off) in [
                        (-1.0, 0.0, 0.0),
                        (-1.0, 0.1, 0.56),
                        (-0.5, 0.3, 0.46),
                        (0.0, 0.5, 0.58),
                        (0.4, 0.6, 0.36),
                        (0.5, 0.6, 0.0),
                        (0.4, 0.7, -0.36),
                        (0.0, 0.8, -0.58),
                        (-0.5, 0.9, -0.46),
                        (-1.0, 1.0, -0.56),
                    ] {
                        let a = (turn + on * lean) * TAU;
                        self.ctl[thread].push(b.put((0.35 + turn + along) * d, a, off * d));
                    }
                }
            }
            turn += step;
            if turn >= said {
                self.mark(if said < 2.0 {
                    "Curl the end of the rope into a tight coil.".to_string()
                } else {
                    format!(
                        "Turn {}: lay the rope against the last turn and sew the two together, over this one and through the one before.",
                        said as usize
                    )
                });
                said += 1.0;
            }
        }
        self.mark("Taper the end of the rope, and sew it down.");
        let top = b.at((0.35 + turn) * d).1;
        self.y = -top;
    }

    /// Right up against woven yarn above, or a little below anything else.
    fn yarn_start(&mut self) {
        self.y += if self.snug { -0.9 } else { 1.0 } * self.d;
    }
    fn post(&self, i: f64) -> f64 {
        (i - (self.n as f64 - 1.0) / 2.0) * YARN_GAP
    }

    /// Rows of separate yarn, over and under the hanging cords. With a shape,
    /// each color has its own yarn, which turns back where the next begins.
    fn yarn(&mut self, s: &Section, count: usize) {
        let (d, n) = (self.d, self.n);
        const P: f64 = 1.0;
        self.yarn_start();
        self.job = Use::Weave;
        let shape = s.shape;
        let goal = |row: usize| shape.edges(n, row, count);
        let areas = goal(0).len() + 1;
        // How far each yarn has got: from its first cord up to its last.
        let mut from = vec![0; areas];
        let mut to = vec![n; areas];
        for (k, g) in goal(0).into_iter().enumerate() {
            (to[k], from[k + 1]) = (g, g);
        }
        let ids: Vec<usize> = (0..areas)
            .map(|k| {
                let id = self.extra(if k == 1 { s.rgb2 } else { s.rgb }, Some(self.ctl.len()));
                // The end is left at the back.
                self.to(id, self.post(from[k] as f64 + 1.4), self.y - 0.1 * d, -1.85);
                self.to(id, self.post(from[k] as f64 + 0.5), self.y - 0.1 * d, -1.75);
                self.to(id, self.post(from[k] as f64) - 0.8, self.y - 0.1 * d, -0.9);
                id
            })
            .collect();
        for row in 0..count {
            let right = row % 2 == 0;
            // A color that gives way stops short first, and then the one beside
            // it moves in on its way out, so each turn goes round a cord.
            for (k, g) in goal(row).into_iter().enumerate() {
                if right {
                    to[k] = g.min(from[k + 1]);
                } else {
                    from[k + 1] = g.max(to[k]);
                }
            }
            for k in 0..areas {
                let path: Vec<usize> = if right {
                    (from[k]..to[k]).collect()
                } else {
                    (from[k]..to[k]).rev().collect()
                };
                let sg = if right { 1.0 } else { -1.0 };
                for &j in &path {
                    let up = if (j + self.shed) % 2 == 0 { 1.0 } else { -1.0 };
                    self.to(ids[k], self.post(j as f64), self.y, 0.72 * up);
                }
                if let Some(&j) = path.last() {
                    self.to(
                        ids[k],
                        self.post(j as f64) + sg * 0.97,
                        self.y + if row + 1 < count { 0.5 * P * d } else { 0.0 },
                        0.0,
                    );
                }
            }
            for j in 0..n {
                let up = if (j + self.shed) % 2 == 0 { 1.0 } else { -1.0 };
                self.to(self.order[j], self.post(j as f64), self.y, -0.3 * up);
            }
            let way = if right {
                "from left to right"
            } else {
                "back from right to left"
            };
            let how = if row == 0 && !self.snug {
                "over one cord, under the next"
            } else {
                "going over the cords the last row went under"
            };
            self.mark(if areas == 1 {
                format!(
                    "Row {} of {count}: weave the yarn {way}, {how}. Push the row up.",
                    row + 1
                )
            } else {
                format!(
                    "Row {} of {count}: weave every yarn {way} as far as its own color goes, {how}. Push the row up.",
                    row + 1
                )
            });
            self.shed += 1;
            self.y += P * d;
        }
        // The other end goes to the back as well.
        for k in 0..areas {
            let (j, sg) = if count % 2 == 1 {
                (to[k] as f64 - 1.0, -1.0)
            } else {
                (from[k] as f64, 1.0)
            };
            let y = self.y - P * d;
            self.to(ids[k], self.post(j) - sg * 0.8, y, -0.9);
            self.to(ids[k], self.post(j + sg * 0.5), y, -1.75);
            self.to(ids[k], self.post(j + sg * 1.4), y, -1.85);
        }
        self.y -= P * d;
        self.y += 0.1 * d;
        self.mark("Take the ends to the back, and weave them in there.");
        self.job = Use::Tie;
        self.y += 0.9 * d;
    }

    /// Rows of yarn that make a picture. Each patch of a color has its own
    /// yarn, going back and forth, which slips behind a cord or two where the
    /// edge of its patch moves.
    fn picture(&mut self, s: &Section) {
        struct Yarn {
            id: usize,
            color: u8,
            /// From its first cord up to its last, on the row before.
            at: (usize, usize),
        }
        let (d, n) = (self.d, self.n);
        const P: f64 = 1.0;
        self.yarn_start();
        self.job = Use::Weave;
        let count = s.grid.len();
        let mut live: Vec<Yarn> = vec![];
        // Which way an end lies at the back, so that it doesn't stick out.
        let tucked = move |j: f64, sg: f64| {
            if (0.0..n as f64 - 0.5).contains(&(j + sg * 1.4)) {
                sg
            } else {
                -sg
            }
        };
        // Takes a yarn's end to the back, after a row that went right or left.
        let finish = |b: &mut Builder, w: &Yarn, right: bool, y: f64| {
            let (j, sg) = if right {
                (w.at.1 as f64 - 1.0, -1.0)
            } else {
                (w.at.0 as f64, 1.0)
            };
            b.to(w.id, b.post(j) - sg * 0.8, y, -0.9);
            let sg = tucked(j, sg);
            b.to(w.id, b.post(j + sg * 0.5), y, -1.75);
            b.to(w.id, b.post(j + sg * 1.4), y, -1.85);
        };
        for (r, row) in s.grid.iter().enumerate() {
            let right = r % 2 == 0;
            let sg = if right { 1.0 } else { -1.0 };
            let mut runs: Vec<(usize, usize, u8)> = vec![];
            for (j, &c) in row.iter().enumerate().take(n) {
                match runs.last_mut() {
                    Some(l) if l.2 == c => l.1 = j + 1,
                    _ => runs.push((j, j + 1, c)),
                }
            }
            // Each patch goes on with the nearest yarn of its color.
            let mut pairs: Vec<(usize, usize, usize)> = vec![];
            for (k, &(a, b, c)) in runs.iter().enumerate() {
                for (w, y) in live.iter().enumerate().filter(|(_, y)| y.color == c) {
                    let gap = a.max(y.at.0).saturating_sub(b.min(y.at.1));
                    if gap <= 1 {
                        pairs.push((a.abs_diff(y.at.0) + b.abs_diff(y.at.1), k, w));
                    }
                }
            }
            pairs.sort_unstable();
            let mut with: Vec<Option<usize>> = vec![None; runs.len()];
            let mut kept = vec![false; live.len()];
            for (_, k, w) in pairs {
                if with[k].is_none() && !kept[w] {
                    (with[k], kept[w]) = (Some(w), true);
                }
            }
            for (w, _) in live.iter().zip(&kept).filter(|(_, k)| !**k) {
                finish(self, w, !right, self.y - P * d);
            }
            let mut next: Vec<Yarn> = vec![];
            for (&(a, b, c), with) in runs.iter().zip(&with) {
                // Where it comes in, and where it was left.
                let first = if right { a } else { b - 1 } as f64;
                let id = match with.map(|w| &live[w]) {
                    Some(w) => {
                        let was = if right { w.at.0 } else { w.at.1 - 1 } as f64;
                        if was != first {
                            let on = (first - was).signum();
                            self.to(w.id, self.post(was) + on * 0.3, self.y - 0.2 * d, -1.7);
                            self.to(w.id, self.post(first) - on * 0.3, self.y - 0.1 * d, -1.7);
                            self.to(w.id, self.post(first) - sg * 0.97, self.y, 0.0);
                        }
                        w.id
                    }
                    None => {
                        let id = self.extra(s.paint[c as usize], Some(self.ctl.len()));
                        let y = self.y - 0.1 * d;
                        let way = tucked(first, sg);
                        self.to(id, self.post(first + way * 1.4), y, -1.85);
                        self.to(id, self.post(first + way * 0.5), y, -1.75);
                        self.to(id, self.post(first) - sg * 0.8, y, -0.9);
                        id
                    }
                };
                let path: Vec<usize> = if right {
                    (a..b).collect()
                } else {
                    (a..b).rev().collect()
                };
                for &j in &path {
                    let up = if (j + self.shed) % 2 == 0 { 1.0 } else { -1.0 };
                    self.to(id, self.post(j as f64), self.y, 0.72 * up);
                }
                let end = path[path.len() - 1] as f64;
                let dy = if r + 1 < count { 0.5 * P * d } else { 0.0 };
                self.to(id, self.post(end) + sg * 0.97, self.y + dy, 0.0);
                next.push(Yarn {
                    id,
                    color: c,
                    at: (a, b),
                });
            }
            live = next;
            for j in 0..n {
                let up = if (j + self.shed) % 2 == 0 { 1.0 } else { -1.0 };
                self.to(self.order[j], self.post(j as f64), self.y, -0.3 * up);
            }
            let list =
                |r: &(usize, usize, u8)| format!("{} {}", r.1 - r.0, crate::report::color_name(s.paint[r.2 as usize]));
            let list: Vec<String> = if right {
                runs.iter().map(list).collect()
            } else {
                runs.iter().rev().map(list).collect()
            };
            self.mark(format!(
                "Row {} of {count}, {}: {}. Push the row up.",
                r + 1,
                if right { "left to right" } else { "right to left" },
                list.join(", ")
            ));
            self.shed += 1;
            self.y += P * d;
        }
        let y = self.y - P * d;
        for w in &live {
            finish(self, w, count % 2 == 1, y);
        }
        self.y = y + 0.1 * d;
        self.mark("Take the ends to the back, and weave them in there.");
        self.job = Use::Tie;
        self.y += 0.9 * d;
    }

    /// The hanging cords, each in its place at the present height.
    fn hold_posts(&mut self) {
        for j in 0..self.n {
            self.to(self.order[j], self.post(j as f64), self.y, 0.0);
        }
    }

    /// Yarn that goes forward over two cords and back round the second.
    fn soumak(&mut self, s: &Section, count: usize) {
        let (d, n) = (self.d, self.n);
        const P: f64 = 2.15;
        self.yarn_start();
        self.y += 0.6 * d;
        self.job = Use::Weave;
        let id = self.extra(s.rgb, Some(self.ctl.len()));
        let y = self.y;
        self.to(id, self.post(1.4), y - 0.7 * d, -1.85);
        self.to(id, self.post(0.5), y - 0.7 * d, -1.75);
        self.to(id, self.post(0.0) - 0.9, y - 0.7 * d, -0.6);
        for row in 0..count {
            let y = self.y;
            let sg = if row % 2 == 0 { 1.0 } else { -1.0 };
            let x = |b: &Builder, k: f64| sg * b.post(k);
            self.hold_posts();
            for k in 0..n {
                let at = k as f64;
                let last = k + 1 == n;
                let mut put = |k: f64, dy: f64, z: f64| {
                    let x = x(self, k);
                    self.to(id, x, y + dy * d, z)
                };
                put(at, -0.5, 1.0);
                if last {
                    put(at + 0.46, 0.0, 0.4);
                } else {
                    put(at + 1.0, 0.5, 1.0);
                    put(at + 1.47, 0.6, 0.0);
                    put(at + 1.0, 0.05, -1.0);
                    put(at + 0.5, -0.55, 0.0);
                }
                let (a, b) = if sg > 0.0 { ("right", "left") } else { ("left", "right") };
                self.mark(if last {
                    format!("Take the yarn over the last cord, and turn round it for the next row. Row {} of {count} is done.", row + 1)
                } else {
                    format!("Take the yarn over 2 cords to the {a}, back to the {b} behind one, and out to the front above itself.")
                });
            }
            self.y += P * d;
        }
        // Tuck the end in behind.
        let sg = if count % 2 == 1 { 1.0 } else { -1.0 };
        let (x, y) = (sg * self.post(n as f64 - 1.0), self.y - P * d);
        self.to(id, x + sg * 0.6, y + 0.3 * d, -0.8);
        self.to(id, x - sg * 1.0, y + 0.9 * d, -1.75);
        self.to(id, x - sg * 2.9, y + 0.9 * d, -1.85);
        self.mark("Take the end to the back, and weave it in there.");
        self.job = Use::Tie;
        self.y += (1.6 - P) * d;
    }

    /// Rows of short pieces knotted on pairs of cords, hanging in front.
    fn fringe(&mut self, s: &Section, count: usize) {
        let (d, n) = (self.d, self.n);
        const P: f64 = 3.3;
        self.yarn_start();
        self.y += 0.4 * d;
        self.job = Use::Fringe(self.section);
        let half = self.post(n as f64 - 1.0).max(1.0);
        for row in 0..count {
            let first = row % 2;
            let knots = (n - first) / 2;
            let y0 = self.y;
            // Lower rows hang under this one. Two rows share a layer, because
            // their ends come down side by side.
            let layer = 2.05 + 1.05 * ((count - 1 - row + self.fringes) / 2) as f64;
            for k in 0..knots {
                let a = first + 2 * k;
                let (l, r) = (self.post(a as f64), self.post(a as f64 + 1.0));
                let c = (l + r) / 2.0;
                // Every other knot sits lower, so they don't get in each
                // other's way.
                let y = y0 + if k % 2 == 1 { 1.1 * d } else { 0.0 };
                let at = c / half;
                let long = s.length_mm
                    * match s.shape {
                        Shape::Down => 1.0 - 0.6 * at.abs(),
                        Shape::Up => 0.4 + 0.6 * at.abs(),
                        Shape::Slope => 0.7 + 0.3 * at,
                        _ => 1.0,
                    };
                let id = self.extra(s.rgb, Some(self.ctl.len()));
                let foot = y0 + (3.0 * d + long).max(5.0 * d);
                let tail = |b: &mut Builder, sg: f64, out: f64| {
                    let x = c + sg * 0.53;
                    let mut p = vec![
                        (c + sg * 0.1, y + out * d, 0.0),
                        (c + sg * 0.4, y + (out + 0.25) * d, 1.15),
                        (x, y + (out + 1.4) * d, layer),
                    ];
                    let from = y + (out + 1.4) * d;
                    p.extend([0.35, 0.7, 1.0].map(|f| (x, from + (foot - from).max(d) * f, layer)));
                    if sg < 0.0 {
                        p.reverse();
                    }
                    p.into_iter().for_each(|(x, y, z)| b.to(id, x, y, z));
                };
                tail(self, -1.0, 1.05);
                for (x, dy, z) in [
                    (l, 0.75, -1.0),
                    (l - 0.95, 0.35, 0.0),
                    (l, 0.0, 1.0),
                    (r, 0.0, 1.0),
                    (r + 0.95, 0.35, 0.0),
                    (r, 1.3, -1.0),
                ] {
                    self.to(id, x, y + dy * d, z);
                }
                tail(self, 1.0, 2.1);
                self.mark(format!(
                    "Fringe row {} of {count}, knot {} of {knots}: lay the middle of a short piece over 2 cords, bring both ends round behind and out to the front between them, and pull down.",
                    row + 1,
                    k + 1
                ));
            }
            for q in [0.0, 1.5, 3.0] {
                self.y = y0 + q * d;
                self.hold_posts();
            }
            self.y = y0 + P * d;
        }
        self.job = Use::Tie;
        self.y += 0.9 * d;
        if s.shape != Shape::Plain || count > 1 {
            self.mark("Comb the ends straight, and trim them.");
        }
    }

    /// Arms out to the rim of a pot, a net round it, and a gathering below.
    fn hanger(&mut self, s: &Section, count: usize) {
        let (d, n) = (self.d, self.n);
        let arms = n / 4;
        let h = s.hanger;
        let part = TAU / arms as f64;
        let (spots, big) = Self::bunch(n);
        self.y += 1.0 * d;
        self.gather(&spots);
        for (i, &(x, z)) in spots.iter().enumerate() {
            let c = self.order[i];
            self.to(c, x, self.y, z);
        }
        let y0 = self.y + 0.5 * big * d;
        // Each arm takes the 4 cords nearest to it, in the order they lie, so
        // that none have to cross.
        let angle = |k: usize| part * (k as f64 + 0.5);
        let mut wanted = Vec::with_capacity(n);
        for k in 0..arms {
            let (sn, cn) = angle(k).sin_cos();
            for i in 0..4 {
                let side = (i as f64 - 1.5) * 0.6;
                wanted.push((0.62 * big * cn + side * sn, 0.62 * big * sn - side * cn));
            }
        }
        self.gather(&wanted);
        let mut round: Vec<(f64, Vec<usize>)> = (0..arms)
            .map(|k| (angle(k), self.order[4 * k..4 * k + 4].to_vec()))
            .collect();
        let mut pot = Pot {
            top: 0.0,
            tall: h.tall_mm,
            wide: h.pot_mm / 2.0,
            narrow: h.pot_mm / 2.0 * 0.7,
            rgb: s.rgb,
            step: 0,
        };
        let knots = if h.spiral { count } else { 2 * count } as f64 * 1.4 * d;
        let (near, out) = (0.3 * big * d, pot.wide + 1.7 * d);
        // An arm must at least reach the rim.
        let loose = h.loose_mm.max((1.2 * out - knots) / 2.0);
        let long = 2.0 * loose + knots;
        let drop = (long * long - (out - near).powi(2)).max(1.0).sqrt();
        let rim = y0 + drop;
        pot.top = rim;
        for k in 0..arms {
            let (a, mut c) = round[k].clone();
            let e = [a.cos(), 0.0, a.sin()];
            let o = [e[0] * near, y0, e[2] * near];
            self.frame = Some(Frame::facing(o, a, [e[0] * (out - near), drop, e[2] * (out - near)]));
            for q in [0.3, 0.75] {
                self.y = loose * q;
                self.cores(&c, 0.0);
            }
            let y = self.y;
            self.mark(format!("Arm {} of {arms}: take the next 4 cords.", k + 1));
            self.y = (y + 1.0 * d).max(loose);
            for q in 0..count {
                self.quiet = true;
                // Each knot goes on where the last one stopped turning.
                let start = self.y;
                if h.spiral {
                    let hw = 1.0;
                    self.cores(&c[1..3], 0.0);
                    self.half_knot(c[0], c[3], 0.0, hw, 1.0, 1.4, q as f64 * PI / 5.0, "core cords");
                    c.swap(0, 3);
                    self.y = start + 1.4 * d;
                } else {
                    self.sennit(&mut c, 1, false);
                }
                self.quiet = false;
                let what = if h.spiral {
                    "half knot, starting with the cord on the left"
                } else {
                    "square knot"
                };
                self.mark(format!("Arm {} of {arms}: tie {what} {} of {count}.", k + 1, q + 1));
            }
            if h.spiral && ((count - 1) as f64 * PI / 5.0).cos() < 0.0 {
                c.swap(0, 3);
            }
            self.y = long - loose * 0.4;
            self.cores(&c, 0.0);
            round[k].1 = c;
        }
        self.frame = None;
        // A place on the pot: angle, height, how far off it, how far to the right.
        let on = |b: &mut Builder, c: usize, a: f64, y: f64, off: f64, right: f64| {
            let r = pot.radius(y) + off * d;
            let a = a - right * d / r;
            b.ctl[c].push([r * a.cos(), y, r * a.sin()]);
        };
        for (a, c) in &round {
            for (i, &c) in c.iter().enumerate() {
                on(self, c, *a, rim, 1.1, (i as f64 - 1.5) * 1.15);
            }
        }
        self.mark("Even up the arms, so the ends of the knots are level.");
        let rows = h.net.clamp(1, 4) as usize;
        let mut was = rim;
        for row in 0..rows {
            let y = rim + h.tall_mm * (row as f64 + 0.8) / (rows as f64 + 0.25);
            round = self.net_row(&round, &|y| pot.radius(y), was, y, &|k| {
                format!(
                    "Net row {}, knot {} of {arms}: tie a square knot with 2 cords from one arm and 2 from the next.",
                    row + 1,
                    k + 1
                )
            });
            was = y + 2.9 * d;
        }
        // Round the bottom edge and together under the pot.
        let base = pot.top + pot.tall;
        self.y = base + (0.55 * pot.narrow).max((big + 1.5) * d);
        let mut all: Vec<(f64, usize)> = Vec::new();
        for (a, c) in &round {
            for (i, &c) in c.iter().enumerate() {
                let right = (i as f64 - 1.5) * 1.1;
                on(self, c, *a, base, 0.7, right);
                let a = a - right * d / pot.narrow;
                let r = 0.62 * pot.narrow;
                self.ctl[c].push([r * a.cos(), base + 0.45 * (self.y - base), r * a.sin()]);
                all.push((a.cos(), c));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.order = all.into_iter().map(|x| x.1).collect();
        self.gather(&spots);
        for q in [0.0, 1.5] {
            for (i, &(x, z)) in spots.iter().enumerate() {
                let c = self.order[i];
                self.to(c, x, self.y + q * d, z);
            }
        }
        self.y += 1.5 * d;
        pot.step = self.marks.len();
        self.mark("Gather all the cords under the middle of the pot.");
        if h.show_pot {
            self.pots.push(pot);
        }
    }

    fn section(&mut self, s: &Section) {
        let (d, n) = (self.d, self.n);
        let (g, m) = s.groups(n);
        let count = s.count.max(1) as usize;
        match s.kind {
            Kind::Loose => {
                self.rest();
                self.y += s.length_mm.max(0.5 * d);
                self.rest();
                self.mark("Leave the cords loose.");
            }
            Kind::Square | Kind::Spiral => {
                let hw = (g as f64 - 2.0) / 2.0;
                let w = 2.0 * hw + 4.0;
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                let square = s.kind == Kind::Square;
                let halves = if square { 2 * count } else { count };
                let p = 1.4;
                let core = if g == 3 { "core cord" } else { "core cords" };
                self.y += 1.3 * d;
                for h in 0..halves {
                    for (k, &cx) in cs.iter().enumerate() {
                        let cords = self.order[k * g..(k + 1) * g].to_vec();
                        self.cores(&cords[1..g - 1], cx);
                        // A square knot's front cord is the same one each time;
                        // a spiral's is always the one on the left.
                        let left_first = !square || h % 2 == 0;
                        let turn = if square { 0.0 } else { h as f64 * PI / 5.0 };
                        let (front, back) = if left_first {
                            (cords[0], cords[g - 1])
                        } else {
                            (cords[g - 1], cords[0])
                        };
                        self.half_knot(front, back, cx, hw, if left_first { 1.0 } else { -1.0 }, p, turn, core);
                        self.order.swap(k * g, (k + 1) * g - 1);
                    }
                    self.spare(m * g, edge);
                    self.y += p * d;
                }
                if !square {
                    // The twist can leave the two cords on each other's side.
                    let turn = (halves - 1) as f64 * PI / 5.0;
                    if turn.cos() < 0.0 {
                        for k in 0..m {
                            self.order.swap(k * g, (k + 1) * g - 1);
                        }
                    }
                }
            }
            Kind::AltSquare => {
                let gap = self.net;
                let x = |i: f64| (i - (n as f64 - 1.0) / 2.0) * gap;
                let p = 1.4;
                self.y += 1.3 * d;
                for row in 0..count {
                    let from = if row % 2 == 1 { 2 } else { 0 };
                    let k = (n - from) / 4;
                    let top = self.y;
                    for h in 0..2 {
                        for q in 0..k {
                            let a = from + 4 * q;
                            let cx = x(a as f64 + 1.5);
                            let c = self.order[a..a + 4].to_vec();
                            self.cores(&c[1..3], cx);
                            let (front, back) = if h == 0 { (c[0], c[3]) } else { (c[3], c[0]) };
                            self.half_knot(
                                front,
                                back,
                                cx,
                                1.0,
                                if h == 0 { 1.0 } else { -1.0 },
                                p,
                                0.0,
                                "two middle cords",
                            );
                            self.order.swap(a, a + 3);
                        }
                        for i in (0..from).chain(from + 4 * k..n) {
                            let c = self.order[i];
                            self.to(c, x(i as f64), self.y, 0.0);
                        }
                        self.y += p * d;
                    }
                    self.y = top + (2.0 * p + 1.9) * d;
                }
                self.y -= 1.4 * d;
            }
            Kind::LarksHead => {
                let hw = (g as f64 - 1.0) / 2.0;
                let w = 2.0 * hw + 3.6;
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                let e = hw * 0.65;
                // Out from the left, over the front, back behind and out over itself.
                let half = [
                    (-(hw + 1.5), -0.75, 0.0),
                    (-(hw + 1.05), -0.1, 0.35),
                    (-e, 0.0, 1.0),
                    (e, 0.0, 1.0),
                    (hw + 0.8, 0.0, 0.0),
                    (e, -0.1, -1.0),
                    (-e, -0.3, -1.0),
                    (-(hw + 0.55), -0.55, 0.0),
                    (-(hw + 0.75), -0.05, 1.45),
                ];
                let p = 1.7;
                self.y += 1.6 * d;
                for _ in 0..count {
                    let y0 = self.y;
                    for (k, &cx) in cs.iter().enumerate() {
                        let cords = self.order[k * g..(k + 1) * g].to_vec();
                        self.cores(&cords[1..], cx);
                        for (x, y, z) in half {
                            self.to(cords[0], cx + x, y0 + y * d, z);
                        }
                        self.mark(
                            "Take the left cord over the others, back behind them, and out over itself. Pull snug.",
                        );
                        self.y = y0 + p * d;
                        self.cores(&cords[1..], cx);
                        // The second half is the first one upside down and backwards.
                        for (x, y, z) in half.into_iter().rev() {
                            self.to(cords[0], cx + x, y0 + (p - y) * d, z);
                        }
                        self.mark("Take the same cord behind the others, back over the front, and down behind itself. Pull snug.");
                        self.y = y0;
                    }
                    self.spare(m * g, edge);
                    self.y = y0 + (p + 1.75) * d;
                }
                self.y -= 0.7 * d;
            }
            Kind::HitchBar => {
                let gap = 2.2;
                let x = |i: f64| (i - (n as f64 - 1.0) / 2.0) * gap;
                let slope = if s.slanted { 1.1 } else { 0.0 };
                self.y += 0.8 * d;
                for bar in 0..count {
                    let right = match s.dir {
                        Dir::Right => true,
                        Dir::Left => false,
                        Dir::ZigZag => bar % 2 == 0,
                    };
                    let sg = if right { 1.0 } else { -1.0 };
                    if !right {
                        self.order.reverse();
                    }
                    let held = self.order[0];
                    self.y += 1.2 * d;
                    let y0 = self.y;
                    self.to(held, sg * (x(0.0) - 0.2), y0 - 1.0 * d, 0.0);
                    self.to(held, sg * (x(0.0) + 0.2), y0 - 0.2 * slope * d, 0.0);
                    for j in 1..n {
                        self.to(held, sg * x(j as f64 - 0.5), y0 + slope * (j as f64 - 0.5) * d, 0.0);
                    }
                    let yend = y0 + (slope * (n as f64 - 1.0)) * d;
                    self.to(held, sg * (x(n as f64 - 1.0) + 0.1), yend, 0.0);
                    self.mark(format!(
                        "Hold the {} cord across the front of the others.",
                        if right { "left" } else { "right" }
                    ));
                    for j in 1..n {
                        let c = self.order[j];
                        let (hx, hy) = (x(j as f64 - 0.5), y0 + slope * (j as f64 - 0.5) * d);
                        for (dx, dy, dz) in HITCH {
                            self.to(c, sg * (hx + dx), hy + (dy + dx * slope / gap) * d, dz);
                        }
                        let nth = if n > 2 {
                            format!("Cord {j} of {}: g", n - 1)
                        } else {
                            "G".into()
                        };
                        self.mark(format!("{nth}o up over the held cord, round behind it and down through the loop, twice. Pull snug."));
                    }
                    self.order.rotate_left(1);
                    self.y = yend + 1.5 * d;
                    for i in 0..n {
                        let c = self.order[i];
                        self.to(c, sg * x(i as f64), self.y, 0.0);
                    }
                    if !right {
                        self.order.reverse();
                    }
                }
            }
            Kind::FlatBraid => {
                let (gap, p) = (1.15, 1.25);
                let w = g as f64 * gap + 0.9;
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                let x = |i: f64| (i - (g as f64 - 1.0) / 2.0) * gap;
                self.y += 0.8 * d;
                for row in 0..count {
                    let first = row % 2;
                    self.y += 0.5 * p * d;
                    for (k, &cx) in cs.iter().enumerate() {
                        let mut i = 0;
                        while i < g {
                            let a = k * g + i;
                            if i >= first && (i - first) % 2 == 0 && i + 1 < g {
                                // Two cords change places; the one on top is
                                // going right in one row and left in the next.
                                let up = if first == 0 { 0.52 } else { -0.52 };
                                let (l, r) = (self.order[a], self.order[a + 1]);
                                self.to(l, cx + x(i as f64 + 0.5), self.y, up);
                                self.to(r, cx + x(i as f64 + 0.5), self.y, -up);
                                self.order.swap(a, a + 1);
                                i += 2;
                            } else {
                                let c = self.order[a];
                                self.to(c, cx + x(i as f64), self.y, 0.0);
                                i += 1;
                            }
                        }
                    }
                    self.spare(m * g, edge);
                    self.y += 0.5 * p * d;
                    let text = match (g, first) {
                        (3, 0) => "Take the left cord over the middle one.",
                        (3, _) => "Take the right cord over the middle one.",
                        (_, 0) => "In pairs from the left, cross each left cord over its neighbor.",
                        _ => "Leave the left cord. In pairs after it, cross each right cord over its neighbor.",
                    };
                    self.mark(text);
                }
            }
            Kind::RoundBraid => {
                let (p, big) = (1.25, 0.5 + 0.15 * g as f64);
                let w = 2.0 * big + 2.6;
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                let start = PI / g as f64;
                // Places round the braid, from left to right as they're seen.
                let mut places: Vec<usize> = (0..g).collect();
                let left = |i: usize| (start + TAU * i as f64 / g as f64).cos();
                places.sort_by(|&a, &b| left(a).total_cmp(&left(b)).then(a.cmp(&b)));
                let mut at: Vec<(usize, f64, usize)> = Vec::new(); // cord, middle, place
                for (k, &cx) in cs.iter().enumerate() {
                    for (j, &pl) in places.iter().enumerate() {
                        at.push((self.order[k * g + j], cx, pl));
                    }
                }
                self.y += 1.6 * d;
                for row in 0..count {
                    let yr = self.y;
                    for &(c, cx, pl) in &at {
                        let way = if pl % 2 == 0 { 1.0 } else { -1.0 };
                        let over = if (pl % 2 == 0) == (row % 2 == 0) { 0.52 } else { -0.52 };
                        let base = start + TAU * pl as f64 / g as f64 + way * TAU * row as f64 / g as f64;
                        let a = base + way * PI / g as f64;
                        self.to(c, cx + (big + over) * a.cos(), yr + 0.5 * p * d, (big + over) * a.sin());
                    }
                    self.spare(m * g, edge);
                    self.y += p * d;
                    self.mark(if row % 2 == 0 {
                        "Cross every pair round the braid: the cords going one way pass on the outside."
                    } else {
                        "Cross every new pair: now the cords going the other way pass on the outside."
                    });
                }
                for k in 0..m {
                    let mut ends: Vec<(f64, usize)> = at[k * g..(k + 1) * g]
                        .iter()
                        .map(|&(c, _, pl)| {
                            let way = if pl % 2 == 0 { 1.0 } else { -1.0 };
                            ((start + TAU * (pl as f64 + way * count as f64) / g as f64).cos(), c)
                        })
                        .collect();
                    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for (j, e) in ends.iter().enumerate() {
                        self.order[k * g + j] = e.1;
                    }
                }
                self.y += 0.8 * d;
            }
            Kind::Weave | Kind::Twill | Kind::Basket | Kind::Herringbone | Kind::Diamond => {
                let two = s.two_wefts();
                let (gap, p) = (if s.kind == Kind::Weave { 1.75 } else { 1.6 }, 1.08);
                let warps = g - 1 - two as usize;
                let w = warps as f64 * gap + if two { 4.2 } else { 2.0 };
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                let x = |i: f64| (i - (warps as f64 - 1.0) / 2.0) * gap;
                let far = x(warps as f64 - 1.0);
                let band = s.band.max(1) as usize;
                // Herringbone turns round at the middle; diamonds also turn
                // round every so many rows, to match how wide they are.
                let mid = |j: usize| j.abs_diff(warps / 2);
                let tall = (warps / 2).next_multiple_of(2).max(4);
                let wave = |row: usize| (row % (2 * tall)).abs_diff(tall);
                let turn = |row: usize| match s.colors {
                    Colors::One => 0,
                    Colors::Bands => row / band % 2,
                    Colors::Columns => row % 2,
                    Colors::Checks => (row + row / (2 * band)) % 2,
                };
                let posts: Vec<Vec<usize>> = (0..m)
                    .map(|k| self.order[k * g + 1..k * g + 1 + warps].to_vec())
                    .collect();
                let wefts: Vec<Vec<usize>> = (0..m)
                    .map(|k| {
                        if two {
                            vec![self.order[k * g], self.order[k * g + g - 1]]
                        } else {
                            vec![self.order[k * g]]
                        }
                    })
                    .collect();
                // Which side each weaving cord is on, and whether it went over
                // the last cord before it came out there.
                let mut side = [-1.0, 1.0];
                let mut out: [Option<bool>; 2] = [None, None];
                self.y += 1.2 * d;
                for row in 0..count {
                    let c = turn(row);
                    let from = side[c];
                    let path: Vec<usize> = if from < 0.0 {
                        (0..warps).collect()
                    } else {
                        (0..warps).rev().collect()
                    };
                    let mut ups: Vec<bool> = path
                        .iter()
                        .map(|&j| match s.kind {
                            Kind::Twill => (j + row) % 4 < 2,
                            Kind::Herringbone => (mid(j) + row) % 4 < 2,
                            Kind::Diamond => (mid(j) + wave(row)) % 4 < 2,
                            Kind::Basket => (j / 2 + row / 2) % 2 == 0,
                            _ => (j + row) % 2 == 0,
                        })
                        .collect();
                    // A cord coming back must go round the edge cord, or the
                    // row would pull straight out again.
                    if let Some(up) = out[c] {
                        ups[0] = !up;
                    }
                    let fresh = two && row > 0 && turn(row - 1) != c;
                    let stay = !two || row + 1 == count || turn(row + 1) == c;
                    for (k, &cx) in cs.iter().enumerate() {
                        let weft = wefts[k][c];
                        if fresh && side[1 - c] == from {
                            self.to(weft, cx + from * (far + 1.3), self.y - 0.45 * p * d, -0.6);
                        }
                        for (&j, &up) in path.iter().zip(&ups) {
                            let up = if up { 1.0 } else { -1.0 };
                            self.to(weft, cx + x(j as f64), self.y, 0.72 * up);
                            self.to(posts[k][j], cx + x(j as f64), self.y, -0.3 * up);
                        }
                        if stay {
                            self.to(weft, cx - from * (far + 0.95), self.y + 0.5 * p * d, 0.0);
                        } else {
                            self.to(weft, cx - from * (far + 1.2), self.y + 0.4 * p * d, 0.6);
                        }
                        if two {
                            // The other cord waits beside the edge.
                            self.to(wefts[k][1 - c], cx + side[1 - c] * (far + 2.0), self.y, 0.0);
                        }
                    }
                    self.spare(m * g, edge);
                    // The row in words: "over 1, under 2, over 1".
                    let mut runs: Vec<(bool, usize)> = Vec::new();
                    for &up in &ups {
                        match runs.last_mut() {
                            Some(r) if r.0 == up => r.1 += 1,
                            _ => runs.push((up, 1)),
                        }
                    }
                    let words: Vec<String> = runs
                        .iter()
                        .map(|(up, k)| format!("{} {k}", if *up { "over" } else { "under" }))
                        .collect();
                    let (a, b) = if from < 0.0 {
                        ("left", "right")
                    } else {
                        ("right", "left")
                    };
                    let name = match (two, c) {
                        (false, _) => "weaving cord",
                        (_, 0) => "first weaving cord",
                        _ => "second weaving cord",
                    };
                    self.mark(format!(
                        "Weave the {name} from {a} to {b}: {}. Push the row up.",
                        words.join(", ")
                    ));
                    out[c] = ups.last().copied();
                    side[c] = -from;
                    self.y += p * d;
                }
                let last = turn(count - 1);
                for k in 0..m {
                    let (mut left, mut right) = (vec![], vec![]);
                    // The one that has just come out is nearest the edge.
                    let mut ends: Vec<usize> = vec![last];
                    if two {
                        ends.push(1 - last);
                    }
                    for e in ends {
                        if side[e] < 0.0 {
                            left.insert(0, wefts[k][e]);
                        } else {
                            right.push(wefts[k][e]);
                        }
                    }
                    let all: Vec<usize> = left.into_iter().chain(posts[k].iter().copied()).chain(right).collect();
                    self.order[k * g..(k + 1) * g].copy_from_slice(&all);
                }
            }
            Kind::Hanger => self.hanger(s, count),
            Kind::NetBag => self.bag(s, count),
            Kind::BasketBase => self.basket_base(s),
            Kind::BasketWeave => self.basket_weave(s, count),
            Kind::BasketTwine => self.basket_twine(s, count),
            Kind::BasketBorder => self.basket_border(),
            Kind::RopeBowl => self.rope_bowl(s),
            Kind::Yarn if s.pictured() => self.picture(s),
            Kind::Yarn => self.yarn(s, count),
            Kind::Soumak => self.soumak(s, count),
            Kind::Fringe => self.fringe(s, count),
            Kind::Mat | Kind::TurksHead => self.mat(s),
            Kind::Friendship => {
                let (gap, p) = (1.36, 2.3);
                let x = |i: f64| (i - (n as f64 - 1.0) / 2.0) * gap;
                // Each cord's color by its number in the picture.
                let start: Vec<u8> = self
                    .order
                    .iter()
                    .map(|&c| s.paint.iter().position(|p| *p == self.rgb[c]).map_or(255, |i| i as u8))
                    .collect();
                let chart = friendship::solve(&s.grid, s.times(), &start);
                // The held cord slants through the knot, so the hitch does too.
                let turn = (0.75 * p / gap).atan();
                let (sn, cn) = turn.sin_cos();
                self.y += 1.6 * d;
                for (row, knots) in chart.rows.iter().enumerate() {
                    let y = self.y;
                    let first = row % 2;
                    for i in (0..first).chain(first + 2 * knots.len()..n) {
                        let c = self.order[i];
                        self.to(c, x(i as f64), y, 0.0);
                    }
                    for (k, knot) in knots.iter().enumerate() {
                        let a = first + 2 * k;
                        let (l, r) = (self.order[a], self.order[a + 1]);
                        let cx = x(a as f64 + 0.5);
                        // Everything is worked out for the right cord tying,
                        // and mirrored for the left.
                        let (tie, held, sg) = if knot.left_ties() { (l, r, -1.0) } else { (r, l, 1.0) };
                        if knot.swaps() {
                            for (hx, hy) in [(-0.62, -0.95), (0.0, 0.0), (0.62, 0.95)] {
                                self.to(held, cx + sg * hx, y + hy * d, 0.0);
                            }
                            for (hx, hy, hz) in HITCH {
                                let (hx, hy) = (hx * 0.95, hy * 0.9);
                                self.to(
                                    tie,
                                    cx + sg * (hx * cn - hy * sn),
                                    y + (hx * sn + hy * cn) * d,
                                    hz * 0.95,
                                );
                            }
                            self.order.swap(a, a + 1);
                        } else {
                            // One hitch each way, like a lark's head, so the
                            // tying cord comes back to its own side.
                            for hy in [-0.9, 0.0, 0.9] {
                                self.to(held, cx - sg * 0.42, y + hy * d, 0.0);
                            }
                            let half = [
                                (0.95, -0.95, 0.0),
                                (0.75, -0.6, 0.35),
                                (-0.42, -0.52, 1.0),
                                (-1.15, -0.5, 0.0),
                                (-0.42, -0.62, -1.0),
                                (0.35, -0.85, 0.0),
                                (0.7, -0.5, 1.3),
                            ];
                            for (hx, hy, hz) in half {
                                self.to(tie, cx + sg * hx, y + hy * d, hz);
                            }
                            for (hx, hy, hz) in half.into_iter().rev() {
                                self.to(tie, cx + sg * hx, y - hy * d, hz);
                            }
                        }
                        let (from, other) = if knot.left_ties() {
                            ("left", "right")
                        } else {
                            ("right", "left")
                        };
                        let ends = if knot.swaps() { other } else { from };
                        let how = if knot.swaps() {
                            "twice round"
                        } else {
                            "once round, then once back round,"
                        };
                        self.mark(format!(
                            "Row {}, knot {} ({}): of these two cords, tie the {from} one {how} the {other} one. It ends on the {ends}.",
                            row + 1,
                            k + 1,
                            knot.short()
                        ));
                    }
                    self.y += p * d;
                }
                self.y -= 0.4 * d;
                self.charts.push((self.section, chart));
            }
            Kind::Beads => {
                let r = s.bead_mm / 2.0 / d;
                // Half the bead's length along its hole.
                let long = r * s.photo.as_ref().map_or(1.0, |p| p.stretch());
                let through = if g <= 2 { 0..g } else { 1..g - 1 };
                let w = (2.0 * r + 3.0).max(g as f64 + 1.0);
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                self.y += 0.9 * d;
                for _ in 0..count {
                    let y0 = self.y;
                    let mid = y0 + long * d;
                    for (k, &cx) in cs.iter().enumerate() {
                        let cords = self.order[k * g..(k + 1) * g].to_vec();
                        let core = cords[through.clone()].to_vec();
                        for q in [0.0, 0.5, 1.0] {
                            self.y = y0 + 2.0 * long * d * q;
                            self.cores(&core, cx);
                        }
                        if g > 2 {
                            for (sg, c) in [(-1.0, cords[0]), (1.0, cords[g - 1])] {
                                for (a, y) in [(0.72, -0.72), (1.0, 0.0), (0.72, 0.72)] {
                                    self.to(c, cx + sg * (r + 0.55) * a, mid + (long + 0.55) * y * d, 0.0);
                                }
                            }
                        }
                        let step = self.marks.len();
                        self.beads.push(Bead {
                            c: [cx * d, mid, 0.0],
                            r: r * d,
                            rgb: s.rgb,
                            through: core,
                            step,
                            button: false,
                            long: long * d,
                            photo: s.photo.clone(),
                        });
                    }
                    self.y = mid;
                    self.spare(m * g, edge);
                    self.mark(if g > 2 {
                        "Thread the middle cords through the bead, and bring the outside cords round it."
                    } else {
                        "Thread the cords through the bead."
                    });
                    self.y = y0 + (2.0 * long + 0.7) * d;
                }
            }
            Kind::Wrap => {
                // Both ends of the wrapping cord lie in the bunch, under the
                // turns, so they have places in it too.
                let (mut spots, big) = Self::bunch(n + 2);
                let big = big + 0.52;
                // The places on the outside, nearest the back, one either side.
                let behind = |p: &(f64, f64)| p.0.atan2(-p.1);
                let mut pick = |side: f64| {
                    let i = (0..spots.len())
                        .min_by(|&i, &j| {
                            let bad = |k: usize| {
                                let p = &spots[k];
                                (behind(p) * side - 0.45).abs() - 1.5 * p.0.hypot(p.1)
                            };
                            bad(i).total_cmp(&bad(j))
                        })
                        .unwrap();
                    spots.remove(i)
                };
                let (first, last) = (pick(-1.0), pick(1.0));
                self.gather(&spots);
                // Room for the cords to come together.
                let room = 0.35 * n.min(16) as f64;
                self.y += (1.0 + room) * d;
                let y0 = self.y;
                let h = (count as f64 + 1.0) * 1.03 * d;
                for q in [0.0, 0.5, 1.0] {
                    for (i, &(x, z)) in spots.iter().enumerate() {
                        let c = self.order[i];
                        self.to(c, x, y0 + h * q, z);
                    }
                }
                self.mark("Bunch the cords together.");
                let id = self.extra(s.rgb, Some(self.ctl.len()));
                // Up the bunch from where the turns will end, out over its
                // top, round and down, and back up inside.
                let turn = 1.03 * d;
                let start = behind(&first) + 0.75;
                let mut end = behind(&last) - 0.75;
                while end < start + (count as f64 - 0.5) * TAU {
                    end += TAU;
                }
                let foot = y0 - 0.2 * d + (end - start) / TAU * turn;
                let under = foot - y0;
                for f in [0.72, 0.42, 0.12] {
                    self.to(id, first.0, y0 + under * f, first.1);
                }
                self.mark("Lay one end of a separate cord along the bunch, with the long part at the top.");
                let round = |a: f64, r: f64| (r * a.sin(), -r * a.cos());
                let (x, z) = round(behind(&first) + 0.12, big * 0.9);
                self.to(id, x, y0 - 0.62 * d, z);
                let bits = ((end - start) / TAU * 12.0).round() as usize;
                for k in 0..=bits {
                    let a = start + (end - start) * k as f64 / bits as f64;
                    let (x, z) = round(a, big);
                    self.to(id, x, y0 - 0.2 * d + (a - start) / TAU * turn, z);
                }
                self.mark(format!(
                    "Wind it round the bunch and its own end {count} times, each turn against the last."
                ));
                let (x, z) = round(behind(&last) - 0.12, big * 0.9);
                self.to(id, x, foot + 0.45 * d, z);
                for f in [0.12, 0.42, 0.72] {
                    self.to(id, last.0, foot - under * f, last.1);
                }
                self.mark("Tuck the other end up under the turns, pull it snug, and trim both ends.");
                self.y = y0 + h + room * d;
            }
            Kind::Overhand => {
                let (spots, r) = Self::bunch(g);
                let big = 2.1 * r; // how thick the bunch is, a little loose
                let w = 3.4 * big;
                let cs = Self::centres(m, w);
                let edge = cs.last().unwrap() + w / 2.0;
                // Down, round a loop to the right, over the front, round
                // behind, and out through the loop.
                let path = [
                    [0.0, -1.9, 0.0],
                    [0.0, -1.0, 0.0],
                    [0.0, 0.3, 0.0],
                    [0.15, 1.25, -0.1],
                    [1.05, 1.65, -0.2],
                    [1.9, 1.0, 0.0],
                    [1.85, 0.0, 0.4],
                    [1.1, -0.65, 0.9],
                    [0.0, -0.75, 1.05],
                    [-0.95, -0.45, 0.55],
                    [-1.1, 0.1, -0.35],
                    [-0.6, 0.35, -0.95],
                    [0.1, 0.4, -1.05],
                    [0.7, 0.55, -0.6],
                    [0.95, 0.85, 0.2],
                    [0.9, 1.5, 0.9],
                    [0.6, 2.3, 0.6],
                    [0.2, 3.1, 0.0],
                ];
                let path = path.map(|q| q.map(|v| v * big));
                let mid = pulled_tight(&path, 2.0 * r);
                let y_gap = 0.25 * g as f64;
                for _ in 0..count {
                    self.y += (y_gap + 1.9 * big) * d;
                    let y0 = self.y;
                    for (k, &cx) in cs.iter().enumerate() {
                        let cords = self.order[k * g..(k + 1) * g].to_vec();
                        // The bunch is carried along the path without twisting.
                        let mut u = [1.0, 0.0, 0.0];
                        let mut across = vec![0.0; g];
                        for i in 0..mid.len() {
                            let (a, b) = (mid[i.saturating_sub(1)], mid[(i + 1).min(mid.len() - 1)]);
                            let l = dist(a, b).max(1e-9);
                            let t = [0, 1, 2].map(|q| (b[q] - a[q]) / l);
                            let dot: f64 = (0..3).map(|q| u[q] * t[q]).sum();
                            u = [0, 1, 2].map(|q| u[q] - dot * t[q]);
                            let ul = dist(u, [0.0; 3]).max(1e-9);
                            u = u.map(|v| v / ul);
                            let v = [
                                u[1] * t[2] - u[2] * t[1],
                                u[2] * t[0] - u[0] * t[2],
                                u[0] * t[1] - u[1] * t[0],
                            ];
                            for (j, &(sx, sz)) in spots.iter().enumerate() {
                                let q = [0, 1, 2].map(|q| mid[i][q] + u[q] * sx + v[q] * sz);
                                across[j] = q[0];
                                self.to(cords[j], cx + q[0], y0 + q[1] * d, q[2]);
                            }
                        }
                        let mut ends: Vec<(f64, usize)> = across.into_iter().zip(cords).collect();
                        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
                        for (j, e) in ends.into_iter().enumerate() {
                            self.order[k * g + j] = e.1;
                        }
                    }
                    self.spare(m * g, edge);
                    self.mark(if g == 1 {
                        "Make a loop with the cord, pass the end round behind and out through the loop, and pull tight."
                    } else {
                        "Hold the cords together as one. Make a loop, pass the ends round behind and out through the loop, and pull tight."
                    });
                    self.y = y0 + 3.1 * big * d;
                }
                self.y += y_gap * d;
            }
            Kind::Button => {
                let r = (s.bead_mm / 2.0 / d).max(1.8);
                let hole = (0.3 * r).max(0.75);
                let mid_z = 1.45;
                self.y += 1.2 * d;
                let (y0, mid) = (self.y, self.y + r * d);
                let at = (n - 2) / 2;
                let core = [self.order[at], self.order[at + 1]];
                for q in [0.0, 1.0, 2.0] {
                    for i in (0..n).filter(|i| *i != at && *i != at + 1) {
                        let c = self.order[i];
                        self.to(c, (i as f64 - (n as f64 - 1.0) / 2.0) * 1.1, y0 + q * r * d, -0.1);
                    }
                }
                for (c, sg) in [(core[0], -1.0), (core[1], 1.0)] {
                    self.to(c, sg * 0.55, y0 - 0.3 * d, 0.0);
                    for (y, z) in [
                        (-1.0, 0.3),
                        (-1.0, 1.4),
                        (-0.55, 2.55),
                        (0.55, 2.55),
                        (1.0, 1.4),
                        (1.0, 0.3),
                    ] {
                        self.to(c, sg * hole, mid + y * hole * d, z);
                    }
                    self.to(c, sg * 0.55, mid + r * d + 0.3 * d, 0.0);
                }
                self.beads.push(Bead {
                    c: [0.0, mid, mid_z * d],
                    r: r * d,
                    rgb: s.rgb,
                    through: core.to_vec(),
                    step: self.marks.len(),
                    button: true,
                    long: r * d,
                    photo: None,
                });
                self.mark("Bring the two middle cords up through the button from behind, across its front, and down through the other two holes.");
                self.y = mid + (r + 0.5) * d;
            }
            Kind::Sliding => {
                let at = (n - 2) / 2;
                let ours = [self.order[at], self.order[at + 1]];
                self.y += 1.2 * d;
                for i in 0..n {
                    let c = self.order[i];
                    self.to(c, (i as f64 - (n as f64 - 1.0) / 2.0) * 1.1, self.y, 0.0);
                }
                if n > 2 {
                    self.mark("Keep the two middle cords at each end. Finish off the others: glue or melt their ends and trim them.");
                }
                self.y += 4.5 * d;
                // The two cords from the other end come up alongside.
                let theirs = [self.rgb[at], self.rgb[at + 1]].map(|c| self.extra(c, None));
                let four = [theirs[0], ours[0], ours[1], theirs[1]];
                for (c, sg) in [(theirs[0], -1.0), (theirs[1], 1.0)] {
                    self.to(c, sg * 1.7, self.y - 2.2 * d, 0.0);
                }
                self.cores(&four, 0.0);
                self.mark("Close the bracelet into a ring, so the two cords from its other end lie beside these, pointing the opposite way.");
                let piece = Some(self.ctl.len());
                let tie = [self.extra(s.rgb, piece), self.extra(s.rgb, piece)];
                for (c, sg) in [(tie[0], -1.0), (tie[1], 1.0)] {
                    self.to(c, 0.0, self.y - 0.1 * d, -1.05);
                    self.to(c, sg * 1.4, self.y - 0.1 * d, -1.0);
                    self.to(c, sg * 3.1, self.y + 0.3 * d, -0.2);
                }
                self.mark("Lay the middle of a separate cord behind all four.");
                self.y += 1.2 * d;
                let mut t = tie;
                for h in 0..2 * count {
                    self.cores(&four, 0.0);
                    let (front, back, sg) = if h % 2 == 0 {
                        (t[0], t[1], 1.0)
                    } else {
                        (t[1], t[0], -1.0)
                    };
                    self.half_knot(front, back, 0.0, 2.0, sg, 1.4, 0.0, "four cords");
                    t.swap(0, 1);
                    self.y += 1.4 * d;
                }
                self.worn_end = Some(self.y);
                self.cores(&four, 0.0);
                for (c, sg) in [(t[0], -1.0), (t[1], 1.0)] {
                    self.to(c, sg * 3.2, self.y + 1.0 * d, 0.0);
                }
                for (c, sg, l) in [
                    (ours[0], -0.6, 8.0),
                    (ours[1], 0.6, 8.0),
                    (theirs[0], -1.7, 13.0),
                    (theirs[1], 1.7, 13.0),
                ] {
                    self.to(c, sg, self.y + l * d, 0.0);
                }
                self.mark("Tie a small knot at the end of each pair, so it can't pull through. Glue and trim the separate cord.");
            }
        }
        if !s.kind.basket() {
            self.y += 0.9 * d;
        }
    }
}

/// A smooth curve through the control points, then even points along it.
/// Gives each control point's place in the result.
fn curve(c: &[[f64; 3]], step: f64) -> (Vec<[f64; 3]>, Vec<usize>) {
    const SUB: usize = 12;
    let mut fine: Vec<([f64; 3], f64)> = vec![(c[0], 0.0)];
    let mut at = vec![0.0];
    for i in 0..c.len() - 1 {
        let (p1, p2) = (c[i], c[i + 1]);
        let p0 = if i > 0 { c[i - 1] } else { p1 };
        let p3 = if i + 2 < c.len() { c[i + 2] } else { p2 };
        // Tangents limited by the gap, so uneven spacing doesn't make kinks.
        let gap = dist(p1, p2);
        let tan = |a: [f64; 3], b: [f64; 3], m: [f64; 3]| -> [f64; 3] {
            let l = dist(a, m) + dist(m, b);
            [0, 1, 2].map(|k| if l > 1e-9 { (b[k] - a[k]) / l * gap } else { 0.0 })
        };
        let (t1, t2) = (tan(p0, p2, p1), tan(p1, p3, p2));
        for s in 1..=SUB {
            let t = s as f64 / SUB as f64;
            let (t_2, t_3) = (t * t, t * t * t);
            let q = [0, 1, 2].map(|k| {
                (2.0 * t_3 - 3.0 * t_2 + 1.0) * p1[k]
                    + (t_3 - 2.0 * t_2 + t) * t1[k]
                    + (3.0 * t_2 - 2.0 * t_3) * p2[k]
                    + (t_3 - t_2) * t2[k]
            });
            let l = fine.last().unwrap();
            let len = l.1 + dist(l.0, q);
            fine.push((q, len));
        }
        at.push(fine.last().unwrap().1);
    }
    let total = fine.last().unwrap().1;
    let n = ((total / step).ceil() as usize).max(2);
    let mut out = Vec::with_capacity(n + 1);
    let mut j = 0;
    for k in 0..=n {
        let want = total * k as f64 / n as f64;
        while j + 2 < fine.len() && fine[j + 1].1 < want {
            j += 1;
        }
        let (a, b) = (fine[j], fine[j + 1]);
        let u = ((want - a.1) / (b.1 - a.1).max(1e-9)).clamp(0.0, 1.0);
        out.push([0, 1, 2].map(|k| a.0[k] + (b.0[k] - a.0[k]) * u));
    }
    let places = at
        .iter()
        .map(|a| ((a / total.max(1e-9)) * n as f64).round() as usize)
        .collect();
    (out, places)
}

/// A thick cord `d` across, tied along `path`, pulled until it's snug.
fn pulled_tight(path: &[[f64; 3]], d: f64) -> Vec<[f64; 3]> {
    let step = relax::STEP * d;
    let mut pts = curve(path, step).0;
    for _ in 0..40 {
        // No ties to where it started: only its ends are held.
        relax::pull(&mut pts, d, 12);
        pts = curve(&pts, step).0;
    }
    pts
}

impl Design {
    /// The dowel can only be used with pairs of cords.
    pub fn one_color(&self) -> bool {
        self.cords.windows(2).all(|c| c[0] == c[1])
    }
    pub fn on_ring(&self) -> bool {
        self.top == Top::Ring && self.cords.len() % 2 == 0
    }
    /// A net bag that starts from two rings.
    pub fn on_handles(&self) -> bool {
        let n = self.cords.len();
        self.top == Top::Handles
            && self
                .sections
                .first()
                .is_some_and(|s| s.kind == Kind::NetBag && s.groups(n).1 > 0)
    }
    /// Whether only colors differ from `other`, so its shape is the same.
    pub fn same_shape(&self, other: &Design) -> bool {
        // A friendship pattern's knots depend on its colors.
        if self.sections.iter().any(|s| s.kind == Kind::Friendship) {
            return false;
        }
        let plain = |d: &Design| {
            let mut d = d.clone();
            d.name.clear();
            d.cords.fill([0; 3]);
            for s in &mut d.sections {
                (s.rgb, s.rgb2) = ([0; 3], [0; 3]);
                s.paint.fill([0; 3]);
            }
            d
        };
        self.cords.len() == other.cords.len() && plain(self) == plain(other)
    }

    /// The model, given the one for `old`. When only colors have changed, the
    /// cords stay where they are, which is much quicker.
    pub fn rebuild(&self, old: &Design, m: &Model) -> Model {
        if self.same_shape(old) {
            // Laid out but not pulled snug: enough to compare them.
            let (mut a, b) = (self.build_with(0), old.build_with(0));
            let alike = a.strands.len() == b.strands.len()
                && a.strands.len() == m.strands.len()
                && a.strands
                    .iter()
                    .zip(&b.strands)
                    .zip(&m.strands)
                    .all(|((a, b), m)| a.pts == b.pts && a.pts.len() == m.pts.len());
            if alike {
                for (a, m) in a.strands.iter_mut().zip(&m.strands) {
                    a.pts.clone_from(&m.pts);
                }
                return a;
            }
        }
        self.build()
    }

    /// A woven basket: it starts with a base.
    pub fn on_basket(&self) -> bool {
        self.sections
            .first()
            .is_some_and(|s| s.kind == Kind::BasketBase && s.groups(self.cords.len()).1 > 0)
            && !self.sections.iter().any(|s| s.kind.whole())
    }
    pub fn on_dowel(&self) -> bool {
        self.top == Top::Dowel && self.cords.len() % 2 == 0
    }

    pub fn build(&self) -> Model {
        self.build_with(90)
    }

    /// How many pattern knots can't be the color in the picture. Quicker than
    /// building the piece.
    pub fn missed_knots(&self) -> usize {
        self.build_with(0).charts.iter().map(|c| c.1.wrong.len()).sum()
    }

    pub(crate) fn build_with(&self, rounds: usize) -> Model {
        let (d, n) = (self.cord_mm, self.cords.len());
        let bars = self.sections.iter().any(|s| s.kind == Kind::HitchBar);
        let yarn = self.sections.iter().any(|s| s.kind.with_yarn());
        let bag = self.sections.iter().any(|s| s.kind == Kind::NetBag);
        let mut b = Builder {
            d,
            n,
            ctl: vec![vec![]; n],
            rgb: self.cords.clone(),
            order: (0..n).collect(),
            y: 0.0,
            marks: vec![],
            beads: vec![],
            pots: vec![],
            frame: None,
            quiet: false,
            round: self.on_ring() || bag || self.sections.iter().any(|s| s.kind == Kind::Hanger),
            section: 0,
            hang: if yarn {
                YARN_GAP
            } else if bars {
                2.0
            } else {
                1.3
            },
            net: if bars || yarn { 2.1 } else { 1.5 },
            extras: vec![],
            worn_end: None,
            charts: vec![],
            job: Use::Tie,
            jobs: vec![],
            snug: false,
            shed: 0,
            fringes: 0,
            basket: None,
        };
        let mut dowel = None;
        let mut rings = Vec::new();
        let whole = self.sections.iter().position(|s| s.kind.whole());
        let basket = self.on_basket();
        let coil = whole.is_some_and(|w| self.sections[w].kind == Kind::RopeBowl);
        if whole.is_some() || basket {
            // A mat has no top to start from.
        } else if self.on_dowel() {
            // A lark's head: the fold hangs in front, both ends go over the
            // dowel and down behind the fold.
            let rod = 2.0f64.max(5.0 / d); // radius, in cords
            let gap = b.net;
            let x = |i: usize| (i as f64 - (n as f64 - 1.0) / 2.0) * gap;
            let mid = |a: usize| (x(a) + x(a + 1)) / 2.0;
            for a in (0..n).step_by(2) {
                for (c, sg) in [(a, -1.0), (a + 1, 1.0)] {
                    let q = rod + 0.55;
                    let cx = mid(a);
                    b.to(c, cx, (rod + 0.6) * d, rod + 1.2);
                    b.to(c, cx + sg * 0.9, (rod + 0.75) * d, rod + 0.9);
                    b.to(c, cx + sg * 1.55, (rod + 0.5) * d, 0.3);
                    for t in [0.25, 0.0, -0.25, -0.5, -0.75, -1.0] {
                        // From underneath, up the back, over the top, down the front.
                        let an: f64 = PI * t;
                        let across = 1.5 - 1.0 * (0.25 - t) / 1.25;
                        b.to(c, cx + sg * across, q * an.sin() * d, -q * an.cos());
                    }
                    b.to(c, cx + sg * 0.5, (rod + 0.7) * d, rod - 0.35);
                    b.to(c, x(c), (rod + 2.2) * d, 0.6);
                }
            }
            b.mark("Fold each long cord in half. Hang the fold over the front of the dowel, bring both ends over the top, and pull them down through the fold.");
            dowel = Some((0.0, rod * d, ((n as f64 - 1.0) / 2.0 * gap + 4.0) * d));
            b.y = (rod + 2.6) * d;
        } else if self.on_ring() {
            // Each cord lies over the bottom of the ring, one half in front
            // and one behind.
            let pairs = n / 2;
            let thick = (0.055 * self.ring_mm).max(1.5);
            let r = (self.ring_mm / 2.0 + thick).max(0.62 * pairs as f64 * d);
            let far = thick / d + 0.55;
            for k in 0..pairs {
                let x = (k as f64 - (pairs as f64 - 1.0) / 2.0) * 1.05;
                let bar = (r * r - (x * d).powi(2)).max(0.0).sqrt() / d;
                for (c, sg) in [(2 * k, 1.0), (2 * k + 1, -1.0)] {
                    for deg in [90.0f64, 60.0, 30.0, 0.0, -30.0] {
                        let (sn, cn) = deg.to_radians().sin_cos();
                        b.to(c, x, (bar - far * sn) * d, sg * far * cn);
                    }
                    b.to(c, x * 0.8, (bar + far + 2.2) * d, sg * 0.55);
                }
            }
            b.mark("Fold each long cord in half through the ring, and even up the ends.");
            b.y = r + (far + 2.4) * d;
            rings.push(Ring { r, thick, z: 0.0 });
        } else if self.on_handles() {
            // The same on two rings, one in front of the other.
            let (each, pairs) = (n / 2, n / 4);
            let thick = (0.055 * self.ring_mm).max(1.5);
            let r = (self.ring_mm / 2.0 + thick).max(0.62 * pairs as f64 * d);
            let far = thick / d + 0.55;
            let apart = (0.35 * bag_radius(&self.sections[0], n, d)).max(thick + 3.0 * d);
            for (h, z) in [(0, apart), (1, -apart)] {
                for k in 0..pairs {
                    let x = (k as f64 - (pairs as f64 - 1.0) / 2.0) * 1.05;
                    let bar = (r * r - (x * d).powi(2)).max(0.0).sqrt() / d;
                    for (c, sg) in [(2 * k, 1.0), (2 * k + 1, -1.0)] {
                        let c = h * each + c;
                        for deg in [90.0f64, 60.0, 30.0, 0.0, -30.0] {
                            let (sn, cn) = deg.to_radians().sin_cos();
                            b.to(c, x, (bar - far * sn) * d, z / d + sg * far * cn);
                        }
                        b.to(c, x * 0.9, (bar + far + 2.0) * d, z / d + sg * 0.55);
                    }
                }
                b.mark(if h == 0 {
                    "Fold half of the long cords through one ring, and even up the ends."
                } else {
                    "Fold the other half through the second ring."
                });
                rings.push(Ring { r, thick, z });
            }
            b.y = r + (far + 2.2) * d;
        } else if self.top == Top::Loop && n % 2 == 0 {
            // Nested arches: the outside cords are the two halves of one.
            let inner = (self.loop_mm / 2.0 / d).max(1.0) + 0.5;
            let half = n / 2;
            let outer = inner + half as f64 - 1.0;
            let legs = 1.35 * inner + 1.6 + 0.5 * half as f64;
            for k in 0..half {
                let r = inner + k as f64;
                for (c, sg) in [(half - 1 - k, -1.0), (half + k, 1.0)] {
                    for deg in [90.0f64, 67.0, 45.0, 22.0, 0.0, -22.0] {
                        let a = deg.to_radians();
                        b.to(c, sg * r * a.cos(), (outer - r * a.sin()) * d, 0.0);
                    }
                    b.to(c, sg * (0.5 + 1.02 * k as f64), (outer + legs) * d, 0.0);
                    b.to(c, sg * (0.5 + 1.02 * k as f64), (outer + legs + 0.8) * d, 0.0);
                }
            }
            b.mark("Fold the long cords in half together, and leave a loop at the top just big enough for the button or bead to push through.");
            b.y = (outer + legs + 0.6) * d;
        } else {
            b.rest();
        }
        let mut spans = Vec::new();
        let mut skipped = Vec::new();
        let mut arrive = Vec::new();
        for (i, s) in self.sections.iter().enumerate() {
            b.section = i;
            arrive.push(b.order.clone());
            let top = b.y;
            b.fringes = self.sections[i + 1..]
                .iter()
                .filter(|s| s.kind == Kind::Fringe)
                .map(|s| s.count as usize)
                .sum();
            // Basket parts only go on a basket, and nothing else does. A border
            // finishes it, and it has one base.
            let astray = s.kind.basket() != basket || b.basket.is_some_and(|b| b.done || s.kind == Kind::BasketBase);
            if s.groups(n).1 == 0 || b.worn_end.is_some() || whole.is_some_and(|w| w != i) || astray {
                skipped.push(i);
            } else {
                b.section(s);
                b.snug = s.kind.with_yarn();
            }
            spans.push((top.min(b.y), top.max(b.y)));
        }
        // A mat that can't be made leaves nothing to draw, so its cords just hang.
        let made = whole.is_some_and(|w| !skipped.contains(&w));
        if whole.is_some() && !made {
            b.rest();
            b.y += 20.0 * d;
        }
        if basket {
            b.basket_end();
        } else if b.worn_end.is_none() && !made {
            b.y += 0.5 * d;
            b.rest();
        }
        if self.sections.is_empty() {
            b.y += 20.0 * d;
            b.rest();
        }

        let (mut strands, mut places) = (Vec::new(), Vec::new());
        for (i, c) in b.ctl.iter().enumerate() {
            let (pts, at) = curve(c, relax::STEP * d);
            strands.push(Strand {
                pts,
                rgb: b.rgb[i],
                extra: i >= n,
                job: if i >= n { b.jobs[i - n] } else { Use::Tie },
                piece: if i >= n {
                    b.extras[i - n]
                } else if made && self.one_color() {
                    // One long cord that follows itself round.
                    Some(0)
                } else {
                    Some(self.partner(i).map_or(i, |p| p.min(i)))
                },
            });
            places.push(at);
        }
        let points: usize = strands.iter().map(|s| s.pts.len()).sum();
        // Very big pieces get fewer rounds, so editing stays quick.
        let rounds = if points > 30_000 { rounds / 2 } else { rounds };
        let solids = relax::Solids {
            hold: if whole.is_some() || basket {
                0.05
            } else if bag {
                0.025
            } else {
                0.0
            },
            beads: &b.beads,
            pots: &b.pots,
            rings: &rings,
        };
        // A coil already lies as it should.
        if !coil {
            relax::relax(&mut strands, &solids, d, rounds);
        }
        let steps = b
            .marks
            .into_iter()
            .map(|(caption, section, at)| Step {
                caption,
                section,
                upto: (0..places.len())
                    .map(|c| at.get(c).map_or(0, |&k| if k == 0 { 0 } else { places[c][k - 1] }))
                    .collect(),
            })
            .collect();
        // A loop fastens over the button or bead near the other end.
        let worn_end = b.worn_end.or_else(|| {
            // The last bead or button, when only its knot and tails come after it.
            let end = |s: &&Section| !matches!(s.kind, Kind::Loose | Kind::Overhand | Kind::Wrap);
            let fastens = self
                .sections
                .iter()
                .rev()
                .find(end)
                .is_some_and(|s| matches!(s.kind, Kind::Beads | Kind::Button));
            let last = b
                .beads
                .last()
                .filter(|_| fastens && self.top == Top::Loop && n % 2 == 0)?;
            Some(last.c[1])
        });
        Model {
            d,
            strands,
            beads: b.beads,
            pots: b.pots,
            rings,
            steps,
            dowel,
            spans,
            skipped,
            arrive,
            charts: b.charts,
            worn_end,
            stiff: basket || coil,
        }
    }

    /// Colors the cords to suit friendship pattern `i`, following each cord
    /// back up to the top.
    pub fn suit_cords(&mut self, i: usize) {
        let n = self.cords.len();
        let Some(s) = self
            .sections
            .get_mut(i)
            .filter(|s| s.kind == Kind::Friendship && !s.paint.is_empty())
        else {
            return;
        };
        if s.groups(n).1 == 0 {
            return;
        }
        s.fit_picture(n);
        let s = s.clone();
        // Only the sections above matter for where the cords arrive.
        let above = Design {
            sections: self.sections[..=i]
                .iter()
                .map(|s| Section {
                    count: if s.kind == Kind::Friendship { 0 } else { s.count },
                    ..s.clone()
                })
                .collect(),
            ..self.clone()
        };
        let has_pattern_above = self.sections[..i].iter().any(|s| s.kind == Kind::Friendship);
        let arrive = if has_pattern_above {
            self.build_with(0).arrive
        } else {
            above.build_with(0).arrive
        };
        let Some(order) = arrive.get(i) else { return };
        // The two halves of a folded cord must match.
        let pairs: Vec<(usize, usize)> = (0..n)
            .filter_map(|a| {
                let b = self.partner(a).filter(|b| *b > a)?;
                Some((order.iter().position(|c| *c == a)?, order.iter().position(|c| *c == b)?))
            })
            .collect();
        let v = friendship::suit(&s.grid, n, s.paint.len(), |v| pairs.iter().all(|&(a, b)| v[a] == v[b]));
        for (&c, k) in order.iter().zip(v) {
            self.cords[c] = s.paint[k as usize];
        }
    }

    /// A short, loose sample of one section with every cord a different
    /// colour, to show how it's made.
    pub fn demo(&self, i: usize) -> Option<Design> {
        let s = self.sections.get(i)?;
        let (g, m) = s.groups(self.cords.len());
        if m == 0 {
            return None;
        }
        if s.kind == Kind::Friendship {
            // The pattern's own colors, in the order they arrive.
            let m = self.build_with(0);
            let cords = m.arrive.get(i)?.iter().map(|&c| self.cords[c]).collect();
            let mut s = Section { count: 1, ..s.clone() };
            s.grid.truncate(8);
            return Some(Design {
                name: s.kind.label().into(),
                cords,
                cord_mm: self.cord_mm,
                look: self.look,
                sections: vec![s],
                ..Design::default()
            });
        }
        if s.kind.whole() {
            return Some(Design {
                sections: vec![s.clone()],
                ..self.clone()
            });
        }
        if s.kind == Kind::Hanger {
            // Fewer knots, and a color for each arm.
            let n = self.cords.len();
            let colours = [
                [46, 118, 126],
                [232, 214, 178],
                [190, 92, 54],
                [214, 164, 66],
                [48, 66, 110],
                [132, 152, 116],
            ];
            return Some(Design {
                name: s.kind.label().into(),
                cords: (0..n).map(|i| colours[i / 4 % 6]).collect(),
                cord_mm: self.cord_mm,
                look: self.look,
                sections: vec![Section {
                    count: s.count.min(4),
                    hanger: crate::Hanger {
                        loose_mm: 0.0,
                        ..s.hanger
                    },
                    ..s.clone()
                }],
                ..Design::default()
            });
        }
        if s.kind.basket() {
            // On a small base of its own, with colors that show who's who.
            let mut base = self.sections[0].clone();
            base.basket.wide_mm = 0.0;
            let mut sections = vec![base];
            if s.kind != Kind::BasketBase {
                sections.push(Section {
                    count: s.count.min(4),
                    ..s.clone()
                });
            }
            for s in &mut sections {
                (s.rgb, s.rgb2) = ([46, 118, 126], [190, 92, 54]);
            }
            if s.kind == Kind::BasketBorder {
                sections[1] = Section {
                    count: 2,
                    ..Section::new(Kind::BasketTwine)
                };
                sections.push(s.clone());
            }
            return Some(Design {
                sections,
                ..self.clone()
            });
        }
        if s.kind == Kind::NetBag {
            // Three rows show how it goes.
            return Some(Design {
                sections: vec![Section {
                    count: s.count.min(3),
                    ..s.clone()
                }],
                ..self.clone()
            });
        }
        let g = match s.kind {
            Kind::Friendship | Kind::Hanger | Kind::NetBag | Kind::Mat | Kind::TurksHead | Kind::RopeBowl => g,
            Kind::BasketBase | Kind::BasketWeave | Kind::BasketTwine | Kind::BasketBorder => g,
            Kind::Yarn if s.shape != Shape::Plain => g.min(12),
            Kind::Yarn | Kind::Soumak | Kind::Fringe => g.min(8),
            Kind::Herringbone | Kind::Diamond => g.min(12),
            Kind::AltSquare => 8,
            Kind::HitchBar => g.min(5),
            Kind::Weave | Kind::FlatBraid => g.min(7),
            Kind::Twill | Kind::Basket => g.min(8),
            Kind::Square | Kind::Spiral | Kind::LarksHead => g.min(6),
            Kind::Overhand => g.min(4),
            Kind::Beads | Kind::Wrap | Kind::Loose | Kind::Button | Kind::Sliding => g.min(6),
            Kind::RoundBraid => g.min(8),
        };
        let colours = [
            [46, 118, 126],
            [232, 214, 178],
            [190, 92, 54],
            [214, 164, 66],
            [48, 66, 110],
            [132, 152, 116],
            [150, 70, 96],
            [120, 170, 190],
        ];
        let mut cords: Vec<[u8; 3]> = (0..g).map(|k| colours[k % 8]).collect();
        if matches!(s.kind, Kind::Square | Kind::Spiral) {
            cords[1..g - 1].fill(colours[1]);
            cords[g - 1] = colours[2];
        }
        if s.kind.woven() {
            cords[1..].fill(colours[1]);
            if s.two_wefts() {
                cords[g - 1] = colours[2];
            }
        }
        if s.kind == Kind::Wrap || s.kind.with_yarn() {
            // Plain, so that the wrapping cord stands out.
            let near = |a: [u8; 3], b: [u8; 3]| (0..3).map(|k| a[k].abs_diff(b[k]) as u32).sum::<u32>() < 120;
            let two = s.kind == Kind::Yarn && s.shape != Shape::Plain;
            let plain = [1, 0, 3, 4].map(|k| colours[k]);
            let clear = plain.into_iter().find(|&c| match s.pictured() {
                true => s.woven_colors().iter().all(|w| !near(c, w.0)),
                false => !near(c, s.rgb) && !(two && near(c, s.rgb2)),
            });
            cords.fill(clear.unwrap_or(colours[1]));
        }
        if s.kind == Kind::LarksHead {
            cords[1..].fill(colours[1]);
        }
        let most = match s.kind {
            Kind::FlatBraid | Kind::RoundBraid => 8,
            k if k.woven() && s.two_wefts() => 12,
            Kind::Herringbone | Kind::Diamond => 12,
            Kind::Weave | Kind::Twill | Kind::Basket => 8,
            Kind::Sliding => 2,
            Kind::Spiral => 8,
            Kind::Square | Kind::LarksHead => 3,
            Kind::AltSquare => 3,
            Kind::Yarn => 12,
            Kind::Soumak | Kind::Fringe => 2,
            Kind::HitchBar => 2,
            Kind::Wrap => 6,
            _ => 1,
        };
        let mut s = s.clone();
        if s.pictured() {
            // The middle of it, from the top.
            s.count = s.count.min(most);
            s.fit_picture(cords.len());
        }
        Some(Design {
            name: s.kind.label().into(),
            cords,
            cord_mm: self.cord_mm,
            look: self.look,
            sections: vec![Section {
                count: s.count.min(most),
                group: 0,
                length_mm: s.length_mm.min(if s.kind == Kind::Fringe { 45.0 } else { 20.0 }),
                ..s.clone()
            }],
            ..Design::default()
        })
    }
}

impl Model {
    /// The finished length, top to bottom, mm.
    pub fn length(&self) -> f64 {
        let (lo, hi) = self.bounds_y();
        self.worn_end.unwrap_or(hi) - lo
    }
    fn bounds_y(&self) -> (f64, f64) {
        let mut b = self
            .strands
            .iter()
            .flat_map(|s| &s.pts)
            .fold((f64::MAX, f64::MIN), |b, p| (b.0.min(p[1]), b.1.max(p[1])));
        for r in &self.rings {
            b.0 = b.0.min(-r.r - r.thick);
        }
        if let Some((y, r, _)) = self.dowel {
            b.0 = b.0.min(y - r);
        }
        b
    }
    /// How wide the worked part is, mm (the dowel not counted).
    pub fn width(&self) -> f64 {
        let b = self
            .strands
            .iter()
            .flat_map(|s| &s.pts)
            .fold((f64::MAX, f64::MIN), |b, p| (b.0.min(p[0]), b.1.max(p[0])));
        b.1 - b.0 + self.d
    }
    /// The middle, and half the width, height and depth.
    pub fn extent(&self) -> ([f64; 3], [f64; 3]) {
        let (y0, y1) = self.bounds_y();
        let mut hx = self.width() / 2.0;
        let mut hz = self
            .strands
            .iter()
            .flat_map(|s| &s.pts)
            .fold(0.0f64, |m, p| m.max(p[2].abs()));
        for p in &self.pots {
            hx = hx.max(p.wide);
            hz = hz.max(p.wide);
        }
        for r in &self.rings {
            hx = hx.max(r.r + r.thick);
            hz = hz.max(r.z.abs() + r.thick);
        }
        for b in &self.beads {
            hx = hx.max(b.c[0].abs() + b.r);
            hz = hz.max(b.r);
        }
        if let Some((_, _, h)) = self.dowel {
            hx = hx.max(h);
        }
        ([0.0, (y0 + y1) / 2.0, 0.0], [hx, (y1 - y0) / 2.0 + self.d, hz + self.d])
    }

    /// The piece partly made: `t` steps done (2.5 is half way through the
    /// third). Each cord hangs down from where it has got to.
    pub fn partly(&self, t: f64) -> Model {
        if self.steps.is_empty() || t >= self.steps.len() as f64 {
            return self.clone();
        }
        let t = t.max(0.0);
        let (k, u) = (t.floor() as usize, t.fract());
        let u = u * u * (3.0 - 2.0 * u);
        let mut m = self.clone();
        let d = self.d;
        for (c, s) in m.strands.iter_mut().enumerate() {
            let from = if k == 0 { 0 } else { self.steps[k - 1].upto[c] };
            let to = self.steps[k].upto[c];
            let at = from as f64 + (to as f64 - from as f64) * u;
            if s.extra && at < 0.5 {
                s.pts.clear();
                continue;
            }
            let i = at.floor() as usize;
            if i + 1 >= s.pts.len() {
                continue;
            }
            let (a, b) = (s.pts[i], s.pts[i + 1]);
            let f = at.fract();
            let tip = [0, 1, 2].map(|q| a[q] + (b[q] - a[q]) * f);
            let l = dist(a, b).max(1e-9);
            let mut dir = [0, 1, 2].map(|q| (b[q] - a[q]) / l);
            if self.stiff {
                // The way it has been going, not its last little bend.
                let a = s.pts[i.saturating_sub(6)];
                let l = dist(a, b).max(1e-9);
                dir = [0, 1, 2].map(|q| (b[q] - a[q]) / l);
            }
            s.pts.truncate(i + 1);
            s.pts.push(tip);
            let mut p = tip;
            // Out the way it was going, then hanging down.
            for _ in 0..24 {
                if !self.stiff {
                    dir[1] += 0.16;
                }
                let l = dist(dir, [0.0; 3]).max(1e-9);
                dir = dir.map(|v| v / l);
                p = [0, 1, 2].map(|q| p[q] + dir[q] * d * 0.4);
                s.pts.push(p);
            }
        }
        m.pots.retain(|p| p.step < k);
        m.beads.retain(|b| b.step < k || (b.step == k && u > 0.35));
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relax::closest;

    fn one(kind: Kind, n: usize, count: u32) -> Design {
        let mut d = Design {
            sections: vec![Section {
                count,
                ..Section::new(kind)
            }],
            ..Design::default()
        };
        if kind.basket() && kind != Kind::BasketBase {
            d.sections.insert(0, Section::new(Kind::BasketBase));
            d.sections[0].basket.wide_mm = 80.0;
        }
        d.set_cords(n);
        d.suit_cords(0);
        d
    }

    /// No two cords end up inside each other, whatever is made.
    #[test]
    fn cords_do_not_overlap() {
        for kind in Kind::ALL {
            for n in [4, 5, 6, 8, 12, 16] {
                let d = one(kind, n, 6);
                let mut m = d.build();
                if d.on_basket() || (kind == Kind::RopeBowl && !m.steps.is_empty() && m.skipped.is_empty()) {
                    // The two halves of a spoke meet in the middle, and one
                    // color of rope starts where the last one ends.
                    m.strands[..n].iter_mut().for_each(|s| drop(s.pts.drain(..4)));
                }
                // The two halves of a separate cord meet in its middle.
                m.strands
                    .iter_mut()
                    .filter(|s| s.extra)
                    .for_each(|s| drop(s.pts.drain(..4)));
                let c = closest(&m.strands, &m.beads, m.d);
                println!("{kind:?} {n}: {c:.2}");
                // Friendship knots sit so close that the cords squash a little.
                let room = if kind == Kind::Friendship { 0.65 } else { 0.72 };
                assert!(c > room, "{kind:?} with {n} cords: {c:.2}");
            }
        }
        for d in Design::samples() {
            let mut m = d.build();
            if d.partner(0).is_some() || d.sections[0].kind == Kind::RopeBowl {
                // The two halves of a folded cord meet at the fold.
                m.strands.iter_mut().for_each(|s| drop(s.pts.drain(..6)));
            }
            m.strands
                .iter_mut()
                .filter(|s| s.extra)
                .for_each(|s| drop(s.pts.drain(..4)));
            let c = closest(&m.strands, &m.beads, m.d);
            println!("{}: {c:.2}", d.name);
            assert!(c > 0.65, "{}: {c:.2}", d.name);
        }
    }

    /// Two-cord weaves in every pattern stay clear of each other, stay woven,
    /// and hand every cord on to the next section.
    #[test]
    fn two_color_weaves() {
        for kind in [Kind::Weave, Kind::Twill, Kind::Basket, Kind::Herringbone, Kind::Diamond] {
            for colors in Colors::ALL {
                for band in [1, 2, 3, 4] {
                    let mut d = one(kind, 10, 14);
                    d.sections[0].colors = colors;
                    d.sections[0].band = band;
                    d.sections.push(Section::new(Kind::Overhand));
                    let m = d.build();
                    let c = closest(&m.strands, &m.beads, m.d);
                    assert!(c > 0.7, "{kind:?} {colors:?} {band}: {c:.2}");
                    assert_eq!(m.steps.len(), 15);
                }
            }
        }
    }

    /// The knot's determinant, from its crossings: 1 for a cord that isn't
    /// knotted, 3 for an overhand knot. Curls and turning don't change it.
    fn determinant(p: &[[f64; 3]]) -> f64 {
        let mut hits: Vec<(f64, f64)> = Vec::new(); // where it goes over, and under
        for i in 0..p.len() - 1 {
            for j in i + 2..p.len() - 1 {
                if let Some((t, u, over)) = crossing_at(p[i], p[i + 1], p[j], p[j + 1]) {
                    let (i, j) = (i as f64 + t, j as f64 + u);
                    hits.push(if over { (i, j) } else { (j, i) });
                }
            }
        }
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        let n = hits.len();
        if n < 2 {
            return 1.0;
        }
        // Between two unders is one arc. At each crossing, twice the arc on
        // top less the two underneath is nothing.
        let mut m = vec![vec![0.0f64; n]; n];
        for (k, h) in hits.iter().enumerate() {
            let top = hits.iter().filter(|q| q.1 < h.0).count() % n;
            m[k][top] += 2.0;
            m[k][k] -= 1.0;
            m[k][(k + 1) % n] -= 1.0;
        }
        // One row and column can always be left out.
        let mut det = 1.0;
        for c in 1..n {
            let best = (c..n).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap();
            if m[best][c].abs() < 1e-9 {
                return 0.0;
            }
            m.swap(c, best);
            det *= m[c][c];
            for r in c + 1..n {
                let f = m[r][c] / m[c][c];
                for q in c..n {
                    m[r][q] -= f * m[c][q];
                }
            }
        }
        det.abs()
    }

    #[test]
    fn an_overhand_knot_stays_tied() {
        for g in 1..=8 {
            let mut d = one(Kind::Overhand, 8, 1);
            d.sections[0].group = g;
            // Cords left over from the groups hang straight.
            let kinds: Vec<f64> = d.build().strands.iter().map(|s| determinant(&s.pts).round()).collect();
            let tied = kinds.iter().filter(|k| **k == 3.0).count();
            assert_eq!(tied, 8 / g * g, "groups of {g}: {kinds:?}");
            assert!(kinds.iter().all(|k| *k == 3.0 || *k == 1.0), "{kinds:?}");
        }
        // And a cord that isn't knotted passes straight through.
        for s in one(Kind::Square, 4, 3).build().strands {
            assert!((determinant(&s.pts) - 1.0).abs() < 1e-6);
        }
    }

    /// A pattern under a braid, on a loop: the cords are followed back up, both
    /// halves of each folded cord match, and every knot has its color.
    #[test]
    fn cords_are_colored_to_suit_a_pattern() {
        for top in [Top::Loose, Top::Loop] {
            let mut d = Design::default();
            d.set_cords(8);
            d.top = top;
            d.sections = vec![
                Section {
                    count: 7,
                    ..Section::new(Kind::FlatBraid)
                },
                Section::friendship(crate::Preset::Chevron, 8, vec![[1; 3], [90; 3], [200; 3]], 3),
            ];
            d.suit_cords(1);
            let m = d.build();
            println!("{top:?}: {} wrong", m.charts[0].1.wrong.len());
            assert!(m.charts[0].1.wrong.is_empty(), "{top:?}");
            for i in 0..8 {
                assert!(d.partner(i).is_none_or(|p| d.cords[p] == d.cords[i]));
            }
        }
    }

    /// Both ends of a wrapping cord are hidden: inside the turns, not on them.
    #[test]
    fn wrap_ends_are_tucked_in() {
        for n in [4, 6, 8, 12, 16, 24] {
            for count in [3, 8] {
                let m = one(Kind::Wrap, n, count).build();
                let w = m.strands.iter().find(|s| s.extra).unwrap();
                let far = |p: &[f64; 3]| p[0].hypot(p[2]);
                let (out, lo, hi) = w.pts.iter().fold((0.0f64, f64::MAX, f64::MIN), |a, p| {
                    (a.0.max(far(p)), a.1.min(p[1]), a.2.max(p[1]))
                });
                for p in [w.pts.first().unwrap(), w.pts.last().unwrap()] {
                    assert!(
                        far(p) < out - 0.8 * m.d,
                        "{n} cords, {count}: an end is out on the turns, {:.2} of {:.2}",
                        far(p) / m.d,
                        out / m.d
                    );
                    assert!(
                        p[1] > lo + 0.5 * m.d && p[1] < hi - 0.3 * m.d,
                        "{n} cords: an end sticks out"
                    );
                }
            }
        }
    }

    #[test]
    fn nothing_is_worked_after_a_sliding_knot() {
        let mut d = one(Kind::Sliding, 4, 3);
        d.sections.push(Section::new(Kind::Square));
        assert_eq!(d.build().skipped, vec![1]);
    }

    /// Following the cords down a braid gives a proper over-one-under-one.
    #[test]
    fn braid_goes_over_and_under_in_turn() {
        for n in 3..8 {
            let m = one(Kind::FlatBraid, n, 24).build();
            for (c, s) in m.strands.iter().enumerate() {
                let mut hits: Vec<(usize, bool)> = Vec::new();
                for (o, q) in m.strands.iter().enumerate().filter(|(o, _)| *o != c) {
                    let _ = o;
                    for i in 0..s.pts.len() - 1 {
                        for j in 0..q.pts.len() - 1 {
                            if let Some(over) = crossing(s.pts[i], s.pts[i + 1], q.pts[j], q.pts[j + 1]) {
                                hits.push((i, over));
                            }
                        }
                    }
                }
                hits.sort();
                assert!(hits.len() > 5);
                assert!(hits.windows(2).all(|w| w[0].1 != w[1].1), "cord {c} of {n}");
            }
        }
    }

    /// Whether two pieces of cord cross as seen from the front, and if the first is on top.
    fn crossing(a: [f64; 3], b: [f64; 3], c: [f64; 3], e: [f64; 3]) -> Option<bool> {
        crossing_at(a, b, c, e).map(|x| x.2)
    }

    /// The same, with how far along each piece they cross.
    fn crossing_at(a: [f64; 3], b: [f64; 3], c: [f64; 3], e: [f64; 3]) -> Option<(f64, f64, bool)> {
        let (r, s) = ([b[0] - a[0], b[1] - a[1]], [e[0] - c[0], e[1] - c[1]]);
        let den = r[0] * s[1] - r[1] * s[0];
        if den.abs() < 1e-12 {
            return None;
        }
        let w = [c[0] - a[0], c[1] - a[1]];
        let t = (w[0] * s[1] - w[1] * s[0]) / den;
        let u = (w[0] * r[1] - w[1] * r[0]) / den;
        ((0.0..1.0).contains(&t) && (0.0..1.0).contains(&u))
            .then(|| (t, u, a[2] + (b[2] - a[2]) * t > c[2] + (e[2] - c[2]) * u))
    }

    /// The knots are still tied after being pulled snug: the crossings seen
    /// from the front, as a signed count for each pair of cords, don't change.
    #[test]
    fn pulling_snug_keeps_the_knots() {
        let writhe = |m: &Model| -> Vec<i32> {
            let k = m.strands.len();
            let mut v = vec![0; k * k];
            for a in 0..k {
                for b in a + 1..k {
                    for w in m.strands[a].pts.windows(2) {
                        for q in m.strands[b].pts.windows(2) {
                            if let Some(over) = crossing(w[0], w[1], q[0], q[1]) {
                                let r = (w[1][0] - w[0][0]) * (q[1][1] - q[0][1])
                                    - (w[1][1] - w[0][1]) * (q[1][0] - q[0][0]);
                                v[a * k + b] += if (r > 0.0) == over { 1 } else { -1 };
                            }
                        }
                    }
                }
            }
            v
        };
        for kind in Kind::ALL {
            for n in [4, 6, 8] {
                let d = one(kind, n, 5);
                let (before, after) = (d.build_with(0), d.build());
                let k = before.strands.len();
                for (i, (x, y)) in writhe(&before).into_iter().zip(writhe(&after)).enumerate() {
                    // A wrapping cord's own ends are loose inside the bunch,
                    // so each may lie either side of the cord next to it. So
                    // are the hanging ends of a fringe.
                    let loose = before.strands[i / k].extra || before.strands[i % k].extra;
                    assert!(
                        (x - y).abs() <= (matches!(kind, Kind::Wrap | Kind::Fringe) && loose) as i32,
                        "{kind:?} with {n} cords: {x} is now {y}"
                    );
                }
            }
        }
    }

    /// Changing colors the quick way gives just what building it afresh does.
    #[test]
    fn recolored_is_the_same_as_rebuilt() {
        for old in Design::samples() {
            let m = old.build();
            let mut d = old.clone();
            d.cords.iter_mut().for_each(|c| c[0] ^= 0x55);
            for s in &mut d.sections {
                s.rgb[1] ^= 0x55;
                s.rgb2[2] ^= 0x55;
            }
            let (a, b) = (d.rebuild(&old, &m), d.build());
            assert_eq!(a.strands.len(), b.strands.len(), "{}", d.name);
            for (a, b) in a.strands.iter().zip(&b.strands) {
                assert!(a.pts == b.pts && a.rgb == b.rgb && a.piece == b.piece, "{}", d.name);
            }
            assert_eq!(a.extent(), b.extent(), "{}", d.name);
        }
    }

    /// Baskets take only their own sections, in order, and those need a base.
    #[test]
    fn baskets_go_together() {
        let part = |k: &[Kind]| {
            let mut d = Design {
                sections: k.iter().map(|&k| Section::new(k)).collect(),
                ..Design::default()
            };
            d.set_cords(16);
            d.build().skipped
        };
        use Kind::*;
        assert!(part(&[BasketBase, BasketWeave, BasketTwine, BasketBorder]).is_empty());
        assert_eq!(
            part(&[BasketBase, Square, BasketBase, BasketBorder, BasketWeave]),
            vec![1, 2, 4]
        );
        assert_eq!(part(&[Square, BasketWeave]), vec![1]);
        // Each spoke is two stakes, opposite each other.
        let d = Design::samples().into_iter().find(|d| d.on_basket()).unwrap();
        for i in 0..d.cords.len() {
            let j = d.partner(i).unwrap();
            assert!(i != j && d.partner(j) == Some(i));
        }
    }

    #[test]
    fn steps_end_with_the_finished_piece() {
        for d in Design::samples() {
            let m = d.build();
            assert!(!m.steps.is_empty() && m.skipped.is_empty());
            for w in m.steps.windows(2) {
                assert!(w[0].upto.iter().zip(&w[1].upto).all(|(a, b)| a <= b));
            }
            m.partly(0.0);
            m.partly(m.steps.len() as f64 - 0.5);
        }
    }

    #[test]
    fn too_few_cords_are_skipped_not_broken() {
        for kind in Kind::ALL {
            for n in 1..=MAX {
                one(kind, n, 2).build_with(2);
            }
        }
        assert_eq!(one(Kind::RoundBraid, 2, 4).build().skipped, vec![0]);
    }
    const MAX: usize = crate::design::MAX_CORDS;
}
