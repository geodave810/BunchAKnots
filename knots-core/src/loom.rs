//! A hanging turned into passes for the loom machine.
//!
//! The loom pulls every yarn right across, always from left to right, so a
//! row in two colors is two passes. A yarn shows in front of the cords that
//! are pushed back, and lies hidden behind the others.

use crate::build::YARN_GAP;
use crate::design::{Design, Kind, Section, Shape};
use crate::machine::Machine;
use crate::report::{color_name, size};

/// Yarns loaded at once, one to an arm.
pub const ARMS: usize = 4;
/// Extra yarn for tying on after a change, and for the tail.
const TIE_ON_M: f64 = 0.5;
/// What to do when the loom stops for a yarn change.
pub const CHANGING: [&str; 7] = [
    "Cut the old yarn near its cone, behind the loom. Swap in the new cone.",
    "Join the new yarn to the old one with tape or a small flat knot.",
    "At the wheel arm, gently pull the old yarn until the new one has come through the guide, the slack weight, the middle of the wheel and both holes in the arm. If the join sticks, thread the new yarn by hand.",
    "Cut the old yarn, leaving a 10 to 15 cm tail at the left edge of the weaving. Cut off the join too.",
    "Tie the new end to the outermost cord on the left, right by the last row, with a 10 to 15 cm tail.",
    "Check that the slack weight hangs in its loop, and that no yarn is crossed over another or caught on the needle.",
    "Keep hands clear, then resume. Leave the motors on, and never home partway.",
];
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
    /// From 1, in the order they're needed.
    pub color: usize,
    /// The arm that holds it, from 1 to 4.
    pub arm: usize,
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
    Change(Change),
    Pass(Pass),
}

/// A new yarn put on an arm, between two rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The row it's needed for.
    pub row: usize,
    pub arm: usize,
    pub remove: Option<usize>,
    pub load: usize,
    /// Enough until it comes off again, with some for tying on.
    pub yarn_m: f64,
}

/// What's on the arms before the first row, and each change after: before
/// which row, on which arm, what comes off and what goes on. All from 0.
#[derive(Debug, Default, PartialEq)]
struct Arms {
    start: Vec<usize>,
    changes: Vec<(usize, usize, Option<usize>, usize)>,
}

