//! A design: the cords, and a list of sections worked from the top down.

use crate::friendship::{self, Preset};
use crate::loom::{self, Loom};
use crate::mat::{self, Mat};
use crate::render::Rgba;
use std::sync::Arc;

/// Most sections in one design.
pub const MAX_SECTIONS: usize = 60;

/// Most cords in one piece.
pub const MAX_CORDS: usize = 48;

/// Cords stay in this many of one section's repeats at most.
pub const MAX_COUNT: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    FlatBraid,
    RoundBraid,
    Weave,
    Twill,
    Basket,
    Herringbone,
    Diamond,
    Yarn,
    Soumak,
    Fringe,
    Mat,
    TurksHead,
    Square,
    Spiral,
    AltSquare,
    LarksHead,
    HitchBar,
    Friendship,
    Hanger,
    NetBag,
    BasketBase,
    BasketWeave,
    BasketTwine,
    BasketBorder,
    RopeBowl,
    Beads,
    Wrap,
    Overhand,
    Button,
    Sliding,
    Loose,
}

impl Kind {
    pub const ALL: [Kind; 31] = [
        Kind::FlatBraid,
        Kind::RoundBraid,
        Kind::Weave,
        Kind::Twill,
        Kind::Basket,
        Kind::Herringbone,
        Kind::Diamond,
        Kind::Yarn,
        Kind::Soumak,
        Kind::Fringe,
        Kind::Mat,
        Kind::TurksHead,
        Kind::Square,
        Kind::Spiral,
        Kind::AltSquare,
        Kind::LarksHead,
        Kind::HitchBar,
        Kind::Friendship,
        Kind::Hanger,
        Kind::NetBag,
        Kind::BasketBase,
        Kind::BasketWeave,
        Kind::BasketTwine,
        Kind::BasketBorder,
        Kind::RopeBowl,
        Kind::Beads,
        Kind::Wrap,
        Kind::Overhand,
        Kind::Button,
        Kind::Sliding,
        Kind::Loose,
    ];
    /// The heading it is listed under.
    pub fn family(self) -> &'static str {
        match self {
            Kind::FlatBraid | Kind::RoundBraid => "Weaving and braids",
            k if k.woven() => "Weaving and braids",
            Kind::Mat | Kind::TurksHead => "Celtic mats",
            Kind::Square | Kind::Spiral | Kind::AltSquare | Kind::LarksHead | Kind::HitchBar => "Macramé knots",
            Kind::Friendship => "Friendship bracelets",
            Kind::Yarn | Kind::Soumak | Kind::Fringe => "Wall hanging weaves",
            Kind::Hanger | Kind::NetBag => "Plant hangers and net bags",
            k if k.basket() || k == Kind::RopeBowl => "Baskets",
            _ => "Beads and finishing",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::FlatBraid => "Flat braid",
            Kind::RoundBraid => "Round braid",
            Kind::Weave => "Flat weave",
            Kind::Twill => "Twill weave",
            Kind::Basket => "Basket weave",
            Kind::Herringbone => "Herringbone weave",
            Kind::Diamond => "Diamond weave",
            Kind::Yarn => "Woven yarn",
            Kind::Soumak => "Soumak braid",
            Kind::Fringe => "Knotted fringe",
            Kind::NetBag => "Net bag",
            Kind::BasketBase => "Basket base",
            Kind::BasketWeave => "Woven sides",
            Kind::BasketTwine => "Twined sides",
            Kind::BasketBorder => "Folded border",
            Kind::RopeBowl => "Coiled basket",
            Kind::Mat => "Celtic mat",
            Kind::TurksHead => "Turk's head",
            Kind::Square => "Square knots",
            Kind::Spiral => "Half-knot spiral",
            Kind::AltSquare => "Alternating square knots",
            Kind::LarksHead => "Lark's head chain",
            Kind::HitchBar => "Half-hitch bars",
            Kind::Friendship => "Friendship pattern",
            Kind::Hanger => "Pot hanger",
            Kind::Beads => "Beads",
            Kind::Wrap => "Wrapped bundle",
            Kind::Overhand => "Overhand knot",
            Kind::Button => "Button",
            Kind::Sliding => "Sliding knot closure",
            Kind::Loose => "Loose cords",
        }
    }
    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::FlatBraid => "flat-braid",
            Kind::RoundBraid => "round-braid",
            Kind::Weave => "weave",
            Kind::Twill => "twill",
            Kind::Basket => "basket",
            Kind::Herringbone => "herringbone",
            Kind::Diamond => "diamond",
            Kind::Yarn => "yarn",
            Kind::Soumak => "soumak",
            Kind::Fringe => "fringe",
            Kind::NetBag => "net-bag",
            Kind::BasketBase => "basket-base",
            Kind::BasketWeave => "basket-weave",
            Kind::BasketTwine => "basket-twine",
            Kind::BasketBorder => "basket-border",
            Kind::RopeBowl => "rope-bowl",
            Kind::Mat => "mat",
            Kind::TurksHead => "turks-head",
            Kind::Square => "square",
            Kind::Spiral => "spiral",
            Kind::AltSquare => "alternating-square",
            Kind::LarksHead => "larks-head",
            Kind::HitchBar => "hitch-bar",
            Kind::Friendship => "friendship",
            Kind::Hanger => "hanger",
            Kind::Beads => "beads",
            Kind::Wrap => "wrap",
            Kind::Overhand => "overhand",
            Kind::Button => "button",
            Kind::Sliding => "sliding",
            Kind::Loose => "loose",
        }
    }
    /// What one of its count is.
    pub fn unit(self) -> &'static str {
        match self {
            Kind::FlatBraid | Kind::RoundBraid => "crossings",
            Kind::Weave | Kind::Twill | Kind::Basket | Kind::Herringbone | Kind::Diamond => "rows",
            Kind::Square => "knots",
            Kind::Spiral => "half knots",
            Kind::AltSquare | Kind::Yarn | Kind::Soumak | Kind::Fringe => "rows",
            Kind::NetBag => "rows in the net",
            Kind::BasketWeave | Kind::BasketTwine => "rows",
            Kind::BasketBase | Kind::BasketBorder | Kind::RopeBowl => "",
            Kind::LarksHead => "knots",
            Kind::HitchBar => "bars",
            Kind::Friendship => "repeats",
            Kind::Hanger => "knots on each arm",
            Kind::Beads => "beads",
            Kind::Wrap => "turns",
            Kind::Sliding | Kind::Overhand => "knots",
            Kind::Loose | Kind::Button | Kind::Mat | Kind::TurksHead => "",
        }
    }
    /// A count of them, in words: "1 knot", "3 knots".
    pub fn counted(self, n: u32) -> String {
        let u = self.unit();
        if n == 1 {
            // The first word is the one that is counted.
            let (a, b) = u
                .split_once(' ')
                .map_or((u, String::new()), |(a, b)| (a, format!(" {b}")));
            return format!("1 {}{b}", a.strip_suffix('s').unwrap_or(a));
        }
        format!("{n} {u}")
    }
    /// The fewest cords one knot or braid of this kind can use.
    pub fn min_group(self) -> usize {
        match self {
            Kind::RoundBraid | Kind::AltSquare | Kind::Friendship => 4,
            Kind::Weave | Kind::FlatBraid | Kind::Square | Kind::Spiral => 3,
            Kind::Hanger => 12,
            Kind::NetBag => 16,
            k if k.basket() => 16,
            Kind::Yarn | Kind::Soumak | Kind::Fringe => 4,
            Kind::Herringbone | Kind::Diamond => 8,
            Kind::Twill | Kind::Basket => 5,
            Kind::LarksHead | Kind::HitchBar | Kind::Button | Kind::Sliding => 2,
            _ => 1,
        }
    }
    /// Whether the cords can be split into groups side by side.
    pub fn grouped(self) -> bool {
        !matches!(
            self,
            Kind::AltSquare
                | Kind::Friendship
                | Kind::Hanger
                | Kind::NetBag
                | Kind::BasketBase
                | Kind::BasketWeave
                | Kind::BasketTwine
                | Kind::BasketBorder
                | Kind::RopeBowl
                | Kind::Yarn
                | Kind::Soumak
                | Kind::Fringe
                | Kind::Mat
                | Kind::TurksHead
                | Kind::HitchBar
                | Kind::Wrap
                | Kind::Loose
                | Kind::Button
                | Kind::Sliding
        )
    }
    /// The numbers of cords it can have, when that's not simply a minimum: the
    /// lowest, the highest and the step, and the same in words.
    pub fn cord_rule(self) -> Option<(usize, usize, usize, &'static str)> {
        match self {
            Kind::Hanger => Some((12, 24, 4, "12, 16, 20 or 24 cords")),
            Kind::NetBag => Some((16, 48, 8, "16, 24, 32, 40 or 48 cords")),
            k if k.basket() => Some((16, 48, 8, "16, 24, 32, 40 or 48 cords")),
            Kind::Friendship => Some((4, friendship::MAX_WIDE, 1, "4 to 24 cords")),
            _ => None,
        }
    }
    /// Woven with a cord that goes back and forth.
    pub fn woven(self) -> bool {
        matches!(
            self,
            Kind::Weave | Kind::Twill | Kind::Basket | Kind::Herringbone | Kind::Diamond
        )
    }
    /// Made with separate yarn on hanging cords, like a wall hanging.
    pub fn with_yarn(self) -> bool {
        matches!(self, Kind::Yarn | Kind::Soumak | Kind::Fringe)
    }
    /// A whole piece in itself, which nothing else is worked onto.
    pub fn whole(self) -> bool {
        matches!(self, Kind::Mat | Kind::TurksHead | Kind::RopeBowl)
    }
    /// Part of a woven basket, which is worked from the base up.
    pub fn basket(self) -> bool {
        matches!(
            self,
            Kind::BasketBase | Kind::BasketWeave | Kind::BasketTwine | Kind::BasketBorder
        )
    }
    pub fn about(self) -> &'static str {
        match self {
            Kind::FlatBraid => {
                "Each cord goes over one, under one, right across. With 3 cords it's the ordinary plait."
            }
            Kind::RoundBraid => {
                "Half the cords go round one way and half the other, over and under in turn, like kumihimo."
            }
            Kind::Weave => "The outside cord is woven over and under the others, back and forth.",
            Kind::Square => "The two outside cords are tied round the ones in the middle. The flat classic.",
            Kind::Spiral => "The first half of a square knot, over and over. It twists by itself.",
            Kind::AltSquare => "Rows of square knots, each row moved over by two cords, making an open net.",
            Kind::LarksHead => "One cord hitched round the others: over then under, making a looped edge.",
            Kind::HitchBar => "One cord is held across, and every other cord is hitched round it twice.",
            Kind::Hanger => "Arms of 4 cords go out and down round a pot, are knotted together into a net that holds it, and are gathered underneath.",
            Kind::Friendship => "A picture in knots: chevrons, stripes, diamonds or your own. Color the grid and the knots are worked out for you.",
            Kind::Beads => "The middle cords go through the bead, the outside ones go round it.",
            Kind::Twill => "Over two, under two, each row one step along, so slanting lines appear.",
            Kind::Basket => "Over two, under two, with two rows the same: a pattern of little squares.",
            Kind::Herringbone => "A twill that slants one way on the left and the other way on the right, making V shapes down the band.",
            Kind::Diamond => "A twill that turns round in both directions, making diamonds one inside another.",
            Kind::Yarn => "Rows of a separate yarn woven over and under the hanging cords, in one color or with a shape in a second color.",
            Kind::Soumak => "A separate yarn wrapped forward over two cords and back round one. A row each way looks like a braid lying across.",
            Kind::Fringe => "Short pieces of yarn, each knotted on two hanging cords, with the ends hanging down in front. Also called rya knots.",
            Kind::NetBag => "A bag of open net, tied in the round with square knots and gathered at the bottom. Drawn as if it's full.",
            Kind::BasketBase => "Spokes crossed in the middle, with two weavers twined round them until the base is big enough. Then the spokes are bent up to make the sides.",
            Kind::BasketWeave => "Two weavers follow each other round, over one stake and under the next. In two colors, they make upright stripes.",
            Kind::BasketTwine => "Two weavers go round together, twisting between the stakes. Strong, and good just above the base and below the border.",
            Kind::BasketBorder => "Each stake is folded down behind the next one, out in front of the one after, and in again. It locks the rim, so it comes last.",
            Kind::RopeBowl => "Rope coiled round and round from the middle, each turn sewn to the one before. No weaving at all.",
            Kind::Mat => "One cord woven over and under itself into a flat mat, with no beginning or end to see. More cords lie side by side.",
            Kind::TurksHead => "One cord plaited round and round into a ring: a coaster, or a bracelet.",
            Kind::Overhand => "All the cords tied together in one knot, to end a piece or stop a bead.",
            Kind::Button => "A flat button with four holes, tied on by the two middle cords. It fastens in a starting loop.",
            Kind::Sliding => "Joins the two ends and slides to fit any wrist: square knots tied round the cords from both ends. Use it last.",
            Kind::Wrap => "A separate piece of cord wound round all the others to gather them.",
            Kind::Loose => "Cords left hanging: ties, a gap or a fringe.",
        }
    }
}

