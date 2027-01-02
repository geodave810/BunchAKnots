//! Simple pictures of things, bold enough to weave on 24 cords.
//!
//! Each is drawn in a box from -1 to 1 both ways, with y going down, as a few
//! filled shapes one over another. A shape's number says which of the
//! picture's colors it takes.

use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    Heart,
    Pine,
    Star,
    Tulip,
    Daisy,
    Rose,
    Butterfly,
    Pumpkin,
    Bat,
    Ghost,
    Moon,
    Egg,
    Rabbit,
    Chick,
    Ornament,
    Wreath,
    CandyCane,
    Turkey,
    Corn,
    MapleLeaf,
    Acorn,
    Fish,
    Turtle,
    Shell,
    Cactus,
    Bird,
    Owl,
    Fox,
    Sun,
    Snowflake,
    Diamond,
    Spider,
    Palm,
    Boat,
    Snowman,
    Firework,
    Lighthouse,
    Anchor,
    Umbrella,
    Starfish,
    Gull,
    AngelFish,
}

type Inside = Box<dyn Fn(f64, f64) -> bool>;

pub struct Part {
    pub color: usize,
    /// Only where the motif has been drawn already.
    pub on: bool,
    pub inside: Inside,
}

fn oval(cx: f64, cy: f64, rx: f64, ry: f64) -> Inside {
    Box::new(move |x, y| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0)
}
fn bar(x0: f64, y0: f64, x1: f64, y1: f64) -> Inside {
    Box::new(move |x, y| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
}
/// A shape with straight sides, by its corners in turn.
fn poly(pts: &'static [(f64, f64)]) -> Inside {
    Box::new(move |x, y| inside(pts, x, y))
}
fn inside(pts: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut odd = false;
    for (k, &(x0, y0)) in pts.iter().enumerate() {
        let (x1, y1) = pts[(k + 1) % pts.len()];
        if (y0 > y) != (y1 > y) && x < (x1 - x0) * (y - y0) / (y1 - y0) + x0 {
            odd = !odd;
        }
    }
    odd
}
/// The same on both sides of the middle.
fn both(f: Inside) -> Inside {
    Box::new(move |x, y| f(x.abs(), y))
}
fn any(v: Vec<Inside>) -> Inside {
    Box::new(move |x, y| v.iter().any(|f| f(x, y)))
}
fn less(a: Inside, b: Inside) -> Inside {
    Box::new(move |x, y| a(x, y) && !b(x, y))
}
/// Thick lines from the middle, every so many degrees.
fn spokes(n: f64, half: f64, from: f64, to: f64) -> Inside {
    Box::new(move |x, y| {
        let (r, a) = (x.hypot(y), (x.atan2(-y) + TAU).rem_euclid(TAU / n));
        let off = a.min(TAU / n - a);
        (from..=to).contains(&(r * off.cos())) && r * off.sin() <= half
    })
}
/// Petals round the middle: how many, how far out, and their size.
fn petals(n: usize, out: f64, size: f64) -> Inside {
    Box::new(move |x, y| {
        (0..n).any(|k| {
            let a = TAU * k as f64 / n as f64;
            (x - out * a.sin()).hypot(y + out * a.cos()) <= size
        })
    })
}

const MAPLE: &[(f64, f64)] = &[
    (0.0, -1.0),
    (0.2, -0.62),
    (0.42, -0.74),
    (0.36, -0.22),
    (0.66, -0.46),
    (0.74, -0.24),
    (1.0, -0.22),
    (0.78, 0.12),
    (0.88, 0.3),
    (0.34, 0.56),
    (0.0, 0.56),
];
const BAT: &[(f64, f64)] = &[
    (0.0, -0.3),
    (0.14, -0.7),
    (0.22, -0.3),
    (0.42, -0.3),
    (0.6, -0.85),
    (1.0, -0.1),
    (0.95, 0.5),
    (0.74, 0.1),
    (0.52, 0.55),
    (0.3, 0.2),
    (0.0, 0.85),
];

impl Motif {
    /// All of them, in the same order.
    pub const ALL: [Motif; 42] = [
        Motif::Heart,
        Motif::Pine,
        Motif::Star,
        Motif::Tulip,
        Motif::Daisy,
        Motif::Rose,
        Motif::Butterfly,
        Motif::Pumpkin,
        Motif::Bat,
        Motif::Ghost,
        Motif::Moon,
        Motif::Egg,
        Motif::Rabbit,
        Motif::Chick,
        Motif::Ornament,
        Motif::Wreath,
        Motif::CandyCane,
        Motif::Turkey,
        Motif::Corn,
        Motif::MapleLeaf,
        Motif::Acorn,
        Motif::Fish,
        Motif::Turtle,
        Motif::Shell,
        Motif::Cactus,
        Motif::Bird,
        Motif::Owl,
        Motif::Fox,
        Motif::Sun,
        Motif::Snowflake,
        Motif::Diamond,
        Motif::Spider,
        Motif::Palm,
        Motif::Boat,
        Motif::Snowman,
        Motif::Firework,
        Motif::Lighthouse,
        Motif::Anchor,
        Motif::Umbrella,
        Motif::Starfish,
        Motif::Gull,
        Motif::AngelFish,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Motif::Heart => "Heart",
            Motif::Pine => "Pine tree",
            Motif::Star => "Star",
            Motif::Tulip => "Tulip",
            Motif::Daisy => "Daisy",
            Motif::Rose => "Rose",
            Motif::Butterfly => "Butterfly",
            Motif::Pumpkin => "Pumpkin",
            Motif::Bat => "Bat",
            Motif::Ghost => "Ghost",
            Motif::Moon => "Moon",
            Motif::Egg => "Easter egg",
            Motif::Rabbit => "Rabbit",
            Motif::Chick => "Chick",
            Motif::Ornament => "Ornament",
            Motif::Wreath => "Wreath",
            Motif::CandyCane => "Candy cane",
            Motif::Turkey => "Turkey",
            Motif::Corn => "Corn",
            Motif::MapleLeaf => "Maple leaf",
            Motif::Acorn => "Acorn",
            Motif::Fish => "Fish",
            Motif::Turtle => "Turtle",
            Motif::Shell => "Seashell",
            Motif::Cactus => "Cactus",
            Motif::Bird => "Bird",
            Motif::Owl => "Owl",
            Motif::Fox => "Fox",
            Motif::Sun => "Sun",
            Motif::Snowflake => "Snowflake",
            Motif::Diamond => "Diamond",
            Motif::Spider => "Spider",
            Motif::Palm => "Palm tree",
            Motif::Boat => "Sailboat",
            Motif::Snowman => "Snowman",
            Motif::Firework => "Firework",
            Motif::Lighthouse => "Lighthouse",
            Motif::Anchor => "Anchor",
            Motif::Umbrella => "Beach umbrella",
            Motif::Starfish => "Starfish",
            Motif::Gull => "Seagull",
            Motif::AngelFish => "Tropical fish",
        }
    }
    /// Its height for a width of 1.
    pub fn tall(self) -> f64 {
        match self {
            Motif::Bat => 0.72,
            Motif::Fish => 0.72,
            Motif::Pine | Motif::Tulip | Motif::Egg | Motif::Ghost => 1.25,
            Motif::Corn | Motif::CandyCane | Motif::Snowman => 1.5,
            Motif::Rabbit | Motif::Rose | Motif::Cactus | Motif::Ornament => 1.25,
            Motif::Butterfly => 0.9,
            Motif::Lighthouse => 1.75,
            Motif::Shell => 0.86,
            Motif::Anchor | Motif::AngelFish => 1.15,
            Motif::Gull => 0.62,
            _ => 1.0,
        }
    }
    /// The fewest cords it can be made out on.
    pub fn least(self) -> usize {
        match self {
            Motif::Heart | Motif::Star | Motif::Diamond | Motif::Pine | Motif::Sun => 7,
            Motif::Moon | Motif::Egg | Motif::Ornament | Motif::CandyCane => 8,
            Motif::Daisy | Motif::Ghost | Motif::Fish | Motif::Acorn | Motif::Bat | Motif::Snowman => 10,
            Motif::Tulip | Motif::Corn | Motif::Boat | Motif::Palm | Motif::Cactus | Motif::Lighthouse => 12,
            Motif::Gull | Motif::Starfish | Motif::AngelFish | Motif::Anchor => 12,
            Motif::Chick | Motif::Bird | Motif::Rose => 12,
            _ => 16,
        }
    }

    /// Its shapes, from the back.
    pub fn parts(self) -> Vec<Part> {
        let p = |color: usize, inside: Inside| Part {
            color,
            on: false,
            inside,
        };
        let on = |color: usize, inside: Inside| Part {
            color,
            on: true,
            inside,
        };
        match self {
            Motif::Heart => vec![p(
                0,
                any(vec![
                    both(oval(0.5, -0.42, 0.52, 0.55)),
                    both(poly(&[(0.0, -0.4), (0.98, -0.25), (0.0, 1.0)])),
                ]),
            )],
            Motif::Pine => vec![
                p(1, both(bar(0.0, 0.7, 0.16, 1.0))),
                p(
                    0,
                    any(vec![
                        both(poly(&[(0.0, -1.0), (0.5, -0.35), (0.0, -0.35)])),
                        both(poly(&[(0.0, -0.7), (0.74, 0.2), (0.0, 0.2)])),
                        both(poly(&[(0.0, -0.2), (1.0, 0.76), (0.0, 0.76)])),
                    ]),
                ),
            ],
            Motif::Star => vec![p(
                0,
                Box::new(|x, y| {
                    let y = y + 0.08;
                    let (r, a) = (x.hypot(y), x.atan2(-y).abs().rem_euclid(TAU / 5.0));
                    let a = a.min(TAU / 5.0 - a);
                    // Between a point and the notch beside it.
                    let (o, i) = (1.1, 0.48);
                    let n = PI / 5.0;
                    r <= o * i * n.sin() / (o * a.sin() + i * (n - a).sin())
                }),
            )],
            Motif::Tulip => vec![
                p(1, both(bar(0.0, -0.1, 0.09, 1.0))),
                p(1, both(poly(&[(0.0, 0.95), (0.34, 0.5), (0.85, 0.15), (0.62, 0.7)]))),
                p(
                    0,
                    both(poly(&[
                        (0.0, -1.0),
                        (0.28, -0.62),
                        (0.62, -1.0),
                        (0.66, -0.3),
                        (0.36, 0.08),
                        (0.0, 0.08),
                    ])),
                ),
                on(2, oval(0.0, -0.36, 0.2, 0.34)),
            ],
            Motif::Daisy => vec![p(0, petals(6, 0.62, 0.38)), p(1, oval(0.0, 0.0, 0.34, 0.34))],
            Motif::Rose => vec![
                p(1, both(bar(0.0, 0.0, 0.09, 1.0))),
                p(1, both(poly(&[(0.0, 0.85), (0.3, 0.45), (0.9, 0.3), (0.6, 0.75)]))),
                p(0, oval(0.0, -0.42, 0.72, 0.58)),
                on(2, less(oval(0.06, -0.42, 0.46, 0.38), oval(0.14, -0.5, 0.36, 0.3))),
                on(2, oval(0.1, -0.44, 0.12, 0.1)),
            ],
            Motif::Butterfly => vec![
                p(0, both(oval(0.56, -0.42, 0.44, 0.52))),
                p(1, both(oval(0.44, 0.5, 0.38, 0.44))),
                on(1, both(oval(0.6, -0.42, 0.2, 0.24))),
                p(2, both(bar(0.0, -0.7, 0.085, 0.8))),
            ],
            Motif::Pumpkin => vec![
                p(1, poly(&[(-0.1, -0.6), (-0.06, -1.0), (0.24, -1.0), (0.14, -0.6)])),
                p(
                    0,
                    any(vec![both(oval(0.5, 0.15, 0.5, 0.75)), oval(0.0, 0.15, 0.5, 0.85)]),
                ),
                on(2, both(poly(&[(0.16, 0.0), (0.38, -0.36), (0.6, 0.0)]))),
                on(
                    2,
                    both(poly(&[
                        (0.0, 0.34),
                        (0.2, 0.34),
                        (0.28, 0.46),
                        (0.42, 0.26),
                        (0.72, 0.24),
                        (0.5, 0.64),
                        (0.0, 0.72),
                    ])),
                ),
            ],
            Motif::Bat => vec![p(0, both(poly(BAT))), on(1, both(oval(0.09, -0.24, 0.05, 0.1)))],
            Motif::Ghost => vec![
                p(
                    0,
                    any(vec![
                        oval(0.0, -0.3, 0.72, 0.7),
                        both(bar(0.0, -0.3, 0.72, 0.62)),
                        both(poly(&[
                            (0.0, 0.6),
                            (0.0, 1.0),
                            (0.12, 1.0),
                            (0.26, 0.7),
                            (0.4, 0.7),
                            (0.52, 1.0),
                            (0.72, 1.0),
                            (0.72, 0.6),
                        ])),
                    ]),
                ),
                on(1, both(oval(0.27, -0.36, 0.13, 0.17))),
                on(1, oval(0.0, 0.1, 0.16, 0.17)),
            ],
            Motif::Moon => vec![p(0, less(oval(-0.05, 0.0, 0.9, 0.95), oval(0.42, -0.12, 0.72, 0.78)))],
            Motif::Egg => vec![
                p(
                    0,
                    Box::new(|x, y| {
                        let w = 0.86 - 0.16 * (-y).max(0.0);
                        (x / w).powi(2) + y * y <= 1.0
                    }),
                ),
                on(1, Box::new(|x, y| (y - 0.16 * zig(x * 2.0)).abs() < 0.13)),
                on(
                    2,
                    Box::new(|_, y| (0.44..0.64).contains(&y) || (-0.64..-0.44).contains(&y)),
                ),
            ],
            Motif::Rabbit => vec![
                p(0, both(oval(0.34, -0.52, 0.2, 0.48))),
                on(1, both(oval(0.34, -0.5, 0.08, 0.3))),
                p(0, oval(0.0, 0.36, 0.74, 0.62)),
                on(2, both(oval(0.3, 0.24, 0.1, 0.12))),
                on(1, oval(0.0, 0.5, 0.14, 0.1)),
            ],
            Motif::Chick => vec![
                p(1, both(bar(0.16, 0.8, 0.34, 1.0))),
                p(0, oval(0.0, 0.3, 0.76, 0.62)),
                p(0, oval(0.0, -0.46, 0.5, 0.5)),
                on(2, both(oval(0.22, -0.54, 0.1, 0.1))),
                on(1, poly(&[(-0.17, -0.38), (0.17, -0.38), (0.0, -0.12)])),
            ],
            Motif::Ornament => vec![
                p(1, both(bar(0.0, -1.0, 0.18, -0.6))),
                p(0, oval(0.0, 0.2, 0.9, 0.8)),
                on(1, Box::new(|x, y| (y - 0.2 - 0.14 * zig(x * 2.0)).abs() < 0.14)),
                on(
                    2,
                    Box::new(|_, y| (0.6..0.74).contains(&y) || (-0.34..-0.2).contains(&y)),
                ),
            ],
            Motif::Wreath => vec![
                p(0, less(oval(0.0, 0.0, 1.0, 1.0), oval(0.0, 0.0, 0.5, 0.5))),
                on(1, petals(7, 0.75, 0.13)),
                p(
                    1,
                    any(vec![
                        both(poly(&[(0.0, 0.72), (0.46, 0.5), (0.46, 0.98)])),
                        oval(0.0, 0.74, 0.13, 0.13),
                    ]),
                ),
            ],
            Motif::CandyCane => vec![
                p(
                    0,
                    any(vec![
                        Box::new(|x, y| {
                            let (x, y) = (x + 0.08, (y + 0.42) * 1.5);
                            y <= 0.0 && (0.34..=0.86).contains(&x.hypot(y))
                        }),
                        bar(0.26, -0.42, 0.78, 1.0),
                        bar(-0.94, -0.42, -0.42, -0.2),
                    ]),
                ),
                on(1, Box::new(|x, y| (x * 0.55 + y).rem_euclid(0.5) < 0.25)),
            ],
            Motif::Turkey => vec![
                // Feathers in two colors, each with a round end.
                p(
                    0,
                    Box::new(|x, y| {
                        let (dy, a) = (0.35 - y, x.atan2(0.35 - y) * 9.0 / PI);
                        x.hypot(dy / 1.3) <= 0.9 + 0.1 * (a * TAU).cos() && dy > -0.35 && x.abs() < dy * 9.0 + 3.0
                    }),
                ),
                on(
                    1,
                    Box::new(|x, y| (x.atan2(0.35 - y) * 9.0 / PI + 20.5).rem_euclid(2.0) < 1.0),
                ),
                p(3, oval(0.0, 0.46, 0.46, 0.5)),
                p(3, oval(0.0, -0.14, 0.27, 0.3)),
                on(1, poly(&[(-0.16, -0.1), (0.16, -0.1), (0.0, 0.18)])),
            ],
            Motif::Corn => vec![
                p(0, oval(0.0, -0.2, 0.52, 0.8)),
                on(
                    2,
                    Box::new(|x, y| {
                        let k = ((x + 2.0) / 0.3).floor() + ((y + 2.0) / 0.2).floor();
                        y < 0.2 && k.rem_euclid(2.0) < 1.0
                    }),
                ),
                p(
                    1,
                    both(poly(&[
                        (0.0, 1.0),
                        (0.0, 0.45),
                        (0.3, 0.1),
                        (0.9, -0.4),
                        (0.72, 0.5),
                        (0.25, 1.0),
                    ])),
                ),
            ],
            Motif::MapleLeaf => vec![p(1, both(bar(0.0, 0.3, 0.07, 1.0))), p(0, both(poly(MAPLE)))],
            Motif::Acorn => vec![
                p(1, both(bar(0.0, -1.0, 0.1, -0.6))),
                p(
                    0,
                    Box::new(|x, y| y > -0.1 && (x / 0.62).powi(2) + ((y + 0.1) / 1.08).powi(2) <= 1.0),
                ),
                p(
                    1,
                    Box::new(|x, y| y <= 0.06 && (x / 0.84).powi(2) + ((y - 0.06) / 0.8).powi(2) <= 1.0),
                ),
            ],
            Motif::Fish => vec![
                p(1, poly(&[(0.36, 0.0), (1.0, -0.8), (0.84, 0.0), (1.0, 0.8)])),
                p(0, oval(-0.22, 0.0, 0.78, 0.78)),
                on(1, Box::new(|x, _| (-0.06..0.14).contains(&x))),
                on(2, oval(-0.62, -0.16, 0.1, 0.15)),
            ],
            Motif::Turtle => vec![
                p(0, oval(0.0, -0.8, 0.22, 0.22)),
                p(0, both(oval(0.66, -0.4, 0.3, 0.24))),
                p(0, both(oval(0.58, 0.58, 0.22, 0.2))),
                p(0, both(poly(&[(0.0, 1.0), (0.12, 0.6), (0.0, 0.6)]))),
                p(1, oval(0.0, 0.04, 0.66, 0.72)),
                on(0, Box::new(|x, y| x.abs() / 0.34 + (y - 0.04).abs() / 0.4 <= 1.0)),
            ],
            Motif::Shell => vec![
                p(0, both(bar(0.0, 0.8, 0.34, 1.0))),
                p(
                    0,
                    any(vec![
                        // A wavy rim, drawn in to the hinge.
                        Box::new(|x, y| {
                            let a = x.atan2(-(y + 0.02));
                            y < 0.1 && x.hypot((y + 0.02) * 1.08) <= 0.93 + 0.06 * (a * 10.0).cos()
                        }),
                        both(poly(&[(0.0, 0.05), (1.0, 0.05), (0.22, 0.86), (0.0, 0.86)])),
                    ]),
                ),
                on(
                    1,
                    // Ribs from the hinge.
                    Box::new(|x, y| {
                        let dy = 1.0 - y;
                        let rib = x.abs() < 0.1 || (x.abs() - 0.46 * dy).abs() < 0.08;
                        rib && y < 0.45 && x.hypot(y) < 0.74
                    }),
                ),
            ],
            Motif::Cactus => vec![p(
                0,
                any(vec![
                    bar(-0.2, -0.85, 0.2, 1.0),
                    oval(0.0, -0.85, 0.2, 0.15),
                    bar(0.2, 0.05, 0.72, 0.3),
                    bar(0.46, -0.5, 0.8, 0.3),
                    oval(0.63, -0.5, 0.17, 0.14),
                    bar(-0.72, 0.25, -0.2, 0.5),
                    bar(-0.8, -0.2, -0.46, 0.5),
                    oval(-0.63, -0.2, 0.17, 0.14),
                ]),
            )],
            Motif::Bird => vec![
                p(0, poly(&[(0.3, 0.1), (1.0, -0.4), (0.95, 0.15), (0.5, 0.5)])),
                p(1, poly(&[(-0.7, -0.5), (-1.0, -0.32), (-0.7, -0.2)])),
                p(0, oval(-0.45, -0.36, 0.36, 0.36)),
                p(0, oval(-0.05, 0.2, 0.62, 0.52)),
                on(1, oval(0.14, 0.12, 0.34, 0.26)),
                on(2, oval(-0.52, -0.42, 0.1, 0.1)),
            ],
            Motif::Owl => vec![
                p(0, both(poly(&[(0.3, -0.6), (0.72, -1.0), (0.78, -0.3)]))),
                p(0, oval(0.0, 0.12, 0.84, 0.88)),
                on(1, oval(0.0, 0.5, 0.44, 0.26)),
                on(1, both(oval(0.35, -0.22, 0.31, 0.29))),
                on(2, both(oval(0.33, -0.22, 0.13, 0.13))),
                on(3, poly(&[(-0.13, -0.05), (0.13, -0.05), (0.0, 0.22)])),
            ],
            Motif::Fox => vec![
                p(
                    0,
                    both(poly(&[
                        (0.0, 1.0),
                        (0.98, -0.05),
                        (0.92, -1.0),
                        (0.36, -0.46),
                        (0.0, -0.4),
                    ])),
                ),
                on(1, both(poly(&[(0.1, 0.72), (0.74, 0.08), (0.3, 0.14), (0.1, 0.42)]))),
                on(2, both(oval(0.42, -0.14, 0.13, 0.13))),
                on(2, oval(0.0, 0.82, 0.18, 0.17)),
            ],
            Motif::Sun => vec![p(1, spokes(8.0, 0.12, 0.0, 1.0)), p(0, oval(0.0, 0.0, 0.6, 0.6))],
            Motif::Snowflake => vec![p(
                0,
                any(vec![
                    spokes(6.0, 0.075, 0.0, 1.0),
                    Box::new(|x, y| {
                        // A small V on each arm.
                        let (r, a) = (x.hypot(y), (x.atan2(-y) + TAU).rem_euclid(TAU / 6.0));
                        let a = a.min(TAU / 6.0 - a);
                        let (along, off) = (r * a.cos(), r * a.sin());
                        off <= 0.3 && (along - 0.5 - off * 0.8).abs() < 0.1
                    }),
                ]),
            )],
            Motif::Diamond => vec![
                p(0, Box::new(|x, y| x.abs() + y.abs() <= 1.0)),
                on(1, Box::new(|x, y| x.abs() + y.abs() <= 0.66)),
                on(2, Box::new(|x, y| x.abs() + y.abs() <= 0.34)),
            ],
            Motif::Spider => vec![
                p(
                    0,
                    both(any(vec![
                        poly(&[
                            (0.0, -0.05),
                            (0.6, -0.72),
                            (0.9, -0.2),
                            (0.78, -0.2),
                            (0.58, -0.5),
                            (0.0, 0.15),
                        ]),
                        poly(&[
                            (0.0, 0.1),
                            (0.72, -0.14),
                            (1.0, 0.34),
                            (0.88, 0.36),
                            (0.66, 0.04),
                            (0.0, 0.3),
                        ]),
                        poly(&[
                            (0.0, 0.25),
                            (0.62, 0.36),
                            (0.74, 1.0),
                            (0.6, 1.0),
                            (0.5, 0.54),
                            (0.0, 0.5),
                        ]),
                    ])),
                ),
                p(0, oval(0.0, 0.3, 0.38, 0.5)),
                p(0, oval(0.0, -0.3, 0.26, 0.26)),
                on(1, both(oval(0.1, -0.34, 0.06, 0.08))),
            ],
            Motif::Palm => vec![
                p(1, poly(&[(-0.1, -0.4), (0.14, -0.4), (0.34, 1.0), (0.06, 1.0)])),
                p(
                    0,
                    any(vec![
                        both(poly(&[
                            (0.0, -0.6),
                            (0.5, -0.9),
                            (1.0, -0.4),
                            (0.5, -0.56),
                            (0.0, -0.3),
                        ])),
                        both(poly(&[
                            (0.0, -0.5),
                            (0.5, -0.42),
                            (0.8, 0.2),
                            (0.4, -0.12),
                            (0.0, -0.25),
                        ])),
                        both(poly(&[(0.0, -0.95), (0.24, -1.0), (0.1, -0.4), (0.0, -0.4)])),
                    ]),
                ),
            ],
            Motif::Boat => vec![
                p(1, poly(&[(-0.95, 0.5), (0.95, 0.5), (0.62, 1.0), (-0.62, 1.0)])),
                p(0, poly(&[(-0.08, -1.0), (-0.08, 0.36), (-0.85, 0.36)])),
                p(0, poly(&[(0.08, -0.7), (0.08, 0.36), (0.72, 0.36)])),
            ],
            Motif::Snowman => vec![
                p(0, oval(0.0, 0.5, 0.78, 0.5)),
                p(0, oval(0.0, -0.22, 0.54, 0.38)),
                p(2, both(bar(0.0, -1.0, 0.36, -0.56))),
                p(2, both(bar(0.0, -0.66, 0.6, -0.54))),
                on(1, both(bar(0.0, 0.0, 0.56, 0.14))),
                on(2, both(oval(0.2, -0.34, 0.09, 0.07))),
                on(2, oval(0.0, 0.4, 0.1, 0.07)),
                on(2, oval(0.0, 0.72, 0.1, 0.07)),
            ],
            Motif::Firework => vec![
                p(0, spokes(8.0, 0.07, 0.3, 1.0)),
                p(1, oval(0.0, 0.0, 0.22, 0.22)),
                p(1, petals(8, 0.86, 0.12)),
            ],
            Motif::Lighthouse => vec![
                p(0, both(poly(&[(0.0, -0.44), (0.5, -0.44), (0.86, 1.0), (0.0, 1.0)]))),
                on(
                    1,
                    Box::new(|_, y| (-0.18..0.12).contains(&y) || (0.42..0.72).contains(&y)),
                ),
                p(2, both(bar(0.0, -0.54, 0.74, -0.43))),
                p(3, both(bar(0.0, -0.78, 0.36, -0.54))),
                p(2, both(poly(&[(0.0, -1.06), (0.62, -0.76), (0.0, -0.76)]))),
            ],
            Motif::Anchor => vec![
                p(0, less(oval(0.0, -0.78, 0.25, 0.22), oval(0.0, -0.78, 0.1, 0.1))),
                p(0, both(bar(0.0, -0.6, 0.11, 0.9))),
                p(1, both(bar(0.0, -0.48, 0.5, -0.32))),
                p(
                    0,
                    Box::new(|x, y| y > 0.25 && x.hypot(y - 0.1) <= 0.88 && (x / 0.66).hypot((y - 0.1) / 0.62) >= 1.0),
                ),
                p(0, both(poly(&[(0.52, 0.42), (0.82, -0.04), (1.0, 0.5)]))),
            ],
            Motif::Umbrella => vec![
                p(2, both(bar(0.0, -1.0, 0.07, 1.0))),
                p(0, Box::new(|x, y| y <= 0.0 && x.hypot(y / 0.88) <= 1.0)),
                on(
                    1,
                    Box::new(|x, y| {
                        // Panels that meet at the top.
                        let w = (1.0 - (y / 0.88).powi(2)).max(0.0).sqrt();
                        let u = (x / w.max(0.01)).abs();
                        y > -0.8 && (0.24..0.66).contains(&u)
                    }),
                ),
            ],
            Motif::Starfish => vec![
                p(
                    0,
                    Box::new(|x, y| {
                        let y = y + 0.05;
                        x.hypot(y) <= 0.68 + 0.34 * (x.atan2(-y) * 5.0).cos()
                    }),
                ),
                on(1, petals(5, 0.5, 0.12)),
                on(1, oval(0.0, -0.05, 0.13, 0.13)),
            ],
            Motif::Gull => vec![
                p(
                    0,
                    both(poly(&[
                        (0.0, -0.1),
                        (0.24, -0.46),
                        (0.56, -0.9),
                        (0.84, -0.66),
                        (1.0, 0.1),
                        (0.7, -0.34),
                        (0.52, -0.42),
                        (0.28, 0.0),
                        (0.0, 0.3),
                    ])),
                ),
                on(1, both(bar(0.76, -1.0, 1.0, 1.0))),
                p(0, oval(0.0, 0.1, 0.13, 0.52)),
            ],
            Motif::AngelFish => vec![
                p(
                    0,
                    Box::new(|x, y| inside(&[(-0.3, 0.3), (0.1, 0.5), (0.72, 1.0), (0.36, 0.2)], x, y.abs())),
                ),
                p(
                    0,
                    Box::new(|x, y| inside(&[(0.3, 0.0), (0.4, 0.14), (1.0, 0.46), (0.86, 0.0)], x, y.abs())),
                ),
                p(0, oval(-0.2, 0.0, 0.72, 0.6)),
                on(
                    1,
                    Box::new(|x, _| (-0.44..-0.22).contains(&x) || (0.06..0.28).contains(&x)),
                ),
                on(2, oval(-0.66, -0.1, 0.1, 0.11)),
            ],
        }
    }
}

/// Up and down between -1 and 1 in straight lines, once for each 2.
pub fn zig(x: f64) -> f64 {
    1.0 - 2.0 * (x.rem_euclid(2.0) - 1.0).abs()
}
