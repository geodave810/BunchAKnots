//! The loom machine's own settings, how long it takes, and its G-code.
//!
//! The needle runs right (0) to left, the wheel turns a color's arm clear or
//! in to be picked, the finger pushes cords back, and the lift carries it all
//! down the cords row by row.

use crate::design::Design;
use crate::loom::{Item, Pass, Place, Plan, ARMS, CHANGING, CORDS, CORD_GAP_MM};
use crate::report::color_name;

/// Distances in mm and degrees, from the CAD model. Speeds a second.
#[derive(Clone, Debug, PartialEq)]
pub struct Machine {
    pub max_long: f64,
    pub both_ways: f64,
    pub yarn_m: f64,
    pub needle_1: f64,
    pub needle_left: f64,
    pub lift_first: f64,
    pub lift_low: f64,
    pub lift_high: f64,
    pub pack: f64,
    /// Further down a row for each color after the first.
    pub extra_drop: f64,
    /// Bare cord above the first row, where knots can go.
    pub bare: f64,
    pub wheel_low: f64,
    pub wheel_high: f64,
    pub clear: [f64; ARMS],
    pub pick: [f64; ARMS],
    pub needle_speed: f64,
    pub lift_speed: f64,
    pub wheel_speed: f64,
    pub finger_s: f64,
    pub servo_out: f64,
    pub servo_in: f64,
    pub needle_axis: String,
    pub lift_axis: String,
    pub wheel_axis: String,
    pub start: String,
    pub home: String,
    pub servo: String,
    pub wait: String,
    pub pause: String,
    pub message: String,
    /// Waits for the moves to finish.
    pub settle: String,
    pub end: String,
    pub each: bool,
}

impl Default for Machine {
    fn default() -> Self {
        Machine {
            max_long: 220.0,
            both_ways: 6.0,
            yarn_m: 0.6,
            needle_1: 216.0,
            needle_left: 247.0,
            lift_first: 391.0,
            lift_low: 165.5,
            lift_high: 430.0,
            pack: 37.5,
            extra_drop: 0.0,
            bare: 20.0,
            wheel_low: -288.0,
            wheel_high: 42.0,
            clear: [-7.0, -97.0, -187.0, -277.0],
            pick: [36.0, -54.0, -144.0, -234.0],
            needle_speed: 100.0,
            lift_speed: 10.0,
            wheel_speed: 90.0,
            finger_s: 0.25,
            servo_out: 10.0,
            servo_in: 5.0,
            needle_axis: "X".into(),
            lift_axis: "Z".into(),
            wheel_axis: "A".into(),
            start: "G21 | G90".into(),
            home: "G28".into(),
            servo: "M400 | M280 S{n}".into(),
            wait: "G4 P{ms}".into(),
            pause: "M600".into(),
            message: String::new(),
            settle: "M400".into(),
            end: "M400 | M281".into(),
            each: false,
        }
    }
}

/// A number that can be set: its name in the file, what it's called, its
/// value, its unit and its limits.
pub struct Number<'a> {
    pub key: &'static str,
    pub label: &'static str,
    pub value: &'a mut f64,
    pub unit: &'static str,
    pub range: (f64, f64),
}

pub const GROUPS: [&str; 3] = [
    "Checks and estimates",
    "Speeds and finger (starting guesses, to be tested)",
    "Distances, from the CAD model",
];