/// Which way half-hitch bars run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dir {
    Right,
    Left,
    #[default]
    ZigZag,
}

impl Dir {
    pub const ALL: [Dir; 3] = [Dir::ZigZag, Dir::Right, Dir::Left];
    pub fn label(self) -> &'static str {
        match self {
            Dir::ZigZag => "Back and forth",
            Dir::Right => "To the right",
            Dir::Left => "To the left",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Dir::ZigZag => "zigzag",
            Dir::Right => "right",
            Dir::Left => "left",
        }
    }
}

/// How a weave uses color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colors {
    /// One weaving cord: the one on the left.
    #[default]
    One,
    /// Two weaving cords, the outside ones, taking turns.
    Bands,
    Columns,
    Checks,
}

impl Colors {
    pub const ALL: [Colors; 4] = [Colors::One, Colors::Bands, Colors::Columns, Colors::Checks];
    pub fn label(self) -> &'static str {
        match self {
            Colors::One => "One weaving cord",
            Colors::Bands => "Two: stripes across",
            Colors::Columns => "Two: stripes along",
            Colors::Checks => "Two: checks",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Colors::One => "one",
            Colors::Bands => "bands",
            Colors::Columns => "columns",
            Colors::Checks => "checks",
        }
    }
}

/// A bead's photo, with its hole from side to side.
#[derive(Clone, Debug)]
pub struct Photo {
    /// A built-in photo's name, or a name for your own.
    pub name: String,
    /// Your own picture, as text, so it's saved in the design file.
    pub data: String,
    /// The picture itself, once the program has found it.
    pub pixels: Rgba,
}

impl PartialEq for Photo {
    fn eq(&self, o: &Self) -> bool {
        self.name == o.name && self.data == o.data
    }
}

impl Photo {
    /// How long the bead is along its hole, for each mm across.
    pub fn stretch(&self) -> f64 {
        if self.pixels.height == 0 {
            return 1.0;
        }
        self.pixels.width as f64 / self.pixels.height as f64
    }
}

/// The parts of a pot hanger that aren't in every section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hanger {
    /// The pot: across its top, and its height.
    pub pot_mm: f64,
    pub tall_mm: f64,
    /// Loose cord above and below the knots on each arm.
    pub loose_mm: f64,
    /// Rows of knots in the net.
    pub net: u32,
    pub spiral: bool,
    pub show_pot: bool,
}

impl Default for Hanger {
    fn default() -> Self {
        Hanger {
            pot_mm: 150.0,
            tall_mm: 135.0,
            loose_mm: 110.0,
            net: 2,
            spiral: true,
            show_pot: true,
        }
    }
}

/// A second color in woven yarn, or how a fringe is trimmed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Plain,
    Up,
    Down,
    Diamond,
    Slope,
    /// Any picture at all, from the section's grid: a color for each cord of
    /// each row.
    Picture,
}

/// Most colors in a woven picture.
pub const MAX_YARNS: usize = 8;

