//! Themes that people build themselves: any pictures together, in front of any
//! background. Colors aren't given here. Each picture takes the ones from the
//! palette that are nearest to its usual ones.

use super::*;
use crate::recolor::apart;

choices!(Ground {
    #[default]
    Auto "Surprise me",
    Plain "Plain",
    Hills "Hills",
    Mountains "Mountains",
    Sea "Sea",
    Sky "Banded sky",
    Stripes "Stripes",
    Checks "Checks",
    Zigzag "Zigzags",
});
choices!(Extra {
    #[default]
    Auto "Surprise me",
    None "Nothing",
    Sun "Sun",
    Moon "Moon",
    Gulls "Gulls far away",
    Dots "Small dots",
});
choices!(Size {
    Small "Small",
    #[default]
    Medium "Medium",
    Large "Large",
});
choices!(Edging {
    #[default]
    Auto "Surprise me",
    Lines "Lines",
    Teeth "Triangles",
    Checks "Checks",
    Zigzag "Zigzag",
});

/// Most pictures in one theme.
pub const MOST: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub motif: Motif,
    pub often: Amount,
    /// Its main color's place in the palette, or the nearest to its usual one.
    pub color: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Build {
    pub items: Vec<Item>,
    pub ground: Ground,
    pub extra: Extra,
    pub size: Size,
    pub edging: Edging,
}

pub fn often(a: Amount) -> &'static str {
    match a {
        Amount::Low => "Rarely",
        Amount::Medium => "Sometimes",
        Amount::High => "Often",
    }
}

fn word(m: Motif) -> String {
    m.label().to_lowercase().replace(' ', "-")
}

impl Item {
    pub fn new(motif: Motif) -> Item {
        Item {
            motif,
            often: Amount::Medium,
            color: None,
        }
    }
}

impl Build {
    /// Something to start from: what another theme shows.
    pub fn like(theme: Theme) -> Build {
        let mut items: Vec<Item> = theme.motifs().iter().map(|m| Item::new(m.0)).collect();
        if items.is_empty() {
            items = vec![Item::new(M::Lighthouse), Item::new(M::Pine)];
        }
        Build {
            items,
            ..Build::default()
        }
    }

    /// One word with all of it.
    pub(super) fn to_text(&self) -> String {
        let items: Vec<String> = self
            .items
            .iter()
            .map(|i| format!("{}:{}:{}", word(i.motif), i.often as usize, i.color.unwrap_or(0)))
            .collect();
        format!(
            "{}/{}/{}/{}/{}",
            items.join(","),
            self.ground as usize,
            self.extra as usize,
            self.size as usize,
            self.edging as usize
        )
    }
    pub(super) fn from_text(t: &str) -> Option<Build> {
        fn one<T: Copy>(all: &[T], t: &str) -> Option<T> {
            all.get(t.parse::<usize>().ok()?).copied()
        }
        let v: Vec<&str> = t.split('/').collect();
        let [items, ground, extra, size, edging] = v[..] else {
            return None;
        };
        let mut list: Vec<Item> = vec![];
        for i in items.split(',').filter(|i| !i.is_empty()) {
            let w: Vec<&str> = i.split(':').collect();
            let [name, often, color] = w[..] else { return None };
            let motif = *Motif::ALL.iter().find(|&&m| word(m) == name)?;
            if list.iter().all(|i| i.motif != motif) {
                list.push(Item {
                    motif,
                    often: one(Amount::ALL, often)?,
                    color: color.parse().ok().filter(|c| (1..6).contains(c)),
                });
            }
        }
        list.truncate(MOST);
        Some(Build {
            items: list,
            ground: one(Ground::ALL, ground)?,
            extra: one(Extra::ALL, extra)?,
            size: one(Size::ALL, size)?,
            edging: one(Edging::ALL, edging)?,
        })
    }

    /// What to call a hanging made from it.
    pub(super) fn name(&self) -> String {
        match &self.items[..] {
            [] => "My pattern".into(),
            [a] => a.motif.label().into(),
            [a, b] => format!("{} and {}", a.motif.label(), b.motif.label().to_lowercase()),
            [a, ..] => format!("{} and more", a.motif.label()),
        }
    }
}

