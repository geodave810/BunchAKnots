//! Makes patterns for wall hangings: a theme and a number give a picture 24
//! cords wide. The same choices always give the same picture.

use crate::design::{Design, Kind, Section, Shape, Top};
use crate::motif::{zig, Motif};
use std::f64::consts::TAU;

pub const WIDE: usize = 24;
/// A cord's share of the width, and a row's height, as they're woven.
const CELL: (f64, f64) = (8.4, 4.0);
pub const ROWS: (usize, usize) = (20, 120);
/// The fewest cells a patch of color can have.
const PATCH: usize = 4;
/// Most colors in one row, so that it suits the loom.
const ROW_COLORS: usize = 4;

type Rgb = [u8; 3];

/// A small random number generator (SplitMix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// From 0 up to `n` - 1.
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn between(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }
    fn real(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn coin(&mut self) -> bool {
        self.below(2) == 0
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len())]
    }
}

macro_rules! choices {
    ($(#[$doc:meta])* $name:ident { $($(#[$d:meta])* $x:ident $label:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub enum $name { $($(#[$d])* $x,)* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$x,)*];
            pub fn label(self) -> &'static str {
                match self { $($name::$x => $label,)* }
            }
        }
    };
}

choices!(Symmetry {
    #[default]
    Auto "As suits the theme",
    None "None",
    Sides "Left and right",
    Ends "Top and bottom",
    Both "Both ways",
});
choices!(
    /// Of density, and of complexity.
    Amount {
    Low "Low",
    #[default]
    Medium "Medium",
    High "High",
});
choices!(Border {
    #[default]
    Auto "As suits the theme",
    None "None",
    Sides "Down the sides",
    Ends "Top and bottom",
    Round "All round",
});
choices!(Arrange {
    #[default]
    Auto "As suits the theme",
    One "One big picture",
    Bands "Bands",
    Scattered "Scattered",
    /// Only for themes that people build.
    Pair "Two together",
});

mod own;
pub use own::{icon, often, Build, Edging, Extra, Ground, Item, Size, MOST};
choices!(
    /// A theme's place here is part of every pattern made from it, so new ones go
    /// at the end. `GROUPS` has the order they're shown in.
    Theme {
    Spring "Spring",
    Summer "Summer",
    Autumn "Autumn",
    Winter "Winter",
    Christmas "Christmas",
    Halloween "Halloween",
    Easter "Easter",
    Valentine "Valentine's Day",
    Thanksgiving "Thanksgiving",
    Patriotic "Stars and stripes",
    Mountains "Sunset mountains",
    Woodland "Woodland",
    Ocean "Ocean",
    Desert "Desert",
    Garden "Flower garden",
    Butterflies "Butterflies",
    #[default]
    Southwestern "Southwestern",
    Chevron "Chevrons and zigzags",
    Pyramid "Stepped pyramids",
    Mosaic "Stained glass mosaic",
    Rainbow "Rainbow geometry",
    Maze "Maze",
    Deco "Art Deco",
    Abstract "Modern abstract",
    Mandala "Mandala",
    Beach "Beach",
    Nautical "Nautical",
    SeaLife "Sea life",
    Waves "Waves",
    /// What it shows is in the recipe.
    Own "Build Your Own",
});

/// The themes as they're shown.
pub const GROUPS: [(&str, &[Theme]); 5] = [
    ("Seasons", &[Theme::Spring, Theme::Summer, Theme::Autumn, Theme::Winter]),
    (
        "Holidays",
        &[
            Theme::Christmas,
            Theme::Halloween,
            Theme::Easter,
            Theme::Valentine,
            Theme::Thanksgiving,
            Theme::Patriotic,
        ],
    ),
    (
        "Nature",
        &[
            Theme::Mountains,
            Theme::Woodland,
            Theme::Ocean,
            Theme::Desert,
            Theme::Garden,
            Theme::Butterflies,
        ],
    ),
    (
        "Coastal",
        &[Theme::Beach, Theme::Nautical, Theme::SeaLife, Theme::Waves],
    ),
    (
        "Geometric",
        &[
            Theme::Southwestern,
            Theme::Chevron,
            Theme::Pyramid,
            Theme::Mosaic,
            Theme::Rainbow,
            Theme::Maze,
            Theme::Deco,
            Theme::Abstract,
            Theme::Mandala,
        ],
    ),
];

const WHITE: Rgb = [246, 243, 234];
const CREAM: Rgb = [238, 226, 200];
const BLACK: Rgb = [36, 34, 37];
const NAVY: Rgb = [34, 48, 92];
const SKY: Rgb = [150, 198, 224];
const TEAL: Rgb = [30, 132, 136];
const AQUA: Rgb = [112, 200, 196];
const GREEN: Rgb = [46, 116, 62];
const LEAF: Rgb = [112, 158, 76];
const MINT: Rgb = [178, 216, 184];
const RED: Rgb = [190, 34, 44];
const PINK: Rgb = [232, 122, 156];
const BLUSH: Rgb = [246, 200, 208];
const PURPLE: Rgb = [108, 62, 142];
const LILAC: Rgb = [184, 158, 212];
const ORANGE: Rgb = [226, 118, 36];
const GOLD: Rgb = [222, 168, 48];
const YELLOW: Rgb = [244, 208, 84];
const RUST: Rgb = [176, 74, 42];
const BROWN: Rgb = [104, 66, 42];
const SAND: Rgb = [214, 184, 136];
const BLUE: Rgb = [44, 88, 164];
const WINE: Rgb = [122, 28, 54];

use Motif as M;