impl Shape {
    pub const ALL: [Shape; 6] = [
        Shape::Plain,
        Shape::Up,
        Shape::Down,
        Shape::Diamond,
        Shape::Slope,
        Shape::Picture,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Shape::Plain => "None, one color",
            Shape::Up => "Triangle, point up",
            Shape::Down => "Triangle, point down",
            Shape::Diamond => "Diamond",
            Shape::Slope => "Slope",
            Shape::Picture => "My own picture",
        }
    }
    /// Where one color ends and the next begins on a row of `count`, across
    /// `n` cords. Too few cords for a shape have none.
    pub fn edges(self, n: usize, row: usize, count: usize) -> Vec<usize> {
        if n < 6 || matches!(self, Shape::Plain | Shape::Picture) {
            return vec![];
        }
        let most = ((n - 2) / 2) as f64;
        let f = (row as f64 + 0.5) / count as f64;
        let near = |f: f64| (most + (2.0 - most) * f).round() as usize;
        let e = match self {
            Shape::Up => near(f),
            Shape::Down => near(1.0 - f),
            Shape::Diamond => near(1.0 - (2.0 * f - 1.0).abs()),
            _ => return vec![(2.0 + (n as f64 - 4.0) * f).round() as usize],
        };
        vec![e, n - e]
    }
    /// What it means for a fringe.
    pub fn trim(self) -> &'static str {
        match self {
            Shape::Up => "Shorter in the middle",
            Shape::Down => "To a point in the middle",
            Shape::Slope => "Slanting",
            _ => "Straight across",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Shape::Plain => "plain",
            Shape::Up => "up",
            Shape::Down => "down",
            Shape::Diamond => "diamond",
            Shape::Slope => "slope",
            Shape::Picture => "picture",
        }
    }
}

/// A net bag's size: its width lying flat, and its height below the handles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bag {
    pub wide_mm: f64,
    pub tall_mm: f64,
}

/// A basket's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basket {
    /// Across the base.
    pub wide_mm: f64,
    /// The height, for a coiled one. A woven one is as tall as its rows.
    pub tall_mm: f64,
    /// How far the sides lean out, in degrees.
    pub lean: f64,
}

impl Default for Basket {
    fn default() -> Self {
        Basket {
            wide_mm: 150.0,
            tall_mm: 90.0,
            lean: 12.0,
        }
    }
}

impl Default for Bag {
    fn default() -> Self {
        Bag {
            wide_mm: 300.0,
            tall_mm: 280.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub kind: Kind,
    pub count: u32,
    /// Cords in each knot or braid (0: all of them together).
    pub group: usize,
    /// Half-hitch bars only.
    pub dir: Dir,
    pub slanted: bool,
    /// Beads: size and colour. A wrap uses the colour for its cord.
    pub bead_mm: f64,
    pub rgb: [u8; 3],
    /// Loose cords only.
    pub length_mm: f64,
    /// Weaves only: one weaving cord or two, and the rows in a stripe or check.
    pub colors: Colors,
    pub band: u32,
    /// Friendship patterns only: the picture, a color number for each knot of
    /// each row, and the colors themselves.
    pub preset: Preset,
    pub grid: Vec<Vec<u8>>,
    pub paint: Vec<[u8; 3]>,
    /// Beads only: a photo instead of a plain color.
    pub photo: Option<Arc<Photo>>,
    pub hanger: Hanger,
    pub mat: Mat,
    /// Woven yarn and fringes only: the shape, and its color.
    pub shape: Shape,
    pub rgb2: [u8; 3],
    pub bag: Bag,
    pub basket: Basket,
    /// Its height as measured on the loom machine, or 0 to go by the drawing.
    pub hand_mm: f64,
}

impl Section {
    pub fn new(kind: Kind) -> Self {
        let (count, group) = match kind {
            Kind::FlatBraid => (16, 0),
            Kind::RoundBraid => (16, 0),
            Kind::Weave | Kind::Twill | Kind::Basket | Kind::Herringbone | Kind::Diamond => (12, 0),
            Kind::Square => (4, 4),
            Kind::Spiral => (12, 4),
            Kind::AltSquare => (4, 4),
            Kind::LarksHead => (6, 4),
            Kind::HitchBar => (2, 0),
            Kind::Beads => (1, 4),
            Kind::Wrap => (8, 0),
            Kind::Sliding => (3, 0),
            Kind::Mat | Kind::TurksHead => (1, 0),
            Kind::Friendship => (6, 0),
            Kind::Hanger => (24, 0),
            Kind::NetBag => (5, 0),
            Kind::BasketWeave => (12, 0),
            Kind::BasketTwine => (3, 0),
            Kind::BasketBase | Kind::BasketBorder | Kind::RopeBowl => (1, 0),
            Kind::Yarn => (12, 0),
            Kind::Soumak | Kind::Fringe => (2, 0),
            Kind::Overhand | Kind::Button | Kind::Loose => (1, 0),
        };
        Section {
            kind,
            count,
            group,
            dir: Dir::ZigZag,
            slanted: kind == Kind::HitchBar,
            bead_mm: if kind == Kind::Button { 14.0 } else { 8.0 },
            rgb: match kind {
                Kind::Wrap => [150, 92, 60],
                Kind::Hanger => [186, 104, 74],
                Kind::Soumak => GOLD,
                Kind::Fringe => CREAM,
                Kind::RopeBowl => [120, 84, 56],
                k if k.basket() => REED,
                _ => [58, 128, 134],
            },
            length_mm: if kind == Kind::Fringe { 80.0 } else { 40.0 },
            colors: Colors::One,
            band: 4,
            photo: None,
            hanger: Hanger::default(),
            mat: Mat::default(),
            shape: Shape::Plain,
            rgb2: if kind.basket() { REED } else { RUST },
            bag: Bag::default(),
            basket: Basket::default(),
            hand_mm: 0.0,
            preset: Preset::Chevron,
            grid: if kind == Kind::Friendship {
                Preset::Chevron.grid(8, 4)
            } else {
                vec![]
            },
            paint: if kind == Kind::Friendship {
                vec![TEAL, CREAM, GOLD, RUST]
            } else {
                vec![]
            },
        }
    }
    fn with(kind: Kind, count: u32, group: usize) -> Self {
        Section {
            count,
            group,
            ..Section::new(kind)
        }
    }
    /// A friendship pattern `n` cords wide.
    pub fn friendship(preset: Preset, n: usize, paint: Vec<[u8; 3]>, count: u32) -> Self {
        Section {
            preset,
            grid: preset.grid(n, paint.len()),
            paint,
            count,
            ..Section::new(Kind::Friendship)
        }
    }
    fn is_picture(&self) -> bool {
        self.kind == Kind::Yarn && self.shape == Shape::Picture
    }
    /// Whether it's woven from a picture.
    pub fn pictured(&self) -> bool {
        self.is_picture() && !self.grid.is_empty() && !self.paint.is_empty()
    }
    /// The woven colors, and about how much there is of each.
    pub fn woven_colors(&self) -> Vec<([u8; 3], u32)> {
        match self.kind {
            Kind::Yarn if self.pictured() => {
                let mut v: Vec<_> = self.paint.iter().map(|&c| (c, 0)).collect();
                for &c in self.grid.iter().flatten() {
                    v[c as usize].1 += 1;
                }
                v.retain(|c| c.1 > 0);
                v
            }
            Kind::Yarn if self.shape != Shape::Plain => vec![(self.rgb, self.count * 12), (self.rgb2, self.count * 12)],
            Kind::Yarn => vec![(self.rgb, self.count * 24)],
            _ => vec![],
        }
    }
    /// Starts a picture `n` cords wide from a shape, to paint on.
    pub fn start_picture(&mut self, from: Shape, n: usize) {
        let rows = self.count.max(1) as usize;
        self.paint = vec![self.rgb, self.rgb2];
        if self.rgb == self.rgb2 {
            self.paint.pop();
        }
        let second = self.paint.len() as u8 - 1;
        self.grid = (0..rows)
            .map(|r| {
                let e = from.edges(n, r, rows);
                let inside = |j: usize| e.first().is_some_and(|&a| j >= a) && e.get(1).is_none_or(|&b| j < b);
                (0..n).map(|j| if inside(j) { second } else { 0 }).collect()
            })
            .collect();
        self.shape = Shape::Picture;
    }
    /// Makes a woven picture `n` cords wide and as many rows as the section:
    /// what's over is taken off both sides and the bottom.
    fn fit_woven(&mut self, n: usize) {
        if self.paint.is_empty() {
            self.paint = vec![self.rgb];
        }
        if self.grid.is_empty() {
            self.grid = vec![vec![0]];
        }
        let most = self.paint.len() as u8 - 1;
        for row in &mut self.grid {
            if row.is_empty() {
                row.push(0);
            }
            row.iter_mut().for_each(|c| *c = (*c).min(most));
            while row.len() > n {
                if (row.len() - n) % 2 == 0 {
                    row.remove(0);
                } else {
                    row.pop();
                }
            }
            while row.len() < n {
                if (n - row.len()) % 2 == 0 {
                    row.insert(0, row[0]);
                } else {
                    row.push(row[row.len() - 1]);
                }
            }
        }
        let last = self.grid[self.grid.len() - 1].clone();
        self.grid.resize(self.count.max(1) as usize, last);
    }
    /// Makes the picture fit `n` cords: a ready-made one is drawn again, and
    /// your own keeps what fits.
    pub fn fit_picture(&mut self, n: usize) {
        if self.is_picture() {
            return self.fit_woven(n);
        }
        if self.kind != Kind::Friendship || !(2..=friendship::MAX_WIDE).contains(&n) {
            return;
        }
        let fits = |g: &[Vec<u8>]| {
            g.iter()
                .enumerate()
                .all(|(r, row)| row.len() == friendship::knots_in_row(n, r))
        };
        if self.preset != Preset::Custom {
            if !fits(&self.grid) {
                self.grid = self.preset.grid(n, self.paint.len());
            }
            return;
        }
        for (r, row) in self.grid.iter_mut().enumerate() {
            row.resize(friendship::knots_in_row(n, r), 0);
        }
    }
    /// How many times the picture is tied: a very long one is cut short.
    pub fn times(&self) -> usize {
        (self.count.max(1) as usize).min((400 / self.grid.len().max(1)).max(1))
    }
    /// The fewest cords this section can be made with.
    pub fn min_cords(&self) -> usize {
        self.kind.min_group() + self.two_wefts() as usize
    }
    /// Whether two cords do the weaving.
    pub fn two_wefts(&self) -> bool {
        self.kind.woven() && self.colors != Colors::One
    }
    /// The colors of its separate yarn or weavers, to change.
    pub fn yarns(&mut self) -> Vec<&mut [u8; 3]> {
        match self.kind {
            Kind::BasketBase | Kind::BasketWeave | Kind::BasketTwine => vec![&mut self.rgb, &mut self.rgb2],
            Kind::Yarn if self.pictured() => self.paint.iter_mut().collect(),
            Kind::Yarn if self.shape != Shape::Plain => vec![&mut self.rgb, &mut self.rgb2],
            Kind::Yarn | Kind::Soumak | Kind::Fringe => vec![&mut self.rgb],
            _ => vec![],
        }
    }
    /// Cords in each group when there are `n` cords, and how many groups.
    /// (0, 0) when there are too few cords for this kind.
    pub fn groups(&self, n: usize) -> (usize, usize) {
        if self.kind.whole() {
            return if (1..=mat::MAX_PASSES).contains(&n) {
                (n, 1)
            } else {
                (0, 0)
            };
        }
        if self.kind.basket() {
            return if (16..=48).contains(&n) && n % 8 == 0 {
                (n, 1)
            } else {
                (0, 0)
            };
        }
        if self.kind == Kind::Hanger {
            return if (12..=24).contains(&n) && n % 4 == 0 {
                (4, n / 4)
            } else {
                (0, 0)
            };
        }
        if self.kind == Kind::NetBag {
            return if n >= 16 && n % 8 == 0 { (4, n / 4) } else { (0, 0) };
        }
        if n < self.min_cords() || (self.kind == Kind::Friendship && n > friendship::MAX_WIDE) {
            return (0, 0);
        }
        let mut g = if self.group == 0 || !self.kind.grouped() {
            n
        } else {
            self.group.clamp(self.min_cords(), n)
        };
        if self.kind == Kind::RoundBraid {
            g = g.min(16) / 2 * 2; // as many each way
        }
        (g, n / g)
    }
}

/// How the cord is made, which is how it's drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CordLook {
    #[default]
    Twisted,
    Braided,
    Smooth,
}

impl CordLook {
    pub const ALL: [CordLook; 3] = [CordLook::Twisted, CordLook::Braided, CordLook::Smooth];
    pub fn label(self) -> &'static str {
        match self {
            CordLook::Twisted => "Twisted cotton or jute",
            CordLook::Braided => "Braided cord or paracord",
            CordLook::Smooth => "Smooth cord or reed",
        }
    }
    fn key(self) -> &'static str {
        match self {
            CordLook::Twisted => "twisted",
            CordLook::Braided => "braided",
            CordLook::Smooth => "smooth",
        }
    }
}

