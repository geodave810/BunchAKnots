//! What to cut and what to do.

use crate::build::{Model, Use};
use crate::design::{Design, Kind, Section, Shape};

/// Cord to cut: one piece, or a number of pieces alike.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    pub what: String,
    pub rgb: [u8; 3],
    pub mm: f64,
    pub count: usize,
}

impl Cut {
    /// How much to cut: "40 in", or "24 × 8 in".
    pub fn size(&self, inches: bool) -> String {
        let one = cut_size(self.mm, inches);
        if self.count == 1 {
            one
        } else {
            format!("{} × {one}", self.count)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub length_mm: f64,
    /// What the length is measured to, in words, when it isn't the whole piece.
    pub measured: &'static str,
    /// It's a ring to wear: the length is then the width of its band.
    pub ring: bool,
    /// It's a basket, measured by its height and across the top.
    pub basket: bool,
    pub width_mm: f64,
    pub cuts: Vec<Cut>,
    pub total_mm: f64,
    /// How many, their color, and their size.
    pub bead_counts: Vec<(usize, [u8; 3], String)>,
    /// The hole each size needs.
    pub beads: Vec<String>,
    pub steps: Vec<String>,
    /// Friendship patterns, row by row.
    pub charts: Vec<String>,
    pub notes: Vec<String>,
}

/// A length in the units people measure cord in.
pub fn size(mm: f64, inches: bool) -> String {
    if inches {
        format!("{:.1} in", mm / 25.4)
    } else if mm >= 100.0 {
        format!("{:.1} cm", mm / 10.0)
    } else {
        format!("{mm:.0} mm")
    }
}

pub fn cut_size(mm: f64, inches: bool) -> String {
    // Rounded up: to half an inch, or half a centimetre.
    if inches {
        format!("{} in", (mm / 25.4 * 2.0).ceil() / 2.0)
    } else {
        format!("{} cm", (mm / 5.0).ceil() / 2.0)
    }
}

pub fn total_text(mm: f64, inches: bool) -> String {
    if inches {
        format!("{:.1} yards of cord", mm / 914.4)
    } else {
        format!("{:.1} m of cord", mm / 1000.0)
    }
}

/// How to weave with yarn. Said in full the first time only.
const YARN_HOW: &str = "Go over one cord and under the next, the opposite way on every row, and right round the edge cord as you turn. Leave the yarn loose enough that the sides don't pull in.";

fn instruction(s: &Section, n: usize, inches: bool) -> String {
    let (g, m) = s.groups(n);
    let c = s.count;
    let each = if m > 1 {
        format!(" in each of the {m} groups of {g} cords")
    } else {
        String::new()
    };
    let times = |one: &str, many: &str| {
        if c == 1 {
            format!("1 {one}")
        } else {
            format!("{c} {many}")
        }
    };
    match s.kind {
        Kind::FlatBraid if g == 3 => format!("Plait{each}: left cord over the middle, then right cord over the middle. Make {}.", times("crossing", "crossings")),
        Kind::FlatBraid => format!("Braid flat with {g} cords{each}. First cross the pairs from the left edge, left cord over right. Next leave the left cord and cross the pairs after it, right cord over left. Take turns for {}.", times("crossing row", "crossing rows")),
        Kind::RoundBraid => format!("Braid round with {g} cords{each}: half go round one way, half the other, over and under in turn, for {}.", times("crossing", "crossings")),
        Kind::Weave | Kind::Twill | Kind::Basket | Kind::Herringbone | Kind::Diamond => weave(s, g, &each),
        Kind::Mat | Kind::TurksHead => {
            let m = &s.mat;
            let shape = if s.kind == Kind::Mat {
                format!("a mat {} loops across and {} loops down", m.across, m.along)
            } else {
                format!("a ring {} cords wide with {} loops round its edge", m.leads, m.bights)
            };
            let on = if s.kind == Kind::TurksHead && m.worn { "round a jar or tube the size of your wrist" } else { "on a board you can pin it to" };
            let more = if n > 1 { format!(" Then follow it round {} more time{}, keeping the cords side by side and in the same order.", n - 1, if n == 2 { "" } else { "s" }) } else { String::new() };
            let t = if s.kind == Kind::Mat {
                crate::mat::Track::mat(m.across, m.along, 1)
            } else {
                crate::mat::Track::turks_head(m.leads, m.bights, 1, None)
            };
            let turns: Vec<char> = t.turns().iter().map(|&o| if o { 'O' } else { 'U' }).collect();
            let turns: Vec<String> = turns.chunks(5).map(|c| c.iter().collect()).collect();
            let turns = turns.join(" ");
            format!("Lay the first cord out as {shape}, {on}, following the picture. Begin where Show Me How begins. Each time you come to cord already lying there, go over it (O) or under it (U), in this order: {turns}. In the finished piece the cord goes over and under in turn all the way.{more} Work the slack out a little at a time. Sew or glue the ends together underneath.")
        }
        Kind::Friendship => format!("Tie the friendship pattern {}, following the knot chart.", if s.times() == 1 { "once".into() } else { format!("{} times", s.times()) }),
        Kind::Overhand => format!("Tie {}{}, and pull tight.", times("overhand knot", "overhand knots"), if m > 1 { each } else { " with all the cords held together".into() }),
        Kind::Button => format!("Tie on a {} mm button: the two middle cords come up through two of its holes, across the front and down through the other two. The other cords pass behind it.", s.bead_mm),
        Kind::Sliding => format!("Finish off all but the two middle cords at each end. Close the piece into a ring with those cords lying side by side, pointing opposite ways, and tie {} round all four with a separate cord. Knot the end of each pair. Pull the pairs to tighten it, and slide it apart to take it off.", times("square knot", "square knots")),
        Kind::Square => format!("Tie {} round the {}{each}. Start each knot with the same cord in front.", times("square knot", "square knots"), if g == 3 { "middle cord".into() } else { format!("{} middle cords", g - 2) }),
        Kind::Spiral => format!("Tie {}{each}, always starting with the cord on the left. Let the work twist as you go.", times("half knot", "half knots")),
        Kind::AltSquare => format!("Tie {} of square knots, 4 cords to a knot. On every second row leave 2 cords at the left, so the knots sit between the ones above.", times("row", "rows")),
        Kind::LarksHead => format!("With the left cord, tie {} round the other {}{each}: over and through, then under and through.", times("lark's head knot", "lark's head knots"), g - 1),
        Kind::HitchBar => format!(
            "Make {}: hold the outside cord {} and tie two half hitches round it with each of the others. {}",
            times("half-hitch bar", "half-hitch bars"),
            if s.slanted { "slanting across" } else { "straight across" },
            match s.dir {
                crate::Dir::ZigZag => "Start from the left, then go back and forth.",
                crate::Dir::Right => "Go from left to right each time.",
                crate::Dir::Left => "Go from right to left each time.",
            }
        ),
        Kind::Hanger => {
            let h = &s.hanger;
            let knots = if h.spiral { times("half knot, always from the left, so it spirals", "half knots, always from the left, so they spiral") } else { times("square knot", "square knots") };
            let l = size(h.loose_mm, inches);
            format!(
                "Divide the cords into {m} arms of 4. On each arm leave {l} loose, tie {knots}, and leave {l} loose again. Then make a net for a pot about {} across, with {}: tie 2 cords from each arm to 2 from the next with a square knot, the first row about {} below the arms{}. Gather all the cords under the pot.",
                size(h.pot_mm, inches),
                if h.net == 1 { "1 row of knots".into() } else { format!("{} rows of knots", h.net) },
                size(h.tall_mm * 0.8 / (h.net as f64 + 0.25), inches),
                if h.net > 1 { format!(" and each row {} below the last", size(h.tall_mm / (h.net as f64 + 0.25), inches)) } else { String::new() }
            )
        }
        Kind::BasketBase => format!(
            "Cross {} spokes over {} others in the middle. Each one is two of the side stakes. Twine round the four arms twice with {} weavers, then round the spokes two at a time, and then one at a time as they spread out like a wheel. Go on until the base is about {} across. Wet the spokes and bend them up{}.",
            n / 4,
            n / 4,
            if s.rgb == s.rgb2 { format!("two {}", color_name(s.rgb)) } else { format!("a {} and a {}", color_name(s.rgb), color_name(s.rgb2)) },
            size(s.basket.wide_mm, inches),
            if s.basket.lean >= 5.0 { ", leaning out a little" } else { "" }
        ),
        Kind::BasketWeave => format!(
            "Weave {} with two weavers, {}. Each goes outside one stake and inside the next, and the second does the opposite of the first. Let them follow each other round, and push every row down.",
            times("row", "rows"),
            if s.rgb == s.rgb2 { format!("both {}", color_name(s.rgb)) } else { format!("{} and {}", color_name(s.rgb), color_name(s.rgb2)) }
        ),
        Kind::BasketTwine => format!(
            "Twine {} with two weavers, {}: one outside each stake and one inside, twisting round each other before the next stake.",
            times("row", "rows"),
            if s.rgb == s.rgb2 { format!("both {}", color_name(s.rgb)) } else { format!("{} and {}", color_name(s.rgb), color_name(s.rgb2)) }
        ),
        Kind::BasketBorder => "Wet the stakes again. Fold each one down behind the next, out in front of the one after, and in. Tuck the last ones under the first. Let it dry, then trim the ends inside.".into(),
        Kind::RopeBowl => format!(
            "Curl the end of the rope into a tight coil and sew through it. Lay the rope round and round, sewing each turn to the last one, until the base is about {} across. Then lay each turn on top of the one before{}, until it is about {} tall. Taper the end and sew it down.",
            size(s.basket.wide_mm, inches),
            if s.basket.lean >= 5.0 { ", and a little further out" } else { "" },
            size(s.basket.tall_mm, inches)
        ),
        Kind::NetBag => format!(
            "Work in the round, {} knots to a row. Tie a square knot with each 4 cords, about {} below where they start. Then tie {}: 2 cords from one knot and 2 from the next, each row about {} below the last. Gather all the cords at the bottom. It comes out about {} wide lying flat, and {} tall.",
            n / 4,
            size(crate::build::BAG_NECK * s.bag.wide_mm / std::f64::consts::PI, inches),
            times("row of net", "rows of net"),
            size(s.bag.tall_mm * 0.86 / c as f64, inches),
            size(s.bag.wide_mm, inches),
            size(s.bag.tall_mm, inches)
        ),
        Kind::Yarn => {
            let rows = times("row", "rows");
            let end = YARN_HOW;
            let shape = match s.shape {
                Shape::Up => "a triangle with its point at the top",
                Shape::Down => "a triangle with its point at the bottom",
                Shape::Diamond => "a diamond",
                _ => "",
            };
            let (a, b) = (color_name(s.rgb), color_name(s.rgb2));
            match s.shape {
                Shape::Picture => format!("Weave the picture in {rows}, following the weaving chart. Give each patch of color a yarn of its own, and turn it back where the next color begins. {end}"),
                _ if s.shape == Shape::Plain || n < 6 => format!("Weave {rows} of {a} yarn across all {n} cords. {end}"),
                Shape::Slope => format!("Weave {rows} with two yarns, {a} on the left and {b} on the right. Move the place where they meet from the left side to the right, a cord or so at a time. {end}"),
                _ => format!("Weave {rows} with three yarns: {b} in the middle, and a {a} one on each side. Change where they meet a little at a time, to make {shape}. {end}"),
            }
        }
        Kind::Soumak => format!(
            "Work {} of soumak in {} yarn: over 2 cords forward, back behind 1, and out to the front above the last stitch. Go the other way on every row, so that two rows look like a braid.",
            times("row", "rows"),
            color_name(s.rgb)
        ),
        Kind::Fringe => {
            let trim = match s.shape {
                Shape::Down => " Trim them to a point in the middle.",
                Shape::Up => " Trim them shorter in the middle.",
                Shape::Slope => " Trim them on a slant.",
                _ => " Trim them straight.",
            };
            format!(
                "Knot {} of {} fringe, a piece to every 2 cords: middle across the front, ends round behind and out between the two cords. Start every second row one cord in. Let about {} hang down.{trim}",
                times("row", "rows"),
                color_name(s.rgb),
                size(s.length_mm, inches)
            )
        }
        Kind::Beads => format!("Add {} ({} mm{}){each}: {}.", times("bead", "beads"), s.bead_mm, s.photo.as_ref().map_or(String::new(), |p| format!(" {}", bead_name(&p.name))), if g > 2 { "middle cords through it, outside cords round it" } else { "all the cords go through it" }),
        Kind::Wrap => format!("Bunch all the cords together and wind a separate cord round them {}. Tuck in both ends.", if c == 1 { "once".into() } else { format!("{c} times") }),
        Kind::Loose => format!("Leave {} of loose cord.", size(s.length_mm, inches)),
    }
}

/// A bead photo's name in words: "RoseQuartz-oval" is "rose quartz oval".
pub fn bead_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim_end_matches("-round").chars() {
        match c {
            '-' | '_' => out.push(' '),
            c if c.is_uppercase() => {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.extend(c.to_lowercase());
            }
            c => out.push(c),
        }
    }
    out
}

/// A plain name for a color, for written instructions.
pub fn color_name(c: [u8; 3]) -> &'static str {
    let [r, g, b] = c.map(|v| v as f64 / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let (light, sat) = ((hi + lo) / 2.0, if hi > 0.0 { (hi - lo) / hi } else { 0.0 });
    if sat < 0.12 {
        return match light {
            l if l > 0.88 => "white",
            l if l < 0.16 => "black",
            l if l > 0.6 => "light gray",
            _ => "gray",
        };
    }
    if light < 0.1 {
        return "black";
    }
    let d = hi - lo;
    let hue = 60.0
        * if hi == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if hi == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
    if sat < 0.3 && light > 0.7 && (15.0..75.0).contains(&hue) {
        return "cream";
    }
    match hue {
        h if !(12.0..345.0).contains(&h) => {
            if light > 0.68 {
                "pink"
            } else {
                "red"
            }
        }
        h if h < 34.0 => {
            if light < 0.36 {
                "brown"
            } else if light > 0.72 {
                "peach"
            } else {
                "orange"
            }
        }
        h if h < 48.0 && sat < 0.5 && light > 0.45 => "tan",
        h if h < 48.0 && light > 0.35 && light < 0.72 => "gold",
        h if h < 68.0 => {
            if light < 0.35 {
                "olive"
            } else {
                "yellow"
            }
        }
        h if h < 165.0 => {
            if light < 0.25 {
                "dark green"
            } else if light > 0.65 {
                "light green"
            } else {
                "green"
            }
        }
        h if h < 195.0 => {
            if light > 0.6 {
                "aqua"
            } else {
                "teal"
            }
        }
        h if h < 252.0 => {
            if light < 0.33 {
                "navy"
            } else if light > 0.65 {
                "light blue"
            } else {
                "blue"
            }
        }
        h if h < 295.0 => {
            if light > 0.7 {
                "lavender"
            } else {
                "purple"
            }
        }
        _ => {
            if light > 0.6 {
                "pink"
            } else {
                "magenta"
            }
        }
    }
}

fn weave(s: &Section, g: usize, each: &str) -> String {
    use crate::Colors;
    let rows = s.kind.counted(s.count);
    let how = match s.kind {
        Kind::Twill => "over two, under two, moving one cord along on every row",
        Kind::Herringbone => "over two, under two, moving one cord along on every row, out from the middle to both edges",
        Kind::Diamond => "over two, under two, moving one cord along on every row, then turning back the other way when a diamond is half made (Show Me How gives each row)",
        Kind::Basket => "over two, under two, making two rows the same and then swapping",
        _ => "over one, under one, the opposite way on every row",
    };
    let end = "Always take the weaving cord round the edge cord as you turn, and push each row up against the last.";
    if !s.two_wefts() {
        return format!(
            "Weave the left outside cord across the other {}{each}, back and forth: {how}. Make {rows}. {end}",
            g - 1
        );
    }
    let b = s.band.max(1);
    let turns = match s.colors {
        Colors::Bands if b == 1 => "They take turns, a row each.".to_string(),
        Colors::Bands => format!("They take turns, {b} rows each."),
        Colors::Columns => "They take turns, a row each, so each color lines up into stripes along the band.".into(),
        _ => format!("They take turns, a row each. After every {} rows, use the same cord twice running, so the colors swap places.", 2 * b),
    };
    format!(
        "Weave with the two outside cords across the {} in the middle{each}: {how}. {turns} Make {rows}. {end}",
        g - 2
    )
}

impl Design {
    pub fn report(&self, m: &Model, inches: bool) -> Report {
        let mut r = Report {
            length_mm: m.length(),
            width_mm: m.width(),
            ..Report::default()
        };
        let n = self.cords.len();
        let more = (1.0 + self.adjust_pct / 100.0).max(0.3) * (1.0 + self.extra_pct / 100.0);
        // Once a hanger's cords are bunched, nobody can tell which is which, so
        // they're all cut long enough for either end to do the tying.
        let hanger = m.arrive.len() == self.sections.len()
            && self
                .sections
                .iter()
                .enumerate()
                .any(|(i, s)| matches!(s.kind, Kind::Hanger | Kind::NetBag) && !m.skipped.contains(&i));
        let longest = m.strands[..n].iter().map(|s| s.length()).fold(0.0, f64::max);
        let used = |i: usize| if hanger { longest } else { m.strands[i].length() } * more;
        if hanger {
            r.notes.push("All the hanging cords are cut the same, so any of them can do the tying. Some will have cord to spare at the end.".into());
        }
        if self
            .sections
            .iter()
            .enumerate()
            .any(|(i, s)| s.kind.with_yarn() && !m.skipped.contains(&i))
        {
            r.notes.push(format!("The weaving yarn is drawn and measured as thick as the hanging cords ({} mm). Thinner yarn needs more rows, or a few strands held together.", self.cord_mm));
        }
        for (i, s) in self.sections.iter().enumerate() {
            if s.kind == Kind::NetBag && !m.skipped.contains(&i) {
                let hole = 4.0 * s.bag.wide_mm / n as f64 * 2.0;
                r.notes.push(format!("The net's holes are about {} across when it's full, so small things can fall through. More cords or more rows make them smaller.", size(hole, inches)));
            }
        }
        let mat = self
            .sections
            .iter()
            .enumerate()
            .find(|(i, s)| s.kind.whole() && !m.skipped.contains(i))
            .map(|x| x.1);
        let bowl = mat.filter(|s| s.kind == Kind::RopeBowl);
        r.basket = bowl.is_some() || self.on_basket();
        if bowl.is_some() {
            for (i, &rgb) in self.cords.iter().enumerate() {
                r.cuts.push(Cut {
                    what: if n == 1 {
                        format!("Rope ({})", total_text(used(i), inches).replace(" of cord", ""))
                    } else {
                        format!("Rope {} from the middle", i + 1)
                    },
                    rgb,
                    mm: used(i) + 2.0 * self.ends_mm,
                    count: 1,
                });
            }
        } else if self.on_basket() {
            // All as long as the longest, by color.
            let mm = 2.0 * longest * more + 2.0 * self.ends_mm;
            for i in 0..n {
                if self.partner(i).is_some_and(|j| j < i) {
                    continue;
                }
                match r.cuts.iter_mut().find(|c| c.rgb == self.cords[i]) {
                    Some(c) => c.count += 1,
                    None => r.cuts.push(Cut {
                        what: "Spokes, side to side".into(),
                        rgb: self.cords[i],
                        mm,
                        count: 1,
                    }),
                }
            }
        } else if mat.is_some() {
            if self.one_color() {
                let mm = m.strands[..n].iter().map(|s| s.length()).sum::<f64>() * more + 2.0 * self.ends_mm;
                let what = if n == 1 {
                    "One cord".into()
                } else {
                    format!("One cord, laid {n} times round")
                };
                r.cuts.push(Cut {
                    what,
                    rgb: self.cords[0],
                    mm,
                    count: 1,
                });
            } else {
                for i in 0..n {
                    r.cuts.push(Cut {
                        what: format!("Pass {}", i + 1),
                        rgb: self.cords[i],
                        mm: used(i) + 2.0 * self.ends_mm,
                        count: 1,
                    });
                }
            }
        }
        for i in 0..if mat.is_some() || self.on_basket() { 0 } else { n } {
            match self.partner(i) {
                None => r.cuts.push(Cut {
                    what: format!("Cord {} from the left", i + 1),
                    rgb: self.cords[i],
                    mm: used(i) + 2.0 * self.ends_mm,
                    count: 1,
                }),
                Some(j) if j > i => {
                    r.cuts.push(Cut {
                        what: format!(
                            "Cord {} (folded: {} and {} from the left)",
                            r.cuts.len() + 1,
                            i + 1,
                            j + 1
                        ),
                        rgb: self.cords[i],
                        mm: used(i) + used(j) + 2.0 * self.ends_mm,
                        count: 1,
                    });
                    if self.cords[i] != self.cords[j] && !r.notes.iter().any(|t| t.starts_with("Each folded")) {
                        r.notes.push(
                            "Each folded cord is one piece, so both halves of a pair should be the same color.".into(),
                        );
                    }
                }
                _ => {}
            }
        }
        // Separate pieces: strands with the same number are cut as one.
        let mut pieces: Vec<(usize, [u8; 3], f64)> = Vec::new();
        // Yarn by color, and fringes by section and how many.
        let mut yarn: Vec<([u8; 3], f64, usize)> = Vec::new();
        let mut fringes: Vec<(usize, [u8; 3], f64, usize)> = Vec::new();
        for s in m.strands.iter().filter(|s| s.extra) {
            match s.job {
                Use::Tie => {}
                Use::Weave => {
                    let mm = s.length() * more + 200.0;
                    match yarn.iter_mut().find(|y| y.0 == s.rgb) {
                        Some(y) => (y.1, y.2) = (y.1 + mm, y.2 + 1),
                        None => yarn.push((s.rgb, mm, 1)),
                    }
                    continue;
                }
                Use::Stitch => {
                    r.notes.push(format!(
                        "You also need about {} of strong thread, and a needle. Work with an arm's length at a time.",
                        total_text(s.length() * more, inches).replace(" of cord", "")
                    ));
                    continue;
                }
                Use::Fringe(i) => {
                    let mm = s.length() * (1.0 + self.adjust_pct / 100.0).max(0.3) + 20.0;
                    match fringes.iter_mut().find(|f| f.0 == i) {
                        Some(f) => (f.2, f.3) = (f.2.max(mm), f.3 + 1),
                        None => fringes.push((i, s.rgb, mm, 1)),
                    }
                    continue;
                }
            }
            let Some(p) = s.piece else { continue };
            match pieces.iter_mut().find(|x| x.0 == p) {
                Some(x) => x.2 += s.length(),
                None => pieces.push((p, s.rgb, s.length())),
            }
        }
        for (k, (_, rgb, mm)) in pieces.into_iter().enumerate() {
            // Room to hold and pull each end.
            r.cuts.push(Cut {
                what: format!("Separate cord {}", k + 1),
                rgb,
                mm: mm * more + 160.0,
                count: 1,
            });
        }
        for (rgb, mm, lengths) in yarn {
            r.cuts.push(Cut {
                what: format!(
                    "{} ({}{})",
                    if self.on_basket() { "Weavers" } else { "Weaving yarn" },
                    total_text(mm, inches).replace(" of cord", ""),
                    if lengths == 1 {
                        String::new()
                    } else {
                        format!(", in {lengths} lengths")
                    }
                ),
                rgb,
                mm,
                count: 1,
            });
        }
        for (i, rgb, mm, count) in fringes {
            r.cuts.push(Cut {
                what: format!("Fringe pieces, section {}", i + 1),
                rgb,
                mm,
                count,
            });
        }
        // Folded cords cut alike are one line in the list.
        let mut cuts: Vec<Cut> = Vec::new();
        let mut first = 1;
        for (k, c) in std::mem::take(&mut r.cuts).into_iter().enumerate() {
            match cuts.last_mut() {
                Some(l)
                    if c.what.contains("(folded")
                        && l.what.contains("folded")
                        && l.rgb == c.rgb
                        && cut_size(l.mm, inches) == cut_size(c.mm, inches) =>
                {
                    l.count += 1;
                    l.mm = l.mm.max(c.mm);
                    l.what = format!("Cords {first} to {}, each folded in half", k + 1);
                }
                _ => {
                    first = k + 1;
                    cuts.push(c);
                }
            }
        }
        r.cuts = cuts;
        r.total_mm = r.cuts.iter().map(|c| c.mm * c.count as f64).sum();

        let mut beads: Vec<(f64, [u8; 3], usize, usize, String)> = Vec::new(); // size, color, cords through, how many
        for s in self.sections.iter().filter(|s| s.kind == Kind::Beads) {
            let (g, k) = s.groups(n);
            if k == 0 {
                continue;
            }
            let through = if g > 2 { g - 2 } else { g };
            // The smallest round hole that many cords fit through.
            let hole = match through {
                1 => 1.0,
                2 => 2.0,
                3 => 2.155,
                4 => 2.414,
                _ => 1.0 + 1.1 * (through as f64).sqrt() * 0.95,
            } * self.cord_mm;
            let more = s.count as usize * k;
            let stone = s
                .photo
                .as_ref()
                .map_or(String::new(), |p| format!("{} ", bead_name(&p.name)));
            match beads
                .iter_mut()
                .find(|b| (b.0, b.1, b.2) == (s.bead_mm, s.rgb, through) && b.4 == stone)
            {
                Some(b) => b.3 += more,
                None => beads.push((s.bead_mm, s.rgb, through, more, stone)),
            }
            let holes = format!(
                "{} mm bead: the hole must be about {hole:.1} mm or more ({through} cord{} through it)",
                s.bead_mm,
                if through == 1 { "" } else { "s" }
            );
            if !r.beads.contains(&holes) {
                r.beads.push(holes);
            }
            if hole > s.bead_mm * 0.6 {
                r.notes.push(format!("A {} mm bead is unlikely to have a {hole:.1} mm hole. Use a bigger bead, thinner cord or fewer cords in the middle.", s.bead_mm));
            }
        }
        r.bead_counts = beads
            .iter()
            .map(|b| {
                (
                    b.3,
                    b.1,
                    format!("{} mm {}bead{}", b.0, b.4, if b.3 == 1 { "" } else { "s" }),
                )
            })
            .collect();
        if self.sections.iter().any(|s| s.photo.is_some()) {
            r.notes.push(
                "Stone beads are often drilled at only about 1 mm. Check the hole before you buy, or use thinner cord."
                    .into(),
            );
        }
        for s in self.sections.iter().filter(|s| s.kind == Kind::Button) {
            let mm = s.bead_mm.max(3.6 * self.cord_mm);
            r.bead_counts
                .push((1, s.rgb, format!("{mm} mm button with four holes")));
            r.beads.push(format!(
                "{mm} mm button: each hole must be about {:.1} mm or more",
                self.cord_mm
            ));
        }
        let fastener = self
            .sections
            .iter()
            .rev()
            .find(|s| matches!(s.kind, Kind::Button | Kind::Beads));
        if self.top == crate::Top::Loop {
            match fastener {
                Some(s) if self.loop_mm < s.bead_mm => r.notes.push(format!("The loop is {:.0} mm wide, too small for the {:.0} mm button or bead at the end. Make it about {:.0} mm.", self.loop_mm, s.bead_mm, s.bead_mm + 1.0)),
                Some(s) if self.loop_mm > s.bead_mm * 1.5 => r.notes.push(format!("The loop is {:.0} mm wide, so the {:.0} mm button or bead at the end could slip out. Make it about {:.0} mm.", self.loop_mm, s.bead_mm, s.bead_mm + 1.0)),
                None => r.notes.push("A starting loop needs a button or a bead near the other end to fasten it.".into()),
                _ => {}
            }
        }
        for (i, s) in self.sections.iter().enumerate().filter(|(_, s)| s.pictured()) {
            r.charts.push(format!("Weaving chart for section {}", i + 1));
            r.charts
                .push("How many cords each color crosses, counted from the left on every row.".into());
            let mut at = 0;
            for same in s.grid.chunk_by(|a, b| a == b) {
                let runs = same[0].chunk_by(|a, b| a == b);
                let list: Vec<String> = runs
                    .map(|c| format!("{} {}", c.len(), color_name(s.paint[c[0] as usize])))
                    .collect();
                let rows = match same.len() {
                    1 => format!("Row {}", at + 1),
                    n => format!("Row {} to {}", at + 1, at + n),
                };
                r.charts.push(format!("{rows}: {}", list.join(", ")));
                at += same.len();
            }
        }
        for (i, c) in &m.charts {
            let name = |c: [u8; 3]| color_name(c);
            let start: Vec<&str> = m.arrive[*i].iter().map(|&c| name(self.cords[c])).collect();
            r.charts.push(format!("Knot chart for section {}", i + 1));
            r.charts
                .push(format!("Lay the cords out from the left: {}.", start.join(", ")));
            r.charts
                .push("F: the left cord ties twice round the right one, and ends on the right.".into());
            r.charts
                .push("B: the right cord ties twice round the left one, and ends on the left.".into());
            if c.rows.iter().flatten().any(|k| *k == crate::Knot::FB) {
                r.charts
                    .push("FB: the left cord ties once each way, and comes back to the left.".into());
            }
            if c.rows.iter().flatten().any(|k| *k == crate::Knot::BF) {
                r.charts
                    .push("BF: the right cord ties once each way, and comes back to the right.".into());
            }
            for (k, row) in c.rows.iter().take(c.period).enumerate() {
                let lead = if k % 2 == 1 { "(leave 1)  " } else { "" };
                r.charts.push(format!(
                    "Row {}: {lead}{}",
                    k + 1,
                    row.iter().map(|k| k.short()).collect::<Vec<_>>().join("  ")
                ));
            }
            if c.period < c.rows.len() {
                r.charts.push(format!(
                    "Then start again from row 1, until you have tied {} rows.",
                    c.rows.len()
                ));
            }
            if !c.wrong.is_empty() {
                r.notes.push(format!("{} of the {} knots in section {} can't be the color in the picture, because neither cord there has it. They're marked in the grid.", c.wrong.len(), c.rows.iter().map(Vec::len).sum::<usize>(), i + 1));
            }
        }
        for s in self
            .sections
            .iter()
            .filter(|s| s.kind == Kind::Friendship && s.times() < s.count as usize)
        {
            r.notes.push(format!(
                "The pattern is tied {} times, the most that fits in one section. Copy the section to go on.",
                s.times()
            ));
        }
        if let Some(s) = mat.filter(|s| s.kind == Kind::TurksHead && s.mat.worn) {
            r.ring = true;
            r.notes.push("There is nothing to undo on this bracelet, so it has to slip over your hand. Leave it loose, put it on, and then work the slack out.".into());
            let inside = (m.width() - 4.2 * self.cord_mm).max(0.0) * std::f64::consts::PI;
            if inside > s.mat.wrist_mm * 1.12 {
                r.notes.push(format!("This many loops and cords can't be made smaller than about {} round. Use fewer loops, fewer passes or thinner cord.", size(inside, inches)));
            }
        }
        let sliding = self.sections.iter().any(|s| s.kind == Kind::Sliding);
        r.measured = match (m.worn_end.is_some(), sliding) {
            (true, true) => " to the end of the sliding knot",
            (true, false) => " from the loop to where it fastens",
            _ => "",
        };
        if sliding && m.worn_end.is_some() {
            if self.top != crate::Top::Loose {
                r.notes
                    .push("A sliding knot needs loose cords at both ends, so start the piece with loose ends.".into());
            } else if self.ends_mm < 100.0 {
                r.notes
                    .push("For a sliding knot, leave at least 10 cm (4 in) loose at each end.".into());
            }
        }
        r.notes.dedup();
        if self.on_dowel() {
            r.steps
                .push("Fold each long cord in half and hang it on the dowel with a lark's head knot.".into());
        }
        if self.on_ring() {
            r.steps.push(format!(
                "Fold each long cord in half through a ring about {} across, and even up the ends.",
                size(self.ring_mm, inches)
            ));
        }
        if self.top == crate::Top::Loop && n % 2 == 0 {
            r.steps.push(format!(
                "Fold the long cords in half together, leaving a loop {:.0} mm wide at the top.",
                self.loop_mm
            ));
        }
        if self.on_ring() || self.on_handles() {
            // Wide enough for its folded cords side by side.
            let pairs = if self.on_ring() { n / 2 } else { n / 4 };
            let need = 1.24 * pairs as f64 * self.cord_mm;
            if self.ring_mm * 1.11 < need {
                r.notes.push(format!(
                    "The folded cords don't fit side by side on a {} ring. Use one about {} across inside.",
                    size(self.ring_mm, inches),
                    size(need, inches)
                ));
            }
        }
        if self.on_basket() {
            r.notes.push("Round reed or cane is sold for baskets, in about these thicknesses. Soak it until it bends easily. Stiff rope works too, but the sides need holding up until the border is done.".into());
            if !self.sections.iter().any(|s| s.kind == Kind::BasketBorder) {
                r.notes
                    .push("Nothing holds the last row yet. Add a folded border to finish the rim.".into());
            }
            let across = 2.0
                * m.strands[..n]
                    .iter()
                    .flat_map(|s| &s.pts)
                    .filter(|p| p[1] > -1.5 * self.cord_mm)
                    .map(|p| p[0].hypot(p[2]))
                    .fold(0.0, f64::max);
            let want = self.sections[0].basket.wide_mm;
            if (across - want).abs() > 0.15 * want + 3.0 * self.cord_mm {
                r.notes.push(format!(
                    "With {n} stakes of {} mm, the base comes out about {} across, not {}.",
                    self.cord_mm,
                    size(across, inches),
                    size(want, inches)
                ));
            }
        }
        if self.on_handles() {
            r.steps.push(format!(
                "Fold each long cord in half through a ring about {} across: half of them on one ring, and half on another.",
                size(self.ring_mm, inches)
            ));
        } else if self.top == crate::Top::Handles {
            r.notes.push(
                "Two ring handles only work when the first section is a net bag, so the cords start loose.".into(),
            );
        }
        for (i, s) in self.sections.iter().enumerate() {
            let astray = s.kind.basket() != self.on_basket() && !self.sections.iter().any(|s| s.kind.whole());
            if m.skipped.contains(&i) && s.groups(n).1 > 0 && (astray || self.on_basket()) {
                let what = s.kind.label().to_lowercase();
                r.notes.push(if s.kind == Kind::BasketBase {
                    "A basket has one base, and it comes first.".into()
                } else if !s.kind.basket() {
                    format!("A basket is made only of basket sections, so {what} was left out.")
                } else if self.on_basket() {
                    format!("The border finishes a basket, so {what} after it was left out.")
                } else {
                    format!("A basket starts with a base, so {what} was left out.")
                });
            } else if m.skipped.contains(&i) && s.groups(n).1 > 0 && self.sections.iter().any(|s| s.kind.whole()) {
                r.notes.push(format!(
                    "This is a whole piece in itself, so {} was left out.",
                    s.kind.label().to_lowercase()
                ));
            } else if m.skipped.contains(&i) && s.kind.whole() {
                r.notes.push("This can have 1 to 6 cords.".into());
            } else if m.skipped.contains(&i) && s.groups(n).1 > 0 {
                r.notes.push(format!(
                    "{} comes after the sliding knot, so it was left out. The sliding knot must be last.",
                    s.kind.label()
                ));
            } else if let Some(rule) = s.kind.cord_rule().filter(|_| m.skipped.contains(&i)) {
                r.notes.push(format!(
                    "A {} needs {}, so it was left out.",
                    s.kind.label().to_lowercase(),
                    rule.3
                ));
            } else if m.skipped.contains(&i) {
                r.notes.push(format!(
                    "{} needs at least {} cords, so it was left out.",
                    s.kind.label(),
                    s.min_cords()
                ));
            } else {
                let mut t = instruction(s, n, inches);
                if s.kind == Kind::Yarn && r.steps.iter().any(|t| t.contains(YARN_HOW)) {
                    t = t.replace(YARN_HOW, "Go over and under as before.");
                }
                r.steps.push(t);
            }
        }
        if self.top != crate::Top::Loose && n % 2 == 1 && mat.is_none() {
            r.notes
                .push("Folded cords come in pairs, so a dowel or a starting loop needs an even number.".into());
        }
        r
    }

