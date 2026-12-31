//! A hanging turned into passes for the loom machine.
//!
//! The loom pulls every yarn right across, always from left to right, so a
//! row in two colors is two passes. A yarn shows in front of the cords that
//! are pushed back, and lies hidden behind the others.

use crate::build::YARN_GAP;
use crate::design::{Design, Kind, Section};
use crate::machine::Machine;
use crate::report::{color_name, size};

/// Yarns loaded at once.
pub const COLORS: usize = 4;
pub const CORDS: usize = 24;
/// The thickest yarn the loom takes.
pub const MAX_YARN_MM: f64 = 2.5;
/// The cords are this far apart on the loom.
pub const CORD_GAP_MM: f64 = 8.4;
/// Each pass's loop hangs this far past the right edge.
pub const LOOP_MM: f64 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loom {
    pub yarn_mm: f64,
    /// How much cloth one row makes. Each pass lays two strands.
    pub row_mm: f64,
    /// Most cords in a row that a yarn may run loose behind.
    pub loose: u32,
    /// Bring a yarn over a cord wherever it would run loose for longer.
    pub catch: bool,
}

impl Default for Loom {
    fn default() -> Self {
        Loom {
            yarn_mm: 2.0,
            row_mm: 4.0,
            loose: 3,
            catch: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    /// From 1. The two passes of a two-color row have the same number.
    pub row: usize,
    /// From 1 to 4.
    pub color: usize,
    pub rgb: [u8; 3],
    /// The cords to push back, from the left.
    pub back: Vec<bool>,
    /// Which of those only catch down a loose yarn.
    pub caught: Vec<bool>,
}

impl Pass {
    /// The most cords in a row that the yarn crosses without changing sides,
    /// in front (`true`) or behind.
    pub fn longest(&self, front: bool) -> usize {
        self.back.split(|&b| b != front).map(<[bool]>::len).max().unwrap_or(0)
    }
}

/// Where handwork comes among the woven rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Before,
    Between,
    After,
}

impl Place {
    fn key(self) -> &'static str {
        match self {
            Place::Before => "before",
            Place::Between => "between",
            Place::After => "after",
        }
    }
}

/// Handwork that moves the weaving down, for measuring.
#[derive(Clone, Debug, PartialEq)]
pub struct Hand {
    pub section: usize,
    pub what: String,
    /// From the drawing, until it's been measured.
    pub guess_mm: f64,
}

/// The handwork above and between the woven rows.
pub fn handwork(d: &Design) -> Vec<Hand> {
    let Some(last) = d.sections.iter().rposition(|s| s.kind == Kind::Yarn) else {
        return vec![];
    };
    let by_hand: Vec<usize> = (0..last).filter(|&i| d.sections[i].kind != Kind::Yarn).collect();
    if by_hand.is_empty() {
        return vec![];
    }
    let spans = d.build().spans;
    let one = |section: usize| Hand {
        section,
        what: format!("{}. {}", section + 1, d.sections[section].kind.label()),
        guess_mm: spans.get(section).map_or(0.0, |(a, b)| (b - a).abs()),
    };
    by_hand.into_iter().map(one).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// Something to do by hand, where, and how much of the piece it takes up.
    Stop(String, Place, f64),
    Pass(Pass),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub items: Vec<Item>,
    /// The yarns, in the order they're needed.
    pub colors: Vec<[u8; 3]>,
    pub cords: usize,
    pub rows: usize,
    /// From the first row to the last, with any handwork between.
    pub long_mm: f64,
    /// The handwork above the first row.
    pub above_mm: f64,
    /// Worth knowing before weaving it.
    pub notes: Vec<String>,
}