/// How the piece starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Top {
    #[default]
    Loose,
    /// Each pair of cords is one long cord folded over a dowel.
    Dowel,
    /// Cords folded in half into a loop, for a button or bead to fasten in.
    Loop,
    /// Each pair of cords is one long cord folded through a ring to hang from.
    Ring,
    /// The same, with half of the cords on each of two rings: a net bag's handles.
    Handles,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub name: String,
    pub cord_mm: f64,
    pub look: CordLook,
    /// One colour for each cord, from the left at the top.
    pub cords: Vec<[u8; 3]>,
    pub top: Top,
    /// The width of the starting loop's opening.
    pub loop_mm: f64,
    /// The hanging ring, across the inside.
    pub ring_mm: f64,
    pub sections: Vec<Section>,
    /// Left at each loose end, for tying and finishing.
    pub ends_mm: f64,
    /// Spare cord, percent.
    pub extra_pct: f64,
    /// Correction from your own test piece, percent (can be negative).
    pub adjust_pct: f64,
    /// For weaving it on the loom machine.
    pub loom: Loom,
    /// What the pattern maker made it from, if it did (see `generate`).
    pub recipe: String,
}

pub const CREAM: [u8; 3] = [232, 218, 190];
pub const TEAL: [u8; 3] = [46, 118, 126];
pub const RUST: [u8; 3] = [190, 92, 54];
pub const NAVY: [u8; 3] = [48, 66, 110];
pub const GOLD: [u8; 3] = [214, 164, 66];
pub const SAGE: [u8; 3] = [132, 152, 116];
pub const REED: [u8; 3] = [208, 172, 120];

impl Default for Design {
    fn default() -> Self {
        Design {
            name: "New design".into(),
            cord_mm: 2.0,
            look: CordLook::Twisted,
            cords: vec![TEAL, CREAM, CREAM, RUST],
            top: Top::Loose,
            loop_mm: 11.0,
            ring_mm: 50.0,
            sections: vec![],
            ends_mm: 150.0,
            extra_pct: 10.0,
            adjust_pct: 0.0,
            loom: Loom::default(),
            recipe: String::new(),
        }
    }
}

impl Design {
    /// The number of cords, keeping the colours there are and repeating the last.
    pub fn set_cords(&mut self, n: usize) {
        let n = n.clamp(1, MAX_CORDS);
        let last = self.cords.last().copied().unwrap_or(CREAM);
        self.cords.resize(n, last);
    }

    /// The other half of a folded cord, counting cords from the left.
    pub fn partner(&self, i: usize) -> Option<usize> {
        let n = self.cords.len();
        if self.on_basket() {
            // The other end of the same spoke, across the base.
            let k = n / 4;
            return Some((i / k + 2) % 4 * k + k - 1 - i % k);
        }
        match self.top {
            _ if n % 2 == 1 => None,
            Top::Loose => None,
            Top::Dowel | Top::Ring => Some(i ^ 1),
            Top::Handles => self.on_handles().then_some(i ^ 1),
            Top::Loop => Some(n - 1 - i),
        }
    }

    /// Ready-made designs to start from.
    pub fn samples() -> Vec<Design> {
        Self::sample_groups().into_iter().flat_map(|g| g.1).collect()
    }

