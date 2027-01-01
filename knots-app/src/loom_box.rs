//! The box for saving a hanging for the loom machine.

use crate::platform;
use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use knots_core::loom::{self, Hand, Item, Pass, Plan, CORD_GAP_MM, LOOP_MM};
use knots_core::machine::{gcode, Machine, GROUPS};
use knots_core::{report::color_name, Design};
use std::rc::Rc;

pub enum Did {
    Nothing,
    Close,
    /// The design's colors, so it has to be drawn again.
    Changed,
    /// What kind of file, its ending, and what's in it.
    Save(&'static str, &'static str, String),
}

const WARN: Color32 = Color32::from_rgb(160, 70, 20);
/// Passes a second when it's playing.
const PACE: f64 = 4.0;

pub struct LoomBox {
    machine: Machine,
    kept: Machine,
    /// What the plan was made from.
    from: Option<(Design, Machine, bool)>,
    plan: Rc<Result<Plan, String>>,
    hands: Vec<Hand>,
    /// Which rows the G-code is for, or all of them.
    part: Option<usize>,
    /// How many of the plan's items are done in the picture.
    at: usize,
    playing: bool,
    since: f64,
    /// Bring the newest row into view.
    follow: bool,
    back: bool,
    settings: bool,
    /// Asked for only as many colors as there are arms.
    fewer: bool,
    problem: String,
}