/// Works out which arm holds which color, from the colors in each row, with
/// as few changes as can be. Fails with a row that has too many colors.
fn arms(rows: &[Vec<usize>]) -> Result<Arms, usize> {
    if let Some(r) = rows.iter().position(|r| r.len() > ARMS) {
        return Err(r);
    }
    let mut on: [Option<usize>; ARMS] = [None; ARMS];
    let mut out = Arms::default();
    for &c in rows.iter().flatten() {
        if out.start.len() < ARMS && !out.start.contains(&c) {
            on[out.start.len()] = Some(c);
            out.start.push(c);
        }
    }
    for (at, row) in rows.iter().enumerate() {
        for &c in row {
            if on.contains(&Some(c)) {
                continue;
            }
            // Needed again last, or never, and then the one that's sat longest.
            let idle = |c: usize| {
                rows[..at]
                    .iter()
                    .rev()
                    .position(|r| r.contains(&c))
                    .unwrap_or(usize::MAX)
            };
            let again = |c: usize| rows[at..].iter().position(|r| r.contains(&c)).unwrap_or(usize::MAX);
            let arm = on.iter().position(Option::is_none).or_else(|| {
                (0..ARMS)
                    .filter(|&k| on[k].is_some_and(|c| !row.contains(&c)))
                    .max_by_key(|&k| (on[k].map(again), on[k].map(idle), ARMS - k))
            });
            let Some(arm) = arm else { return Err(at) };
            out.changes.push((at, arm, on[arm], c));
            on[arm] = Some(c);
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub items: Vec<Item>,
    /// The yarns, in the order they're needed.
    pub colors: Vec<[u8; 3]>,
    /// The colors on arms 1 to 4 at the start.
    pub start: Vec<usize>,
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
    pub fn changes(&self) -> impl Iterator<Item = &Change> {
        self.items.iter().filter_map(|i| match i {
            Item::Change(c) => Some(c),
            _ => None,
        })
    }
    /// The color on each arm when a row is about to start, before any change
    /// made for it.
    pub fn arms_at(&self, row: usize) -> Vec<usize> {
        let mut on = self.start.clone();
        for c in self.changes().filter(|c| c.row < row) {
            if c.arm > on.len() {
                on.push(c.load);
            } else {
                on[c.arm - 1] = c.load;
            }
        }
        on
    }
    /// How much of its first yarn an arm uses, in meters.
    pub fn first_load_m(&self, arm: usize, m: &Machine) -> f64 {
        let until = self.changes().find(|c| c.arm == arm).map_or(usize::MAX, |c| c.row);
        let mine = |p: &&Pass| p.arm == arm && p.row < until;
        self.passes().filter(mine).count() as f64 * m.yarn_m
    }
    /// A color's name, with its number if another has the same name.
    pub fn name(&self, color: usize) -> String {
        let name = color_name(self.colors[color - 1]);
        match self.colors.iter().filter(|c| color_name(**c) == name).count() {
            1 => name.into(),
            _ => format!("{name} (color {color})"),
        }
    }
    pub fn say(&self, c: &Change) -> String {
        let on = self.name(c.load);
        match c.remove {
            Some(off) => format!("Change yarn on arm {}: take off {}, put on {on}", c.arm, self.name(off)),
            None => format!("Put yarn on arm {}: {on}", c.arm),
        }
    }
    /// The rows between one lot of handwork and the next, first and last.
    pub fn parts(&self) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = vec![];
        let mut fresh = true;
        for i in &self.items {
            match i {
                Item::Stop(..) => fresh = true,
                Item::Change(_) => {}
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
                "{{\"stop\": {}, \"kind\": \"hand\", \"where\": \"{}\", \"height_mm\": {mm:.1}}}",
                quote(say),
                place.key()
            ),
            Item::Change(c) => format!(
                "{{\"stop\": {}, \"kind\": \"yarn\", \"arm\": {}, \"remove\": {}, \"load\": {}, \"yarn_m\": {:.1}, \"where\": \"between\", \"height_mm\": 0}}",
                quote(&self.say(c)),
                c.arm,
                c.remove.map_or("null".into(), |r| r.to_string()),
                c.load,
                c.yarn_m
            ),
            Item::Pass(p) => {
                pass += 1;
                let on: Vec<&str> = (0..CORDS)
                    .map(|j| if p.back.get(j) == Some(&true) { "1" } else { "0" })
                    .collect();
                format!(
                    "{{\"pass\": {pass}, \"row\": {}, \"color\": {}, \"arm\": {}, \"cords\": [{}]}}",
                    p.row,
                    p.color,
                    p.arm,
                    on.join(",")
                )
            }
        });
        let start = self.start.iter().enumerate();
        let start = start.map(|(k, c)| format!("{{\"arm\": {}, \"color\": {c}}}", k + 1));
        format!(
            "{{\n  \"format\": \"bunch-a-knots-loom\",\n  \"version\": 4,\n  \"name\": {},\n  \"cords_used\": {},\n  \"rows\": {},\n  \"passes\": {},\n  \"yarn_mm\": {},\n  \"row_mm\": {},\n  \"length_mm\": {:.1},\n  \"above_mm\": {:.1},\n  \"warnings\": {},\n  \"colors\": {},\n  \"yarn_changes\": {},\n  \"arms_at_start\": {},\n  \"steps\": {}\n}}\n",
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
            self.changes().count(),
            list(start.collect()),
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
            // The colors of the row, and the one that shows at each cord.
            let shown: Vec<[u8; 3]> = if s.pictured() {
                // The loom's rows may be taller or shorter than the picture's.
                let from = ((row as f64 + 0.5) * s.grid.len() as f64 / count as f64) as usize;
                let from = &s.grid[from.min(s.grid.len() - 1)];
                (0..n).map(|j| s.paint[from[j] as usize]).collect()
            } else {
                (0..n).map(|j| if !one && inside(j) { s.rgb2 } else { s.rgb }).collect()
            };
            let mut colors: Vec<[u8; 3]> = vec![];
            let order = s.woven_colors().into_iter().map(|c| c.0);
            for c in order.filter(|c| shown.contains(c)) {
                if !colors.contains(&c) {
                    colors.push(c);
                }
            }
            let mut passes = Row::new();
            for rgb in colors {
                let plain: Vec<bool> = (0..n).map(|j| (j + shed) % 2 == 0 && shown[j] == rgb).collect();
                // It would be behind the cords all the way.
                if !plain.contains(&true) {
                    continue;
                }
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
                    arm: 0,
                    rgb,
                    back,
                    caught,
                }));
            }
        }
    }

    load_arms(&mut p, m)?;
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
    let changes: Vec<&Change> = p.changes().collect();
    if changes.len() > MANY {
        notes.push(format!("That's a lot of yarn changes: {}.", changes.len()));
    }
    // Ones that were on an arm before.
    let mut back: Vec<String> = vec![];
    for (k, c) in changes.iter().enumerate() {
        if p.start.contains(&c.load) || changes[..k].iter().any(|b| b.load == c.load) {
            back.push(format!("{} at row {}", p.name(c.load), c.row));
        }
    }
    if !back.is_empty() {
        notes.push(format!("Put on again after being taken off: {}.", back.join(", ")));
    }
    p.notes = notes;
    Ok(p)
}