    /// The ready-made designs by type, for the menu.
    pub fn sample_groups() -> Vec<(&'static str, Vec<Design>)> {
        let mut all = Self::ready_made();
        let mut pick = |names: &[&str]| -> Vec<Design> {
            names
                .iter()
                .filter_map(|n| all.iter().position(|d| d.name == *n).map(|i| all.remove(i)))
                .collect()
        };
        vec![
            (
                "Woven bands",
                pick(&[
                    "Woven band",
                    "Two-color checked band",
                    "Twill band",
                    "Herringbone band",
                    "Two-color herringbone",
                    "Diamond band",
                ]),
            ),
            ("Braids", pick(&["Five-strand flat braid", "Eight-strand round braid"])),
            (
                "Celtic mats",
                pick(&[
                    "Celtic coaster",
                    "Long Celtic mat",
                    "Turk's head coaster",
                    "Turk's head bracelet",
                ]),
            ),
            (
                "Friendship bracelets",
                pick(&[
                    "Chevron friendship bracelet",
                    "Diagonal stripe friendship bracelet",
                    "Zigzag friendship bracelet",
                    "Diamond friendship bracelet",
                ]),
            ),
            (
                "Knotted bracelets",
                pick(&[
                    "Square-knot bead bracelet",
                    "Stone bead bracelet",
                    "Spiral bracelet",
                    "Braid and knot bracelet",
                    "Loop and button bracelet",
                    "Sliding-knot bracelet",
                ]),
            ),
            (
                "Wall hangings",
                pick(&[
                    "Small wall hanging",
                    "Woven wall hanging",
                    "Desert sunset hanging",
                    "Fringed diamond hanging",
                    "Little ugly sweater hanging",
                ]),
            ),
            (
                "Plant hangers and net bags",
                pick(&["Plant hanger", "Market bag", "Hanging net bag"]),
            ),
            (
                "Baskets",
                pick(&[
                    "Round basket",
                    "Striped bread basket",
                    "Pencil basket",
                    "Rope bowl",
                    "Tall rope basket",
                ]),
            ),
        ]
    }