/// The colors a thing usually has, by the numbers of its shapes' colors.
fn usual(m: Motif) -> [Rgb; 4] {
    match m {
        M::Star => [GOLD; 4],
        M::Moon => [YELLOW; 4],
        M::Snowflake => [WHITE; 4],
        M::Sun => [YELLOW; 4],
        M::Diamond => [RED, GOLD, NAVY, NAVY],
        M::Pine | M::Palm => [GREEN, BROWN, BROWN, BROWN],
        M::Pumpkin => [ORANGE, BROWN, BROWN, BROWN],
        M::Chick => [YELLOW, ORANGE, ORANGE, ORANGE],
        M::CandyCane => [RED, WHITE, WHITE, WHITE],
        M::Turtle => [GREEN, BROWN, BROWN, BROWN],
        M::Boat => [WHITE, RED, RED, RED],
        M::Snowman => [WHITE, BLACK, RED, RED],
        M::AngelFish => [YELLOW, BLUE, BLACK, BLACK],
        M::Bird => [BLUE, GOLD, NAVY, NAVY],
        M::Gull => [WHITE, NAVY, NAVY, NAVY],
        M::Starfish => [ORANGE, CREAM, CREAM, CREAM],
        M::Shell => [PINK, CREAM, CREAM, CREAM],
        M::Umbrella => [RED, WHITE, BROWN, BROWN],
        M::Butterfly => [ORANGE, GOLD, BLACK, BLACK],
        _ => {
            let (t, c) = Theme::ALL
                .iter()
                .find_map(|t| t.motifs().iter().find(|x| x.0 == m).map(|x| (t, x.1)))
                .unwrap_or((&Theme::Spring, [1, 2, 3, 3]));
            let p = t.palettes()[0];
            c.map(|c| p[c.min(p.len() - 1)])
        }
    }
}

/// A small picture of one, `n` dots each way: red, green, blue and how solid.
pub fn icon(m: Motif, n: usize) -> Vec<[u8; 4]> {
    let colors = usual(m);
    let parts = m.parts();
    let half = n as f64 / 2.0;
    let (hw, hh) = if m.tall() > 1.0 {
        (half / m.tall(), half)
    } else {
        (half, half * m.tall())
    };
    (0..n * n)
        .map(|k| {
            let x = ((k % n) as f64 + 0.5 - half) / hw;
            let y = ((k / n) as f64 + 0.5 - half) / hh;
            let top = parts.iter().fold(None, |was, p| {
                if (!p.on || was.is_some()) && (p.inside)(x, y) {
                    Some(p.color)
                } else {
                    was
                }
            });
            top.map_or([0; 4], |c| {
                let c = colors[c];
                [c[0], c[1], c[2], 255]
            })
        })
        .collect()
}

/// The allowed color nearest to one that's wanted. Those to avoid are only
/// taken if there's nothing else. Never the background.
fn near(paint: &[Rgb], want: Rgb, avoid: &[usize]) -> usize {
    let cost = |&c: &usize| {
        let faint = if apart(paint[c], paint[0]) < 90.0 { 300.0 } else { 0.0 };
        apart(paint[c], want) + faint + if avoid.contains(&c) { 1000.0 } else { 0.0 }
    };
    (1..paint.len()).min_by(|a, b| cost(a).total_cmp(&cost(b))).unwrap_or(1)
}

/// The color that looks most like land.
fn land(paint: &[Rgb], avoid: &[usize]) -> usize {
    let like = |want| near(paint, want, avoid);
    let c = [GREEN, LEAF, BROWN, SAND, NAVY].map(|w| (apart(paint[like(w)], w), like(w)));
    let free = |c: &&(f64, usize)| !avoid.contains(&c.1);
    let best = |a: &&(f64, usize), b: &&(f64, usize)| a.0.total_cmp(&b.0);
    c.iter().filter(free).min_by(best).unwrap_or(&c[0]).1
}