fn ink(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn yarn(m: f64, inches: bool) -> String {
    if inches {
        format!("{:.1} yards", m / 0.9144)
    } else {
        format!("{m:.1} m")
    }
}

impl LoomBox {
    pub fn new() -> LoomBox {
        let machine = platform::kept_machine().map_or_else(Machine::default, |t| Machine::from_text(&t));
        LoomBox {
            kept: machine.clone(),
            machine,
            from: None,
            plan: Rc::new(Err(String::new())),
            hands: vec![],
            part: None,
            at: usize::MAX,
            playing: false,
            since: 0.0,
            follow: false,
            back: false,
            settings: false,
            fewer: false,
            problem: String::new(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, d: &mut Design, inches: bool) -> Did {
        let same = |f: &(Design, Machine, bool)| f.0 == *d && f.1 == self.machine && f.2 == inches;
        if !self.from.as_ref().is_some_and(same) {
            self.plan = Rc::new(loom::plan(d, &self.machine, inches));
            self.hands = loom::handwork(d);
            self.from = Some((d.clone(), self.machine.clone(), inches));
            (self.at, self.playing) = (usize::MAX, false);
            self.problem.clear();
        }
        let plan = self.plan.clone();
        let room = ctx.screen_rect().size();
        let mut did = Did::Nothing;
        let r = egui::Modal::new("loom".into()).show(ctx, |ui| {
            ui.set_width((room.x - 50.0).clamp(220.0, 560.0));
            let tall = (room.y - 60.0).clamp(200.0, 780.0);
            ui.heading("Save for Loom");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.settings, false, "Weaving");
                ui.selectable_value(&mut self.settings, true, "Machine settings");
            });
            ui.separator();
            if self.settings {
                // Room below for the buttons.
                let h = tall - 110.0;
                egui::ScrollArea::vertical()
                    .max_height(h)
                    .min_scrolled_height(h)
                    .show(ui, |ui| self.machine_settings(ui));
            } else {
                weave_settings(ui, d, &self.hands);
                ui.separator();
                match &*plan {
                    Ok(p) => self.weaving(ui, d, p, inches, tall),
                    Err(why) => {
                        ui.colored_label(WARN, why);
                    }
                }
            }
            if !self.problem.is_empty() {
                ui.colored_label(WARN, &self.problem);
            }
            ui.add_space(6.0);
            if let Ok(p) = &*plan {
                self.which_part(ui, p);
            }
            ui.horizontal(|ui| {
                if let Ok(p) = &*plan {
                    if ui
                        .button("Save Passes (JSON)…")
                        .on_hover_text("Every pass: its number, color, arm and 24 values")
                        .clicked()
                    {
                        did = Did::Save("Loom passes", "json", p.json(d, &self.machine));
                    }
                    if ui
                        .button("Save G-code…")
                        .on_hover_text("The machine's moves, using the machine settings")
                        .clicked()
                    {
                        match gcode(p, d, &self.machine, self.part) {
                            Ok(t) => did = Did::Save("G-code", "gcode", t),
                            Err(why) => self.problem = why,
                        }
                    }
                }
                if ui.button("Close").clicked() {
                    did = Did::Close;
                }
            });
        });
        if std::mem::take(&mut self.fewer) {
            loom::fewer_colors(d);
            did = Did::Changed;
        }
        if r.should_close() && matches!(did, Did::Nothing) {
            did = Did::Close;
        }
        if self.machine != self.kept && !ctx.input(|i| i.pointer.any_down()) {
            platform::keep_machine(&self.machine.to_text());
            self.kept = self.machine.clone();
        }
        did
    }

    /// With handwork between the rows, the G-code can be saved a part at a
    /// time, so the handwork can be measured before going on.
    fn which_part(&mut self, ui: &mut egui::Ui, p: &Plan) {
        let parts = p.parts();
        if parts.len() < 2 {
            self.part = None;
            return;
        }
        self.part = self.part.filter(|&k| k < parts.len());
        let name = |k: Option<usize>| match k.map(|k| (k, parts[k])) {
            None => "all of it, pausing for handwork".to_string(),
            Some((0, (a, b))) => format!("rows {a} to {b}"),
            Some((_, (a, b))) => format!("rows {a} to {b}, going on without homing"),
        };
        ui.horizontal(|ui| {
            ui.label("G-code for");
            egui::ComboBox::from_id_salt("part")
                .width(250.0)
                .selected_text(name(self.part))
                .show_ui(ui, |ui| {
                    for k in std::iter::once(None).chain((0..parts.len()).map(Some)) {
                        ui.selectable_value(&mut self.part, k, name(k));
                    }
                })
                .response
                .on_hover_text("A part at a time lets you measure the handwork, type in its real height, and then save the next part. Leave the loom switched on in between.");
        });
    }

    fn machine_settings(&mut self, ui: &mut egui::Ui) {
        ui.label("These belong to the machine, so they're kept for every design. Nothing here has been tried on a real loom yet.");
        for (k, (title, list)) in GROUPS.iter().zip(self.machine.numbers()).enumerate() {
            ui.add_space(4.0);
            ui.label(RichText::new(*title).strong());
            if k == 1 {
                ui.label("The finger moves 17 mm, about 139° of servo turn. Find its two numbers by testing.");
            }
            egui::Grid::new(("machine", k)).num_columns(2).show(ui, |ui| {
                for n in list {
                    ui.label(n.label);
                    let speed = (*n.value).abs().max(1.0) * 0.004;
                    ui.add(
                        egui::DragValue::new(n.value)
                            .range(n.range.0..=n.range.1)
                            .speed(speed)
                            .max_decimals(if n.key == "both_ways" { 0 } else { 2 })
                            .suffix(n.unit),
                    );
                    ui.end_row();
                }
            });
        }
        ui.add_space(4.0);
        ui.label(RichText::new("G-code").strong());
        ui.label("Put | between two commands. The wait is {ms} in milliseconds or {s} in seconds. A message can be shown at each pause if the controller has a command for it.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Homing and wait for a Smoothieboard set up as a");
            if ui.button("3D printer").clicked() {
                self.machine.smoothie(false);
            }
            if ui.button("CNC machine").clicked() {
                self.machine.smoothie(true);
            }
        });
        egui::Grid::new("words").num_columns(2).show(ui, |ui| {
            for (_, label, v) in self.machine.words() {
                ui.label(label);
                ui.add(egui::TextEdit::singleline(v).desired_width(220.0));
                ui.end_row();
            }
        });
        ui.checkbox(&mut self.machine.each, "Pause after every pass, for testing");
        ui.add_space(4.0);
        if ui.button("Put Them All Back").clicked() {
            self.machine = Machine::default();
        }
    }

    fn weaving(&mut self, ui: &mut egui::Ui, d: &Design, p: &Plan, inches: bool, tall: f32) {
        let top = ui.min_rect().height();
        let total = p.passes().count();
        let minutes = (self.machine.seconds(p, d.loom.row_mm) / 60.0).ceil();
        let stops = match p.stops() {
            1 => "1 handwork stop".into(),
            n => format!("{n} handwork stops"),
        };
        ui.label(
            RichText::new(format!(
                "{} rows, {total} passes, {stops}, {} long, about {minutes} minutes",
                p.rows,
                knots_core::report::size(p.long_mm, inches)
            ))
            .strong(),
        )
        .on_hover_text("The time is worked out from the speeds in the machine settings. It leaves out the stops.");
        let changes = p.changes().count();
        ui.horizontal_wrapped(|ui| {
            for (k, c) in p.colors.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                ui.painter().rect_filled(r, 2.0, ink(*c));
                // With no changes, each color has an arm of its own.
                let arm = if changes == 0 { "Arm " } else { "" };
                ui.label(format!(
                    "{arm}{}. {}, {}",
                    k + 1,
                    color_name(*c),
                    yarn(p.yarn_m(k + 1, &self.machine), inches)
                ));
                ui.add_space(6.0);
            }
        });
        if changes > 0 {
            let s = if changes == 1 { "" } else { "s" };
            let rows: Vec<String> = p.changes().map(|c| c.row.to_string()).collect();
            let start: Vec<String> = (1..)
                .zip(&p.start)
                .map(|(k, &c)| format!("arm {k} {}", p.name(c)))
                .collect();
            ui.label(format!(
                "{changes} yarn change{s}, before row{s} {}. Starts with {}.",
                rows.join(", "),
                start.join(", ")
            ));
            if ui
                .button("Use Only 4 Colors")
                .on_hover_text(
                    "Makes the closest woven colors the same, so the loom needn't stop. Undo brings them back.",
                )
                .clicked()
            {
                self.fewer = true;
            }
            egui::CollapsingHeader::new("How to change a yarn").show(ui, |ui| {
                for (k, s) in loom::CHANGING.iter().enumerate() {
                    ui.label(format!("{}. {s}", k + 1));
                }
            });
        }
        for n in &p.notes {
            ui.colored_label(WARN, n);
        }
        let all = p.items.len();
        self.at = self.at.min(all);
        self.steps(ui, p);
        let used = ui.min_rect().height().max(top) + if p.parts().len() > 1 { 86.0 } else { 60.0 };
        let h = (tall - used).max(120.0);
        egui::ScrollArea::vertical()
            .max_height(h)
            .min_scrolled_height(h)
            .show(ui, |ui| {
                picture(ui, d, p, self.at, self.back, std::mem::take(&mut self.follow))
            });
    }

    /// The buttons for going through it a pass at a time.
    fn steps(&mut self, ui: &mut egui::Ui, p: &Plan) {
        let all = p.items.len();
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.back, false, "Front");
            ui.selectable_value(&mut self.back, true, "Back");
            ui.separator();
            let mut to = None;
            if ui.button("Start").clicked() {
                to = Some(0);
            }
            if ui
                .add_enabled(self.at > 0, egui::Button::new("−"))
                .on_hover_text("Back one")
                .clicked()
            {
                to = Some(self.at - 1);
            }
            if ui.button(if self.playing { "Pause" } else { "Play" }).clicked() {
                self.playing = !self.playing;
                self.since = ui.input(|i| i.time);
                if self.playing && self.at >= all {
                    (self.at, self.follow) = (0, true);
                }
            }
            if ui
                .add_enabled(self.at < all, egui::Button::new("+"))
                .on_hover_text("One more")
                .clicked()
            {
                to = Some(self.at + 1);
            }
            if ui.button("End").clicked() {
                to = Some(all);
            }
            if let Some(to) = to {
                (self.at, self.playing, self.follow) = (to, false, true);
            }
        });
        if self.playing {
            let now = ui.input(|i| i.time);
            if now - self.since >= 1.0 / PACE {
                (self.since, self.follow) = (now, true);
                self.at += 1;
                // It waits at a stop, as the loom does.
                self.playing = self.at < all && matches!(p.items[self.at - 1], Item::Pass(_));
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
        }
        let done = p.items[..self.at].iter().filter(|i| matches!(i, Item::Pass(_))).count();
        let text = match self.at.checked_sub(1).map(|k| &p.items[k]) {
            None => "Nothing woven yet.".into(),
            Some(Item::Stop(what, ..)) => format!("Stop. {what}."),
            Some(Item::Change(c)) => format!("Stop. {}.", p.say(c)),
            Some(Item::Pass(x)) => {
                let on: Vec<String> = (0..p.cords)
                    .filter(|&j| x.back[j])
                    .map(|j| (j + 1).to_string())
                    .collect();
                format!(
                    "Pass {done}, row {}, arm {} ({}). Cords pushed back: {}",
                    x.row,
                    x.arm,
                    color_name(x.rgb),
                    on.join(" ")
                )
            }
        };
        // One height, so the picture doesn't jump about.
        ui.allocate_ui(Vec2::new(ui.available_width(), 34.0), |ui| {
            ui.set_min_height(34.0);
            ui.label(text);
        });
    }
}

