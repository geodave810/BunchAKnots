//! The box that makes patterns from a theme, a few at a time to choose from.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, StrokeKind, Vec2};
use knots_core::generate::{Amount, Arrange, Border, Recipe, Symmetry, Theme, GROUPS, ROWS};
use knots_core::{loom, machine::Machine, report::size, Design};

pub enum Did {
    Nothing,
    Close,
    Use(Box<Design>),
}

/// How many to choose from, and the largest number for one.
const MANY: u32 = 6;
const LAST: u32 = 99_999;

pub struct Maker {
    /// What they all have in common. Its number is the first one's.
    base: Recipe,
    shown: Vec<(Recipe, egui::TextureHandle)>,
    picked: usize,
    /// What's worth knowing about the one that's picked.
    about: (Option<Recipe>, String),
}

/// A number nobody has to think of.
fn any_number() -> u32 {
    let t = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(1, |t| t.as_millis() as u64);
    (t.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as u32 % 9_000 + 1
}

/// Woven, as it's seen from the front: on every other cord of a row the cord
/// is in front of the yarn.
fn picture(r: &Recipe) -> egui::ColorImage {
    let (grid, paint) = r.picture();
    const CELL: (usize, usize) = (10, 5);
    let wide = grid[0].len() * CELL.0;
    let mut px = Vec::with_capacity(wide * grid.len() * CELL.1);
    let color = |c: [u8; 3], dark: f32| {
        let [r, g, b] = c.map(|v| (v as f32 * dark) as u8);
        Color32::from_rgb(r, g, b)
    };
    for y in 0..grid.len() * CELL.1 {
        let row = &grid[y / CELL.1];
        for x in 0..wide {
            let c = x / CELL.0;
            let over = (c + y / CELL.1) % 2 == 0;
            let yarn = paint[row[c] as usize];
            px.push(if !over && (3..7).contains(&(x % CELL.0)) {
                color(r.paint[0], 0.94)
            } else {
                color(yarn, if y % CELL.1 == 4 { 0.84 } else { 1.0 })
            });
        }
    }
    egui::ColorImage {
        size: [wide, grid.len() * CELL.1],
        pixels: px,
    }
}

impl Maker {
    pub fn new(d: &Design) -> Maker {
        // Goes on from a design that was made here.
        let base = Recipe::from_text(&d.recipe).unwrap_or_else(|| Recipe::new(Theme::default(), any_number()));
        Maker {
            base,
            shown: vec![],
            picked: 0,
            about: (None, String::new()),
        }
    }

    /// The ones to choose from, drawn again when something has changed.
    fn make(&mut self, ctx: &egui::Context) {
        let want: Vec<Recipe> = (0..MANY)
            .map(|k| Recipe {
                seed: (self.base.seed + k).min(LAST),
                ..self.base.clone()
            })
            .collect();
        if self.shown.iter().map(|s| &s.0).eq(want.iter()) {
            return;
        }
        let mut old = std::mem::take(&mut self.shown);
        for (k, r) in want.into_iter().enumerate() {
            let t = match old.iter().position(|o| o.0 == r) {
                Some(i) => old.swap_remove(i).1,
                None => ctx.load_texture(format!("made-{k}"), picture(&r), egui::TextureOptions::LINEAR),
            };
            self.shown.push((r, t));
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, inches: bool) -> Did {
        self.make(ctx);
        let room = ctx.screen_rect().size();
        let wide = room.x > 760.0;
        let mut did = Did::Nothing;
        let r = egui::Modal::new("maker".into()).show(ctx, |ui| {
            ui.set_width(if wide {
                860.0_f32.min(room.x - 50.0)
            } else {
                (room.x - 40.0).max(220.0)
            });
            ui.heading("Make a Pattern");
            let tall = (room.y - 150.0).clamp(160.0, if wide { 400.0 } else { 900.0 });
            if wide {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui(Vec2::new(300.0, tall), |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(300.0);
                            egui::ScrollArea::vertical()
                                .max_height(tall)
                                .min_scrolled_height(tall)
                                .show(ui, |ui| self.choices(ui, inches));
                        });
                    });
                    // No line between them: it would stretch the box.
                    ui.add_space(12.0);
                    ui.vertical(|ui| self.gallery(ui, tall, &mut did));
                });
            } else {
                egui::ScrollArea::vertical()
                    .max_height(tall)
                    .min_scrolled_height(tall)
                    .show(ui, |ui| {
                        self.gallery(ui, tall, &mut did);
                        ui.separator();
                        self.choices(ui, inches);
                    });
            }
            ui.add_space(4.0);
            ui.label(self.about(inches));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(RichText::new("Use This One").strong()).clicked() {
                    did = Did::Use(Box::new(self.shown[self.picked].0.design()));
                }
                if ui
                    .button("Make 6 More")
                    .on_hover_text("The same theme and choices, with new numbers")
                    .clicked()
                {
                    self.base.seed = if self.base.seed + 2 * MANY > LAST {
                        1
                    } else {
                        self.base.seed + MANY
                    };
                    self.picked = 0;
                }
                if ui.button("Close").clicked() {
                    did = Did::Close;
                }
            });
        });
        if r.should_close() && matches!(did, Did::Nothing) {
            did = Did::Close;
        }
        did
    }

    /// The pictures, to click on. Clicking twice uses one.
    fn gallery(&mut self, ui: &mut egui::Ui, tall: f32, did: &mut Did) {
        let across = 3.0;
        let w = ((ui.available_width() - 30.0) / across).max(60.0);
        // All the same size, in the shape they're woven.
        let shape = self.base.rows as f32 * 4.0 / 201.6;
        let w = w.min((tall / 2.0 - 34.0).max(70.0) / shape);
        egui::Grid::new("made").spacing(Vec2::new(10.0, 8.0)).show(ui, |ui| {
            for (k, (r, t)) in self.shown.iter().enumerate() {
                ui.vertical(|ui| {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, w * shape), Sense::click());
                    let all = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                    ui.painter().image(t.id(), rect, all, Color32::WHITE);
                    if k == self.picked {
                        let ring = Stroke::new(3.0_f32, Color32::from_rgb(40, 90, 200));
                        ui.painter()
                            .rect_stroke(rect.expand(3.0), 2.0, ring, StrokeKind::Inside);
                    }
                    if resp.clicked() {
                        self.picked = k;
                    }
                    if resp.double_clicked() {
                        *did = Did::Use(Box::new(r.design()));
                    }
                    ui.small(format!("No. {}", r.seed));
                });
                if (k + 1) % across as usize == 0 {
                    ui.end_row();
                }
            }
        });
    }

    /// The picked one's size and what it takes on the loom.
    fn about(&mut self, inches: bool) -> String {
        let r = &self.shown[self.picked].0;
        if self.about.0.as_ref() != Some(r) {
            let d = r.design();
            let colors = d.sections[0].paint.len();
            let loom = match loom::plan(&d, &Machine::default(), inches) {
                Ok(p) => {
                    let changes = match p.changes().count() {
                        0 => "no yarn changes".to_string(),
                        1 => "1 yarn change".to_string(),
                        n => format!("{n} yarn changes"),
                    };
                    format!("On the loom: {} passes, {changes}.", p.passes().count())
                }
                Err(_) => "Too long for the loom, but fine by hand.".into(),
            };
            let text = format!("No. {}: {} rows, {colors} colors. {loom}", r.seed, r.rows);
            self.about = (Some(r.clone()), text);
        }
        self.about.1.clone()
    }

    fn choices(&mut self, ui: &mut egui::Ui, inches: bool) {
        let b = &mut self.base;
        let was = b.theme;
        egui::Grid::new("choices")
            .num_columns(2)
            .spacing(Vec2::new(8.0, 7.0))
            .show(ui, |ui| {
                let group = GROUPS
                    .iter()
                    .position(|g| g.1.contains(&(b.theme as usize)))
                    .unwrap_or(0);
                ui.label("Kind");
                egui::ComboBox::from_id_salt("group")
                    .width(170.0)
                    .selected_text(GROUPS[group].0)
                    .show_ui(ui, |ui| {
                        for (k, (name, range)) in GROUPS.iter().enumerate() {
                            if ui.selectable_label(k == group, *name).clicked() && k != group {
                                b.theme = Theme::ALL[range.start];
                            }
                        }
                    });
                ui.end_row();
                ui.label("Theme");
                egui::ComboBox::from_id_salt("theme")
                    .width(170.0)
                    .height(420.0)
                    .selected_text(b.theme.label())
                    .show_ui(ui, |ui| {
                        for &t in &Theme::ALL[GROUPS[group].1.clone()] {
                            ui.selectable_value(&mut b.theme, t, t.label());
                        }
                    });
                ui.end_row();
                if b.theme != was {
                    // Its own colors and things. The rest stays as it was set.
                    b.paint = b.theme.palettes()[0].to_vec();
                    b.motif = None;
                }
                if !b.theme.motifs().is_empty() {
                    ui.label("Show");
                    let name = b.motif.map_or("Surprise me", |m| m.label());
                    egui::ComboBox::from_id_salt("motif")
                        .width(170.0)
                        .selected_text(name)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut b.motif, None, "Surprise me");
                            for (m, _) in b.theme.motifs() {
                                ui.selectable_value(&mut b.motif, Some(*m), m.label());
                            }
                        });
                    ui.end_row();
                    pick(ui, "Layout", &mut b.arrange, Arrange::ALL, Arrange::label);
                }
                ui.label("Colors");
                ui.vertical(|ui| {
                    // The theme's own palettes, and then each color to change.
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for p in b.theme.palettes() {
                            let n = p.len().min(4);
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(44.0, 18.0), Sense::click());
                            for (k, c) in p.iter().take(n).enumerate() {
                                let w = r.width() / n as f32;
                                let x = r.left() + w * k as f32;
                                let at = egui::Rect::from_min_size(egui::pos2(x, r.top()), Vec2::new(w, r.height()));
                                ui.painter().rect_filled(at, 0.0, Color32::from_rgb(c[0], c[1], c[2]));
                            }
                            let on = b.paint == *p;
                            let line = if on {
                                Color32::from_rgb(40, 90, 200)
                            } else {
                                Color32::from_gray(150)
                            };
                            let line = Stroke::new(if on { 2.5_f32 } else { 1.0 }, line);
                            ui.painter().rect_stroke(r, 2.0, line, StrokeKind::Outside);
                            if resp.on_hover_text("Use these colors").clicked() {
                                b.paint = p.to_vec();
                            }
                        }
                    });
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        ui.spacing_mut().interact_size = Vec2::new(26.0, 20.0);
                        let n = b.colors.min(b.paint.len());
                        for (k, c) in b.paint.iter_mut().take(n).enumerate() {
                            let tip = if k == 0 {
                                "The background, and the hanging cords"
                            } else {
                                "Change this color"
                            };
                            ui.color_edit_button_srgb(c).on_hover_text(tip);
                        }
                    });
                });
                ui.end_row();
                ui.label("Most colors");
                ui.add(egui::Slider::new(&mut b.colors, 2..=6))
                    .on_hover_text("The loom holds 4 at once. More may need a stop to change yarn.");
                ui.end_row();
                ui.label("Rows");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut b.rows).range(ROWS.0..=ROWS.1));
                    ui.weak(format!("{} woven", size(b.rows as f64 * 4.0, inches)));
                })
                .response
                .on_hover_text("The loom weaves up to 55 rows with 2 mm yarn");
                ui.end_row();
                pick(ui, "Symmetry", &mut b.symmetry, Symmetry::ALL, Symmetry::label);
                pick(ui, "Density", &mut b.density, Amount::ALL, Amount::label);
                pick(ui, "Detail", &mut b.detail, Amount::ALL, Amount::label);
                pick(ui, "Border", &mut b.border, Border::ALL, Border::label);
                ui.label("First number");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut b.seed).range(1..=LAST - MANY).speed(1.0))
                        .on_hover_text("The same number and choices always make the same pattern");
                    if ui
                        .button("Shuffle")
                        .on_hover_text("Start from another number")
                        .clicked()
                    {
                        b.seed = any_number();
                    }
                });
                ui.end_row();
            });
    }
}

fn pick<T: Copy + PartialEq>(ui: &mut egui::Ui, name: &str, v: &mut T, all: &[T], label: fn(T) -> &'static str) {
    ui.label(name);
    egui::ComboBox::from_id_salt(name)
        .width(170.0)
        .selected_text(label(*v))
        .show_ui(ui, |ui| {
            for &x in all {
                ui.selectable_value(v, x, label(x));
            }
        });
    ui.end_row();
}