/// The colors for a picture. `behind` is what it may be in front of.
fn dress(i: &Item, paint: &[Rgb], behind: &[usize]) -> [usize; 4] {
    let want = usual(i.motif);
    let main = i
        .color
        .filter(|&c| c < paint.len())
        .unwrap_or_else(|| near(paint, want[0], behind));
    let parts = i.motif.parts();
    let mut v = [main; 4];
    // On these it would cut into the outline.
    let whole = matches!(
        i.motif,
        M::Fox
            | M::Egg
            | M::CandyCane
            | M::Umbrella
            | M::Lighthouse
            | M::Gull
            | M::AngelFish
            | M::Ornament
            | M::Fish
            | M::Rabbit
    );
    for (j, c) in v.iter_mut().enumerate().skip(1) {
        if want[j] == want[0] {
            continue;
        }
        // What's drawn on the rest may show the background through it, but
        // must not be the same as the rest.
        let on = parts.iter().filter(|p| p.color == j).all(|p| p.on);
        let cost = |&c: &usize| {
            let lost = if c == main {
                if on {
                    500.0
                } else {
                    60.0
                }
            } else {
                0.0
            };
            let hole = if c == 0 { 40.0 } else { 0.0 };
            let faint = if !on && apart(paint[c], paint[0]) < 90.0 {
                300.0
            } else {
                0.0
            };
            apart(paint[c], want[j]) + lost + hole + faint
        };
        let from = if on && !whole { 0 } else { 1 };
        *c = (from..paint.len())
            .min_by(|a, b| cost(a).total_cmp(&cost(b)))
            .unwrap_or(main);
    }
    v
}

/// What's needed to put pictures in place.
struct Place<'a> {
    paint: &'a [Rgb],
    /// Colors of the background, besides the first.
    behind: Vec<usize>,
    /// Keep a gap all round, as the background has a pattern.
    gap: bool,
    /// Where the ground starts, in mm from the top.
    low: f64,
    size: f64,
    /// The width there is, in mm: less with a border down the sides.
    span: f64,
}

impl Place<'_> {
    /// Draws one with its middle at a place. Where it would run into its own
    /// color, or a pattern, there's a gap.
    fn stamp(&self, art: &mut Art, i: &Item, at: (f64, f64), wide: f64, flip: bool) {
        const NONE: u8 = 99;
        let colors = dress(i, self.paint, &self.behind);
        let mut one = Art::new(art.rows(), NONE as usize);
        one.stamp(i.motif, colors, at, wide, flip);
        let ground = (self.low / CELL.1) as usize;
        for r in 0..art.rows() {
            for c in 0..WIDE {
                let p = one.px[r][c];
                if p == NONE {
                    continue;
                }
                for (dr, dc) in [
                    (-2, 0),
                    (-1, 0),
                    (1, 0),
                    (2, 0),
                    (0, -1),
                    (0, 1),
                    (-1, -1),
                    (-1, 1),
                    (1, -1),
                    (1, 1),
                ] {
                    let (r, c) = ((r as i32 + dr) as usize, (c as i32 + dc) as usize);
                    if r < art.rows().min(ground) && c < WIDE && one.px[r][c] == NONE && (self.gap || art.px[r][c] == p)
                    {
                        art.px[r][c] = 0;
                    }
                }
            }
        }
        for (row, new) in art.px.iter_mut().zip(&one.px) {
            for (a, &b) in row.iter_mut().zip(new) {
                if b != NONE {
                    *a = b;
                }
            }
        }
    }
    /// How wide one can be in a space, with the size that was asked for.
    fn wide(&self, m: Motif, room: f64, high: f64) -> f64 {
        let most = room.min(high / m.tall());
        (most * self.size).max(m.least() as f64 * CELL.0).min(most)
    }
}

/// How many rows a border takes at each end.
fn border_rows(s: &Recipe, b: &Build) -> usize {
    let on = matches!(s.border, Border::Ends | Border::Round) && s.rows >= 40;
    match b.edging {
        _ if !on => 0,
        Edging::Lines => 5,
        Edging::Checks => 8,
        Edging::Auto | Edging::Teeth => 7,
        Edging::Zigzag => 10,
    }
}

/// Paints it all, inside the border if there is one.
pub(super) fn paint(art: &mut Art, rng: &mut Rng, s: &Recipe, b: &Build, k: usize) -> Usual {
    let edge = border_rows(s, b);
    let mut inner = Art::new(art.rows() - 2 * edge, 0);
    let usual = fill_in(&mut inner, rng, s, b, k);
    let rows = inner.rows();
    for (r, row) in art.px.iter_mut().enumerate() {
        // The ground and sky go on behind a border's teeth.
        *row = inner.px[r.saturating_sub(edge).min(rows - 1)].clone();
    }
    usual
}