    /// Sets how many times section `i` is repeated, so the piece is as near as
    /// it can be to `want` mm long.
    pub fn fit_length(&mut self, i: usize, want: f64) {
        let Some(s) = self.sections.get_mut(i) else { return };
        if s.kind == Kind::Loose {
            let now = s.length_mm;
            let len = self.build_with(0).length();
            self.sections[i].length_mm = (now + want - len).clamp(2.0, 1000.0);
            return;
        }
        if matches!(s.kind, Kind::Button | Kind::BasketBase | Kind::BasketBorder) || s.kind.whole() {
            return;
        }
        let len = |d: &mut Design, c: u32| {
            d.sections[i].count = c;
            d.build_with(0).length()
        };
        let (a, b) = (len(self, 2), len(self, 12));
        let each = ((b - a) / 10.0).max(1e-6);
        let c = (2.0 + (want - a) / each)
            .round()
            .clamp(1.0, crate::design::MAX_COUNT as f64);
        self.sections[i].count = c as u32;
    }
}

impl Report {
    /// The finished size, in words.
    pub fn finished(&self, inches: bool) -> String {
        let (long, wide) = (size(self.length_mm, inches), size(self.width_mm, inches));
        if self.basket {
            format!("{long} tall, {wide} across the top")
        } else if self.ring {
            format!("a band {long} wide, {wide} across the ring")
        } else {
            format!("{long} long{}, {wide} wide", self.measured)
        }
    }
    pub fn text(&self, name: &str, inches: bool) -> String {
        let mut t = format!("{name}\n\nFinished: {}\n\nCut:\n", self.finished(inches));
        for c in &self.cuts {
            t += &format!("  {}: {}\n", c.what, c.size(inches));
        }
        t += &format!("  Total: {}\n", total_text(self.total_mm, inches));
        if !self.beads.is_empty() {
            t += "\nBeads:\n";
            self.bead_counts
                .iter()
                .for_each(|(n, c, mm)| t += &format!("  {n} × {mm}, color #{:02x}{:02x}{:02x}\n", c[0], c[1], c[2]));
            self.beads.iter().for_each(|b| t += &format!("  {b}\n"));
        }
        t += "\nSteps:\n";
        self.steps
            .iter()
            .enumerate()
            .for_each(|(i, s)| t += &format!("  {}. {s}\n", i + 1));
        if !self.charts.is_empty() {
            t += "\n";
            self.charts.iter().for_each(|s| t += &format!("  {s}\n"));
        }
        if !self.notes.is_empty() {
            t += "\nNotes:\n";
            self.notes.iter().for_each(|s| t += &format!("  {s}\n"));
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tying_cords_need_more_than_core_cords() {
        let d = Design {
            sections: vec![Section {
                count: 20,
                ..Section::new(Kind::Square)
            }],
            ..Design::default()
        };
        let m = d.build();
        let l: Vec<f64> = m.strands.iter().map(|s| s.length() / m.length()).collect();
        println!("square knots, cord used per length: {l:.2?}");
        assert!(l[1] < 1.1 && l[2] < 1.1, "core cords run straight: {l:?}");
        assert!(
            l[0] > 2.5 && l[0] < 7.0 && l[3] > 2.5 && l[3] < 7.0,
            "tying cords: {l:?}"
        );
    }

    #[test]
    fn fits_a_length() {
        for name in [
            "Woven band",
            "Five-strand flat braid",
            "Twill band",
            "Herringbone band",
            "Spiral bracelet",
            "Loop and button bracelet",
        ] {
            let mut d = Design::samples().into_iter().find(|d| d.name == name).unwrap();
            let k = (0..d.sections.len()).max_by_key(|&k| d.sections[k].count).unwrap();
            d.fit_length(k, 175.0);
            let l = d.build().length();
            assert!((l - 175.0).abs() < 6.0, "{}: {l}", d.name);
        }
    }

    #[test]
    fn colors_have_plain_names() {
        use crate::design::*;
        let names = [CREAM, TEAL, RUST, NAVY, GOLD, SAGE, [255; 3], [10; 3], [220, 30, 40]].map(color_name);
        assert_eq!(
            names,
            ["cream", "teal", "orange", "navy", "gold", "green", "white", "black", "red"]
        );
    }

    /// Any cord of a hanger can end up doing the tying.
    #[test]
    fn hanger_cords_are_cut_alike() {
        let d = Design::samples().into_iter().find(|d| d.on_ring()).unwrap();
        let m = d.build();
        let r = d.report(&m, true);
        let main: Vec<f64> = r
            .cuts
            .iter()
            .filter(|c| c.what.contains("folded"))
            .flat_map(|c| vec![c.mm; c.count])
            .collect();
        let longest = m.strands[..16].iter().map(|s| s.length()).fold(0.0, f64::max);
        assert_eq!(main.len(), 8);
        assert!(main.iter().all(|mm| *mm >= 2.0 * longest && *mm == main[0]), "{main:?}");
    }

    #[test]
    fn folded_cords_are_one_piece() {
        let d = Design::samples().into_iter().find(|d| d.on_dowel()).unwrap();
        let r = d.report(&d.build(), true);
        assert_eq!(r.cuts.iter().map(|c| c.count).sum::<usize>(), d.cords.len() / 2);
    }
}