impl Plan {
    pub fn passes(&self) -> impl Iterator<Item = &Pass> {
        self.items.iter().filter_map(|i| match i {
            Item::Pass(p) => Some(p),
            _ => None,
        })
    }
    pub fn stops(&self) -> usize {
        self.items.iter().filter(|i| matches!(i, Item::Stop(..))).count()
    }
    /// The rows between one lot of handwork and the next, first and last.
    pub fn parts(&self) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = vec![];
        let mut fresh = true;
        for i in &self.items {
            match i {
                Item::Stop(..) => fresh = true,
                Item::Pass(p) if fresh => {
                    v.push((p.row, p.row));
                    fresh = false;
                }
                Item::Pass(p) => v.last_mut().unwrap().1 = p.row,
            }
        }
        v
    }
    /// The yarn a color needs, in meters.
    pub fn yarn_m(&self, color: usize, m: &Machine) -> f64 {
        self.passes().filter(|p| p.color == color).count() as f64 * m.yarn_m
    }

    /// The passes as a JSON file. See docs/LOOM-FILE.md.
    pub fn json(&self, d: &Design, m: &Machine) -> String {
        let quote = |s: &str| {
            let mut q = String::from("\"");
            for c in s.chars() {
                match c {
                    '"' | '\\' => q.extend(['\\', c]),
                    c if c.is_control() => q.push(' '),
                    c => q.push(c),
                }
            }
            q + "\""
        };
        let list = |v: Vec<String>| {
            if v.is_empty() {
                "[]".into()
            } else {
                format!("[\n    {}\n  ]", v.join(",\n    "))
            }
        };
        let colors = self.colors.iter().enumerate().map(|(k, c)| {
            format!(
                "{{\"color\": {}, \"name\": {}, \"hex\": \"{:02X}{:02X}{:02X}\", \"yarn_m\": {:.1}}}",
                k + 1,
                quote(color_name(*c)),
                c[0],
                c[1],
                c[2],
                self.yarn_m(k + 1, m)
            )
        });
        let mut pass = 0;
        let steps = self.items.iter().map(|i| match i {
            Item::Stop(say, place, mm) => format!(
                "{{\"stop\": {}, \"where\": \"{}\", \"height_mm\": {mm:.1}}}",
                quote(say),
                place.key()
            ),
            Item::Pass(p) => {
                pass += 1;
                let on: Vec<&str> = (0..CORDS)
                    .map(|j| if p.back.get(j) == Some(&true) { "1" } else { "0" })
                    .collect();
                format!(
                    "{{\"pass\": {pass}, \"row\": {}, \"color\": {}, \"cords\": [{}]}}",
                    p.row,
                    p.color,
                    on.join(",")
                )
            }
        });
        format!(
            "{{\n  \"format\": \"bunch-a-knots-loom\",\n  \"version\": 3,\n  \"name\": {},\n  \"cords_used\": {},\n  \"rows\": {},\n  \"passes\": {},\n  \"yarn_mm\": {},\n  \"row_mm\": {},\n  \"length_mm\": {:.1},\n  \"above_mm\": {:.1},\n  \"warnings\": {},\n  \"colors\": {},\n  \"steps\": {}\n}}\n",
            quote(&d.name),
            self.cords,
            self.rows,
            self.passes().count(),
            d.loom.yarn_mm,
            d.loom.row_mm,
            self.long_mm,
            self.above_mm,
            list(self.notes.iter().map(|n| quote(n)).collect()),
            list(colors.collect()),
            list(steps.collect())
        )
    }
}

/// Pushes back one more cord wherever the yarn runs loose behind too many.
/// They're cords the row's other yarn goes over too, which hides them best.
fn catch_down(back: &mut [bool], most: usize, shed: usize) {
    let n = back.len();
    let (mut start, mut first) = (0, true);
    for j in 0..=n {
        if j < n && !back[j] {
            continue;
        }
        while j - start > most {
            let mut at = start + most;
            if (at + shed) % 2 == 1 && at > start {
                at -= 1;
            }
            // Not in the same place on every row.
            if first && (shed / 2) % 2 == 1 && at >= start + 2 {
                at -= 2;
            }
            first = false;
            back[at] = true;
            start = at + 1;
        }
        (start, first) = (j + 1, true);
    }
}

/// What the person at the loom has to do for a section it can't weave.
fn by_hand(s: &Section, inches: bool) -> String {
    let rows = format!("{} row{}", s.count, if s.count == 1 { "" } else { "s" });
    match s.kind {
        Kind::Soumak => format!("By hand: {rows} of soumak in {} yarn", color_name(s.rgb)),
        Kind::Fringe => format!("By hand: {rows} of knotted fringe in {} yarn", color_name(s.rgb)),
        Kind::Loose => format!("Leave {} of bare cord", size(s.length_mm, inches)),
        _ => format!("By hand: {}, {} times", s.kind.label(), s.count),
    }
}

type Row = Vec<([u8; 3], Vec<bool>, Vec<bool>)>;