/// One of them, the frequent ones more often.
fn draw<'a>(rng: &mut Rng, items: &[&'a Item]) -> Option<&'a Item> {
    let weight = |i: &Item| [1, 2, 5][i.often as usize];
    let mut at = rng.below(items.iter().map(|i| weight(i)).sum());
    items.iter().copied().find(|i| {
        let w = weight(i);
        let here = at < w;
        at = at.wrapping_sub(w);
        here
    })
}

fn fill_in(art: &mut Art, rng: &mut Rng, s: &Recipe, b: &Build, k: usize) -> Usual {
    let paint = &s.paint[..k];
    let all: Vec<&Item> = b.items.iter().collect();
    let ground = match b.ground {
        // A landscape doesn't go with rows of pictures.
        Ground::Auto if s.arrange == Arrange::Bands => Ground::Plain,
        Ground::Auto => rng.pick(&[
            Ground::Plain,
            Ground::Plain,
            Ground::Hills,
            Ground::Hills,
            Ground::Sky,
            Ground::Mountains,
        ]),
        g => g,
    };
    let pattern = matches!(ground, Ground::Stripes | Ground::Checks | Ground::Zigzag);
    let plain = ground == Ground::Plain;
    let arrange = match s.arrange {
        _ if all.is_empty() => Arrange::One,
        Arrange::Auto => {
            let mut v = vec![Arrange::One];
            if !matches!(ground, Ground::Hills | Ground::Mountains | Ground::Sea) {
                v.push(Arrange::Scattered);
            }
            if all.len() > 1 {
                v.extend([Arrange::Pair, Arrange::Pair]);
            }
            if pattern || plain {
                v.push(Arrange::Bands);
            }
            rng.pick(&v)
        }
        a => a,
    };
    let ground = if arrange == Arrange::Bands && !pattern {
        Ground::Plain
    } else {
        ground
    };
    // The ground leaves the pictures the colors they want.
    let taken: Vec<usize> = all.iter().map(|i| dress(i, paint, &[])[0]).collect();
    let (low, behind) = background(art, rng, s, ground, k, &taken);
    let p = Place {
        paint,
        behind,
        gap: pattern,
        low: if low < art.high() { low } else { f64::MAX },
        size: [0.62, 0.84, 1.0][b.size as usize],
        span: if matches!(s.border, Border::Sides | Border::Round) {
            164.0
        } else {
            201.6
        },
    };
    let extra = match b.extra {
        Extra::Auto if arrange != Arrange::One || pattern => Extra::None,
        Extra::Auto if ground == Ground::Sea => rng.pick(&[Extra::None, Extra::Sun, Extra::Gulls]),
        Extra::Auto if plain => rng.pick(&[Extra::None, Extra::Dots]),
        Extra::Auto => rng.pick(&[Extra::None, Extra::Sun, Extra::Moon, Extra::Dots]),
        e => e,
    };
    // The sun or moon is behind everything, to one side.
    let side = rng.pick(&[-1.0, 1.0]);
    let disc = matches!(extra, Extra::Sun | Extra::Moon);
    if disc {
        let m = if extra == Extra::Sun { M::Sun } else { M::Moon };
        let wide = if extra == Extra::Sun { 62.0 } else { 52.0 };
        p.stamp(
            art,
            &Item::new(m),
            (side * (p.span / 2.0 - 37.0), 34.0),
            wide,
            side > 0.0,
        );
    }
    let mut even = false;
    let arrange = match arrange {
        Arrange::Bands if rows_of(art, rng, s, &p, &all, k) => arrange,
        Arrange::Bands => Arrange::One,
        a => a,
    };
    match arrange {
        Arrange::Bands => {}
        Arrange::Scattered => scatter(art, rng, s, &p, &all, low),
        _ => {
            let Some(a) = draw(rng, &all) else {
                extras(art, rng, s, &p, extra, low, false);
                return ((false, false), false);
            };
            let pair = arrange == Arrange::Pair && two(art, rng, &p, &all, a, low, side);
            if !pair {
                let m = a.motif;
                // To one side of the sun, if there's room.
                let room = if disc { p.span - 60.0 } else { p.span - 29.0 };
                let wide = p.wide(m, room, low - 8.0);
                let x = if disc {
                    -side * ((p.span - 6.0 - wide) / 2.0).clamp(0.0, 34.0)
                } else {
                    0.0
                };
                let y = if floats(m) || low >= art.high() {
                    low / 2.0
                } else {
                    low + 13.0 - wide * m.tall() / 2.0
                };
                p.stamp(art, a, (x, y), wide, rng.coin());
                even = !disc && !lopsided(m);
            }
        }
    }
    extras(art, rng, s, &p, extra, low, even);
    ((even, false), false)
}