    fn ready_made() -> Vec<Design> {
        let s = Section::with;
        let bead = |mm: f64, rgb: [u8; 3]| Section {
            bead_mm: mm,
            rgb,
            ..Section::new(Kind::Beads)
        };
        let loose = |mm: f64| Section {
            length_mm: mm,
            ..Section::new(Kind::Loose)
        };
        let friend = |name: &str, p: Preset, n: usize, paint: Vec<[u8; 3]>, count: u32| {
            let mut d = Design {
                name: name.into(),
                cords: vec![CREAM; n],
                cord_mm: 1.2,
                look: CordLook::Smooth,
                sections: vec![loose(20.0), Section::friendship(p, n, paint, count), loose(20.0)],
                ..Design::default()
            };
            d.suit_cords(1);
            d
        };
        let stone = |name: &str, mm: f64, rgb: [u8; 3]| Section {
            photo: Some(Arc::new(Photo {
                name: name.into(),
                data: String::new(),
                pixels: Rgba::filled(0, 0, [0; 4]),
            })),
            ..bead(mm, rgb)
        };
        let wrap = |n: u32| Section {
            rgb: RUST,
            ..s(Kind::Wrap, n, 0)
        };
        let mat = |name: &str, kind: Kind, mm: f64, look: CordLook, cords: Vec<[u8; 3]>, m: Mat| Design {
            name: name.into(),
            cords,
            cord_mm: mm,
            look,
            sections: vec![Section {
                mat: m,
                ..Section::new(kind)
            }],
            ends_mm: 60.0,
            ..Design::default()
        };
        let m = Mat::default();
        let colored = |kind: Kind, n: u32, rgb: [u8; 3]| Section { rgb, ..s(kind, n, 0) };
        let yarn = |n: u32, rgb: [u8; 3]| colored(Kind::Yarn, n, rgb);
        let soumak = |n: u32, rgb: [u8; 3]| colored(Kind::Soumak, n, rgb);
        let shaped = |n: u32, rgb: [u8; 3], shape: Shape, rgb2: [u8; 3]| Section {
            shape,
            rgb2,
            ..colored(Kind::Yarn, n, rgb)
        };
        let fringe = |n: u32, rgb: [u8; 3], mm: f64, shape: Shape| Section {
            shape,
            length_mm: mm,
            ..colored(Kind::Fringe, n, rgb)
        };
        const UGLY_RED: [u8; 3] = [200, 16, 46];
        const UGLY_GREEN: [u8; 3] = [19, 138, 54];
        const UGLY_PINK: [u8; 3] = [255, 47, 146];
        const UGLY_LIME: [u8; 3] = [164, 216, 0];
        const UGLY_WHITE: [u8; 3] = [247, 244, 234];
        const WALNUT: [u8; 3] = [118, 78, 50];
        let base = |mm: f64, lean: f64, rgb: [u8; 3], rgb2: [u8; 3]| Section {
            rgb,
            rgb2,
            basket: Basket {
                wide_mm: mm,
                lean,
                ..Basket::default()
            },
            ..Section::new(Kind::BasketBase)
        };
        let side = |kind: Kind, n: u32, rgb: [u8; 3], rgb2: [u8; 3]| Section {
            rgb,
            rgb2,
            ..s(kind, n, 0)
        };
        let basket = |name: &str, n: usize, mm: f64, sections: Vec<Section>| Design {
            name: name.into(),
            cords: vec![REED; n],
            cord_mm: mm,
            look: CordLook::Smooth,
            sections,
            ends_mm: 40.0,
            ..Design::default()
        };
        let coil = |name: &str, cords: Vec<[u8; 3]>, mm: f64, wide: f64, tall: f64, lean: f64| Design {
            name: name.into(),
            cords,
            cord_mm: mm,
            sections: vec![Section {
                basket: Basket {
                    wide_mm: wide,
                    tall_mm: tall,
                    lean,
                },
                ..Section::new(Kind::RopeBowl)
            }],
            ends_mm: 30.0,
            ..Design::default()
        };
        let hanging = |name: &str, sections: Vec<Section>| Design {
            name: name.into(),
            cord_mm: 4.0,
            cords: vec![CREAM; 24],
            top: Top::Dowel,
            sections,
            ends_mm: 20.0,
            ..Design::default()
        };
        vec![
            mat(
                "Celtic coaster",
                Kind::Mat,
                4.0,
                CordLook::Twisted,
                vec![CREAM; 2],
                Mat {
                    across: 3,
                    along: 4,
                    ..m
                },
            ),
            mat(
                "Long Celtic mat",
                Kind::Mat,
                5.0,
                CordLook::Braided,
                vec![NAVY, CREAM, NAVY],
                Mat {
                    across: 4,
                    along: 7,
                    ..m
                },
            ),
            mat(
                "Turk's head coaster",
                Kind::TurksHead,
                4.0,
                CordLook::Twisted,
                vec![TEAL, CREAM, TEAL],
                Mat {
                    leads: 3,
                    bights: 8,
                    ..m
                },
            ),
            mat(
                "Turk's head bracelet",
                Kind::TurksHead,
                3.0,
                CordLook::Smooth,
                vec![RUST, GOLD],
                Mat {
                    leads: 3,
                    bights: 14,
                    worn: true,
                    ..m
                },
            ),
            Design {
                name: "Herringbone band".into(),
                cords: [vec![TEAL], vec![CREAM; 11]].concat(),
                look: CordLook::Smooth,
                cord_mm: 1.5,
                sections: vec![loose(12.0), s(Kind::Herringbone, 88, 0), loose(12.0)],
                ..Design::default()
            },
            Design {
                name: "Two-color herringbone".into(),
                cords: [vec![RUST], vec![CREAM; 11], vec![NAVY]].concat(),
                look: CordLook::Smooth,
                cord_mm: 1.5,
                sections: vec![
                    loose(12.0),
                    Section {
                        colors: Colors::Bands,
                        band: 8,
                        ..s(Kind::Herringbone, 88, 0)
                    },
                    loose(12.0),
                ],
                ..Design::default()
            },
            Design {
                name: "Diamond band".into(),
                cords: [vec![NAVY], vec![CREAM; 17]].concat(),
                look: CordLook::Smooth,
                cord_mm: 1.5,
                sections: vec![loose(12.0), s(Kind::Diamond, 88, 0), loose(12.0)],
                ..Design::default()
            },
            Design {
                name: "Woven band".into(),
                cords: vec![RUST, CREAM, TEAL, CREAM, TEAL, CREAM, TEAL],
                look: CordLook::Smooth,
                sections: vec![loose(12.0), s(Kind::Weave, 70, 0), loose(12.0)],
                ..Design::default()
            },
            Design {
                name: "Five-strand flat braid".into(),
                cords: vec![TEAL, CREAM, RUST, CREAM, NAVY],
                sections: vec![loose(8.0), s(Kind::FlatBraid, 60, 0), loose(8.0)],
                ..Design::default()
            },
            Design {
                name: "Eight-strand round braid".into(),
                cords: vec![NAVY, GOLD, NAVY, GOLD, NAVY, GOLD, NAVY, GOLD],
                look: CordLook::Smooth,
                sections: vec![loose(8.0), s(Kind::RoundBraid, 64, 0), loose(8.0)],
                ..Design::default()
            },
            friend(
                "Chevron friendship bracelet",
                Preset::Chevron,
                8,
                vec![NAVY, TEAL, CREAM, GOLD],
                7,
            ),
            friend(
                "Diagonal stripe friendship bracelet",
                Preset::Stripes,
                8,
                vec![RUST, GOLD, CREAM, TEAL],
                7,
            ),
            friend(
                "Zigzag friendship bracelet",
                Preset::ZigZag,
                8,
                vec![TEAL, CREAM, RUST],
                7,
            ),
            friend(
                "Diamond friendship bracelet",
                Preset::Diamonds,
                10,
                vec![CREAM, RUST, NAVY],
                5,
            ),
            Design {
                name: "Twill band".into(),
                cords: vec![NAVY, CREAM, CREAM, CREAM, CREAM, CREAM, CREAM, CREAM, CREAM],
                look: CordLook::Smooth,
                cord_mm: 1.5,
                sections: vec![loose(12.0), s(Kind::Twill, 90, 0), loose(12.0)],
                ..Design::default()
            },
            Design {
                name: "Two-color checked band".into(),
                cords: vec![RUST, CREAM, CREAM, CREAM, CREAM, CREAM, CREAM, NAVY],
                look: CordLook::Smooth,
                cord_mm: 1.5,
                sections: vec![
                    loose(12.0),
                    Section {
                        colors: Colors::Bands,
                        ..s(Kind::Weave, 16, 0)
                    },
                    Section {
                        colors: Colors::Checks,
                        ..s(Kind::Weave, 64, 0)
                    },
                    Section {
                        colors: Colors::Bands,
                        ..s(Kind::Weave, 16, 0)
                    },
                    loose(12.0),
                ],
                ..Design::default()
            },
            Design {
                name: "Loop and button bracelet".into(),
                cords: vec![TEAL, GOLD, CREAM, CREAM, GOLD, TEAL],
                top: Top::Loop,
                loop_mm: 15.0,
                sections: vec![
                    s(Kind::Square, 2, 0),
                    s(Kind::FlatBraid, 36, 0),
                    s(Kind::Square, 2, 0),
                    Section {
                        rgb: RUST,
                        ..Section::new(Kind::Button)
                    },
                    s(Kind::Overhand, 1, 0),
                    loose(15.0),
                ],
                ..Design::default()
            },
            Design {
                name: "Sliding-knot bracelet".into(),
                cords: vec![NAVY, CREAM, CREAM, NAVY],
                cord_mm: 1.5,
                sections: vec![
                    loose(30.0),
                    s(Kind::Square, 9, 4),
                    bead(9.0, GOLD),
                    s(Kind::Square, 9, 4),
                    loose(30.0),
                    Section {
                        rgb: NAVY,
                        ..Section::new(Kind::Sliding)
                    },
                ],
                ..Design::default()
            },
            Design {
                name: "Stone bead bracelet".into(),
                cords: vec![NAVY, CREAM, CREAM, NAVY],
                cord_mm: 1.0,
                look: CordLook::Smooth,
                sections: vec![
                    s(Kind::Square, 14, 4),
                    stone("Sodalite-round", 8.0, NAVY),
                    s(Kind::Square, 2, 4),
                    stone("GoldenTigereye-round", 8.0, GOLD),
                    s(Kind::Square, 2, 4),
                    stone("StripedAgate-oval", 7.0, [60; 3]),
                    s(Kind::Square, 2, 4),
                    stone("GoldenTigereye-round", 8.0, GOLD),
                    s(Kind::Square, 2, 4),
                    stone("Sodalite-round", 8.0, NAVY),
                    s(Kind::Square, 14, 4),
                ],
                ..Design::default()
            },
            Design {
                name: "Square-knot bead bracelet".into(),
                sections: vec![
                    s(Kind::Square, 8, 4),
                    bead(8.0, GOLD),
                    s(Kind::Square, 2, 4),
                    bead(10.0, NAVY),
                    s(Kind::Square, 2, 4),
                    bead(8.0, GOLD),
                    s(Kind::Square, 8, 4),
                ],
                ..Design::default()
            },
            Design {
                name: "Spiral bracelet".into(),
                cords: vec![SAGE, CREAM, CREAM, GOLD],
                sections: vec![s(Kind::Spiral, 60, 4)],
                ..Design::default()
            },
            Design {
                name: "Braid and knot bracelet".into(),
                cords: vec![TEAL, CREAM, GOLD, CREAM, GOLD, RUST],
                sections: vec![
                    s(Kind::FlatBraid, 18, 0),
                    s(Kind::Square, 3, 0),
                    Section {
                        slanted: false,
                        ..s(Kind::HitchBar, 4, 0)
                    },
                    s(Kind::Square, 3, 0),
                    s(Kind::FlatBraid, 18, 0),
                ],
                ..Design::default()
            },
            Design {
                name: "Small wall hanging".into(),
                cord_mm: 4.0,
                cords: vec![CREAM; 16],
                top: Top::Dowel,
                sections: vec![
                    s(Kind::AltSquare, 5, 4),
                    s(Kind::HitchBar, 2, 0),
                    s(Kind::AltSquare, 3, 4),
                    loose(130.0),
                ],
                ends_mm: 20.0,
                ..Design::default()
            },
            hanging(
                "Woven wall hanging",
                vec![
                    yarn(6, CREAM),
                    soumak(2, GOLD),
                    shaped(16, TEAL, Shape::Down, CREAM),
                    yarn(4, TEAL),
                    fringe(2, CREAM, 110.0, Shape::Down),
                    yarn(4, CREAM),
                    loose(110.0),
                ],
            ),
            hanging(
                "Desert sunset hanging",
                vec![
                    yarn(8, NAVY),
                    shaped(12, NAVY, Shape::Up, GOLD),
                    yarn(4, GOLD),
                    soumak(2, CREAM),
                    shaped(16, GOLD, Shape::Slope, RUST),
                    yarn(6, RUST),
                    loose(80.0),
                ],
            ),
            hanging(
                "Fringed diamond hanging",
                vec![
                    s(Kind::AltSquare, 3, 4),
                    yarn(4, SAGE),
                    shaped(26, SAGE, Shape::Diamond, CREAM),
                    yarn(4, SAGE),
                    soumak(2, RUST),
                    fringe(3, CREAM, 90.0, Shape::Plain),
                    yarn(3, SAGE),
                    loose(70.0),
                ],
            ),
            Design {
                cords: [UGLY_RED, UGLY_RED, UGLY_WHITE, UGLY_WHITE].repeat(6),
                ..hanging(
                    "Little ugly sweater hanging",
                    vec![
                        yarn(2, UGLY_LIME),
                        yarn(2, UGLY_PINK),
                        shaped(16, UGLY_LIME, Shape::Diamond, UGLY_PINK),
                        yarn(2, UGLY_RED),
                        shaped(12, UGLY_RED, Shape::Up, UGLY_GREEN),
                        shaped(14, UGLY_RED, Shape::Up, UGLY_GREEN),
                        yarn(2, UGLY_PINK),
                        yarn(3, UGLY_LIME),
                        fringe(1, UGLY_WHITE, 60.0, Shape::Down),
                        fringe(1, UGLY_PINK, 60.0, Shape::Down),
                        loose(70.0),
                    ],
                )
            },
            basket(
                "Round basket",
                32,
                3.0,
                vec![
                    base(150.0, 12.0, REED, REED),
                    side(Kind::BasketTwine, 3, WALNUT, WALNUT),
                    side(Kind::BasketWeave, 20, REED, REED),
                    side(Kind::BasketTwine, 2, WALNUT, WALNUT),
                    Section::new(Kind::BasketBorder),
                ],
            ),
            basket(
                "Striped bread basket",
                40,
                3.0,
                vec![
                    base(180.0, 32.0, REED, REED),
                    side(Kind::BasketTwine, 2, TEAL, REED),
                    side(Kind::BasketWeave, 14, REED, TEAL),
                    side(Kind::BasketTwine, 2, TEAL, TEAL),
                    Section::new(Kind::BasketBorder),
                ],
            ),
            basket(
                "Pencil basket",
                24,
                2.5,
                vec![
                    base(70.0, 3.0, REED, REED),
                    side(Kind::BasketTwine, 2, RUST, RUST),
                    side(Kind::BasketWeave, 12, REED, REED),
                    side(Kind::BasketWeave, 8, RUST, REED),
                    side(Kind::BasketWeave, 12, REED, REED),
                    side(Kind::BasketTwine, 2, RUST, RUST),
                    Section::new(Kind::BasketBorder),
                ],
            ),
            coil("Rope bowl", vec![CREAM], 6.0, 110.0, 70.0, 35.0),
            coil(
                "Tall rope basket",
                vec![CREAM, CREAM, CREAM, SAGE],
                7.0,
                170.0,
                150.0,
                5.0,
            ),
            Design {
                name: "Market bag".into(),
                cords: vec![CREAM; 48],
                cord_mm: 3.0,
                top: Top::Handles,
                ring_mm: 110.0,
                sections: vec![s(Kind::NetBag, 6, 0), wrap(6), loose(60.0)],
                ends_mm: 30.0,
                ..Design::default()
            },
            Design {
                name: "Hanging net bag".into(),
                cords: vec![TEAL; 32],
                cord_mm: 3.0,
                top: Top::Ring,
                ring_mm: 60.0,
                sections: vec![
                    wrap(6),
                    Section {
                        bag: Bag {
                            wide_mm: 240.0,
                            tall_mm: 240.0,
                        },
                        ..s(Kind::NetBag, 6, 0)
                    },
                    wrap(6),
                    loose(90.0),
                ],
                ends_mm: 30.0,
                ..Design::default()
            },
            Design {
                name: "Plant hanger".into(),
                cords: vec![CREAM; 16],
                cord_mm: 4.0,
                top: Top::Ring,
                sections: vec![wrap(8), s(Kind::Hanger, 24, 0), wrap(8), loose(160.0)],
                ends_mm: 40.0,
                ..Design::default()
            },
        ]
    }