impl Machine {
    /// Every number, by group.
    pub fn numbers(&mut self) -> [Vec<Number<'_>>; 3] {
        fn n<'a>(
            key: &'static str,
            label: &'static str,
            value: &'a mut f64,
            unit: &'static str,
            range: (f64, f64),
        ) -> Number<'a> {
            Number {
                key,
                label,
                value,
                unit,
                range,
            }
        }
        const NEEDLE: (f64, f64) = (0.0, 1000.0);
        const LIFT: (f64, f64) = (0.0, 2000.0);
        const WHEEL: (f64, f64) = (-720.0, 720.0);
        let [c1, c2, c3, c4] = &mut self.clear;
        let [p1, p2, p3, p4] = &mut self.pick;
        [
            vec![
                n("max_long", "Longest weaving", &mut self.max_long, " mm", (20.0, 2000.0)),
                n(
                    "both_ways",
                    "Rows before a cord must be crossed both ways",
                    &mut self.both_ways,
                    " rows",
                    (1.0, 50.0),
                ),
                n("yarn_m", "Yarn for one pass", &mut self.yarn_m, " m", (0.05, 5.0)),
            ],
            vec![
                n("needle_speed", "Needle", &mut self.needle_speed, " mm/s", (1.0, 500.0)),
                n(
                    "lift_speed",
                    "Lift (10 is F600, 15 is F900, 20 is F1200)",
                    &mut self.lift_speed,
                    " mm/s",
                    (0.5, 100.0),
                ),
                n("wheel_speed", "Wheel", &mut self.wheel_speed, "°/s", (1.0, 720.0)),
                n("finger_s", "Finger, each way", &mut self.finger_s, " s", (0.0, 5.0)),
                n(
                    "servo_out",
                    "Finger out, servo number",
                    &mut self.servo_out,
                    "",
                    (0.0, 2500.0),
                ),
                n(
                    "servo_in",
                    "Finger in, servo number",
                    &mut self.servo_in,
                    "",
                    (0.0, 2500.0),
                ),
            ],
            vec![
                n("needle_1", "Needle at cord 1", &mut self.needle_1, " mm", NEEDLE),
                n("needle_left", "Needle fully left", &mut self.needle_left, " mm", NEEDLE),
                n("lift_first", "Lift at the first row", &mut self.lift_first, " mm", LIFT),
                n("lift_low", "Lift lowest", &mut self.lift_low, " mm", LIFT),
                n("lift_high", "Lift highest", &mut self.lift_high, " mm", LIFT),
                n("pack", "Lift up to pack a row", &mut self.pack, " mm", (0.0, 200.0)),
                n(
                    "extra_drop",
                    "Extra drop for each extra color in a row",
                    &mut self.extra_drop,
                    " mm",
                    (0.0, 20.0),
                ),
                n(
                    "bare",
                    "Bare cord above the first row",
                    &mut self.bare,
                    " mm",
                    (0.0, 200.0),
                ),
                n("wheel_low", "Wheel lowest", &mut self.wheel_low, "°", WHEEL),
                n("wheel_high", "Wheel highest", &mut self.wheel_high, "°", WHEEL),
                n("clear_1", "Color 1 clear", c1, "°", WHEEL),
                n("pick_1", "Color 1 pick", p1, "°", WHEEL),
                n("clear_2", "Color 2 clear", c2, "°", WHEEL),
                n("pick_2", "Color 2 pick", p2, "°", WHEEL),
                n("clear_3", "Color 3 clear", c3, "°", WHEEL),
                n("pick_3", "Color 3 pick", p3, "°", WHEEL),
                n("clear_4", "Color 4 clear", c4, "°", WHEEL),
                n("pick_4", "Color 4 pick", p4, "°", WHEEL),
            ],
        ]
    }

    /// The G-code words: name in the file, what it's called, and the text.
    pub fn words(&mut self) -> [(&'static str, &'static str, &mut String); 11] {
        [
            ("needle_axis", "Needle axis letter", &mut self.needle_axis),
            ("lift_axis", "Lift axis letter", &mut self.lift_axis),
            ("wheel_axis", "Wheel axis letter", &mut self.wheel_axis),
            ("start", "At the start", &mut self.start),
            ("home", "Homing", &mut self.home),
            ("servo", "Finger, {n} is the servo number", &mut self.servo),
            ("wait", "Wait, {ms} or {s}", &mut self.wait),
            ("pause", "Pause for a person", &mut self.pause),
            ("message", "Show a message, {text}", &mut self.message),
            ("settle", "Finish moving, before a yarn change", &mut self.settle),
            ("end", "At the end", &mut self.end),
        ]
    }

    pub fn to_text(&self) -> String {
        // Only what's been changed, so better starting values reach the rest.
        let (mut m, mut made) = (self.clone(), Machine::default());
        let mut t = String::from("Bunch-a-Knots loom machine 2\n");
        let was = made.numbers().into_iter().flatten().map(|n| *n.value);
        for (n, _) in m
            .numbers()
            .into_iter()
            .flatten()
            .zip(was)
            .filter(|(n, was)| *n.value != *was)
        {
            t += &format!("{} = {}\n", n.key, n.value);
        }
        for ((key, _, v), _) in m.words().into_iter().zip(made.words()).filter(|(a, b)| a.2 != b.2) {
            t += &format!("{key} = {}\n", v.replace(['\n', '\r'], " "));
        }
        t + &format!("each = {}\n", self.each as u8)
    }

    /// Reads kept settings. Anything missing or wrong stays as it was made.
    pub fn from_text(text: &str) -> Machine {
        let mut m = Machine::default();
        // The first settings files held every value, old starting ones too.
        let first = text.starts_with("Bunch-a-Knots loom machine 1");
        for (key, val) in text.lines().filter_map(|l| l.split_once(" =")) {
            let val = val.trim();
            if first && matches!((key, val), ("lift_first", "400") | ("lift_high", "440")) {
                continue;
            }
            if key == "each" {
                m.each = val == "1";
            }
            if let Some(n) = m.numbers().into_iter().flatten().find(|n| n.key == key) {
                if let Some(v) = val.parse::<f64>().ok().filter(|v| v.is_finite()) {
                    *n.value = v.clamp(n.range.0, n.range.1);
                }
            }
            // These were once whole commands.
            let old = || val.split(" S").nth(1)?.split(' ').next()?.parse::<f64>().ok();
            match key {
                "finger_out" => m.servo_out = old().unwrap_or(m.servo_out),
                "finger_in" => m.servo_in = old().unwrap_or(m.servo_in),
                _ => {}
            }
            if let Some((_, _, v)) = m.words().into_iter().find(|w| w.0 == key) {
                *v = val.into();
            }
        }
        m
    }

    /// The homing and waiting commands for a Smoothieboard, which differ when
    /// it's set up as a CNC machine.
    pub fn smoothie(&mut self, cnc: bool) {
        self.home = if cnc { "$H" } else { "G28" }.into();
        self.wait = if cnc { "G4 P{s}" } else { "G4 P{ms}" }.into();
    }

    /// One pass, with the lift at `lift` before it and `next` after.
    fn moves(&self, p: &Pass, lift: f64, next: f64) -> Vec<Move> {
        let k = p.arm - 1;
        let mut v = vec![Move::Needle(0.0), Move::Wheel(self.clear[k])];
        for j in (0..p.back.len()).rev().filter(|&j| p.back[j]) {
            v.extend([
                Move::Needle(self.needle_1 - CORD_GAP_MM * j as f64),
                Move::Finger(true),
                Move::Finger(false),
            ]);
        }
        v.extend([
            Move::Needle(self.needle_left),
            Move::Wheel(self.pick[k]),
            Move::Needle(0.0),
            // Out of the way before anything goes up.
            Move::Wheel(self.clear[k]),
            Move::Lift(lift + self.pack),
            Move::Lift(next),
        ]);
        v
    }

    /// How far down the lift goes after a row of some colors.
    pub fn drop(&self, colors: usize, row_mm: f64) -> f64 {
        row_mm + self.extra_drop * colors.saturating_sub(1) as f64
    }
    /// How much lower the first row starts, below handwork this tall.
    pub fn lower(&self, above_mm: f64) -> f64 {
        (above_mm - self.bare).max(0.0)
    }

    /// Where the lift is for each pass, and where it goes after it. It only
    /// goes down a row once all of the row's colors are in.
    fn lifts(&self, p: &Plan, row_mm: f64) -> Vec<(f64, f64)> {
        let mut out = vec![];
        let mut at = self.lift_first - self.lower(p.above_mm);
        let mut colors = 0;
        let mut later = p.passes().skip(1);
        for i in &p.items {
            match i {
                Item::Stop(_, Place::Between, mm) => at -= mm,
                Item::Stop(..) | Item::Change(_) => {}
                Item::Pass(x) => {
                    colors += 1;
                    let more = later.next().is_some_and(|n| n.row == x.row);
                    let next = if more { at } else { at - self.drop(colors, row_mm) };
                    colors = if more { colors } else { 0 };
                    out.push((at, next));
                    at = next;
                }
            }
        }
        out
    }

    /// About how long the machine takes, without the stops, in seconds.
    pub fn seconds(&self, p: &Plan, row_mm: f64) -> f64 {
        let (mut needle, mut lift, mut wheel) = (0.0, self.lift_first - self.lower(p.above_mm), self.clear[0]);
        let mut t = 0.0;
        for (x, (at, next)) in p.passes().zip(self.lifts(p, row_mm)) {
            for m in self.moves(x, at, next) {
                let (now, to, speed) = match m {
                    Move::Needle(v) => (&mut needle, v, self.needle_speed),
                    Move::Lift(v) => (&mut lift, v, self.lift_speed),
                    Move::Wheel(v) => (&mut wheel, v, self.wheel_speed),
                    Move::Finger(_) => {
                        t += self.finger_s;
                        continue;
                    }
                };
                t += (to - *now).abs() / speed;
                *now = to;
            }
        }
        t
    }
}