/// Paints the background. Gives where the ground starts, or the bottom edge,
/// and the colors it has.
fn background(art: &mut Art, rng: &mut Rng, s: &Recipe, g: Ground, k: usize, taken: &[usize]) -> (f64, Vec<usize>) {
    let paint = &s.paint[..k];
    let high = art.high();
    let fine = s.detail as usize;
    // The color most like the first, which leaves the rest to stand out.
    let soft = (1..k)
        .min_by(|&a, &b| apart(paint[a], paint[0]).total_cmp(&apart(paint[b], paint[0])))
        .unwrap_or(1);
    let wave = |rng: &mut Rng, y0: f64, size: f64, long: f64| {
        let (a, b) = (rng.real(0.0, 2.0), rng.real(0.0, 2.0));
        let pi = std::f64::consts::PI;
        move |x: f64| y0 - size * ((pi * (x / long + a)).sin() + 0.5 * (pi * (x / long * 1.7 + b)).sin())
    };
    match g {
        Ground::Auto | Ground::Plain => (high, vec![]),
        // With only two colors, the ground would be all that's seen.
        Ground::Hills | Ground::Sea | Ground::Mountains | Ground::Sky if k < 3 => (high, vec![]),
        Ground::Hills => {
            let low = high * rng.real(0.76, 0.84);
            let c = land(paint, taken);
            let f = wave(rng, low, 5.0, 90.0);
            art.fill(c, |x, y| y > f(x));
            (low, vec![c])
        }
        Ground::Sea => {
            let low = high * rng.real(0.72, 0.8);
            let c = near(paint, BLUE, taken);
            let foam = near(paint, WHITE, &[c]);
            for i in 0..1 + 2 * fine.min(1) {
                let y0 = low + (high - low) * i as f64 / 3.0;
                let f = wave(rng, y0, 3.5, 33.6);
                art.fill(if i == 1 { foam } else { c }, |x, y| y > f(x));
            }
            (low, vec![c])
        }
        Ground::Mountains => {
            // Two ridges, and the land in front.
            let low = high * rng.real(0.8, 0.86);
            let far = near(paint, LILAC, &[]);
            let near_by = land(paint, &[taken, &[far]].concat());
            let (w, at) = (rng.real(70.0, 110.0), rng.real(0.0, 2.0));
            let (top, size) = (high * 0.6, high.min(200.0) * 0.17);
            let ridge = move |x: f64| top - size * (zig(x / w + at) + 0.35 * zig(x / w * 2.3 + at));
            art.fill(far, |x, y| y > ridge(x));
            let snow = near(paint, WHITE, &[far, near_by]);
            if s.detail != Amount::Low && apart(paint[snow], WHITE) < 120.0 {
                let peak = (-24..=24).map(|x| ridge(x as f64 * 4.2)).fold(high, f64::min);
                art.fill(snow, |x, y| y > ridge(x) && y < peak + 15.0);
            }
            let f = wave(rng, low, 4.0, 80.0);
            art.fill(near_by, |x, y| y > f(x));
            (low, vec![near_by, far])
        }
        Ground::Sky => {
            let n = 1 + fine;
            let c = soft;
            let at = rng.real(0.1, 0.2);
            for i in 0..n {
                let (a, b) = (high * (at + 0.26 * i as f64), 8.0 + 5.0 * i as f64);
                art.fill(c, |_, y| y > a && y < a + b);
            }
            (high, vec![c])
        }
        Ground::Stripes | Ground::Checks | Ground::Zigzag => {
            let big = [8, 6, 4][fine];
            for r in 0..art.rows() {
                for c in 0..WIDE {
                    let on = match g {
                        Ground::Stripes => r / big,
                        Ground::Checks => r / (big + big % 4) + c / [4, 4, 2][fine],
                        _ => (r + (c % 8).min(7 - c % 8) * 2) / big,
                    };
                    if on % 2 == 1 {
                        art.px[r][c] = soft as u8;
                    }
                }
            }
            (high, vec![soft])
        }
    }
}