    /// Finds the pictures of bead photos: `find` gets a photo's name, and your
    /// own picture's text if it has any.
    pub fn load_photos(&mut self, find: impl Fn(&str, &str) -> Option<Rgba>) {
        for s in &mut self.sections {
            let Some(p) = s.photo.as_deref().filter(|p| p.pixels.width == 0) else {
                continue;
            };
            s.photo = find(&p.name, &p.data).map(|pixels| Arc::new(Photo { pixels, ..p.clone() }));
        }
    }

    pub fn to_text(&self) -> String {
        let hex = |c: [u8; 3]| format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        let mut t = String::from("Bunch-a-Knots design 1\n");
        t += &format!("name = {}\n", self.name.replace(['\n', '\r'], " "));
        t += &format!("cord_mm = {}\nlook = {}\n", self.cord_mm, self.look.key());
        t += &format!(
            "cords = {}\n",
            self.cords.iter().map(|&c| hex(c)).collect::<Vec<_>>().join(" ")
        );
        t += &format!(
            "top = {}\n",
            match self.top {
                Top::Dowel => "dowel",
                Top::Loop => "loop",
                Top::Ring => "ring",
                Top::Handles => "handles",
                Top::Loose => "loose",
            }
        );
        t += &format!(
            "loop_mm = {}\nring_mm = {}\nends_mm = {}\nextra_pct = {}\nadjust_pct = {}\n",
            self.loop_mm, self.ring_mm, self.ends_mm, self.extra_pct, self.adjust_pct
        );
        // Only when it's been changed, so other designs stay as they were.
        if self.loom != Loom::default() {
            let l = self.loom;
            t += &format!("loom = {} {} {} {}\n", l.yarn_mm, l.row_mm, l.loose, l.catch as u8);
        }
        if !self.recipe.is_empty() {
            t += &format!("recipe = {}\n", self.recipe);
        }
        for s in &self.sections {
            let (h, m) = (s.hanger, s.mat);
            let picture = if s.kind == Kind::RopeBowl {
                let b = s.basket;
                format!(" basket_wide={} basket_tall={} lean={}", b.wide_mm, b.tall_mm, b.lean)
            } else if s.kind.whole() {
                format!(
                    " across={} along={} leads={} bights={} worn={} wrist={}",
                    m.across, m.along, m.leads, m.bights, m.worn as u8, m.wrist_mm
                )
            } else if s.kind == Kind::Hanger {
                format!(
                    " pot={} tall={} loose={} net={} spiral={} show_pot={}",
                    h.pot_mm, h.tall_mm, h.loose_mm, h.net, h.spiral as u8, h.show_pot as u8
                )
            } else if s.pictured() {
                // Rows that are the same are written once.
                let mut rows: Vec<(String, usize)> = vec![];
                for r in &s.grid {
                    let t: String = r.iter().map(|c| c.to_string()).collect();
                    match rows.last_mut() {
                        Some(l) if l.0 == t => l.1 += 1,
                        _ => rows.push((t, 1)),
                    }
                }
                let one = |(t, n): &(String, usize)| if *n == 1 { t.clone() } else { format!("{t}*{n}") };
                let paint: Vec<String> = s.paint.iter().map(|&c| hex(c)).collect();
                format!(
                    " shape=picture paint={} grid={}",
                    paint.join(","),
                    rows.iter().map(one).collect::<Vec<_>>().join("/")
                )
            } else if matches!(s.kind, Kind::Yarn | Kind::Fringe) {
                format!(" shape={} color2={}", s.shape.key(), hex(s.rgb2))
            } else if s.kind.basket() {
                let b = s.basket;
                format!(" color2={} basket_wide={} lean={}", hex(s.rgb2), b.wide_mm, b.lean)
            } else if s.kind == Kind::NetBag {
                format!(" bag_wide={} bag_tall={}", s.bag.wide_mm, s.bag.tall_mm)
            } else if let Some(p) = &s.photo {
                let data = if p.data.is_empty() {
                    String::new()
                } else {
                    format!(" photo_data={}", p.data)
                };
                format!(" photo={}{data}", p.name.replace([' ', '='], "_"))
            } else if s.kind == Kind::Friendship {
                let rows: Vec<String> = s
                    .grid
                    .iter()
                    .map(|r| r.iter().map(|c| c.to_string()).collect())
                    .collect();
                let paint: Vec<String> = s.paint.iter().map(|&c| hex(c)).collect();
                format!(
                    " preset={} paint={} grid={}",
                    s.preset.key(),
                    paint.join(","),
                    rows.join("/")
                )
            } else {
                String::new()
            };
            let hand = match s.hand_mm {
                m if m > 0.0 => format!(" hand={m}"),
                _ => String::new(),
            };
            t += &format!(
                "section = {} count={} group={} dir={} slanted={} bead_mm={} color={} length_mm={} colors={} band={}{hand}{picture}\n",
                s.kind.key(),
                s.count,
                s.group,
                s.dir.key(),
                s.slanted as u8,
                s.bead_mm,
                hex(s.rgb),
                s.length_mm,
                s.colors.key(),
                s.band
            );
        }
        t
    }