/// More yarn changes than this gets a warning.
const MANY: usize = 10;

/// Gives every pass its arm, and puts in the yarn changes.
fn load_arms(p: &mut Plan, m: &Machine) -> Result<(), String> {
    let mut rows: Vec<Vec<usize>> = vec![vec![]; p.rows];
    for x in p.passes() {
        if !rows[x.row - 1].contains(&x.color) {
            rows[x.row - 1].push(x.color);
        }
    }
    let plan = arms(&rows).map_err(|r| {
        format!(
            "Row {} has {} colors. The loom has {ARMS} arms, so a row can't have more.",
            r + 1,
            rows[r].len()
        )
    })?;
    let mut on = plan.start.clone();
    let mut left = plan.changes.iter().enumerate().peekable();
    let mut items = vec![];
    for mut i in std::mem::take(&mut p.items) {
        if let Item::Pass(x) = &mut i {
            while let Some((k, &(row, arm, remove, load))) = left.next_if(|c| c.1 .0 < x.row) {
                let off = plan.changes[k + 1..].iter().find(|c| c.1 == arm);
                let until = off.map_or(rows.len(), |c| c.0);
                let passes = rows[row..until].iter().filter(|r| r.contains(&load)).count();
                items.push(Item::Change(Change {
                    row: row + 1,
                    arm: arm + 1,
                    remove,
                    load,
                    yarn_m: passes as f64 * m.yarn_m + TIE_ON_M,
                }));
                match on.get_mut(arm) {
                    Some(o) => *o = load,
                    None => on.push(load),
                }
            }
            x.arm = on.iter().position(|&c| c == x.color).unwrap_or(0) + 1;
        }
        items.push(i);
    }
    (p.items, p.start) = (items, plan.start);
    Ok(())
}