/// Two different ones: side by side on the ground, or one over the other.
/// False if there's nothing that fits with the first.
fn two(art: &mut Art, rng: &mut Rng, p: &Place, all: &[&Item], a: &Item, low: f64, side: f64) -> bool {
    let cords = |m: Motif| m.least() as f64 * CELL.0;
    let ground = low < art.high();
    // Whether two fit, and if it's one over the other.
    let fit = |b: &Item| -> Option<bool> {
        let (ma, mb) = (a.motif, b.motif);
        let beside = cords(ma) + cords(mb) < p.span;
        let over = cords(ma) * ma.tall() + cords(mb) * mb.tall() + 12.0 < low;
        let stand = !floats(ma) && !floats(mb);
        match (stand, beside, over) {
            (true, true, _) => Some(false),
            (true, _, true) if !ground => Some(true),
            (true, ..) => None,
            (_, _, true) => Some(true),
            (_, true, _) => Some(false),
            _ => None,
        }
    };
    let list: Vec<&Item> = all
        .iter()
        .copied()
        .filter(|b| b.motif != a.motif && fit(b).is_some())
        .collect();
    let Some(b) = (!list.is_empty()).then(|| draw(rng, &list)).flatten() else {
        return false;
    };
    let foot = |m: Motif, wide: f64| low + if ground { 13.0 } else { -4.0 } - wide * m.tall() / 2.0;
    if fit(b) == Some(true) {
        // What flies goes on top.
        let (up, down) = if floats(b.motif) && !floats(a.motif) {
            (b, a)
        } else if floats(a.motif) && !floats(b.motif) || rng.coin() {
            (a, b)
        } else {
            (b, a)
        };
        let (hu, hd) = (cords(up.motif) * up.motif.tall(), cords(down.motif) * down.motif.tall());
        let room = low - 12.0;
        let high_up = (room * hu / (hu + hd)).max(hu);
        let (wu, wd) = (
            p.wide(up.motif, p.span * 0.75, high_up),
            p.wide(down.motif, p.span * 0.84, room - high_up),
        );
        let shift = |w: f64, part: f64| ((p.span - 6.0 - w) / 2.0).max(0.0) * part;
        let yd = if floats(down.motif) || !ground {
            low - (low - high_up) / 2.0
        } else {
            foot(down.motif, wd)
        };
        p.stamp(art, down, (side * shift(wd, 0.35), yd), wd, rng.coin());
        p.stamp(art, up, (-side * shift(wu, 0.5), 4.0 + high_up / 2.0), wu, rng.coin());
        return true;
    }
    let (la, lb) = (cords(a.motif), cords(b.motif));
    let room = p.span - 4.0;
    let (ra, rb) = (room * la / (la + lb), room * lb / (la + lb));
    let (wa, wb) = (p.wide(a.motif, ra, low - 8.0), p.wide(b.motif, rb, low - 8.0));
    // Each in the middle of its share.
    let edge = p.span / 2.0;
    for (i, w, r, sign) in [(a, wa, ra, -side), (b, wb, rb, side)] {
        let m = i.motif;
        let h = wa * a.motif.tall().max(wb * b.motif.tall() / wa);
        let y = if floats(m) {
            low * 0.45
        } else if ground {
            foot(m, w)
        } else {
            // On a line, with the taller in the middle.
            (low + h) / 2.0 - w * m.tall() / 2.0
        };
        p.stamp(art, i, (sign * (edge - 2.0 - r / 2.0), y), w, rng.coin());
    }
    true
}