#[derive(Clone, Copy)]
enum Move {
    Needle(f64),
    Lift(f64),
    Wheel(f64),
    Finger(bool),
}

/// The piece as G-code, or why the machine can't do it. `part` is one of the
/// plan's parts, or all of it with a pause at each lot of handwork.
pub fn gcode(p: &Plan, d: &Design, m: &Machine, part: Option<usize>) -> Result<String, String> {
    let axes = [&m.needle_axis, &m.lift_axis, &m.wheel_axis].map(|a| a.trim().to_uppercase());
    let letter = |a: &String| a.len() == 1 && "XYZABCUVWE".contains(a.as_str());
    if !axes.iter().all(letter) || axes[0] == axes[1] || axes[1] == axes[2] || axes[0] == axes[2] {
        return Err("Each axis needs a letter of its own, such as X, Z and A.".into());
    }
    let lifts = m.lifts(p, d.loom.row_mm);
    let low = lifts.iter().map(|l| l.0.min(l.1)).fold(f64::MAX, f64::min);
    let top = lifts.iter().map(|l| l.0).fold(f64::MIN, f64::max) + m.pack;
    if low < m.lift_low - 0.01 || top > m.lift_high + 0.01 {
        return Err(format!(
            "The lift would go from {top:.1} to {low:.1} mm, but it reaches {} to {} mm.",
            m.lift_high, m.lift_low
        ));
    }
    let turns = m.clear.iter().chain(&m.pick);
    if turns
        .clone()
        .any(|&a| a < m.wheel_low - 0.01 || a > m.wheel_high + 0.01)
    {
        return Err(format!(
            "A wheel angle is outside {}° to {}°.",
            m.wheel_low, m.wheel_high
        ));
    }
    if m.needle_1 - CORD_GAP_MM * (CORDS - 1) as f64 <= 0.0 || m.needle_1 >= m.needle_left {
        return Err("The needle's places for the cords don't fit between 0 and fully left.".into());
    }

    // Comments stay plain, since not every controller takes accents.
    let plain = |s: &str| -> String {
        let ok = |c: char| if (' '..='~').contains(&c) && c != ';' { c } else { ' ' };
        s.chars().map(ok).collect()
    };
    let mut t = String::new();
    let say = |t: &mut String, s: &str| *t += &format!("; {}\n", plain(s));
    // One command to a line. They're set with | between them.
    let word = |t: &mut String, s: &str| {
        for w in s.split('|').map(str::trim).filter(|w| !w.is_empty()) {
            *t += &format!("{w}\n");
        }
    };
    let wait = |t: &mut String| {
        if m.finger_s > 0.0 {
            let w = m.wait.replace("{ms}", &format!("{:.0}", m.finger_s * 1000.0));
            word(t, &w.replace("{s}", &format!("{:.3}", m.finger_s)));
        }
    };
    let go = |t: &mut String, x: Move| {
        let (axis, to, speed) = match x {
            Move::Needle(v) => (0, v, m.needle_speed),
            Move::Lift(v) => (1, v, m.lift_speed),
            Move::Wheel(v) => (2, v, m.wheel_speed),
            Move::Finger(out) => {
                let n = if out { m.servo_out } else { m.servo_in };
                word(t, &m.servo.replace("{n}", &format!("{n}")));
                wait(t);
                return;
            }
        };
        *t += &format!("G1 {}{to:.2} F{:.0}\n", axes[axis], speed * 60.0);
    };

    say(&mut t, &format!("Bunch-a-Knots loom: {}", d.name));
    say(
        &mut t,
        "UNTESTED. Try it first with no yarn and a hand on the stop button.",
    );
    let stop = |t: &mut String, what: &str| {
        word(t, &m.message.replace("{text}", &plain(what).replace('|', " ")));
        word(t, &m.pause);
    };
    let pause = |t: &mut String, what: &str| {
        say(t, &format!("STOP: {what}"));
        stop(t, what);
    };
    let parts = p.parts();
    let rows = match part {
        Some(k) => *parts.get(k).ok_or("There's no such part.")?,
        None => (1, p.rows),
    };
    let from = p.passes().position(|x| x.row == rows.0).unwrap_or(0);
    if part.is_some() {
        say(&mut t, &format!("Rows {} to {} of {} only", rows.0, rows.1, p.rows));
    }
    let going_on = part.is_some_and(|k| k > 0);
    for (k, &c) in p.arms_at(rows.0).iter().enumerate() {
        // Partway through, some of it has been used.
        let long = match going_on {
            true => String::new(),
            false => format!(", {:.1} m", p.first_load_m(k + 1, m)),
        };
        let from = if going_on { "still has" } else { "starts with" };
        say(
            &mut t,
            &format!("Arm {} {from} color {c}, {}{long}", k + 1, color_name(p.colors[c - 1])),
        );
    }
    let mut changing = p.changes().filter(|c| (rows.0..=rows.1).contains(&c.row)).peekable();
    if changing.peek().is_some() {
        for c in changing {
            say(
                &mut t,
                &format!("Before row {}: {} ({:.1} m)", c.row, p.say(c), c.yarn_m),
            );
        }
        say(&mut t, "To change a yarn:");
        for (k, s) in CHANGING.iter().enumerate() {
            say(&mut t, &format!("{}. {s}", k + 1));
        }
    }
    if going_on {
        say(
            &mut t,
            "Goes on from the part before. The loom must have stayed on since then.",
        );
        say(
            &mut t,
            "It doesn't home. Never home partway without unhooking the rod line first.",
        );
        word(&mut t, &m.start);
        go(&mut t, Move::Finger(false));
    } else {
        for i in &p.items {
            if let Item::Stop(what, Place::Before, _) = i {
                say(&mut t, what);
            }
        }
        // The lift would pull the edge rod down into the needle's way.
        pause(&mut t, "Unhook the rod line before homing");
        word(&mut t, &m.start);
        go(&mut t, Move::Finger(false));
        word(&mut t, &m.home);
    }
    go(&mut t, Move::Needle(0.0));
    let first = p.passes().nth(from).map_or(0, |x| x.arm - 1);
    go(&mut t, Move::Wheel(m.clear[first]));
    go(&mut t, Move::Lift(lifts[from].0));
    if !going_on {
        pause(&mut t, "Hook up the rod line, rod point 10 mm above the needle");
    }
    let total = p.passes().count();
    let mut done = 0;
    let mut row = 0;
    let mut lift = lifts[from].0;
    for i in &p.items {
        match i {
            Item::Stop(_, Place::Before, _) => {}
            Item::Stop(what, Place::After, _) => {
                if rows.1 == p.rows {
                    say(&mut t, what);
                }
            }
            Item::Stop(what, Place::Between, mm) => {
                if row < rows.0 || row > rows.1 {
                    continue;
                }
                // Down first, for room to work, and so that nothing moves
                // onto anyone's hands when it goes on.
                lift -= mm;
                say(&mut t, &format!("Down {mm:.1} mm for handwork"));
                go(&mut t, Move::Lift(lift));
                if part.is_none() {
                    pause(&mut t, what);
                } else {
                    say(&mut t, what);
                    say(
                        &mut t,
                        "Measure it, and type its height into Save for Loom before saving the next part.",
                    );
                    say(&mut t, "Leave the loom on, and don't home it.");
                }
            }
            Item::Change(c) => {
                if c.row < rows.0 || c.row > rows.1 {
                    continue;
                }
                // The arm to change is turned clear, which shows which it is.
                let what = format!("{} ({:.1} m)", p.say(c), c.yarn_m);
                say(&mut t, &format!("STOP: {what}"));
                go(&mut t, Move::Needle(0.0));
                go(&mut t, Move::Wheel(m.clear[c.arm - 1]));
                word(&mut t, &m.settle);
                stop(&mut t, &what);
            }
            Item::Pass(x) => {
                row = x.row;
                let (at, next) = lifts[done];
                done += 1;
                if row < rows.0 || row > rows.1 {
                    continue;
                }
                say(
                    &mut t,
                    &format!("Pass {done} of {total}, row {row}, color {}, arm {}", x.color, x.arm),
                );
                for v in m.moves(x, at, next) {
                    go(&mut t, v);
                }
                lift = next;
                if m.each && done < total {
                    word(&mut t, &m.pause);
                }
            }
        }
    }
    word(&mut t, &m.end);
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{Kind, Section, Shape, Top};
    use crate::loom::plan;

    fn small(shape: Shape, rows: u32) -> Design {
        let mut s = Section::new(Kind::Yarn);
        (s.count, s.shape) = (rows, shape);
        let mut d = Design {
            cord_mm: 4.0,
            top: Top::Dowel,
            sections: vec![s],
            ..Design::default()
        };
        d.set_cords(24);
        d
    }

    #[test]
    fn settings_come_back() {
        let mut m = Machine::default();
        (m.pack, m.pick[2], m.each) = (36.5, -140.0, true);
        m.message = "M117 {text}".into();
        assert_eq!(Machine::from_text(&m.to_text()), m);
        assert_eq!(Machine::from_text("nonsense\npack = x\n"), Machine::default());
        // From the version before, with its old limits.
        let old = "Bunch-a-Knots loom machine 1\nlift_first = 400\nlift_high = 440\npack = 36\nfinger_out = M400 | M280 S11.5\n";
        let m = Machine::from_text(old);
        assert_eq!((m.lift_first, m.lift_high, m.pack), (391.0, 430.0, 36.0));
        assert_eq!((m.servo_out, m.servo_in), (11.5, 5.0));
    }

    #[test]
    fn one_pass_as_the_loom_does_it() {
        let (d, m) = (small(Shape::Plain, 1), Machine::default());
        let t = gcode(&plan(&d, &m, false).unwrap(), &d, &m, None).unwrap();
        let pass = t.split("; Pass 1 of 1").nth(1).unwrap();
        let moves: Vec<&str> = pass.lines().filter(|l| l.starts_with("G1")).collect();
        assert_eq!(moves[..3], ["G1 X0.00 F6000", "G1 A-7.00 F5400", "G1 X31.20 F6000"]);
        // Cords 23, 21 ... 1, and then the loop.
        assert_eq!(moves.len(), 2 + 12 + 6);
        assert_eq!(
            moves[13..],
            [
                "G1 X216.00 F6000",
                "G1 X247.00 F6000",
                "G1 A36.00 F5400",
                "G1 X0.00 F6000",
                "G1 A-7.00 F5400",
                "G1 Z428.50 F600",
                "G1 Z387.00 F600"
            ]
        );
        assert_eq!(pass.matches("M280 S10").count(), 12);
    }

    #[test]
    fn down_a_row_after_both_colors() {
        let (d, m) = (small(Shape::Diamond, 10), Machine::default());
        let p = plan(&d, &m, false).unwrap();
        let l = m.lifts(&p, 4.0);
        assert_eq!(l.len(), 20);
        assert_eq!(l[..3], [(391.0, 391.0), (391.0, 387.0), (387.0, 387.0)]);
        assert_eq!(l[19].1, 351.0);
        // Two colors pack thicker.
        let thick = Machine {
            extra_drop: 1.5,
            ..Machine::default()
        };
        assert_eq!(thick.lifts(&p, 4.0)[19].1, 336.0);
        assert_eq!(plan(&d, &thick, false).unwrap().long_mm, 55.0);
        assert!(m.seconds(&p, 4.0) > 100.0);
    }

    #[test]
    fn stays_inside_the_machine() {
        let (d, mut m) = (small(Shape::Plain, 55), Machine::default());
        let p = plan(&d, &m, false).unwrap();
        assert!(gcode(&p, &d, &m, None).is_ok());
        m.lift_first = 380.0; // and too high
        assert!(gcode(&p, &d, &m, None).unwrap_err().contains("lift"));
        m.lift_first = 393.0;
        assert!(gcode(&p, &d, &m, None).unwrap_err().contains("lift"));
        m = Machine::default();
        m.wheel_axis = "X".into();
        assert!(gcode(&p, &d, &m, None).is_err());
    }

    /// Every place the lift goes, with pauses as `None`.
    fn lift_moves(t: &str) -> Vec<Option<f64>> {
        t.lines()
            .filter_map(|l| match l.strip_prefix("G1 Z") {
                Some(z) => Some(z.split(' ').next()?.parse().ok()),
                None => (l == "M600").then_some(None),
            })
            .collect()
    }

    #[test]
    fn homes_with_the_line_unhooked() {
        let (d, m) = (small(Shape::Plain, 2), Machine::default());
        let t = gcode(&plan(&d, &m, false).unwrap(), &d, &m, None).unwrap();
        let at = |s: &str| t.find(s).unwrap_or_else(|| panic!("no {s}"));
        assert!(at("Unhook") < at("M600") && at("M600") < at("G28") && at("G28") < at("Z391"));
        assert!(at("Z391") < at("Hook up") && at("Hook up") < at("Pass 1 "));
    }

    #[test]
    fn down_before_handwork_and_in_parts() {
        let m = Machine::default();
        let mut d = small(Shape::Plain, 2);
        let mut hand = Section::new(Kind::Soumak);
        hand.hand_mm = 20.0;
        d.sections = vec![d.sections[0].clone(), hand, d.sections[0].clone()];
        let p = plan(&d, &m, false).unwrap();
        let t = gcode(&p, &d, &m, None).unwrap();
        // Two pauses to start, two rows, down, pause, and straight on.
        let end = [
            Some(428.5),
            Some(387.0),
            Some(424.5),
            Some(383.0),
            Some(363.0),
            None,
            Some(400.5),
        ];
        assert_eq!(lift_moves(&t)[3..10], end);
        // In parts, the second takes the height as it was measured.
        let one = gcode(&p, &d, &m, Some(0)).unwrap();
        assert_eq!(lift_moves(&one).last(), Some(&Some(363.0)));
        assert!(!one.contains("Pass 3 "));
        d.sections[1].hand_mm = 26.0;
        let two = gcode(&plan(&d, &m, false).unwrap(), &d, &m, Some(1)).unwrap();
        assert_eq!(lift_moves(&two)[..2], [Some(357.0), Some(394.5)]);
        assert!(!two.contains("G28") && !two.contains("Pass 2 ") && two.contains("Pass 3 "));
    }

    #[test]
    fn knots_above_start_lower() {
        let m = Machine::default();
        let mut d = small(Shape::Plain, 2);
        for (tall, start) in [(15.0, 391.0), (52.0, 359.0)] {
            let mut knots = Section::new(Kind::AltSquare);
            knots.hand_mm = tall;
            d.sections = vec![knots, d.sections.last().unwrap().clone()];
            let p = plan(&d, &m, false).unwrap();
            assert_eq!(m.lifts(&p, 4.0)[0].0, start);
        }
    }

    #[test]
    fn yarn_changes() {
        let m = Machine::default();
        let c = |k: u8| [k * 50, 20, 200 - k * 40];
        let mut hand = Section::new(Kind::Soumak);
        hand.hand_mm = 20.0;
        let mut d = small(Shape::Plain, 2);
        let band = |k: u8| Section {
            rgb: c(k),
            ..d.sections[0].clone()
        };
        let v = vec![band(0), band(1), band(2), band(3), hand, band(4), band(0)];
        d.sections = v;
        let p = plan(&d, &m, false).unwrap();
        let t = gcode(&p, &d, &m, None).unwrap();
        let at = |t: &str, s: &str| t.find(s).unwrap_or_else(|| panic!("no {s}"));
        // The handwork first, with its lift, then the yarn.
        let stop = at(&t, "; STOP: Change yarn on arm 2");
        assert!(at(&t, "STOP: By hand") < stop && stop < at(&t, "; Pass 9 of"));
        let lines: Vec<&str> = t[stop..].lines().skip(1).take(5).collect();
        assert_eq!(lines[..4], ["G1 X0.00 F6000", "G1 A-97.00 F5400", "M400", "M600"]);
        assert_eq!(lines[4], "; Pass 9 of 12, row 9, color 5, arm 2");
        // In parts, the change goes with the part that needs it.
        let one = gcode(&p, &d, &m, Some(0)).unwrap();
        assert!(!one.contains("Change yarn"));
        let two = gcode(&p, &d, &m, Some(1)).unwrap();
        assert!(two.contains("Arm 2 still has color 2") && two.contains("STOP: Change yarn on arm 2"));
        assert!(!two.contains("G28"));
    }
}