fn weave_settings(ui: &mut egui::Ui, d: &mut Design, hands: &[Hand]) {
    let l = &mut d.loom;
    let sections = &mut d.sections;
    egui::Grid::new("loom-set").num_columns(2).show(ui, |ui| {
        ui.label("Yarn thickness");
        let y = egui::DragValue::new(&mut l.yarn_mm).range(0.5..=loom::MAX_YARN_MM);
        if ui.add(y.speed(0.02).max_decimals(2).suffix(" mm")).changed() {
            l.row_mm = 2.0 * l.yarn_mm;
        }
        ui.end_row();
        ui.label("One row makes");
        let y = egui::DragValue::new(&mut l.row_mm).range(0.5..=10.0);
        ui.add(y.speed(0.02).max_decimals(2).suffix(" mm of cloth"))
            .on_hover_text("Starts as twice the yarn, since each pass lays a doubled loop. Weave 10 rows, measure them, and put a tenth of that here.");
        ui.end_row();
        ui.label("Warn if yarn crosses more than");
        ui.add(egui::DragValue::new(&mut l.loose).range(1..=12).speed(0.05).suffix(" cords"));
        ui.end_row();
        for h in hands {
            let Some(s) = sections.get_mut(h.section) else { continue };
            ui.label(format!("Height of {}", h.what));
            ui.horizontal(|ui| {
                let known = s.hand_mm > 0.0;
                let mut v = if known { s.hand_mm } else { h.guess_mm };
                let e = egui::DragValue::new(&mut v).range(0.5..=300.0).speed(0.1);
                if ui
                    .add(e.max_decimals(1).suffix(" mm"))
                    .on_hover_text("Handwork is done by a person. Measure it on the loom and put its real height here.")
                    .changed()
                {
                    s.hand_mm = v;
                }
                if !known {
                    ui.weak("estimated");
                } else if ui.small_button("Estimate").clicked() {
                    s.hand_mm = 0.0;
                }
            });
            ui.end_row();
        }
    });
    ui.checkbox(&mut l.catch, "Catch down longer loose yarn").on_hover_text(
        "Brings the hidden yarn over one cord now and then. It shows on the front as small dots of its color.",
    );
}