/// Rows of pictures, with trimming above, between and below.
/// False if there isn't height enough for even one row.
fn rows_of(art: &mut Art, rng: &mut Rng, s: &Recipe, p: &Place, all: &[&Item], k: usize) -> bool {
    const TRIM: usize = 6;
    let rows = art.rows();
    let need = |wide: f64, m: Motif| (wide * m.tall() / CELL.1).ceil() as usize + 3;
    let fits = |i: &&Item| need(i.motif.least() as f64 * CELL.0, i.motif) + 2 * TRIM <= rows;
    // A big one that comes up gets a picture to itself, if that's allowed.
    if s.arrange == Arrange::Auto && draw(rng, all).is_some_and(|i| !fits(&i)) {
        return false;
    }
    let all: Vec<&Item> = all.iter().copied().filter(fits).collect();
    if all.is_empty() {
        return false;
    }
    // Each row: how many, how wide, how high, and what.
    let mut lines: Vec<(usize, f64, usize, [&Item; 2])> = vec![];
    let mut used = TRIM;
    for _ in 0..12 {
        let Some(a) = draw(rng, &all) else { break };
        let most = ((p.span / CELL.0) as usize / a.motif.least()).clamp(1, 3);
        let across = most.min(1 + s.density as usize);
        let room = p.span / across as f64;
        let wide = p.wide(a.motif, room * if across == 1 { 0.72 } else { 0.86 }, f64::MAX);
        // Another one may be in the same row.
        let same: Vec<&Item> = all
            .iter()
            .copied()
            .filter(|b| b.motif.least() as f64 * CELL.0 <= room && b.motif.tall() <= a.motif.tall() * 1.3)
            .collect();
        let b = if across > 1 && rng.coin() {
            draw(rng, &same).unwrap_or(a)
        } else {
            a
        };
        let mut wide = wide;
        let mut high = need(wide, a.motif).max(need(wide, b.motif));
        if lines.is_empty() {
            while used + high + TRIM > rows && wide > 50.0 {
                wide -= 1.0;
                high = need(wide, a.motif).max(need(wide, b.motif));
            }
        }
        if used + high + TRIM > rows && !lines.is_empty() {
            continue;
        }
        used += high + TRIM;
        lines.push((across, wide, high, [a, b]));
    }
    let n = lines.len();
    let spare = rows.saturating_sub(lines.iter().map(|l| l.2).sum());
    let (mut r, mut used) = (0, 0);
    for i in 0..=n {
        let share = spare * (i + 1) / (n + 1);
        while share - used >= 6 {
            let a = rng.between(1, k.min(4) - 1);
            let b = rng.pick(&[0, 0, 1, 2]);
            let b = if b == a || b >= k { 0 } else { b };
            let next = trim(art, rng, s, r, share - used, (a, b));
            used += next - r;
            r = next;
        }
        let Some(&(across, wide, high, what)) = lines.get(i) else {
            break;
        };
        let turned = rng.coin();
        for j in 0..across {
            let x = (j as f64 + 0.5 - across as f64 / 2.0) * p.span / across as f64;
            let y = (r as f64 + high as f64 / 2.0) * CELL.1;
            p.stamp(art, what[j % 2], (x, y), wide, turned && j % 2 == 1);
        }
        r += high;
    }
    true
}

/// Here and there, every other row half a place along.
fn scatter(art: &mut Art, rng: &mut Rng, s: &Recipe, p: &Place, all: &[&Item], low: f64) {
    let fits = |across: usize| -> Vec<&Item> {
        let step = p.span / across as f64;
        let ok = |i: &&Item| i.motif.least() as f64 * CELL.0 <= step * 1.01;
        all.iter().copied().filter(ok).collect()
    };
    // As many across as were asked for, if the first is small enough. Each
    // has its turn at being first.
    let Some(mut first) = draw(rng, all).map(Some) else {
        return;
    };
    let want = 1 + s.density as usize;
    let across = (1..=want)
        .rev()
        .find(|&n| fits(n).iter().any(|i| first.is_some_and(|f| f == *i)))
        .unwrap_or(1);
    let step = p.span / across as f64;
    let here = fits(across);
    let mut top = 4.0;
    let mut odd = false;
    let mut lines: Vec<Vec<(f64, &Item, f64)>> = vec![];
    loop {
        let count = if odd && across > 1 { across - 1 } else { across };
        let line: Vec<(f64, &Item, f64)> = (0..count)
            .filter_map(|j| {
                let i = first.take().or_else(|| draw(rng, &here))?;
                let most = (step * 0.92).min(if across == 1 { 130.0 } else { 100.0 });
                let wide = p.wide(i.motif, most, low - 8.0);
                let x = (j as f64 + 0.5 - count as f64 / 2.0) * step;
                let room = ((p.span - step * count as f64 + step - wide) / 2.0 - 4.0).clamp(0.0, 30.0);
                let x = if count == 1 { x + rng.real(-room, room) } else { x };
                Some((x, i, wide))
            })
            .collect();
        let tall = |l: &[(f64, &Item, f64)]| l.iter().map(|i| i.2 * i.1.motif.tall()).fold(0.0, f64::max);
        let high = tall(&line) + 10.0;
        if top + high > low + 6.0 && !lines.is_empty() || line.is_empty() {
            break;
        }
        top += high;
        lines.push(line);
        odd = !odd;
    }
    // The room that's left goes between them.
    let gap = ((low - top) / (lines.len() + 1) as f64).max(0.0);
    let mut y = gap + 4.0;
    for line in lines {
        let high = line.iter().map(|i| i.2 * i.1.motif.tall()).fold(0.0, f64::max);
        for (x, i, wide) in line {
            p.stamp(art, i, (x, y + high / 2.0), wide, rng.coin());
        }
        y += high + 10.0 + gap;
    }
}