impl Theme {
    /// Its colors, a few ways. The first is the background.
    pub fn palettes(self) -> &'static [&'static [Rgb]] {
        match self {
            Theme::Spring => &[
                &[WHITE, PINK, LEAF, YELLOW, LILAC, SKY],
                &[SKY, WHITE, GREEN, YELLOW, PINK, LILAC],
                &[MINT, PURPLE, GREEN, YELLOW, WHITE, PINK],
            ],
            Theme::Summer => &[
                &[SKY, GOLD, TEAL, SAND, WHITE, ORANGE],
                &[AQUA, ORANGE, NAVY, CREAM, YELLOW, PINK],
                &[ORANGE, YELLOW, NAVY, RED, CREAM, PURPLE],
            ],
            Theme::Autumn => &[
                &[CREAM, RUST, BROWN, GOLD, ORANGE, GREEN],
                &[GOLD, RED, BROWN, CREAM, ORANGE, GREEN],
                &[BROWN, ORANGE, GOLD, CREAM, RUST, LEAF],
            ],
            Theme::Winter => &[
                &[NAVY, WHITE, SKY, TEAL, BLUE, LILAC],
                &[SKY, WHITE, NAVY, GREEN, BLUE, TEAL],
                &[WHITE, BLUE, NAVY, SKY, TEAL, GREEN],
            ],
            Theme::Christmas => &[
                &[WHITE, GREEN, RED, GOLD, BROWN, SKY],
                &[RED, GREEN, GOLD, WHITE, BROWN, WINE],
                &[GREEN, RED, GOLD, WHITE, WINE, BROWN],
            ],
            Theme::Halloween => &[
                &[PURPLE, ORANGE, BLACK, WHITE, LEAF, YELLOW],
                &[BLACK, ORANGE, PURPLE, WHITE, LEAF, YELLOW],
                &[ORANGE, BLACK, PURPLE, WHITE, LEAF, YELLOW],
            ],
            Theme::Easter => &[
                &[MINT, LILAC, YELLOW, WHITE, PINK, SKY],
                &[BLUSH, AQUA, YELLOW, WHITE, LILAC, LEAF],
                &[SKY, PINK, YELLOW, WHITE, LILAC, LEAF],
            ],
            Theme::Valentine => &[
                &[BLUSH, RED, WHITE, PINK, WINE, GREEN],
                &[WHITE, RED, PINK, WINE, BLUSH, GREEN],
                &[WINE, PINK, WHITE, RED, BLUSH, GREEN],
            ],
            Theme::Thanksgiving => &[
                &[CREAM, RUST, GOLD, BROWN, ORANGE, GREEN],
                &[SAND, WINE, GOLD, BROWN, ORANGE, GREEN],
                &[GOLD, RUST, CREAM, BROWN, ORANGE, GREEN],
            ],
            Theme::Patriotic => &[&[WHITE, RED, NAVY], &[NAVY, WHITE, RED], &[CREAM, WINE, NAVY]],
            Theme::Mountains => &[
                &[GOLD, ORANGE, PURPLE, NAVY, RED, CREAM],
                &[BLUSH, PINK, LILAC, PURPLE, NAVY, YELLOW],
                &[SKY, CREAM, BLUE, NAVY, TEAL, GOLD],
            ],
            Theme::Woodland => &[
                &[CREAM, GREEN, BROWN, ORANGE, BLACK, WHITE],
                &[MINT, GREEN, BROWN, RUST, BLACK, WHITE],
                &[SKY, GREEN, BROWN, GOLD, BLACK, WHITE],
            ],
            Theme::Ocean => &[
                &[AQUA, NAVY, WHITE, ORANGE, TEAL, GOLD],
                &[TEAL, WHITE, NAVY, GOLD, AQUA, PINK],
                &[SKY, BLUE, WHITE, RED, NAVY, YELLOW],
            ],
            Theme::Desert => &[
                &[GOLD, GREEN, RUST, CREAM, ORANGE, PURPLE],
                &[BLUSH, TEAL, RUST, YELLOW, SAND, WINE],
                &[SKY, GREEN, RUST, SAND, ORANGE, YELLOW],
            ],
            Theme::Garden => &[
                &[CREAM, PINK, GREEN, YELLOW, PURPLE, RED],
                &[NAVY, PINK, LEAF, YELLOW, WHITE, LILAC],
                &[SKY, RED, GREEN, YELLOW, WHITE, PURPLE],
            ],
            Theme::Butterflies => &[
                &[CREAM, ORANGE, BLACK, GOLD, TEAL, LEAF],
                &[MINT, PURPLE, NAVY, PINK, YELLOW, WHITE],
                &[NAVY, AQUA, WHITE, YELLOW, PINK, LILAC],
            ],
            Theme::Southwestern => &[
                &[CREAM, RUST, TEAL, BROWN, GOLD, BLACK],
                &[SAND, TEAL, WINE, CREAM, ORANGE, BROWN],
                &[RUST, CREAM, NAVY, GOLD, TEAL, BROWN],
            ],
            Theme::Chevron => &[
                &[WHITE, TEAL, GOLD, NAVY, ORANGE, AQUA],
                &[CREAM, PINK, WINE, GOLD, PURPLE, BLUSH],
                &[SKY, NAVY, WHITE, RUST, BLUE, GOLD],
            ],
            Theme::Pyramid => &[
                &[CREAM, NAVY, RUST, GOLD, TEAL, WINE],
                &[BLACK, GOLD, RED, CREAM, TEAL, ORANGE],
                &[MINT, GREEN, CREAM, BROWN, GOLD, TEAL],
            ],
            Theme::Mosaic => &[
                &[BLACK, RED, BLUE, GOLD, GREEN, PURPLE],
                &[BLACK, TEAL, WINE, YELLOW, BLUE, ORANGE],
                &[WHITE, BLUE, TEAL, PURPLE, AQUA, NAVY],
            ],
            Theme::Rainbow => &[
                &[RED, ORANGE, YELLOW, GREEN, BLUE, PURPLE],
                &[PINK, ORANGE, YELLOW, MINT, SKY, LILAC],
                &[WINE, RUST, GOLD, LEAF, TEAL, NAVY],
            ],
            Theme::Maze => &[&[WHITE, BLACK], &[CREAM, TEAL], &[NAVY, GOLD], &[BLUSH, WINE]],
            Theme::Deco => &[
                &[BLACK, GOLD, CREAM, TEAL, GREEN, RUST],
                &[CREAM, TEAL, GOLD, BLACK, GREEN, WINE],
                &[GREEN, GOLD, CREAM, BLACK, TEAL, RUST],
            ],
            Theme::Abstract => &[
                &[CREAM, RUST, NAVY, GOLD, TEAL, BLACK],
                &[WHITE, RED, BLUE, YELLOW, BLACK, SKY],
                &[BLUSH, WINE, ORANGE, PURPLE, CREAM, TEAL],
            ],
            Theme::Mandala => &[
                &[CREAM, PURPLE, TEAL, GOLD, WINE, AQUA],
                &[NAVY, GOLD, AQUA, WHITE, PINK, TEAL],
                &[SAND, RUST, GREEN, CREAM, BROWN, GOLD],
            ],
            // Sky, sea, something dark, the sun, sand, and a band in the sky.
            Theme::Beach => &[
                &[GOLD, TEAL, NAVY, RED, CREAM, ORANGE],
                &[SKY, BLUE, GREEN, ORANGE, SAND, WHITE],
                &[PINK, PURPLE, NAVY, YELLOW, SAND, BLUSH],
            ],
            Theme::Nautical => &[
                &[SKY, NAVY, RED, WHITE, GOLD, BLUE],
                &[NAVY, SKY, RED, WHITE, GOLD, TEAL],
                &[TEAL, NAVY, RUST, CREAM, GOLD, SAND],
            ],
            Theme::SeaLife => &[
                &[TEAL, ORANGE, WHITE, SAND, NAVY, PINK],
                &[NAVY, GOLD, WHITE, AQUA, PINK, ORANGE],
                &[AQUA, RED, NAVY, CREAM, GOLD, WHITE],
            ],
            Theme::Own => &[
                &[SKY, GREEN, RED, NAVY, WHITE, GOLD],
                &[CREAM, RUST, GREEN, NAVY, GOLD, BROWN],
                &[NAVY, WHITE, GOLD, RED, GREEN, SKY],
                &[SAND, TEAL, RUST, NAVY, CREAM, GREEN],
                &[MINT, PURPLE, PINK, GREEN, YELLOW, WHITE],
            ],
            // Sky, three kinds of water, foam last, and the sun.
            Theme::Waves => &[
                &[CREAM, NAVY, TEAL, AQUA, WHITE, GOLD],
                &[SKY, NAVY, BLUE, AQUA, WHITE, YELLOW],
                &[ORANGE, NAVY, PURPLE, BLUSH, PINK, YELLOW],
            ],
        }
    }

    /// The things it can show, each with its colors from the palette.
    pub fn motifs(self) -> &'static [(Motif, [usize; 4])] {
        match self {
            Theme::Spring => &[
                (M::Tulip, [1, 2, 3, 3]),
                (M::Butterfly, [1, 3, 2, 2]),
                (M::Bird, [1, 3, 2, 2]),
                (M::Daisy, [1, 3, 2, 2]),
            ],
            Theme::Summer => &[
                (M::Sun, [1, 1, 1, 1]),
                (M::Palm, [2, 3, 2, 2]),
                (M::Shell, [3, 2, 2, 2]),
                (M::Boat, [3, 2, 1, 1]),
            ],
            Theme::Autumn => &[
                (M::MapleLeaf, [1, 2, 2, 2]),
                (M::Acorn, [3, 2, 2, 2]),
                (M::Pumpkin, [1, 2, 1, 1]),
            ],
            Theme::Winter => &[
                (M::Snowflake, [1, 1, 1, 1]),
                (M::Snowman, [1, 3, 2, 2]),
                (M::Pine, [3, 2, 1, 1]),
                (M::Star, [1, 1, 1, 1]),
            ],
            Theme::Christmas => &[
                (M::Pine, [1, 3, 2, 2]),
                (M::Star, [3, 3, 3, 3]),
                (M::Ornament, [2, 3, 1, 1]),
                (M::Wreath, [1, 2, 3, 3]),
                (M::CandyCane, [3, 2, 2, 2]),
                (M::Snowflake, [3, 3, 3, 3]),
            ],
            Theme::Halloween => &[
                (M::Pumpkin, [1, 2, 2, 2]),
                (M::Bat, [2, 1, 1, 1]),
                (M::Ghost, [3, 2, 2, 2]),
                (M::Spider, [2, 1, 1, 1]),
                (M::Moon, [1, 1, 1, 1]),
            ],
            Theme::Easter => &[
                (M::Egg, [1, 2, 3, 3]),
                (M::Rabbit, [3, 1, 1, 1]),
                (M::Chick, [2, 1, 1, 1]),
                (M::Tulip, [1, 2, 3, 3]),
            ],
            Theme::Valentine => &[(M::Heart, [1, 2, 3, 3]), (M::Rose, [1, 5, 3, 3])],
            Theme::Thanksgiving => &[
                (M::Turkey, [1, 2, 2, 3]),
                (M::Corn, [2, 1, 3, 3]),
                (M::MapleLeaf, [1, 3, 3, 3]),
                (M::Acorn, [2, 3, 3, 3]),
                (M::Pumpkin, [1, 3, 1, 1]),
            ],
            Theme::Patriotic => &[(M::Star, [2, 2, 2, 2]), (M::Firework, [1, 2, 2, 2])],
            Theme::Mountains => &[(M::Sun, [1, 1, 1, 1]), (M::Pine, [3, 3, 3, 3])],
            Theme::Woodland => &[
                (M::Pine, [1, 2, 2, 2]),
                (M::Fox, [3, 5, 2, 2]),
                (M::Owl, [2, 0, 1, 3]),
                (M::Acorn, [3, 2, 2, 2]),
            ],
            Theme::Ocean => &[
                (M::Fish, [3, 2, 1, 1]),
                (M::Turtle, [2, 1, 1, 1]),
                (M::Shell, [2, 3, 3, 3]),
                (M::Boat, [2, 3, 3, 3]),
            ],
            Theme::Desert => &[(M::Cactus, [1, 1, 1, 1]), (M::Sun, [3, 3, 3, 3])],
            Theme::Garden => &[
                (M::Tulip, [1, 2, 3, 3]),
                (M::Daisy, [1, 3, 2, 2]),
                (M::Rose, [1, 2, 3, 3]),
            ],
            Theme::Butterflies => &[(M::Butterfly, [1, 3, 2, 2]), (M::Daisy, [3, 1, 2, 2])],
            Theme::Beach => &[
                (M::Palm, [2, 2, 2, 2]),
                (M::Umbrella, [3, 1, 2, 2]),
                (M::Starfish, [3, 2, 2, 2]),
                (M::Shell, [3, 2, 2, 2]),
                (M::Gull, [2, 3, 3, 3]),
            ],
            Theme::Nautical => &[
                (M::Lighthouse, [3, 2, 1, 4]),
                (M::Anchor, [1, 2, 2, 2]),
                (M::Boat, [3, 2, 1, 1]),
                (M::Gull, [3, 1, 2, 2]),
            ],
            Theme::SeaLife => &[
                (M::AngelFish, [1, 2, 3, 3]),
                (M::Fish, [1, 2, 3, 3]),
                (M::Starfish, [1, 2, 2, 2]),
                (M::Turtle, [3, 1, 1, 1]),
                (M::Shell, [2, 1, 1, 1]),
            ],
            _ => &[],
        }
    }
}

/// Everything a pattern is made from.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub theme: Theme,
    pub seed: u32,
    pub paint: Vec<Rgb>,
    /// Most colors, from 2 to 6.
    pub colors: usize,
    pub rows: usize,
    pub arrange: Arrange,
    /// One of the theme's motifs, or whichever comes up.
    pub motif: Option<Motif>,
    pub symmetry: Symmetry,
    pub density: Amount,
    pub detail: Amount,
    pub border: Border,
    /// For `Theme::Own`, and only for that.
    pub build: Option<Build>,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe::new(Theme::default(), 1)
    }
}

/// The picture being made, as numbers of the recipe's colors.
struct Art {
    px: Vec<Vec<u8>>,
}

impl Art {
    fn new(rows: usize, color: usize) -> Art {
        Art {
            px: vec![vec![color as u8; WIDE]; rows],
        }
    }
    fn rows(&self) -> usize {
        self.px.len()
    }
    fn high(&self) -> f64 {
        self.rows() as f64 * CELL.1
    }
    /// The middle of a cell, in mm from the middle of the top edge.
    fn at(r: usize, c: usize) -> (f64, f64) {
        ((c as f64 + 0.5 - WIDE as f64 / 2.0) * CELL.0, (r as f64 + 0.5) * CELL.1)
    }
    /// Colors what's mostly inside a shape.
    fn fill(&mut self, color: usize, inside: impl Fn(f64, f64) -> bool) {
        for r in 0..self.rows() {
            for c in 0..WIDE {
                if mostly(r, c, &inside) {
                    self.px[r][c] = color as u8;
                }
            }
        }
    }
    /// Gives every cell a color, or leaves it.
    fn each(&mut self, color: impl Fn(f64, f64) -> Option<usize>) {
        for r in 0..self.rows() {
            for c in 0..WIDE {
                let (x, y) = Art::at(r, c);
                if let Some(k) = color(x, y) {
                    self.px[r][c] = k as u8;
                }
            }
        }
    }
    /// A motif with its middle at a place, `wide` mm across.
    fn stamp(&mut self, m: Motif, colors: [usize; 4], (cx, cy): (f64, f64), wide: f64, flip: bool) {
        let (hw, hh) = (wide / 2.0, wide / 2.0 * m.tall());
        // A small one goes over the middle of a cord, or its stem could fall
        // between two. Away from the middle, so that pairs match
        // and don't touch.
        let cx = if wide < 110.0 {
            ((cx.abs() / CELL.0 + 0.1).floor() + 0.5) * CELL.0 * if cx < 0.0 { -1.0 } else { 1.0 }
        } else {
            cx
        };
        let mut drawn = vec![vec![false; WIDE]; self.rows()];
        for p in m.parts() {
            let f = |x: f64, y: f64| {
                let x = if flip { cx - x } else { x - cx };
                (p.inside)(x / hw, (y - cy) / hh)
            };
            for (r, line) in drawn.iter_mut().enumerate() {
                for (c, d) in line.iter_mut().enumerate() {
                    if (!p.on || *d) && mostly(r, c, &f) {
                        self.px[r][c] = colors[p.color] as u8;
                        *d = true;
                    }
                }
            }
        }
    }
    /// A band of rows in stripes of some colors.
    fn stripes(&mut self, from: usize, each: usize, colors: &[usize]) -> usize {
        for (k, &c) in colors.iter().enumerate() {
            for r in from + k * each..(from + (k + 1) * each).min(self.rows()) {
                self.px[r] = vec![c as u8; WIDE];
            }
        }
        from + each * colors.len()
    }
}

fn mostly(r: usize, c: usize, inside: &impl Fn(f64, f64) -> bool) -> bool {
    let (x, y) = Art::at(r, c);
    let mut n = 0;
    for i in -1..=1 {
        for j in -1..=1 {
            n += inside(x + j as f64 * CELL.0 / 3.0, y + i as f64 * CELL.1 / 3.0) as u32;
        }
    }
    n >= 5
}