/// Calls `band` for each run of cords where `on` is so.
fn runs(n: usize, on: impl Fn(usize) -> bool, mut band: impl FnMut(usize, usize)) {
    let mut from = None;
    for j in 0..=n {
        match (j < n && on(j), from) {
            (true, None) => from = Some(j),
            (false, Some(a)) => {
                band(a, j);
                from = None;
            }
            _ => {}
        }
    }
}

/// The cloth at its true shape, row by row, with the stops between. What isn't
/// woven yet is bare cord.
fn picture(ui: &mut egui::Ui, d: &Design, p: &Plan, at: usize, back: bool, follow: bool) {
    enum Line<'a> {
        Row(Vec<(usize, &'a Pass)>),
        Stop(usize, String),
    }
    let mut lines: Vec<Line> = vec![];
    for (k, i) in p.items.iter().enumerate() {
        match i {
            Item::Stop(s, ..) => lines.push(Line::Stop(k, s.clone())),
            Item::Change(c) => lines.push(Line::Stop(k, p.say(c))),
            Item::Pass(x) => match lines.last_mut() {
                Some(Line::Row(v)) if v[0].1.row == x.row => v.push((k, x)),
                _ => lines.push(Line::Row(vec![(k, x)])),
            },
        }
    }
    let left = 34.0;
    let n = p.cords;
    let across = n as f32 * CORD_GAP_MM as f32 + LOOP_MM as f32;
    let mm = ((ui.available_width() - left - 14.0) / across).min(2.4);
    let (wide, tall) = (CORD_GAP_MM as f32 * mm, d.loom.row_mm as f32 * mm);
    let out = LOOP_MM as f32 * mm;
    // From the back, the right edge and its loops are on the left.
    let x0 = left + if back { out } else { 0.0 };
    let font = FontId::proportional(12.0);
    let high = |l: &Line| if matches!(l, Line::Stop(..)) { 20.0 } else { tall };
    let size = Vec2::new(ui.available_width(), lines.iter().map(high).sum::<f32>() + 6.0);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let text = ui.visuals().text_color();
    let mut y = area.top() + 3.0;
    for l in &lines {
        let h = high(l);
        let r = Rect::from_min_size(egui::pos2(area.left(), y), Vec2::new(area.width(), h));
        y += h;
        let newest = |k: usize| k + 1 == at;
        let here = match l {
            Line::Row(v) => v.iter().any(|x| newest(x.0)),
            Line::Stop(k, _) => newest(*k),
        };
        if follow && (here || at == 0 && r.top() < area.top() + 4.0) {
            ui.scroll_to_rect(r.expand(24.0), None);
        }
        if !ui.is_rect_visible(r) {
            continue;
        }
        let paint = ui.painter();
        let span = |a: usize, b: usize, part: f32, of: f32| {
            let (a, b) = if back { (n - b, n - a) } else { (a, b) };
            Rect::from_min_max(
                egui::pos2(r.left() + x0 + a as f32 * wide, r.top() + h * part / of),
                egui::pos2(r.left() + x0 + b as f32 * wide, r.top() + h * (part + 1.0) / of),
            )
        };
        for j in 0..n {
            let c = span(j, j + 1, 0.0, 1.0);
            paint.rect_filled(c.shrink2(Vec2::new(wide * 0.26, 0.0)), 0.0, ink(d.cords[j]));
        }
        match l {
            Line::Stop(_, s) => {
                let at = r.left_center() + Vec2::new(x0, 0.0);
                let g = paint.layout_no_wrap(format!("Stop. {s}"), font.clone(), text);
                let b = Rect::from_min_size(at - Vec2::new(0.0, g.size().y / 2.0), g.size());
                paint.rect_filled(b.expand(2.0), 2.0, ui.visuals().window_fill());
                paint.galley(b.min, g, text);
            }
            Line::Row(v) => {
                if v[0].1.row % 10 == 0 {
                    let at = r.left_center() + Vec2::new(left - 6.0, 0.0);
                    paint.text(at, Align2::RIGHT_CENTER, v[0].1.row, font.clone(), text);
                }
                let of = v.len() as f32;
                for (part, (_, q)) in v.iter().enumerate().filter(|(_, x)| x.0 < at) {
                    let part = part as f32;
                    // Each pass ends in a loop past the right edge.
                    let edge = span(n - 1, n, part, of);
                    let e = if back {
                        Rect::from_min_max(egui::pos2(edge.left() - out, edge.top()), edge.left_bottom())
                    } else {
                        Rect::from_min_max(edge.right_top(), egui::pos2(edge.right() + out, edge.bottom()))
                    };
                    let thick = (e.height() * 0.3).clamp(0.7, 2.0);
                    paint.rect_stroke(
                        e.shrink2(Vec2::new(0.0, e.height() * 0.08)),
                        e.height() / 2.0,
                        Stroke::new(thick, ink(q.rgb)),
                        StrokeKind::Inside,
                    );
                    if back {
                        runs(
                            n,
                            |j| !q.back[j],
                            |a, b| {
                                let c = span(a, b, part, of);
                                paint.rect_filled(c.shrink2(Vec2::new(0.0, 0.3)), 1.5, ink(q.rgb));
                            },
                        );
                    } else {
                        runs(
                            n,
                            |j| q.back[j] && !q.caught[j],
                            |a, b| {
                                let c = span(a, b, 0.0, 1.0);
                                paint.rect_filled(c.shrink2(Vec2::new(0.0, 0.5)), 1.5, ink(q.rgb));
                            },
                        );
                    }
                }
                for (_, q) in v.iter().filter(|x| x.0 < at && !back) {
                    for j in (0..n).filter(|&j| q.caught[j]) {
                        let c = span(j, j + 1, 0.0, 1.0);
                        paint.rect_filled(c.shrink2(Vec2::new(wide * 0.3, h * 0.25)), 1.0, ink(q.rgb));
                    }
                }
            }
        }
    }
}