/// Makes the closest woven colors the same until the arms can hold them all.
/// The one that's used less takes the other's color. Two colors of one shape
/// are kept apart, or the shape would be lost, unless there's no other way.
pub fn fewer_colors(d: &mut Design) {
    loop {
        let mut used: Vec<([u8; 3], u32)> = vec![];
        for (rgb, n) in d.sections.iter().flat_map(Section::woven_colors) {
            match used.iter_mut().find(|u| u.0 == rgb) {
                Some(u) => u.1 += n,
                None => used.push((rgb, n)),
            }
        }
        if used.len() <= ARMS {
            return;
        }
        let far = |a: [u8; 3], b: [u8; 3]| {
            let [r, g, b] = [0, 1, 2].map(|k| (a[k] as i64 - b[k] as i64).pow(2));
            3 * r + 6 * g + 2 * b
        };
        let shares = |a, b| {
            let pair = |s: &&Section| {
                let c = s.woven_colors();
                s.shape != Shape::Picture && c.iter().any(|c| c.0 == a) && c.iter().any(|c| c.0 == b)
            };
            d.sections.iter().any(|s| pair(&s))
        };
        // How far apart, which to keep and which to lose.
        let mut best: Option<((bool, i64), [u8; 3], [u8; 3])> = None;
        for (i, a) in used.iter().enumerate() {
            for b in &used[i + 1..] {
                let score = (shares(a.0, b.0), far(a.0, b.0));
                if best.is_none_or(|(s, ..)| score < s) {
                    let (keep, lose) = if a.1 >= b.1 { (a.0, b.0) } else { (b.0, a.0) };
                    best = Some((score, keep, lose));
                }
            }
        }
        let Some((_, keep, lose)) = best else { return };
        for s in d.sections.iter_mut().filter(|s| s.kind == Kind::Yarn) {
            for c in s.yarns() {
                if *c == lose {
                    *c = keep;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::CREAM;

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
                assert_eq!(
                    of.len(),
                    if matches!(shape, Shape::Plain | Shape::Picture) {
                        1
                    } else {
                        2
                    }
                );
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
        assert!(plan(&hanging(vec![yarn(CREAM, Shape::Plain, 55)]), &m, false).is_ok());
        assert!(plan(&hanging(vec![yarn(CREAM, Shape::Plain, 56)]), &m, false).is_err());
    }

    #[test]
    fn finds_bad_passes() {
        let pass = |row: usize, cords: &str| Pass {
            row,
            color: 1,
            arm: 1,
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
        for d in [
            get("Woven wall hanging"),
            get("Desert sunset hanging"),
            get("Little ugly sweater hanging"),
            diamond,
        ] {
            let p = plan(&d, &m, false).unwrap();
            let t = p.json(&d, &m);
            for l in t.lines().filter(|l| l.contains("\"pass\"")) {
                assert_eq!(l.split("cords").nth(1).unwrap().matches(['0', '1']).count(), CORDS);
            }
            assert!(crate::machine::gcode(&p, &d, &m, None).is_ok(), "{}", d.name);
        }
    }

    const C: [[u8; 3]; 6] = [
        [200, 0, 0],
        [0, 200, 0],
        [0, 0, 200],
        [200, 200, 0],
        [0, 200, 200],
        [90, 40, 10],
    ];

    /// Follows the arms from the start through every change.
    fn follow(p: &Plan) {
        let mut on = p.start.clone();
        let mut row = 0;
        for i in &p.items {
            match i {
                Item::Change(c) => {
                    assert_eq!(c.remove, on.get(c.arm - 1).copied());
                    assert_eq!(c.row, row + 1, "only between rows");
                    on[c.arm - 1] = c.load;
                }
                Item::Pass(x) => {
                    assert_eq!(on[x.arm - 1], x.color);
                    assert_eq!(p.colors[x.color - 1], x.rgb);
                    row = x.row;
                }
                Item::Stop(..) => {}
            }
        }
    }

    #[test]
    fn four_colors_need_no_change() {
        let bands = [0, 1, 2, 3, 0, 2].map(|k| yarn(C[k], Shape::Plain, 3));
        let p = plan(&hanging(bands.into()), &Machine::default(), false).unwrap();
        assert_eq!((p.changes().count(), p.start.clone()), (0, vec![1, 2, 3, 4]));
        assert!(p.passes().all(|x| x.arm == x.color));
    }

    #[test]
    fn six_bands_need_two_changes() {
        let bands = C.map(|c| yarn(c, Shape::Plain, 3));
        let m = Machine::default();
        let d = hanging(bands.into());
        let p = plan(&d, &m, false).unwrap();
        follow(&p);
        let c: Vec<_> = p.changes().map(|c| (c.row, c.arm, c.remove, c.load)).collect();
        assert_eq!(c, [(13, 1, Some(1), 5), (16, 2, Some(2), 6)]);
        // Three passes, and some to tie it on.
        assert!((p.changes().next().unwrap().yarn_m - 2.3).abs() < 1e-9);
        assert!(p
            .json(&d, &m)
            .contains("\"kind\": \"yarn\", \"arm\": 1, \"remove\": 1, \"load\": 5"));
        assert_eq!(p.arms_at(13), [1, 2, 3, 4]);
        assert_eq!(p.arms_at(16), [5, 2, 3, 4]);
    }

    #[test]
    fn a_color_that_comes_back() {
        // Every color is needed again, so one has to go and come back.
        let bands = [0, 1, 2, 3, 4, 0, 1, 2, 3, 4].map(|k| yarn(C[k], Shape::Plain, 2));
        let p = plan(&hanging(bands.into()), &Machine::default(), false).unwrap();
        follow(&p);
        // The fourth goes, as it's needed again last.
        assert_eq!(p.changes().next().unwrap().remove, Some(4));
        assert_eq!(p.changes().count(), 2);
        assert!(p.notes.iter().any(|n| n.starts_with("Put on again")));
    }

    #[test]
    fn a_row_with_five_colors() {
        assert_eq!(arms(&[vec![1], vec![1, 2, 3, 4, 5]]), Err(1));
        assert!(arms(&[vec![1, 2, 3, 4], vec![2, 3, 4, 5]]).is_ok());
    }

    #[test]
    fn a_change_never_splits_a_row() {
        let mut v = vec![];
        for k in 0..12 {
            let mut s = yarn(C[k % 6], Shape::Slope, 4);
            s.rgb2 = C[(k * 5 + 2) % 6];
            v.push(s);
        }
        follow(&plan(&hanging(v), &Machine::default(), false).unwrap());
    }

    #[test]
    fn a_picture_is_one_pass_for_each_color() {
        let mut s = yarn(C[0], Shape::Picture, 3);
        s.paint = C[..4].to_vec();
        // A single cord's width shows only on the rows that go over it.
        s.grid = vec![
            [vec![0; 10], vec![1; 14]].concat(),
            [vec![0; 10], vec![3], vec![2; 13]].concat(),
            [vec![0; 10], vec![3], vec![2; 13]].concat(),
        ];
        let d = hanging(vec![s]);
        let p = plan(&d, &Machine::default(), false).unwrap();
        follow(&p);
        let of = |r: usize| p.passes().filter(|x| x.row == r).map(|x| x.rgb).collect::<Vec<_>>();
        assert_eq!(
            (of(1), of(2), of(3)),
            (vec![C[0], C[1]], vec![C[0], C[2]], vec![C[0], C[2], C[3]])
        );
        for r in 1..=3 {
            for j in 0..24 {
                let over = p.passes().filter(|x| x.row == r && x.back[j]).count();
                assert_eq!(over, (j + r) % 2);
            }
        }
        assert_eq!(Design::from_text(&d.to_text()).unwrap(), (d, 0));
    }

    #[test]
    fn only_four_colors() {
        let mut v = C.map(|c| yarn(c, Shape::Plain, 4)).to_vec();
        // Close to red, but it makes a shape on it.
        let mut s = yarn(C[0], Shape::Diamond, 10);
        s.rgb2 = [210, 10, 0];
        v.push(s);
        let mut d = hanging(v);
        fewer_colors(&mut d);
        let p = plan(&d, &Machine::default(), false).unwrap();
        assert_eq!((p.colors.len(), p.changes().count()), (4, 0));
        assert_ne!(d.sections[6].rgb, d.sections[6].rgb2);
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