impl Recipe {
    pub fn new(theme: Theme, seed: u32) -> Recipe {
        Recipe {
            theme,
            seed,
            paint: theme.palettes()[0].to_vec(),
            colors: 4,
            rows: 50,
            arrange: Arrange::Auto,
            motif: None,
            symmetry: Symmetry::Auto,
            density: Amount::Medium,
            detail: Amount::Medium,
            border: Border::Auto,
            build: (theme == Theme::Own).then(|| Build::like(theme)),
        }
    }
    /// One to build on, which starts as what this one is.
    pub fn to_build(&self) -> Recipe {
        Recipe {
            theme: Theme::Own,
            motif: None,
            colors: self.colors.max(5),
            build: Some(Build::like(self.theme)),
            ..self.clone()
        }
    }

    /// One short line that holds all of it.
    pub fn to_text(&self) -> String {
        let at = |k: usize| k.to_string();
        let hex: Vec<String> = self
            .paint
            .iter()
            .map(|c| format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2]))
            .collect();
        let line = [
            self.theme.label().to_lowercase().replace([' ', '\''], "-"),
            self.seed.to_string(),
            at(self.colors),
            at(self.rows),
            at(self.arrange as usize),
            self.motif
                .map_or("-".into(), |m| m.label().to_lowercase().replace(' ', "-")),
            at(self.symmetry as usize),
            at(self.density as usize),
            at(self.detail as usize),
            at(self.border as usize),
            hex.join(","),
        ]
        .join(" ");
        match &self.build {
            Some(b) => format!("{line} {}", b.to_text()),
            None => line,
        }
    }
    pub fn from_text(t: &str) -> Option<Recipe> {
        let mut w: Vec<&str> = t.split_whitespace().collect();
        let build = match w.len() {
            12 => Some(Build::from_text(w.pop()?)?),
            _ => None,
        };
        let [theme, seed, colors, rows, arrange, motif, symmetry, density, detail, border, paint] = w[..] else {
            return None;
        };
        fn one<T: Copy>(all: &[T], t: &str) -> Option<T> {
            all.get(t.parse::<usize>().ok()?).copied()
        }
        let theme = *Theme::ALL
            .iter()
            .find(|x| x.label().to_lowercase().replace([' ', '\''], "-") == theme)?;
        if build.is_some() != (theme == Theme::Own) {
            return None;
        }
        let paint: Vec<Rgb> = paint
            .split(',')
            .filter_map(|h| {
                let v = u32::from_str_radix(h, 16).ok()?;
                Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
            })
            .take(6)
            .collect();
        Some(Recipe {
            theme,
            seed: seed.parse().ok()?,
            paint: (paint.len() >= 2).then_some(paint)?,
            colors: colors.parse::<usize>().ok()?.clamp(2, 6),
            rows: rows.parse::<usize>().ok()?.clamp(ROWS.0, ROWS.1),
            arrange: one(Arrange::ALL, arrange)?,
            motif: theme
                .motifs()
                .iter()
                .map(|m| m.0)
                .find(|m| m.label().to_lowercase().replace(' ', "-") == motif),
            symmetry: one(Symmetry::ALL, symmetry)?,
            density: one(Amount::ALL, density)?,
            detail: one(Amount::ALL, detail)?,
            border: one(Border::ALL, border)?,
            build,
        })
    }

    /// The colors it may use: no more than are wanted.
    fn allowed(&self) -> usize {
        self.colors.clamp(2, 6).min(self.paint.len())
    }

    /// The picture: a color number for each cord of each row, and the colors.
    pub fn picture(&self) -> (Vec<Vec<u8>>, Vec<Rgb>) {
        // Nothing but the seed and the theme decides the chances, so that a
        // change of color or border leaves the rest as it was.
        let mut rng = Rng((self.seed as u64) << 8 | self.theme as u64);
        let k = self.allowed();
        let mut art = Art::new(self.rows.clamp(ROWS.0, ROWS.1), 0);
        let (mirror, border) = match self.theme {
            Theme::Own => match &self.build {
                Some(b) => own::paint(&mut art, &mut rng, self, b, k),
                None => ((false, false), false),
            },
            Theme::Southwestern => southwestern(&mut art, &mut rng, self),
            Theme::Chevron => chevron(&mut art, &mut rng, self, k),
            Theme::Pyramid => pyramid(&mut art, &mut rng, self, k),
            Theme::Mosaic => mosaic(&mut art, &mut rng, self, k),
            Theme::Rainbow => rainbow(&mut art, &mut rng, self, k),
            Theme::Maze => maze(&mut art, &mut rng, self),
            Theme::Deco => deco(&mut art, &mut rng, self),
            Theme::Abstract => shapes(&mut art, &mut rng, self, k),
            Theme::Mandala => mandala(&mut art, &mut rng, self, k),
            Theme::Waves => waves(&mut art, &mut rng, self, k),
            _ => things(&mut art, &mut rng, self, k),
        };
        let (sides, ends) = match self.symmetry {
            Symmetry::Auto => mirror,
            Symmetry::None => (false, false),
            Symmetry::Sides => (true, false),
            Symmetry::Ends => (false, true),
            Symmetry::Both => (true, true),
        };
        let rows = art.rows();
        if sides {
            for row in &mut art.px {
                for c in 0..WIDE / 2 {
                    row[WIDE - 1 - c] = row[c];
                }
            }
        }
        if ends {
            for r in 0..rows / 2 {
                art.px[rows - 1 - r] = art.px[r].clone();
            }
        }
        let (sides, ends) = match self.border {
            Border::Auto => (false, border),
            Border::None => (false, false),
            Border::Sides => (true, false),
            Border::Ends => (false, true),
            Border::Round => (true, true),
        };
        match self.build.as_ref().map(|b| b.edging) {
            None | Some(Edging::Auto) => edge(&mut art, &mut rng, self.detail, sides, ends, k),
            Some(style) => own::edging(&mut art, style, sides, ends, k),
        }
        // Colors past what's allowed turn into the nearest that is, but never
        // into the background, or things would vanish.
        let far = |a: Rgb, b: Rgb| (0..3).map(|i| (a[i] as i32 - b[i] as i32).pow(2)).sum::<i32>();
        let to: Vec<u8> = (0..8)
            .map(|c| match c {
                c if c < k => c as u8,
                c => {
                    let want = self.paint.get(c).copied().unwrap_or(self.paint[1]);
                    (1..k).min_by_key(|&x| far(self.paint[x], want)).unwrap_or(1) as u8
                }
            })
            .collect();
        art.px.iter_mut().flatten().for_each(|c| *c = to[*c as usize]);
        for _ in 0..3 {
            tidy(&mut art.px);
            thin_rows(&mut art.px);
        }
        // Only the colors that are there.
        let used: Vec<u8> = (0..k as u8)
            .filter(|c| art.px.iter().flatten().any(|p| p == c))
            .collect();
        for c in art.px.iter_mut().flatten() {
            *c = used.iter().position(|u| u == c).unwrap_or(0) as u8;
        }
        (art.px, used.iter().map(|&u| self.paint[u as usize]).collect())
    }

    /// The whole wall hanging.
    pub fn design(&self) -> Design {
        let (grid, paint) = self.picture();
        Design {
            name: match &self.build {
                Some(b) => format!("{} {}", b.name(), self.seed),
                None => format!("{} {}", self.theme.label(), self.seed),
            },
            cord_mm: 4.0,
            cords: vec![self.paint[0]; WIDE],
            top: Top::Dowel,
            ends_mm: 20.0,
            sections: vec![
                Section {
                    count: grid.len() as u32,
                    shape: Shape::Picture,
                    rgb: paint[0],
                    grid,
                    paint,
                    ..Section::new(Kind::Yarn)
                },
                Section {
                    length_mm: 90.0,
                    ..Section::new(Kind::Loose)
                },
            ],
            recipe: self.to_text(),
            ..Design::default()
        }
    }
}

/// Ready-made ones, by group: some good ones that were picked out.
pub fn collections() -> Vec<(&'static str, Vec<Design>)> {
    use Arrange::{Auto, Bands, One, Scattered};
    // Name, theme, motif, arrangement, palette, number, and most colors.
    type Pick = (&'static str, Theme, Option<Motif>, Arrange, usize, u32, usize);
    let seasons: &[Pick] = &[
        ("Spring tulips", Theme::Spring, Some(M::Tulip), Bands, 0, 1, 4),
        ("Spring butterfly", Theme::Spring, Some(M::Butterfly), One, 1, 2, 4),
        ("Summer sailboat", Theme::Summer, Some(M::Boat), One, 1, 8, 5),
        ("Summer sunshine", Theme::Summer, Some(M::Sun), One, 0, 1, 4),
        ("Autumn leaf", Theme::Autumn, Some(M::MapleLeaf), One, 0, 7, 4),
        ("Autumn acorns", Theme::Autumn, Some(M::Acorn), Bands, 1, 2, 4),
        ("Winter snowflake", Theme::Winter, Some(M::Snowflake), One, 0, 1, 4),
        ("Winter snowmen", Theme::Winter, Some(M::Snowman), Bands, 1, 2, 4),
    ];
    let holidays: &[Pick] = &[
        ("Christmas tree", Theme::Christmas, Some(M::Pine), One, 0, 1, 5),
        (
            "Christmas ornaments",
            Theme::Christmas,
            Some(M::Ornament),
            Bands,
            2,
            3,
            4,
        ),
        ("Candy canes", Theme::Christmas, Some(M::CandyCane), Bands, 1, 5, 4),
        ("Halloween pumpkin", Theme::Halloween, Some(M::Pumpkin), One, 0, 1, 6),
        ("Halloween ghosts", Theme::Halloween, Some(M::Ghost), Bands, 2, 3, 4),
        ("Halloween bats", Theme::Halloween, Some(M::Bat), Scattered, 0, 7, 4),
        ("Easter eggs", Theme::Easter, Some(M::Egg), Bands, 0, 1, 4),
        ("Easter rabbit", Theme::Easter, Some(M::Rabbit), One, 2, 6, 5),
        ("Valentine hearts", Theme::Valentine, Some(M::Heart), Bands, 0, 1, 4),
        ("Valentine rose", Theme::Valentine, Some(M::Rose), One, 1, 2, 6),
        (
            "Thanksgiving turkey",
            Theme::Thanksgiving,
            Some(M::Turkey),
            Bands,
            0,
            1,
            4,
        ),
        ("Stars and stripes", Theme::Patriotic, None, One, 0, 7, 3),
    ];
    let nature: &[Pick] = &[
        ("Sunset mountains", Theme::Mountains, None, Auto, 0, 4, 6),
        ("Blue mountains", Theme::Mountains, None, Auto, 2, 9, 6),
        ("Fox", Theme::Woodland, Some(M::Fox), One, 1, 2, 6),
        ("Owl", Theme::Woodland, Some(M::Owl), One, 2, 3, 4),
        ("Striped fish", Theme::Ocean, Some(M::Fish), One, 0, 1, 4),
        ("Sea turtle", Theme::Ocean, Some(M::Turtle), One, 2, 6, 4),
        ("Desert cactus", Theme::Desert, Some(M::Cactus), One, 0, 1, 4),
        ("Flower garden", Theme::Garden, Some(M::Daisy), Scattered, 1, 2, 4),
        ("Butterfly", Theme::Butterflies, Some(M::Butterfly), One, 0, 1, 4),
    ];
    let coastal: &[Pick] = &[
        ("Palm tree sunset", Theme::Beach, Some(M::Palm), One, 0, 1, 6),
        ("Beach umbrella", Theme::Beach, Some(M::Umbrella), One, 1, 2, 6),
        ("Starfish", Theme::Beach, Some(M::Starfish), One, 0, 5, 5),
        ("Seashell", Theme::SeaLife, Some(M::Shell), One, 0, 3, 4),
        ("Lighthouse", Theme::Nautical, Some(M::Lighthouse), One, 0, 6, 5),
        ("Anchor", Theme::Nautical, Some(M::Anchor), One, 1, 3, 4),
        ("Sailboat and gulls", Theme::Nautical, Some(M::Boat), One, 0, 1, 4),
        ("Seagull", Theme::Nautical, Some(M::Gull), One, 0, 3, 4),
        ("Tropical fish", Theme::SeaLife, Some(M::AngelFish), One, 0, 1, 4),
        ("Ocean waves", Theme::Waves, None, Auto, 0, 4, 6),
    ];
    let geometric: &[Pick] = &[
        ("Southwestern diamond", Theme::Southwestern, None, Auto, 0, 4, 4),
        ("Southwestern double diamond", Theme::Southwestern, None, Auto, 2, 3, 4),
        ("Chevrons", Theme::Chevron, None, Auto, 1, 2, 4),
        ("Stepped pyramid", Theme::Pyramid, None, Auto, 0, 7, 4),
        ("Stained glass", Theme::Mosaic, None, Auto, 0, 1, 4),
        ("Rainbow arch", Theme::Rainbow, None, Auto, 2, 3, 6),
        ("Maze", Theme::Maze, None, Auto, 2, 3, 2),
        ("Art Deco fans", Theme::Deco, None, Auto, 0, 3, 4),
        ("Art Deco sunrise", Theme::Deco, None, Auto, 1, 2, 4),
        ("Modern shapes", Theme::Abstract, None, Auto, 0, 1, 5),
        ("Mandala", Theme::Mandala, None, Auto, 0, 4, 4),
    ];
    let make = |&(name, theme, motif, arrange, palette, seed, colors): &Pick| Design {
        name: name.into(),
        ..Recipe {
            paint: theme.palettes()[palette].to_vec(),
            motif,
            arrange,
            colors,
            ..Recipe::new(theme, seed)
        }
        .design()
    };
    [seasons, holidays, nature, coastal, geometric]
        .iter()
        .zip(GROUPS)
        .map(|(v, g)| (g.0, v.iter().map(make).collect()))
        .collect()
}

/// Patches too small to weave take the color round them.
fn tidy(px: &mut [Vec<u8>]) {
    let (rows, wide) = (px.len(), px[0].len());
    for _ in 0..4 {
        let mut seen = vec![vec![false; wide]; rows];
        let mut changed = false;
        for r in 0..rows {
            for c in 0..wide {
                if seen[r][c] {
                    continue;
                }
                let color = px[r][c];
                let (mut patch, mut round) = (vec![(r, c)], [0; 8]);
                seen[r][c] = true;
                let mut k = 0;
                while k < patch.len() {
                    let (r, c) = patch[k];
                    k += 1;
                    for (a, b) in [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)] {
                        if a < rows && b < wide {
                            if px[a][b] != color {
                                round[px[a][b] as usize] += 1;
                            } else if !seen[a][b] {
                                seen[a][b] = true;
                                patch.push((a, b));
                            }
                        }
                    }
                }
                let most = (0..8).max_by_key(|&k| (round[k], 8 - k)).unwrap_or(0);
                if patch.len() < PATCH && round[most] > 0 {
                    patch.iter().for_each(|&(r, c)| px[r][c] = most as u8);
                    changed = true;
                }
            }
        }
        if !changed {
            return;
        }
    }
}