/// Dots or gulls, where there's room.
fn extras(art: &mut Art, rng: &mut Rng, s: &Recipe, p: &Place, extra: Extra, low: f64, even: bool) {
    let some = 1 + s.density as usize;
    match extra {
        Extra::Gulls => {
            let c = near(
                p.paint,
                if apart(p.paint[0], WHITE) < 200.0 { NAVY } else { WHITE },
                &p.behind,
            );
            for _ in 0..some {
                gull(art, rng, c, low * 0.7);
            }
        }
        Extra::Dots => {
            let c = rng.between(1, p.paint.len().min(4) - 1);
            for _ in 0..some * 12 {
                let at = (
                    rng.real(-92.0, if even { -24.0 } else { 92.0 }),
                    rng.real(10.0, low - 12.0),
                );
                let clear = (0..art.rows()).all(|r| {
                    (0..WIDE).all(|c| {
                        let (x, y) = Art::at(r, c);
                        art.px[r][c] == 0 || (x - at.0).abs() > 24.0 || (y - at.1).abs() > 18.0
                    })
                });
                if clear {
                    dot(art, c, at);
                }
            }
        }
        _ => {}
    }
}

/// The border, in a style that was asked for.
pub(super) fn edging(art: &mut Art, style: Edging, sides: bool, ends: bool, k: usize) {
    let (a, b) = (1u8, if k > 2 { 2u8 } else { 0 });
    let rows = art.rows();
    for r in 0..rows {
        let from = r.min(rows - 1 - r);
        for c in 0..WIDE {
            let in_six = (c % 6).min(5 - c % 6);
            let end = match (style, from) {
                (Edging::Checks, 0..=7) => Some(if (from / 4 + c / 2) % 2 == 0 { a } else { b }),
                (Edging::Zigzag, 0..=1) => Some(b),
                (Edging::Zigzag, 2..=9) => Some(if (in_six * 2..in_six * 2 + 4).contains(&(from - 2)) {
                    a
                } else {
                    0
                }),
                (Edging::Auto | Edging::Lines | Edging::Teeth, 0..=2) => Some(a),
                (Edging::Auto | Edging::Lines | Edging::Teeth, 3..=4) => Some(b),
                (Edging::Teeth, 5..=8) if from - 5 <= in_six * 2 => Some(a),
                _ => None,
            };
            let out = c.min(WIDE - 1 - c);
            let turn = (r / 4) % 2 == 1;
            let side = (out < 2).then_some(match style {
                Edging::Checks => {
                    if turn == (out == 0) {
                        a
                    } else {
                        b
                    }
                }
                Edging::Zigzag => {
                    if out == 0 || turn {
                        a
                    } else {
                        0
                    }
                }
                Edging::Teeth => {
                    if turn {
                        b
                    } else {
                        a
                    }
                }
                _ => a,
            });
            let new = end.filter(|_| ends).or(side.filter(|_| sides));
            if let Some(c0) = new {
                art.px[r][c] = c0;
            }
        }
    }
}