    /// Reads a saved design. Lines it doesn't know are counted, not fatal.
    pub fn from_text(text: &str) -> Result<(Design, usize), String> {
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        if !lines.next().unwrap_or("").starts_with("Bunch-a-Knots design") {
            return Err("This isn't a Bunch-a-Knots design file.".into());
        }
        let hex = |s: &str| -> Option<[u8; 3]> {
            let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
            Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
        };
        let num = |s: &str, lo: f64, hi: f64| s.parse::<f64>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(lo, hi));
        let mut d = Design {
            cords: vec![],
            ..Design::default()
        };
        let mut skipped = 0;
        for line in lines.filter(|l| !l.trim().is_empty()) {
            let (key, val) = line.split_once('=').unwrap_or((line, ""));
            let val = val.trim();
            let ok = match key.trim() {
                "name" => {
                    d.name = val.into();
                    Some(())
                }
                "cord_mm" => num(val, 0.3, 12.0).map(|v| d.cord_mm = v),
                "look" => CordLook::ALL.into_iter().find(|l| l.key() == val).map(|l| d.look = l),
                "cords" => {
                    d.cords = val.split_whitespace().filter_map(hex).take(MAX_CORDS).collect();
                    Some(())
                }
                "top" => {
                    d.top = match val {
                        "dowel" => Top::Dowel,
                        "loop" => Top::Loop,
                        "ring" => Top::Ring,
                        "handles" => Top::Handles,
                        _ => Top::Loose,
                    };
                    Some(())
                }
                "loop_mm" => num(val, 3.0, 60.0).map(|v| d.loop_mm = v),
                "ring_mm" => num(val, 15.0, 200.0).map(|v| d.ring_mm = v),
                "ends_mm" => num(val, 0.0, 2000.0).map(|v| d.ends_mm = v),
                "extra_pct" => num(val, 0.0, 200.0).map(|v| d.extra_pct = v),
                "adjust_pct" => num(val, -50.0, 200.0).map(|v| d.adjust_pct = v),
                "recipe" => {
                    // Written again, so that it's sure to be a good one.
                    let r = crate::generate::Recipe::from_text(val);
                    r.map(|r| d.recipe = r.to_text())
                }
                "loom" => match val.split_whitespace().collect::<Vec<_>>()[..] {
                    [y, r, l, c] => (|| {
                        d.loom = Loom {
                            yarn_mm: num(y, 0.5, loom::MAX_YARN_MM)?,
                            row_mm: num(r, 0.5, 10.0)?,
                            loose: num(l, 1.0, 12.0)? as u32,
                            catch: c == "1",
                        };
                        Some(())
                    })(),
                    _ => None,
                },
                "section" => {
                    let mut w = val.split_whitespace();
                    let kind = w.next().and_then(|k| Kind::ALL.into_iter().find(|x| x.key() == k));
                    kind.map(|k| {
                        let mut s = Section::new(k);
                        for (a, b) in w.filter_map(|p| p.split_once('=')) {
                            match a {
                                "count" => s.count = num(b, 1.0, MAX_COUNT as f64).map_or(s.count, |v| v as u32),
                                "group" => s.group = num(b, 0.0, MAX_CORDS as f64).map_or(s.group, |v| v as usize),
                                "dir" => s.dir = Dir::ALL.into_iter().find(|x| x.key() == b).unwrap_or_default(),
                                "slanted" => s.slanted = b == "1",
                                "bead_mm" => s.bead_mm = num(b, 2.0, 40.0).unwrap_or(s.bead_mm),
                                "color" => s.rgb = hex(b).unwrap_or(s.rgb),
                                "colors" => {
                                    s.colors = Colors::ALL.into_iter().find(|x| x.key() == b).unwrap_or_default()
                                }
                                "preset" => {
                                    s.preset = Preset::ALL.into_iter().find(|x| x.key() == b).unwrap_or(Preset::Custom)
                                }
                                "paint" => {
                                    s.paint = b
                                        .split(',')
                                        .filter_map(hex)
                                        .take(if k == Kind::Yarn {
                                            MAX_YARNS
                                        } else {
                                            friendship::MAX_PAINT
                                        })
                                        .collect()
                                }
                                "grid" if k == Kind::Yarn => {
                                    for r in b.split('/') {
                                        let (r, times) = r.split_once('*').unwrap_or((r, "1"));
                                        let row: Vec<u8> = r
                                            .chars()
                                            .take(MAX_CORDS)
                                            .map(|c| c.to_digit(10).unwrap_or(0) as u8)
                                            .collect();
                                        let times = times.parse().unwrap_or(1).min(MAX_COUNT as usize);
                                        s.grid.extend(std::iter::repeat_n(row, times));
                                        s.grid.truncate(MAX_COUNT as usize);
                                    }
                                }
                                "grid" => {
                                    s.grid = b
                                        .split('/')
                                        .take(friendship::MAX_ROWS)
                                        .map(|r| {
                                            r.chars()
                                                .take(MAX_CORDS)
                                                .map(|c| c.to_digit(6).unwrap_or(0) as u8)
                                                .collect()
                                        })
                                        .collect();
                                    if s.grid.len() % 2 == 1 {
                                        s.grid.pop();
                                    }
                                }
                                "band" => s.band = num(b, 1.0, 50.0).map_or(s.band, |v| v as u32),
                                "across" => s.mat.across = num(b, 2.0, 12.0).map_or(4, |v| v as u32),
                                "along" => s.mat.along = num(b, 2.0, 12.0).map_or(5, |v| v as u32),
                                "leads" => s.mat.leads = num(b, 3.0, 8.0).map_or(4, |v| v as u32),
                                "bights" => s.mat.bights = num(b, 4.0, 40.0).map_or(9, |v| v as u32),
                                "worn" => s.mat.worn = b == "1",
                                "wrist" => s.mat.wrist_mm = num(b, 20.0, 1000.0).unwrap_or(180.0),
                                "shape" => s.shape = Shape::ALL.into_iter().find(|x| x.key() == b).unwrap_or_default(),
                                "color2" => s.rgb2 = hex(b).unwrap_or(s.rgb2),
                                "basket_wide" => s.basket.wide_mm = num(b, 30.0, 600.0).unwrap_or(150.0),
                                "basket_tall" => s.basket.tall_mm = num(b, 0.0, 600.0).unwrap_or(90.0),
                                "lean" => s.basket.lean = num(b, 0.0, 50.0).unwrap_or(12.0),
                                "hand" => s.hand_mm = num(b, 0.0, 500.0).unwrap_or(0.0),
                                "bag_wide" => s.bag.wide_mm = num(b, 80.0, 1000.0).unwrap_or(300.0),
                                "bag_tall" => s.bag.tall_mm = num(b, 80.0, 1000.0).unwrap_or(280.0),
                                "pot" => s.hanger.pot_mm = num(b, 40.0, 500.0).unwrap_or(150.0),
                                "tall" => s.hanger.tall_mm = num(b, 30.0, 500.0).unwrap_or(135.0),
                                "loose" => s.hanger.loose_mm = num(b, 5.0, 1000.0).unwrap_or(110.0),
                                "net" => s.hanger.net = num(b, 1.0, 4.0).map_or(2, |v| v as u32),
                                "spiral" => s.hanger.spiral = b == "1",
                                "show_pot" => s.hanger.show_pot = b == "1",
                                "photo" | "photo_data" if b.len() < 120_000 => {
                                    let old = s.photo.as_deref();
                                    let mut p = Photo {
                                        name: old.map_or(String::new(), |p| p.name.clone()),
                                        data: old.map_or(String::new(), |p| p.data.clone()),
                                        pixels: Rgba::filled(0, 0, [0; 4]),
                                    };
                                    if a == "photo" {
                                        p.name = b.into()
                                    } else {
                                        p.data = b.into()
                                    }
                                    s.photo = Some(Arc::new(p));
                                }
                                "length_mm" => s.length_mm = num(b, 2.0, 1000.0).unwrap_or(s.length_mm),
                                _ => {}
                            }
                        }
                        if d.sections.len() < MAX_SECTIONS {
                            d.sections.push(s);
                        }
                    })
                }
                _ => None,
            };
            skipped += ok.is_none() as usize;
        }
        if d.cords.is_empty() {
            return Err("The design file has no cords in it.".into());
        }
        for s in &mut d.sections {
            // Only sizes that one cord can fill.
            s.mat.along = mat::near(s.mat.along, s.mat.across, mat::SIDE);
            s.mat.bights = mat::near(s.mat.bights, s.mat.leads, mat::BIGHTS);
        }
        let n = d.cords.len();
        d.sections
            .iter_mut()
            .filter(|s| s.is_picture())
            .for_each(|s| s.fit_picture(n));
        for s in d.sections.iter_mut().filter(|s| s.kind == Kind::Friendship) {
            if s.paint.is_empty() || s.grid.is_empty() {
                (s.paint, s.grid) = (vec![TEAL, CREAM], Preset::Chevron.grid(n, 2));
            }
            let most = s.paint.len() as u8 - 1;
            s.grid.iter_mut().flatten().for_each(|c| *c = (*c).min(most));
            s.fit_picture(n);
        }
        d.name = d.name.chars().take(80).collect();
        Ok((d, skipped))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_round_trip() {
        for d in Design::samples() {
            assert_eq!(Design::from_text(&d.to_text()).unwrap(), (d, 0));
        }
        let mut d = Design::default();
        (d.loom.yarn_mm, d.loom.catch) = (2.5, true);
        assert_eq!(Design::from_text(&d.to_text()).unwrap(), (d, 0));
        assert!(Design::from_text("hello").is_err());
    }
}