/// No row has more colors than the loom has arms: the rarest give way to what's
/// beside them.
fn thin_rows(px: &mut [Vec<u8>]) {
    for row in px {
        loop {
            let mut n = [0; 8];
            row.iter().for_each(|&c| n[c as usize] += 1);
            if n.iter().filter(|&&n| n > 0).count() <= ROW_COLORS {
                break;
            }
            let rare = (0..8).filter(|&c| n[c] > 0).min_by_key(|&c| n[c]).unwrap_or(0) as u8;
            // The nearer side first, which keeps both halves alike.
            let next = |c: usize| {
                let left = row[..c].iter().rev().find(|&&p| p != rare);
                let right = row[c..].iter().find(|&&p| p != rare);
                let (a, b) = if c < row.len() / 2 {
                    (left, right)
                } else {
                    (right, left)
                };
                a.or(b).copied().unwrap_or(0)
            };
            *row = (0..row.len())
                .map(|c| if row[c] == rare { next(c) } else { row[c] })
                .collect();
        }
    }
}

/// A border down the sides, across the ends or both.
fn edge(art: &mut Art, rng: &mut Rng, detail: Amount, sides: bool, ends: bool, k: usize) {
    let (a, b) = (1, if k > 2 { 2 } else { 0 });
    let rows = art.rows();
    let teeth = rng.coin() && detail != Amount::Low;
    if ends {
        for r in 0..rows {
            let in_from = r.min(rows - 1 - r);
            match in_from {
                0..=2 => art.px[r] = vec![a; WIDE],
                3..=4 => art.px[r] = vec![b; WIDE],
                5..=8 if teeth => {
                    // Small triangles pointing in.
                    for c in 0..WIDE {
                        let at = (c % 6).min(5 - c % 6);
                        if in_from - 5 <= at * 2 {
                            art.px[r][c] = a;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if sides {
        for (r, row) in art.px.iter_mut().enumerate() {
            let other = teeth && (r / 4) % 2 == 1 && !(ends && (r < 5 || r + 5 >= rows));
            for c in [0, 1, WIDE - 2, WIDE - 1] {
                row[c] = if other { b } else { a };
            }
        }
    }
}

/// Mirrored by themselves, and with a border of their own: left and right,
/// top and bottom, and whether the ends have one.
type Usual = ((bool, bool), bool);

// ---- Geometric themes ----

fn southwestern(art: &mut Art, rng: &mut Rng, s: &Recipe) -> Usual {
    let rows = art.rows();
    // Bands from the top to the middle, and the same back again.
    let half = rows.div_ceil(2);
    let steps = match s.detail {
        Amount::Low => 4,
        Amount::Medium => 3,
        Amount::High => 2,
    };
    let big = match s.density {
        Amount::Low => rows * 2 / 3,
        Amount::Medium => rows / 2,
        Amount::High => rows / 3,
    } / 4
        * 4;
    let colors = [1, 2, 3, 4, 0];
    let from = rng.below(3);
    let color = |k: usize| colors[(from + k) % 4];
    let mut r = 0;
    while r < half {
        let left = half.saturating_sub(big / 2).saturating_sub(r);
        if left < 3 {
            break;
        }
        let (a, b) = (color(rng.below(4)), 0);
        r = match rng.below(4) {
            0 => art.stripes(r, rng.between(1, 2), &[a, b, color(rng.below(4))]),
            1 => {
                // A row of triangles.
                let n = rng.pick(&[6, 8, 12]);
                let high = n;
                for i in 0..high.min(rows - r) {
                    for c in 0..WIDE {
                        let at = (c % n).min(n - 1 - c % n);
                        art.px[r + i][c] = if at * 2 + 1 >= high - 1 - i { a as u8 } else { b as u8 };
                    }
                }
                r + high
            }
            2 => {
                let high = 8;
                let c2 = color(rng.below(4));
                for i in 0..high.min(rows - r) {
                    for c in 0..WIDE {
                        let wave = (c % 8).min(7 - c % 8);
                        let k = (i + wave) / 2;
                        art.px[r + i][c] = [a, a, b, c2][k % 4] as u8;
                    }
                }
                r + high
            }
            _ => art.stripes(r, 2, &[a]),
        };
    }
    // The big diamond, in steps.
    let mid = rows as f64 / 2.0;
    let across = rng.pick(&[1, 1, 2]);
    let wide = WIDE / across;
    let order = [rng.below(4), rng.below(4), rng.below(4)];
    for r in 0..rows {
        let y = ((r as f64 + 0.5 - mid).abs() / 2.0).floor() as usize;
        if y * 2 >= big / 2 {
            continue;
        }
        for c in 0..WIDE {
            let c0 = c % wide;
            let x = c0.max(wide - 1 - c0) - wide / 2;
            // Two rows are about as tall as a cord is wide.
            let out = x + y * wide / (big / 2).max(1);
            let ring = (wide / 2).saturating_sub(out).div_ceil(steps);
            art.px[r][c] = match ring {
                0 => 0,
                n => color(order[n % 3] + n) as u8,
            };
            if ring > 0 && ring == (wide / 2).div_ceil(steps) && steps > 2 {
                art.px[r][c] = 0;
            }
        }
    }
    ((true, true), false)
}

fn chevron(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let k = k.min(ROW_COLORS);
    // How many points across, and how steep.
    let points = match s.density {
        Amount::Low => 1,
        Amount::Medium => rng.pick(&[1, 2]),
        Amount::High => rng.pick(&[2, 3]),
    };
    let wide = WIDE / points;
    let steep = rng.pick(&[1, 2]);
    let n = match s.detail {
        Amount::Low => 2,
        Amount::Medium => 3,
        Amount::High => 6,
    }
    .min(k);
    // Stripes of different heights, over and over.
    let mut heights = vec![];
    for i in 0..n * rng.between(1, 2) {
        heights.push((
            i % n,
            rng.between(steep + 2, if s.density == Amount::High { 5 } else { 8 }),
        ));
    }
    let total: usize = heights.iter().map(|h| h.1).sum();
    let turn = rng.pick(&[0, 0, art.rows() / 2]);
    for r in 0..art.rows() {
        for c in 0..WIDE {
            let wave = (c % wide).min(wide - 1 - c % wide) * steep;
            // Some turn round halfway down, which makes diamonds.
            let r = if turn > 0 && r >= turn {
                2 * turn - 1 - r.min(2 * turn - 1)
            } else {
                r
            };
            let mut at = (r + wave) % total;
            for &(color, high) in &heights {
                if at < high {
                    art.px[r][c] = color as u8;
                    break;
                }
                at -= high;
            }
        }
    }
    if turn > 0 {
        let rows = art.rows();
        for r in turn..rows {
            art.px[r] = art.px[(2 * turn - 1).saturating_sub(r)].clone();
        }
    }
    ((points == 1, false), false)
}

fn pyramid(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let k = if s.detail == Amount::High { k.min(ROW_COLORS) } else { k };
    let step = match s.detail {
        Amount::Low => 3,
        Amount::Medium => 2,
        Amount::High => 1,
    };
    let panels = match s.density {
        Amount::Low => 1,
        Amount::Medium => rng.pick(&[1, 2]),
        Amount::High => rng.pick(&[2, 3]),
    };
    let high = art.rows().div_ceil(panels);
    let kinds: Vec<usize> = (0..panels).map(|_| rng.below(4)).collect();
    let shift = rng.below(k);
    for r in 0..art.rows() {
        let kind = kinds[r / high];
        let y = ((r % high) as f64 + 0.5) / high as f64;
        for c in 0..WIDE {
            let x = c.max(WIDE - 1 - c) - WIDE / 2;
            let half = (WIDE / 2) as f64;
            let down = match kind {
                // A pyramid, one upside down, an hourglass and a diamond.
                0 => y,
                1 => 1.0 - y,
                2 => (2.0 * y - 1.0).abs(),
                _ => 1.0 - (2.0 * y - 1.0).abs(),
            };
            let y = ((1.0 - down) * half / step as f64).floor() as usize * step;
            let ring = (x + y) / (2 * step);
            art.px[r][c] = ((ring + shift) % k) as u8;
        }
    }
    ((true, false), false)
}

fn mosaic(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let n = match s.density {
        Amount::Low => 9,
        Amount::Medium => 15,
        Amount::High => 24,
    } * art.rows()
        / 50;
    let high = art.high();
    // Spread out: each of a few tries, the one furthest from the rest.
    let mut sites: Vec<(f64, f64)> = vec![];
    for _ in 0..n.max(4) {
        let tries: Vec<(f64, f64)> = (0..6).map(|_| (rng.real(-100.0, 100.0), rng.real(0.0, high))).collect();
        let room = |p: &(f64, f64)| {
            sites
                .iter()
                .map(|q| (p.0 - q.0).hypot(p.1 - q.1))
                .fold(f64::MAX, f64::min)
        };
        let best = tries.into_iter().max_by(|a, b| room(a).total_cmp(&room(b)));
        sites.extend(best);
    }
    // Dark lines between the pieces, as in a window.
    let lines = s.detail != Amount::Low && k > 2;
    let first = lines as usize;
    let near = |x: f64, y: f64| {
        let (mut a, mut b) = ((f64::MAX, 0), (f64::MAX, 0));
        for (i, q) in sites.iter().enumerate() {
            let d = (x - q.0).hypot(y - q.1);
            if d < a.0 {
                (a, b) = ((d, i), a);
            } else if d < b.0 {
                b = (d, i);
            }
        }
        (a, b)
    };
    let mut beside = vec![vec![false; sites.len()]; sites.len()];
    for r in 0..art.rows() {
        for c in 0..WIDE {
            let (x, y) = Art::at(r, c);
            let (a, b) = near(x, y);
            if b.0 - a.0 < 12.0 {
                beside[a.1][b.1] = true;
                beside[b.1][a.1] = true;
            }
        }
    }
    let mut colors: Vec<usize> = vec![];
    for i in 0..sites.len() {
        let mut left: Vec<usize> = (first..k)
            .filter(|c| !(0..i).any(|j| beside[i][j] && colors[j] == *c))
            .collect();
        if left.is_empty() {
            left = (first..k).collect();
        }
        colors.push(rng.pick(&left));
    }
    art.each(|x, y| {
        let (a, b) = near(x, y);
        // How far it is from the line halfway between the two.
        let (p, q) = (sites[a.1], sites[b.1]);
        let apart = (p.0 - q.0).hypot(p.1 - q.1).max(1.0);
        let off = (b.0 * b.0 - a.0 * a.0) / (2.0 * apart);
        Some(if lines && off < 4.3 { 0 } else { colors[a.1] })
    });
    ((false, false), false)
}

fn rainbow(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let high = art.high();
    let band: f64 = match s.density {
        Amount::Low => 20.0,
        Amount::Medium => 14.0,
        Amount::High => 10.0,
    };
    let kind = rng.below(5);
    // With many colors, flatter and wider, so that no row has too many.
    let band = if k > ROW_COLORS && kind < 2 { 32.0 } else { band };
    let most: f64 = if k > ROW_COLORS { 2.6 * band } else { 1000.0 };
    let (points, slant) = (most.min(42.0), (most / 201.6).min(0.48));
    let down = rng.coin();
    let fine = s.detail == Amount::High;
    let mid = rng.pick(&[0.5, 0.5, 1.0]) * high;
    art.each(|x, y| {
        let v = match kind {
            // Arches, a diamond, points, slanting stripes and steps.
            0 => x.hypot(y - high),
            1 => x.abs() * 0.95 + (y - mid).abs(),
            2 => y + points * zig(x / 50.4).abs(),
            3 => y + x * slant + 200.0,
            _ => y + ((x + 200.0) / 33.6).floor().rem_euclid(2.0) * band * k as f64 / 2.0,
        };
        let v = if down { 1000.0 * band - v } else { v };
        let at = (v / band).floor() as usize;
        // A thin line of the next color through the middle of each.
        let split = fine && band > 12.0 && (v / band).fract() > 0.66;
        Some((at + split as usize * 2) % k)
    });
    ((false, false), false)
}

fn maze(art: &mut Art, rng: &mut Rng, s: &Recipe) -> Usual {
    // Passages and walls are both two cords wide or both one.
    let (w, h) = match s.detail {
        Amount::Low => (3, 6),
        Amount::Medium => (2, 4),
        Amount::High => (1, 2),
    };
    let (across, down) = (WIDE / w / 2, art.rows() / h / 2);
    let (gw, gh) = (across * 2 - 1, down * 2 - 1);
    let mut open = vec![vec![false; gw]; gh];
    let start = (rng.below(down), rng.below(across));
    open[start.0 * 2][start.1 * 2] = true;
    let mut path = vec![start];
    // Goes straight on more often when it's meant to be simple.
    while let Some(&(r, c)) = path.last() {
        let mut ways = vec![];
        for (dr, dc) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
            let (a, b) = (r as i32 + dr, c as i32 + dc);
            if (0..down as i32).contains(&a) && (0..across as i32).contains(&b) && !open[a as usize * 2][b as usize * 2]
            {
                ways.push((a as usize, b as usize));
            }
        }
        if ways.is_empty() {
            path.pop();
            continue;
        }
        let to = rng.pick(&ways);
        open[r + to.0][c + to.1] = true;
        open[to.0 * 2][to.1 * 2] = true;
        path.push(to);
    }
    // A few walls fall, for a more open look.
    let extra = match s.density {
        Amount::Low => across * down / 3,
        Amount::Medium => across * down / 10,
        Amount::High => 0,
    };
    for _ in 0..extra {
        let (r, c) = (rng.below(gh), rng.below(gw));
        open[r][c] |= (r + c) % 2 == 1;
    }
    // In the middle, with a wall all round.
    let (top, left) = (art.rows().saturating_sub(gh * h) / 2, WIDE.saturating_sub(gw * w) / 2);
    for r in top..art.rows() {
        for c in left..WIDE {
            let (r0, c0) = (r, c);
            let (r, c) = (r - top, c - left);
            let on = open.get(r / h).and_then(|l| l.get(c / w)).copied().unwrap_or(false);
            art.px[r0][c0] = on as u8;
        }
    }
    ((rng.coin(), false), false)
}

fn deco(art: &mut Art, rng: &mut Rng, s: &Recipe) -> Usual {
    let high = art.high();
    let kind = rng.below(3);
    let ring = match s.detail {
        Amount::Low => 20.0,
        Amount::Medium => 14.0,
        Amount::High => 9.0,
    };
    let order = [[1, 0, 2, 0], [2, 1, 0, 3], [1, 3, 0, 2]][rng.below(3)];
    match kind {
        0 => {
            // Fans, one row behind another like scales.
            let wide: f64 = match s.density {
                Amount::Low => 201.6,
                Amount::Medium => 100.8,
                Amount::High => 67.2,
            };
            let (rad, drop) = (wide / 2.0 * 1.02, wide * 0.36);
            art.each(|x, y| {
                let last = ((high + wide) / drop) as i32;
                // The lowest fan that reaches here is in front.
                (-1..=last).rev().find_map(|i| {
                    let base = high - (last - i) as f64 * drop + drop;
                    let shift = if i % 2 == 0 { 0.0 } else { wide / 2.0 };
                    let cx = ((x - shift) / wide).round() * wide + shift;
                    let r = (x - cx).hypot(y - base);
                    (y <= base && r <= rad).then(|| {
                        let k = ((rad - r) / ring).floor() as usize;
                        order[k % 4]
                    })
                })
            });
            ((false, false), false)
        }
        1 => {
            // A rising sun under stepped arches.
            let rays = match s.density {
                Amount::Low => 5.0,
                Amount::Medium => 7.0,
                Amount::High => 9.0,
            };
            let base = high * 0.86;
            art.each(|x, y| {
                let (dy, r) = (base - y, x.hypot(base - y));
                Some(if dy < 0.0 {
                    order[((y - base) / ring) as usize % 3]
                } else if r < 34.0 {
                    1
                } else if r < 42.0 {
                    0
                } else {
                    let a = x.atan2(dy) / std::f64::consts::PI + 0.5;
                    if ((a * rays).floor() as usize) % 2 == 0 {
                        1
                    } else if s.detail == Amount::High && r > 110.0 {
                        3
                    } else {
                        2
                    }
                })
            });
            ((true, false), true)
        }
        _ => {
            // Tall arches, one in another, mirrored top and bottom.
            art.each(|x, y| {
                let y = (y - high / 2.0).abs();
                let top = high / 2.0;
                let (step, x) = (ring, x.abs());
                let x = (x / 8.4).floor() * 8.4;
                let y = (y / 8.0).floor() * 8.0;
                let out = (x * 1.15).max(x * 0.5 + y * 100.0 / top * 0.66);
                Some(order[((out / step) as usize) % 4])
            });
            ((true, true), false)
        }
    }
}

fn shapes(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    // Tiles, each with a simple shape in it.
    let across = match s.density {
        Amount::Low => 2,
        Amount::Medium => 3,
        Amount::High => 4,
    };
    let size = 201.6 / across as f64;
    let down = (art.high() / size).ceil() as usize;
    let mut last = vec![0; across];
    for i in 0..down {
        let mut left = k;
        for (j, over) in last.iter_mut().enumerate() {
            // Not the color beside it or above it.
            let ground: Vec<usize> = (0..k).filter(|c| *c != left && *c != *over).collect();
            let ground = if ground.is_empty() { j % k } else { rng.pick(&ground) };
            let shape: Vec<usize> = (0..k).filter(|c| *c != ground).collect();
            let (shape, other) = (rng.pick(&shape), rng.pick(&shape));
            (left, *over) = (ground, ground);
            let (x0, y0) = (-100.8 + j as f64 * size, i as f64 * size);
            let (fx, fy) = (rng.coin(), rng.coin());
            let kind = rng.below(7);
            let fine = s.detail != Amount::Low && rng.below(3) > 0;
            art.each(|x, y| {
                let (u, v) = ((x - x0) / size, (y - y0) / size);
                if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                    return None;
                }
                let (u, v) = (if fx { 1.0 - u } else { u }, if fy { 1.0 - v } else { v });
                let r = u.hypot(v);
                let d = (u - 0.5).hypot(v - 0.5);
                Some(match kind {
                    0 if fine && r < 0.5 => other,
                    0 if r < 0.96 => shape,
                    1 if u + v < 1.0 => shape,
                    2 if fine && d < 0.2 => other,
                    2 if d < 0.44 => shape,
                    3 if (u - 0.5).hypot(v) < 0.5 => shape,
                    4 if v < 0.5 => shape,
                    5 if (v * 4.0).floor() as usize % 2 == 0 => shape,
                    _ => ground,
                })
            });
        }
    }
    ((false, false), false)
}

fn mandala(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let k = k.min(ROW_COLORS);
    let n = match s.density {
        Amount::Low => 6.0,
        Amount::Medium => 8.0,
        Amount::High => 12.0,
    };
    let rings = match s.detail {
        Amount::Low => 3,
        Amount::Medium => 4,
        Amount::High => 6,
    };
    let mid = art.high() / 2.0;
    let out: f64 = 98.0_f64.min(mid - 2.0);
    let each = out / rings as f64;
    let mut last = 0;
    let rows: Vec<(usize, usize, f64, f64)> = (0..rings)
        .map(|_| {
            // Petals of one color on a ring of another.
            let a = (last + rng.between(1, k - 1)) % k;
            let b = (a + rng.between(1, k - 1)) % k;
            last = a;
            (a, b, rng.pick(&[0.0, 0.5]), rng.pick(&[0.25, 0.4, 0.5]))
        })
        .collect();
    art.each(|x, y| {
        let (dy, r) = (y - mid, x.hypot(y - mid));
        let a = x.atan2(-dy) / std::f64::consts::TAU * n;
        // The edge goes in and out with the petals.
        let wave = |turn: f64| zig((a + turn) * 2.0) * 0.5 + 0.5;
        let ring = (0..rings).rev().find(|&i| {
            let (.., turn, _) = rows[i];
            r >= each * i as f64 + if i == 0 { -1.0 } else { each * 0.35 * wave(turn) }
        })?;
        let edge = out - each * 0.35 * wave(0.5);
        if r > edge {
            // The corners.
            let corner = (100.8 - x.abs()) + (mid - dy.abs());
            return (corner < 42.0).then_some(rows[0].0.max(1));
        }
        let (a, b, turn, thick) = rows[ring];
        let inner = r / each - ring as f64;
        Some(if ring > 0 && wave(turn) > thick && (0.4..0.95).contains(&inner) {
            b
        } else {
            a
        })
    });
    ((true, true), false)
}

// ---- Themes with pictures of things ----

fn things(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let list = s.theme.motifs();
    let chosen = s.motif.and_then(|m| list.iter().find(|x| x.0 == m));
    // The colors a motif can really have: anything past the end is made one
    // of the rest later.
    let pick = |rng: &mut Rng| *chosen.unwrap_or(&list[rng.below(list.len())]);
    let arrange = match s.arrange {
        Arrange::Auto if s.theme == Theme::Mountains => Arrange::One,
        Arrange::Auto if s.theme == Theme::Patriotic => rng.pick(&[Arrange::One, Arrange::Bands]),
        Arrange::Auto => rng.pick(&[Arrange::One, Arrange::One, Arrange::Bands, Arrange::Scattered]),
        a => a,
    };
    let (rows, high) = (art.rows(), art.high());
    match arrange {
        Arrange::Bands => {
            // Rows of motifs, with trimming above, between and below.
            let (m, colors) = pick(rng);
            let most = (WIDE / m.least()).max(1);
            let across = match s.density {
                Amount::Low => 1,
                Amount::Medium => most.min(2),
                Amount::High => most.min(3),
            };
            let full = 201.6 / across as f64 * if across == 1 { 0.66 } else { 0.84 };
            let least = (m.least() as f64 * 8.4).max(full * 0.8);
            let need = |wide: f64| (wide * m.tall() / 4.0).ceil() as usize + 3;
            let mut n = 1;
            while (n + 1) * need(least) + (n + 2) * 7 <= rows {
                n += 1;
            }
            // As big as fits with that many.
            let mut wide = full;
            while n * need(wide) + (n + 1) * 7 > rows && wide > 40.0 {
                wide -= 2.0;
            }
            let high = need(wide);
            let spare = rows - (n * high).min(rows);
            let other = if s.motif.is_none() { pick(rng) } else { (m, colors) };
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
                if i == n {
                    break;
                }
                // Every other row may show something else, if it fits.
                let (m, colors) = match other {
                    o if i % 2 == 1
                        && WIDE / o.0.least() >= across
                        && need(wide) >= (wide * o.0.tall() / 4.0) as usize =>
                    {
                        o
                    }
                    _ => (m, colors),
                };
                let turned = rng.coin();
                for j in 0..across {
                    let x = (j as f64 + 0.5 - across as f64 / 2.0) * 201.6 / across as f64;
                    let y = (r as f64 + high as f64 / 2.0) * 4.0;
                    art.stamp(m, colors, (x, y), wide, turned && j % 2 == 1);
                }
                r += high;
            }
            ((false, false), false)
        }
        Arrange::Scattered => {
            let (m0, m1) = (pick(rng), pick(rng));
            let least = m0.0.least().max(m1.0.least()) as f64 * 8.4;
            let across = match s.density {
                Amount::Low => 1.0,
                Amount::Medium => (201.6 / least).floor().min(2.0),
                Amount::High => (201.6 / least).floor().min(3.0),
            }
            .max(1.0);
            let step = 201.6 / across;
            let tall = m0.0.tall().max(m1.0.tall());
            let wide = (step * 0.84)
                .min(if across < 2.0 { 125.0 } else { 90.0 })
                .min((high - 12.0) / tall);
            let tall = wide * tall;
            let gap = tall + 10.0;
            let n = ((high - 6.0) / gap).floor().max(1.0) as usize;
            let gap = high / n as f64;
            for i in 0..n {
                // Every other row is moved half a place along, and the ones
                // that would be cut off are left out.
                let odd = i % 2 == 1;
                let (m, colors) = if odd { m1 } else { m0 };
                let count = if odd && across > 1.0 {
                    across as usize - 1
                } else {
                    across as usize
                };
                for j in 0..count {
                    let x = (j as f64 + 0.5 - count as f64 / 2.0) * step;
                    let room = ((201.6 - step * count as f64) / 2.0 + step * 0.06).min(step * 0.12);
                    let x = x + if across > 1.0 && !odd {
                        0.0
                    } else {
                        rng.real(-room, room)
                    };
                    art.stamp(m, colors, (x, (i as f64 + 0.5) * gap), wide, rng.coin());
                }
                if odd && across > 1.0 && s.detail != Amount::Low {
                    for x in [-100.8, 100.8] {
                        dot(art, 1 + rng.below(k - 1), (x * 0.84, (i as f64 + 0.5) * gap));
                    }
                }
            }
            ((false, false), false)
        }
        _ => {
            let mut what = pick(rng);
            if s.theme == Theme::Butterflies && s.motif.is_none() {
                what = list[0];
            }
            let even = scene(art, rng, s, what, k);
            ((even, false), false)
        }
    }
}

/// A small round dot, always the same few cells.
fn dot(art: &mut Art, color: usize, (x, y): (f64, f64)) {
    let c = ((x / CELL.0 + WIDE as f64 / 2.0).floor() as usize).clamp(1, WIDE - 2);
    let r = (y / CELL.1) as usize;
    for (i, half) in [0, 1, 1, 0].into_iter().enumerate() {
        if let Some(row) = art.px.get_mut((r + i).saturating_sub(2)) {
            row[c - half..=c + half].fill(color as u8);
        }
    }
}

/// A few rows of trimming in two colors, no more than `most`. Gives the row
/// after it.
fn trim(art: &mut Art, rng: &mut Rng, s: &Recipe, r: usize, most: usize, (a, b): (usize, usize)) -> usize {
    let kind = match s.detail {
        Amount::Low => 0,
        Amount::Medium => rng.below(3),
        Amount::High => rng.between(1, 4),
    };
    let kind = match most {
        0..8 => 0,
        8 | 9 if kind == 4 => 2,
        _ => kind,
    };
    // How far a cord is from the edge of its six.
    let in_six = |c: usize| (c % 6).min(5 - c % 6);
    let high = [6, 8, 8, 8, 10][kind];
    for i in 0..high.min(art.rows().saturating_sub(r)) {
        for c in 0..WIDE {
            let first = match kind {
                // Stripes, a zigzag, checks, teeth, and diamonds between lines.
                0 => i / 2 != 1,
                1 => (in_six(c) * 2..in_six(c) * 2 + 4).contains(&i),
                2 => (i / 4 + c / 2) % 2 == 0,
                3 => i < 2 || i < 2 + (in_six(c) + 1) * 2,
                _ => {
                    let y = (i as i32 - 5).unsigned_abs() as usize;
                    i < 2 || i >= 9 || in_six(c) * 2 > y && y < 4 && in_six(c) > 0
                }
            };
            art.px[r + i][c] = if first { a } else { b } as u8;
        }
    }
    (r + high).min(art.rows())
}

/// What's round a big picture. The colors are numbers in the theme's palette.
struct Backdrop {
    /// At the bottom, and whether it's water.
    ground: Option<(usize, bool)>,
    /// The line of foam on water.
    foam: usize,
    /// One thing in the sky.
    sky: Option<(Motif, usize)>,
    /// The dots where there's room: any color if there's none here.
    specks: Option<usize>,
    /// Gulls take the place of the dots.
    gulls: Option<usize>,
}

fn backdrop(theme: Theme, m: Motif, k: usize) -> Backdrop {
    let b = Backdrop {
        ground: None,
        foam: 1,
        sky: None,
        specks: None,
        gulls: None,
    };
    let land = |c: usize, on: bool| on.then_some((c, false));
    match theme {
        Theme::Spring | Theme::Garden => Backdrop {
            ground: land(2, m != M::Butterfly),
            ..b
        },
        Theme::Summer => Backdrop {
            ground: Some(if m == M::Palm { (3, false) } else { (2, true) }),
            foam: 0,
            sky: (m != M::Sun).then_some((M::Sun, 1)),
            ..b
        },
        Theme::Autumn => Backdrop {
            ground: land(2, m != M::MapleLeaf),
            ..b
        },
        Theme::Winter => Backdrop {
            ground: land(1, true),
            specks: Some(1),
            ..b
        },
        Theme::Christmas => Backdrop {
            ground: land(2, matches!(m, M::Pine | M::CandyCane)),
            sky: (m == M::Pine).then_some((M::Star, 3)),
            specks: Some(3),
            ..b
        },
        Theme::Halloween => Backdrop {
            ground: land(2, matches!(m, M::Pumpkin | M::Ghost)),
            sky: (m != M::Moon && m != M::Bat).then_some((M::Moon, if k > 4 { 5 } else { 3 })),
            specks: Some(3),
            ..b
        },
        Theme::Easter => Backdrop {
            ground: land(1, matches!(m, M::Rabbit | M::Chick | M::Egg)),
            ..b
        },
        Theme::Thanksgiving => Backdrop {
            ground: land(3, !matches!(m, M::MapleLeaf | M::Turkey)),
            ..b
        },
        Theme::Woodland => Backdrop {
            ground: land(2, matches!(m, M::Pine | M::Owl)),
            ..b
        },
        Theme::Ocean => Backdrop {
            ground: (m == M::Boat).then_some((1, true)),
            ..b
        },
        Theme::Desert => Backdrop {
            ground: land(2, true),
            sky: (m != M::Sun).then_some((M::Sun, 3)),
            ..b
        },
        Theme::Nautical => Backdrop {
            ground: match m {
                M::Lighthouse => Some((1, false)),
                M::Boat | M::Gull => Some((1, true)),
                _ => None,
            },
            foam: 3,
            gulls: (m != M::Anchor).then_some(3),
            specks: Some(3),
            ..b
        },
        Theme::SeaLife => Backdrop {
            ground: land(3, m == M::Shell),
            specks: Some(2),
            ..b
        },
        _ => b,
    }
}

/// A gull a long way off, where there's room for one in the sky.
fn gull(art: &mut Art, rng: &mut Rng, color: usize, low: f64) {
    const GULL: [&str; 3] = ["##...##", ".##.##.", "..###.."];
    let rows = ((low / CELL.1) as usize).clamp(8, art.rows().saturating_sub(3).max(8));
    for _ in 0..30 {
        let (r, c) = (rng.between(2, rows - 4), rng.between(1, WIDE - 8));
        let sky = art.px[0][0];
        let clear = (r - 2..r + 5).all(|r| (c - 1..c + 8).all(|c| art.px.get(r).is_none_or(|l| l[c] == sky)));
        if clear && r + 3 <= art.rows() {
            for (i, l) in GULL.iter().enumerate() {
                for (j, _) in l.bytes().enumerate().filter(|b| b.1 == b'#') {
                    art.px[r + i][c + j] = color as u8;
                }
            }
            return;
        }
    }
}

/// The sea with the sun going down in it, and something on the sand. Things
/// that lie on the sand are seen from above, with the water's edge over them.
fn shore(art: &mut Art, rng: &mut Rng, s: &Recipe, (m, colors): (Motif, [usize; 4]), k: usize) -> bool {
    let high = art.high();
    let few = s.density as usize;
    // Without a color for it, the land is dark.
    let sand = if k > 4 { 4 } else { 2 };
    let wave = |rng: &mut Rng, y0: f64, size: f64| {
        let at = rng.real(0.0, 2.0);
        move |x: f64| y0 - size * (std::f64::consts::PI * (x / 33.6 + at)).sin()
    };
    if matches!(m, M::Starfish | M::Shell) {
        let edge = high * rng.real(0.24, 0.3);
        let f = wave(rng, edge, 5.0);
        if k > 4 {
            art.fill(4, |_, _| true);
        }
        art.fill(1, |x, y| y < f(x));
        if s.detail != Amount::Low {
            art.fill(if k > 5 { 5 } else { 0 }, |x, y| y < f(x) && y > f(x) - 8.0);
        }
        let room = high - edge - 8.0;
        let wide = 150.0_f64.min(room * 0.9 / m.tall());
        art.stamp(m, colors, (0.0, high - room * 0.5), wide, false);
        return false;
    }
    let (sea, land) = (high * rng.real(0.54, 0.6), high * rng.real(0.8, 0.86));
    if s.detail != Amount::Low && k > 5 {
        // Bands in the sky, wider toward the sea.
        for (a, b) in [(0.3, 0.4), (0.62, 0.8)] {
            art.fill(5, |_, y| y > sea * a && y < sea * b);
        }
    }
    let side = rng.pick(&[-1.0, 1.0]);
    let sun = side * if m == M::Gull { rng.real(0.0, 50.0) } else { 50.0 };
    let r = rng.real(30.0, 38.0);
    // An umbrella has the sun's color, and is nearly as round.
    let shines = m != M::Umbrella;
    if shines {
        art.fill(3, |x, y| (x - sun).hypot(y - sea + 8.0) <= r);
    }
    art.fill(1, |_, y| y > sea);
    // The sun on the water, or a little foam.
    for (i, half) in [26.0, 17.0, 9.0].into_iter().enumerate().take(1 + s.detail as usize) {
        let y0 = sea + 8.0 + 12.0 * i as f64;
        let c = if shines { 3 } else { 0 };
        art.fill(c, |x, y| (x - sun).abs() < half && y > y0 && y < y0 + 4.0);
    }
    let f = wave(rng, land, 4.0);
    art.fill(sand, |x, y| y > f(x));
    if m == M::Gull {
        let wide = rng.real(110.0, 140.0);
        art.stamp(m, colors, (-side * 20.0, sea * 0.42), wide, false);
    } else {
        let most = if shines { 150.0 } else { 132.0_f64 };
        let wide = most.min((land + 8.0) * 0.95 / m.tall());
        art.stamp(
            m,
            colors,
            (-side * 24.0, land + 10.0 - wide * m.tall() / 2.0),
            wide,
            side > 0.0,
        );
    }
    for _ in 0..few {
        gull(art, rng, 2, sea * 0.6);
    }
    false
}

/// One wave behind another, with foam along the top and the sun over them.
fn waves(art: &mut Art, rng: &mut Rng, s: &Recipe, k: usize) -> Usual {
    let high = art.high();
    let n = 4 + s.density as usize;
    let top = high * rng.real(0.26, 0.34);
    let sun = if k > 5 { 5 } else { 3.min(k - 1) };
    if s.detail != Amount::Low {
        let (x, r) = (rng.pick(&[-45.0, 0.0, 45.0]), rng.real(26.0, 36.0));
        art.fill(sun, |a, b| (a - x).hypot(b - top + 14.0) <= r);
    }
    let kind = rng.below(3);
    let long: f64 = rng.pick(&[50.4, 67.2, 100.8]);
    // Not so high that one wave hides the next.
    let size = (long * 0.16).min((high - top) / n as f64 * 0.34);
    let foam = if k > 4 { 4 } else { 3 };
    for i in 0..n {
        let y0 = top + (high - top) * i as f64 / n as f64;
        // Each is half a wave along from the one behind it.
        let at = i as f64 * 0.5;
        let f = move |x: f64| {
            let u = (x / long + at).rem_euclid(1.0);
            y0 - size
                * match kind {
                    // Round swells, points, and crests that lean over.
                    0 => 1.0 - (u * TAU).cos(),
                    1 => 2.0 * (1.0 - (u * TAU / 2.0).sin()),
                    _ => {
                        2.0 * if u < 0.75 {
                            (u / 0.75).powf(1.8)
                        } else {
                            1.0 - (u - 0.75) / 0.25
                        }
                    }
                }
        };
        let c = if k > 3 { [1, 2][i % 2] } else { 1 };
        let foam = if k > 2 { foam.min(k - 1) } else { 0 };
        art.fill(foam, |x, y| y > f(x));
        let thick = if s.detail == Amount::High { 6.0 } else { 8.0 };
        art.fill(c, |x, y| y > f(x) + thick);
        if k > 4 && s.detail == Amount::High {
            art.fill(3, |x, y| y > f(x) + 18.0 && y < f(x) + 24.0);
        }
    }
    ((false, false), false)
}

/// Things that don't stand on the ground.
fn floats(m: Motif) -> bool {
    matches!(
        m,
        M::Star
            | M::Snowflake
            | M::Heart
            | M::Butterfly
            | M::Bat
            | M::Sun
            | M::Moon
            | M::Fish
            | M::Daisy
            | M::Ornament
            | M::Wreath
            | M::MapleLeaf
            | M::Turtle
            | M::Firework
            | M::Turkey
            | M::Anchor
            | M::Starfish
            | M::AngelFish
            | M::Gull
    )
}

/// Things with a left and a right.
fn lopsided(m: Motif) -> bool {
    matches!(
        m,
        M::Moon | M::Fish | M::Bird | M::Rose | M::CandyCane | M::Palm | M::Boat | M::Pumpkin | M::AngelFish
    )
}

/// One big picture. Whether it's the same on both sides.
fn scene(art: &mut Art, rng: &mut Rng, s: &Recipe, (m, colors): (Motif, [usize; 4]), k: usize) -> bool {
    let high = art.high();
    let few = match s.density {
        Amount::Low => 0,
        Amount::Medium => 1,
        Amount::High => 2,
    };
    // Hills: some waves added up, or straight-sided peaks.
    let hills = |rng: &mut Rng, top: f64, size: f64, peaks: bool| {
        let v: Vec<(f64, f64, f64)> = (0..3)
            .map(|i| {
                (
                    rng.real(60.0, 130.0) / (1 + i) as f64,
                    rng.real(0.0, 2.0),
                    size / (1 + i) as f64,
                )
            })
            .collect();
        move |x: f64| {
            let up: f64 = v
                .iter()
                .map(|&(w, at, s)| {
                    let p = x / w + at;
                    s * if peaks {
                        zig(p)
                    } else {
                        (p * std::f64::consts::PI).sin()
                    }
                })
                .sum();
            top - up
        }
    };
    match s.theme {
        Theme::Beach => shore(art, rng, s, (m, colors), k),
        Theme::Mountains => {
            // Bands of sky, a sun, and one ridge before another.
            let sky = rng.between(1, 2);
            for i in 0..sky {
                let y0 = high * (0.16 + 0.17 * i as f64);
                let c = [1, 4][i];
                art.fill(c, |_, y| {
                    y > y0 && y < y0 + if s.detail == Amount::Low { 12.0 } else { 20.0 }
                });
            }
            let (x, r) = (rng.real(-55.0, 55.0), rng.real(24.0, 36.0));
            let y = high * rng.real(0.24, 0.36);
            art.fill(if k > 5 { 5 } else { 1 }, |a, b| (a - x).hypot(b - y) <= r);
            let n = 2 + few;
            for i in 0..n {
                let f = hills(rng, high * (0.52 + 0.4 * i as f64 / n as f64), 20.0, true);
                // The nearest is the darkest.
                let c = [[2, 3, 2, 3], [1, 2, 3, 3], [1, 2, 4, 3]][n - 2][i];
                art.fill(c, |x, y| y > f(x));
                if s.detail == Amount::High && i == 0 {
                    let snow = if k > 5 { 5 } else { 0 };
                    art.fill(snow, |x, y| y > f(x) && y < f(x) + 8.0 && y < high * 0.44);
                }
            }
            if m == Motif::Pine && s.motif.is_some() {
                let w = 75.0;
                art.stamp(m, colors, (rng.real(-50.0, 50.0), high - w * 0.62), w, false);
            }
            false
        }
        Theme::Patriotic if s.motif.is_none() => {
            // Stripes, with a field of stars.
            let each = match s.detail {
                Amount::Low => 5,
                Amount::Medium => 4,
                Amount::High => 3,
            };
            let rows = art.rows();
            let big = rng.below(3);
            for r in 0..rows {
                art.px[r] = vec![if (r / each) % 2 == 0 { 1 } else { 0 }; WIDE];
            }
            let ground = if s.paint[0] == NAVY { 0 } else { 2 };
            let white = if ground == 0 { 1 } else { 0 };
            if ground == 0 {
                for r in 0..rows {
                    art.px[r] = vec![if (r / each) % 2 == 0 { 2 } else { 1 }; WIDE];
                }
            }
            let star = [white; 4];
            match big {
                0 => {
                    // One star on a wide band.
                    let (a, b) = (high * 0.2, high * 0.8);
                    art.fill(ground, |_, y| y > a && y < b);
                    art.stamp(
                        Motif::Star,
                        star,
                        (0.0, high / 2.0 + 4.0),
                        high.min(200.0) * 0.56,
                        false,
                    );
                }
                1 => {
                    let cut = (high * 0.52 / 4.0 / each as f64).round() * each as f64 * 4.0;
                    art.fill(ground, |_, y| y < cut);
                    for x in [-50.4, 50.4] {
                        art.stamp(Motif::Star, star, (x, cut / 2.0 + 3.0), 84.0_f64.min(cut * 0.86), false);
                    }
                }
                _ => {
                    // A star in a diamond.
                    let h = high / 2.0;
                    art.fill(ground, |x, y| x.abs() / 100.0 + (y - h).abs() / (h * 0.92) <= 1.0);
                    art.stamp(Motif::Star, star, (0.0, h + 3.0), 92.0, false);
                }
            }
            true
        }
        _ => {
            // Ground or water at the bottom, something in the sky, and the
            // motif in the middle.
            let b = backdrop(s.theme, m, k);
            let ground = b.ground;
            let clash = ground.is_some_and(|g| g.0 == colors[0]);
            let ground = ground.filter(|_| !clash);
            let low = if ground.is_some() {
                rng.real(0.76, 0.84) * high
            } else {
                high
            };
            if let Some((c, waves)) = ground {
                if waves {
                    let n = if s.detail == Amount::Low { 1 } else { 3 };
                    for i in 0..n {
                        let y0 = low + (high - low) * i as f64 / n as f64;
                        let (c, at) = ([c, b.foam, c][i], rng.real(0.0, 2.0));
                        art.fill(c, |x, y| y > y0 - 4.5 * (std::f64::consts::PI * (x / 33.6 + at)).sin());
                    }
                } else {
                    let f = hills(rng, low, 5.0, false);
                    art.fill(c, |x, y| y > f(x));
                }
            }
            let tall = m.tall();
            let most = 168.0_f64.min((low - 8.0) * 0.94 / tall);
            let wide = most * rng.real(0.86, 1.0);
            let (on_ground, floats) = if floats(m) {
                (false, true)
            } else {
                (ground.is_some(), ground.is_none())
            };
            let sink = if on_ground { 13.0 } else { 0.0 };
            let y = if floats {
                low / 2.0
            } else {
                low + sink - wide * tall / 2.0
            };
            // Small things behind it, in the sky or round about.
            let small = b.sky;
            let side = rng.pick(&[-1.0, 1.0]);
            let big = match small {
                Some((M::Star, c)) => {
                    // On top of the tree.
                    let wide = wide * 0.92;
                    let y = low + sink - wide * tall / 2.0;
                    art.stamp(m, colors, (0.0, y), wide, false);
                    let top = (y - wide * tall / 2.0 + 4.0).max(18.0);
                    art.stamp(M::Star, [c; 4], (0.0, top), 46.0, false);
                    None
                }
                Some((n, c)) => {
                    let w = if n == M::Moon { 52.0 } else { 62.0 };
                    art.stamp(n, [c; 4], (side * 66.0, 34.0), w, side > 0.0);
                    // Smaller, and off to the other side.
                    let wide = wide.min(128.0);
                    Some((-side * 24.0, wide))
                }
                None => Some((0.0, wide)),
            };
            if let Some((x, wide)) = big {
                let y = if floats { y } else { low + sink - wide * tall / 2.0 };
                art.stamp(m, colors, (x, y), wide, rng.coin());
            }
            // And specks where there's room: snow, stars, lights or dots.
            let even = big.is_none() || small.is_none();
            if let Some(c) = b.gulls {
                for _ in 0..few {
                    gull(art, rng, c, low * 0.5);
                }
            } else if few > 0 {
                let speck = b.specks.unwrap_or_else(|| rng.between(1, k.min(4) - 1));
                for _ in 0..few * 14 {
                    let half = if even { -24.0 } else { 92.0 };
                    let p = (rng.real(-92.0, half), rng.real(10.0, low - 12.0));
                    let clear = (0..art.rows()).all(|r| {
                        (0..WIDE).all(|c| {
                            let (x, y) = Art::at(r, c);
                            art.px[r][c] == 0 || (x - p.0).abs() > 24.0 || (y - p.1).abs() > 18.0
                        })
                    });
                    if clear {
                        dot(art, speck, p);
                    }
                }
            }
            even && !lopsided(m)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{loom, machine::Machine};

    const MARKS: &[u32] = &[
        1865728367, 2599851376, 1184784351, 1678706055, 3723453948, 316398295, 3516493671, 591611517, 3979146791,
        1857144135, 1115332370, 2218982906, 2197094770, 3095926105, 3555493068, 1303775819, 4123969863, 3453936903,
        3123502215, 2618621992, 545032041, 3458993671, 4226485255, 693694960, 520236167, 2399120790, 303871592,
        2933130096, 1257054046, 351107052,
    ];

    /// Some pictures or none, and everything else by chance.
    fn any_build(rng: &mut Rng) -> Build {
        let mut items: Vec<Item> = vec![];
        for _ in 0..rng.below(7) {
            let motif = rng.pick(&Motif::ALL);
            if items.iter().all(|i| i.motif != motif) {
                items.push(Item {
                    motif,
                    often: rng.pick(Amount::ALL),
                    color: rng.pick(&[None, None, Some(1), Some(3), Some(5)]),
                });
            }
        }
        Build {
            items,
            ground: rng.pick(Ground::ALL),
            extra: rng.pick(Extra::ALL),
            size: rng.pick(Size::ALL),
            edging: rng.pick(Edging::ALL),
        }
    }

    /// Every theme with all sorts of choices.
    fn all(seeds: u32) -> Vec<Recipe> {
        let mut v = vec![];
        for &theme in Theme::ALL {
            for seed in 0..seeds {
                let mut rng = Rng(seed as u64 * 77 + theme as u64);
                let paint = rng.pick(theme.palettes()).to_vec();
                let motif = theme.motifs().get(rng.below(6)).map(|m| m.0);
                let build = (theme == Theme::Own).then(|| any_build(&mut rng));
                v.push(Recipe {
                    paint,
                    motif,
                    colors: rng.between(2, 6),
                    rows: rng.pick(&[20, 37, 50, 55, 120]),
                    arrange: rng.pick(Arrange::ALL),
                    symmetry: rng.pick(Symmetry::ALL),
                    density: rng.pick(Amount::ALL),
                    detail: rng.pick(Amount::ALL),
                    border: rng.pick(Border::ALL),
                    build,
                    ..Recipe::new(theme, seed)
                });
            }
        }
        v
    }

    #[test]
    fn pictures_can_be_woven() {
        for s in all(60) {
            let (g, paint) = s.picture();
            let what = s.to_text();
            assert_eq!(g.len(), s.rows, "{what}");
            assert!(g.iter().all(|r| r.len() == WIDE), "{what}");
            assert!((1..=s.colors).contains(&paint.len()), "{what}");
            assert!(g.iter().flatten().all(|&c| (c as usize) < paint.len()), "{what}");
            for row in &g {
                let mut c = row.clone();
                c.sort_unstable();
                c.dedup();
                assert!(c.len() <= ROW_COLORS, "{what}");
            }
            // The same again, from its own words.
            let again = Recipe::from_text(&what).unwrap();
            assert_eq!(again, s);
            assert_eq!(again.picture(), (g, paint));
        }
    }

    /// A theme and a number go on giving the same pattern, whatever is added.
    /// If this fails, patterns that people made from a number have changed.
    #[cfg(target_os = "linux")]
    #[test]
    fn numbers_keep_their_patterns() {
        let mark = |t: Theme| {
            (1..=6).fold(7u32, |h, seed| {
                let (g, _) = Recipe::new(t, seed).picture();
                g.iter()
                    .flatten()
                    .fold(h, |h, &c| h.wrapping_mul(31).wrapping_add(c as u32))
            })
        };
        let marks: Vec<u32> = Theme::ALL.iter().map(|&t| mark(t)).collect();
        assert_eq!(marks, MARKS);
    }

    #[test]
    fn themes_are_all_shown() {
        for t in Theme::ALL {
            // The one to build has a place of its own.
            let n = if *t == Theme::Own { 0 } else { 1 };
            assert_eq!(GROUPS.iter().filter(|g| g.1.contains(t)).count(), n, "{}", t.label());
        }
    }

    #[test]
    fn motifs_are_all_listed() {
        for (k, m) in Motif::ALL.iter().enumerate() {
            assert_eq!(*m as usize, k);
            assert!(icon(*m, 24).iter().any(|c| c[3] > 0));
        }
    }

    /// Any of the things can be seen, on any background.
    #[test]
    fn built_ones_show_their_things() {
        for m in Motif::ALL {
            for &ground in Ground::ALL {
                let r = |items| Recipe {
                    arrange: Arrange::One,
                    colors: 6,
                    build: Some(Build {
                        items,
                        ground,
                        extra: Extra::None,
                        ..Build::default()
                    }),
                    ..Recipe::new(Theme::Own, 5)
                };
                let count = |r: Recipe| {
                    let (g, p) = r.picture();
                    let v: Vec<Rgb> = g.iter().flatten().map(|&c| p[c as usize]).collect();
                    v
                };
                let (with, without) = (count(r(vec![Item::new(m)])), count(r(vec![])));
                let n = with.iter().zip(&without).filter(|(a, b)| a != b).count();
                assert!(n > 60, "{} on {}: {n}", m.label(), ground.label());
            }
        }
    }

    #[test]
    fn bad_builds_are_refused() {
        let good = Recipe::new(Theme::Own, 1).to_text();
        assert!(Recipe::from_text(&good).is_some());
        let line = good.rsplit_once(' ').unwrap().0;
        for end in [
            "",
            " x",
            " pine-tree:1:0/0/0/0",
            " moose:1:0/0/0/0/0",
            " pine-tree:9:0/0/0/0/0",
            " /0/0/99/0",
        ] {
            assert_eq!(Recipe::from_text(&format!("{line}{end}")), None, "{end}");
        }
        let beach = Recipe::new(Theme::Beach, 1);
        assert_eq!(
            Recipe::from_text(&format!("{} pine-tree:1:0/0/0/1/0", beach.to_text())),
            None
        );
        // Any theme can be built on, and keeps its colors.
        for t in Theme::ALL {
            let r = Recipe::new(*t, 3);
            let b = r.to_build();
            assert!(b.paint == r.paint && Recipe::from_text(&b.to_text()) == Some(b.clone()));
        }
    }

    #[test]
    fn few_come_out_plain() {
        // One color alone isn't a pattern.
        let plain = |s: &&Recipe| s.picture().1.len() < 2;
        let all = all(60);
        let n = all.iter().filter(plain).count();
        assert!(n * 100 < all.len(), "{n} of {}", all.len());
    }

    #[test]
    fn the_collections_fit_the_loom() {
        let mut seen = vec![];
        for d in collections().into_iter().flat_map(|g| g.1) {
            let p = loom::plan(&d, &Machine::default(), false).unwrap_or_else(|e| panic!("{}: {e}", d.name));
            assert!(p.changes().count() <= 4, "{}: {}", d.name, p.changes().count());
            let back = Design::from_text(&d.to_text()).unwrap();
            assert!(back == (d.clone(), 0), "{}", d.name);
            assert!(!seen.contains(&d.name));
            seen.push(d.name);
        }
        assert!(seen.len() >= 40);
    }

    #[test]
    fn they_can_be_built() {
        for d in collections().into_iter().flat_map(|g| g.1) {
            let m = d.build();
            assert!(m.skipped.is_empty(), "{}", d.name);
            // No yarn end sticks out at the side.
            assert!(m.width() < 24.0 * CELL.0 + 12.0, "{}: {}", d.name, m.width());
            let r = d.report(&m, true);
            let pdf = crate::pdf::design_sheet(&crate::pdf::Sheet {
                design: &d,
                model: &m,
                report: &r,
                inches: true,
                jpeg: &[0xFF, 0xD8, 0xFF, 0xD9],
                pixels: (400, 600),
                version: "test",
            });
            let pages = String::from_utf8_lossy(&pdf).matches("/Type /Page ").count();
            assert!(pages <= 2, "{}: {pages} pages", d.name);
            let demo = d.demo(0).unwrap();
            assert!(demo.sections[0].grid.len() == 12 && demo.sections[0].grid[0].len() == demo.cords.len());
            assert!(demo.build().skipped.is_empty());
        }
    }

    #[test]
    fn symmetry_is_kept() {
        for s in all(20) {
            let s = Recipe {
                symmetry: Symmetry::Both,
                border: Border::None,
                rows: 50,
                ..s
            };
            let (g, _) = s.picture();
            // A few cells may differ, where small patches were tidied away.
            let off = (0..50).flat_map(|r| (0..WIDE).map(move |c| (r, c)));
            let off = off.filter(|&(r, c)| g[r][c] != g[49 - r][WIDE - 1 - c]).count();
            assert!(off < 60, "{}: {off}", s.to_text());
        }
    }
}