/// "1 to 4, 9, 12 to 13", from numbers in order.
fn ranges(of: impl Iterator<Item = usize>) -> String {
    let mut spans: Vec<(usize, usize)> = vec![];
    for x in of {
        match spans.last_mut() {
            Some(s) if x <= s.1 + 1 => s.1 = x,
            _ => spans.push((x, x)),
        }
    }
    let one = |&(a, b): &(usize, usize)| if a == b { format!("{a}") } else { format!("{a} to {b}") };
    spans.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// What could go wrong with the cloth.
fn checks(p: &[&Pass], most: usize, both: usize) -> Vec<String> {
    let mut notes = vec![];
    for (front, side) in [(false, "behind"), (true, "in front of")] {
        let long: Vec<_> = p.iter().filter(|x| x.longest(front) > most).collect();
        if !long.is_empty() {
            notes.push(format!(
                "Loose yarn: {} of {} passes run {side} more than {most} cords in a row, up to {}. Rows {}.",
                long.len(),
                p.len(),
                long.iter().map(|x| x.longest(front)).max().unwrap_or(0),
                ranges(long.iter().map(|x| x.row))
            ));
        }
    }
    let same = |k: &usize| p[k - 1].back == p[*k].back;
    let twice: Vec<usize> = (1..p.len()).filter(same).map(|k| k + 1).collect();
    if !twice.is_empty() {
        notes.push(format!(
            "Same cords as the pass before, so it won't hold: passes {}.",
            ranges(twice.into_iter())
        ));
    }
    // A cord is held by yarn in front of it on some rows and not on others.
    let mut slack = vec![];
    for j in 0..p.first().map_or(0, |x| x.back.len()) {
        let (mut run, mut last) = (0, None);
        for row in p.chunk_by(|a, b| a.row == b.row) {
            let on = row.iter().any(|x| x.back[j]);
            run = if last == Some(on) { run + 1 } else { 1 };
            last = Some(on);
            if run > both {
                slack.push(j + 1);
                break;
            }
        }
    }
    if !slack.is_empty() {
        notes.push(format!(
            "Crossed on one side only for more than {both} rows: cords {}.",
            ranges(slack.into_iter())
        ));
    }
    notes
}

pub fn plan(d: &Design, m: &Machine, inches: bool) -> Result<Plan, String> {
    let n = d.cords.len();
    if !d.sections.iter().any(|s| s.kind == Kind::Yarn) {
        return Err("The loom weaves yarn across hanging cords. This design has no Woven yarn section, so there's nothing for it to do. Try one of the hangings in the Patterns menu.".into());
    }
    if n > CORDS {
        return Err(format!(
            "The loom has {CORDS} cords and this design has {n}. Set it to {CORDS} or fewer under Cords."
        ));
    }
    if n < 2 {
        return Err("Weaving needs at least 2 cords.".into());
    }
    let set = d.loom;
    let first = d.sections.iter().position(|s| s.kind == Kind::Yarn).unwrap_or(0);
    let last = d.sections.iter().rposition(|s| s.kind == Kind::Yarn).unwrap_or(0);
    let hands = handwork(d);
    let mut p = Plan {
        cords: n,
        ..Plan::default()
    };
    let mut shed = 0;
    for (at, s) in d.sections.iter().enumerate() {
        if s.kind != Kind::Yarn {
            let what = by_hand(s, inches);
            let place = match at {
                _ if at < first => Place::Before,
                _ if at > last => Place::After,
                _ => Place::Between,
            };
            let guess = hands.iter().find(|h| h.section == at).map_or(0.0, |h| h.guess_mm);
            // What's after the last row doesn't move anything.
            let mm = match s.hand_mm {
                _ if place == Place::After => 0.0,
                m if m > 0.0 => m,
                _ => guess,
            };
            let what = match place {
                Place::Before => format!("Before weaving. {what}"),
                Place::Between => what,
                Place::After => format!("After weaving. {what}"),
            };
            match place {
                Place::Before => p.above_mm += mm,
                _ => p.long_mm += mm,
            }
            p.items.push(Item::Stop(what, place, mm));
            continue;
        }
        let count = ((s.count as f64 * d.cord_mm / set.row_mm).round() as usize).max(1);
        for row in 0..count {
            let edges = s.shape.edges(n, row, count);
            // The shape itself is the part between the first edge and the next.
            let inside = |j: usize| edges.first().is_some_and(|&e| j >= e) && edges.get(1).is_none_or(|&e| j < e);
            let one = edges.is_empty() || s.rgb == s.rgb2;
            let mut passes = Row::new();
            for (rgb, shape) in [(s.rgb, false), (s.rgb2, true)] {
                if one && shape {
                    break;
                }
                let plain: Vec<bool> = (0..n)
                    .map(|j| (j + shed) % 2 == 0 && (one || inside(j) == shape))
                    .collect();
                let mut back = plain.clone();
                if set.catch {
                    catch_down(&mut back, set.loose.max(1) as usize, shed);
                }
                let caught = back.iter().zip(&plain).map(|(b, p)| b != p).collect();
                passes.push((rgb, back, caught));
            }
            shed += 1;
            p.rows += 1;
            p.long_mm += m.drop(passes.len(), set.row_mm);
            for (rgb, back, caught) in passes {
                let color = p.colors.iter().position(|c| *c == rgb).unwrap_or_else(|| {
                    p.colors.push(rgb);
                    p.colors.len() - 1
                });
                p.items.push(Item::Pass(Pass {
                    row: p.rows,
                    color: color + 1,
                    rgb,
                    back,
                    caught,
                }));
            }
        }
    }

    if p.colors.len() > COLORS {
        return Err(format!(
            "The loom holds {COLORS} yarn colors and the woven rows use {}. Make some of them the same under Cords.",
            p.colors.len()
        ));
    }
    // Handwork above the first row uses up some of the length, past what fits
    // in the bare cord there anyway.
    let lower = m.lower(p.above_mm);
    let over = p.long_mm + lower - m.max_long;
    if over > 0.01 {
        let above = if lower > 0.0 {
            format!(", and the handwork above that takes {} more", size(lower, inches))
        } else {
            String::new()
        };
        return Err(format!(
            "The loom weaves up to {} long. This is {} from the first row to the last{above}. It's {} too long: take out {} rows or so.",
            size(m.max_long, inches),
            size(p.long_mm, inches),
            size(over, inches),
            (over / set.row_mm).ceil()
        ));
    }
    let all: Vec<&Pass> = p.passes().collect();
    let mut notes = checks(&all, set.loose as usize, m.both_ways as usize);
    if n < CORDS {
        notes.push(format!("Only {n} cords: string cords 1 to {n}, from the left."));
    }
    let gap = YARN_GAP * d.cord_mm;
    if (gap - CORD_GAP_MM).abs() > 0.4 {
        notes.push(format!(
            "The cords are {gap:.1} mm apart in the design and {CORD_GAP_MM} mm on the loom, so the piece will be {:.0} mm wide, not {:.0} mm.",
            n as f64 * CORD_GAP_MM,
            n as f64 * gap
        ));
    }
    p.notes = notes;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{Shape, CREAM};

    fn hanging(sections: Vec<Section>) -> Design {
        let mut d = Design {
            cord_mm: 4.0,
            sections,
            ..Design::default()
        };
        d.set_cords(24);
        d
    }
    fn yarn(rgb: [u8; 3], shape: Shape, count: u32) -> Section {
        let mut s = Section::new(Kind::Yarn);
        (s.rgb, s.shape, s.count) = (rgb, shape, count);
        s
    }

    #[test]
    fn a_row_is_a_plain_weave_whatever_the_colors() {
        for shape in Shape::ALL {
            let p = plan(&hanging(vec![yarn(CREAM, shape, 12)]), &Machine::default(), false).unwrap();
            assert_eq!(p.rows, 12);
            for r in 1..=p.rows {
                let of: Vec<_> = p.passes().filter(|x| x.row == r).collect();
                assert_eq!(of.len(), if shape == Shape::Plain { 1 } else { 2 });
                for j in 0..24 {
                    let over = of.iter().filter(|x| x.back[j]).count();
                    assert_eq!(over, (j + r) % 2, "{shape:?} row {r} cord {j}");
                }
            }
        }
    }

    #[test]
    fn catching_leaves_nothing_loose() {
        for shape in Shape::ALL {
            for loose in 1..=12 {
                for n in 6..=24 {
                    let mut d = hanging(vec![yarn(CREAM, shape, 25)]);
                    d.cords.truncate(n);
                    d.loom.loose = loose;
                    d.loom.catch = true;
                    let p = plan(&d, &Machine::default(), false).unwrap();
                    assert!(p
                        .passes()
                        .all(|x| x.longest(false) <= loose as usize && x.longest(true) == 1));
                    // No cord gets a yarn in front that the row goes behind.
                    for x in p.passes() {
                        for j in 0..n {
                            assert!(!x.back[j] || (j + x.row) % 2 == 1);
                        }
                    }
                }
            }
        }
        let p = plan(
            &hanging(vec![yarn(CREAM, Shape::Diamond, 26)]),
            &Machine::default(),
            false,
        )
        .unwrap();
        assert!(p.notes[0].starts_with("Loose yarn"));
    }

    #[test]
    fn rows_follow_the_yarn() {
        let mut d = hanging(vec![yarn(CREAM, Shape::Plain, 20)]);
        d.loom.row_mm = 5.0;
        assert_eq!(plan(&d, &Machine::default(), false).unwrap().rows, 16);
        d.cord_mm = 3.0;
        assert_eq!(plan(&d, &Machine::default(), false).unwrap().rows, 12);
    }

    #[test]
    fn stops_at_the_limits() {
        let c = |i: u8| [i * 40, 10, 200];
        let rows = |n: u8| (0..n).map(|i| yarn(c(i % 5), Shape::Plain, 2)).collect();
        let m = Machine::default();
        assert!(plan(&hanging(rows(4)), &m, false).is_ok());
        assert!(plan(&hanging(rows(5)), &m, false)
            .unwrap_err()
            .contains("4 yarn colors"));
        assert!(plan(&hanging(vec![yarn(CREAM, Shape::Plain, 55)]), &m, false).is_ok());
        assert!(plan(&hanging(vec![yarn(CREAM, Shape::Plain, 56)]), &m, false).is_err());
    }

    #[test]
    fn finds_bad_passes() {
        let pass = |row: usize, cords: &str| Pass {
            row,
            color: 1,
            rgb: CREAM,
            back: cords.chars().map(|c| c == '1').collect(),
            caught: vec![false; cords.len()],
        };
        let find = |v: &[Pass]| checks(&v.iter().collect::<Vec<_>>(), 3, 2).join(" ");
        let good = [pass(1, "101010"), pass(2, "010101"), pass(3, "101010")];
        assert_eq!(find(&good), "");
        assert!(find(&[pass(1, "111101")]).contains("in front of more than 3"));
        assert!(find(&[pass(1, "100001")]).contains("behind more than 3"));
        assert!(find(&[pass(1, "1010"), pass(2, "1010")]).contains("passes 2."));
        let bad = find(&[pass(1, "110"), pass(2, "101"), pass(3, "110")]);
        assert_eq!(bad, "Crossed on one side only for more than 2 rows: cords 1.");
    }

    #[test]
    fn ready_made_hangings() {
        let m = Machine::default();
        let all = Design::samples();
        let get = |name: &str| all.iter().find(|d| d.name == name).unwrap().clone();
        let mut diamond = get("Fringed diamond hanging");
        // Its knots at the top leave too little length, until some rows go.
        assert!(plan(&diamond, &m, false).unwrap_err().contains("handwork above"));
        let big = diamond.sections.iter_mut().find(|s| s.shape == Shape::Diamond).unwrap();
        big.count -= 8;
        for d in [get("Woven wall hanging"), get("Desert sunset hanging"), diamond] {
            let p = plan(&d, &m, false).unwrap();
            let t = p.json(&d, &m);
            for l in t.lines().filter(|l| l.contains("\"pass\"")) {
                assert_eq!(l.split("cords").nth(1).unwrap().matches(['0', '1']).count(), CORDS);
            }
            assert!(crate::machine::gcode(&p, &d, &m, None).is_ok(), "{}", d.name);
        }
    }

    #[test]
    fn measured_handwork() {
        let m = Machine::default();
        let mut d = hanging(vec![
            yarn(CREAM, Shape::Plain, 5),
            Section::new(Kind::Soumak),
            yarn(CREAM, Shape::Plain, 5),
        ]);
        let guess = handwork(&d)[0].guess_mm;
        assert!((plan(&d, &m, false).unwrap().long_mm - 40.0 - guess).abs() < 1e-6);
        d.sections[1].hand_mm = 25.0;
        let p = plan(&d, &m, false).unwrap();
        assert_eq!(p.long_mm, 65.0);
        assert_eq!(p.parts(), [(1, 5), (6, 10)]);
        assert_eq!(Design::from_text(&d.to_text()).unwrap(), (d, 0));
    }

    #[test]
    fn says_why_not() {
        assert!(plan(&hanging(vec![]), &Machine::default(), false).is_err());
        let mut d = hanging(vec![yarn(CREAM, Shape::Plain, 2)]);
        d.set_cords(26);
        assert!(plan(&d, &Machine::default(), false).unwrap_err().contains("26"));
    }
}
