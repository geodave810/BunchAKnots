//! The box that makes patterns from a theme, a few at a time to choose from.

use crate::color_box::swatch;
use crate::platform;
use eframe::egui::{self, Color32, RichText, Sense, Stroke, StrokeKind, Vec2};
use knots_core::generate::{
    icon, often, Amount, Arrange, Border, Build, Edging, Extra, Ground, Item, Recipe, Size, Symmetry, Theme, GROUPS,
    MOST, ROWS,
};
use knots_core::motif::Motif;
use knots_core::mytheme::{self, MyTheme};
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
    /// Their own themes, and the name of the one that's chosen.
    themes: Vec<MyTheme>,
    mine: Option<String>,
    asking: Asking,
    /// What was just done with a theme.
    note: String,
    /// A small picture of each thing there is.
    icons: Vec<egui::TextureHandle>,
}

/// What the line of buttons is asking about a theme.
#[derive(PartialEq)]
enum Asking {
    Nothing,
    /// A name for the choices there are now.
    Name(String),
    /// Another name for the one that's chosen.
    Rename(String),
    Delete,
}

/// The themes that were saved.
pub fn kept() -> Vec<MyTheme> {
    let t = platform::kept_themes().and_then(|t| mytheme::from_text(&t));
    t.map_or(vec![], |t| t.0)
}

/// The same choices, whatever the number.
fn same(a: &Recipe, b: &Recipe) -> bool {
    Recipe {
        seed: b.seed,
        ..a.clone()
    } == *b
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
        let themes = kept();
        let mine = themes.iter().find(|t| same(&t.recipe, &base)).map(|t| t.name.clone());
        Maker {
            base,
            shown: vec![],
            picked: 0,
            about: (None, String::new()),
            themes,
            mine,
            asking: Asking::Nothing,
            note: String::new(),
            icons: vec![],
        }
    }
    /// The theme that's being built, to go on with later.
    pub fn building(&self) -> Option<Recipe> {
        (self.base.theme == Theme::Own).then(|| self.base.clone())
    }
    /// Starts with a theme to build, or goes on with the last one.
    pub fn builder(d: &Design, last: Option<&Recipe>) -> Maker {
        let mut m = Maker::new(d);
        if let Some(r) = last {
            m.base = r.clone();
            m.mine = m.themes.iter().find(|t| same(&t.recipe, r)).map(|t| t.name.clone());
        } else if m.base.theme != Theme::Own {
            m.base = Recipe {
                colors: 6,
                ..Recipe::new(Theme::Own, any_number())
            };
            m.mine = None;
        }
        m
    }
    /// Starts with one of their own themes.
    pub fn with(t: &MyTheme) -> Maker {
        let mut m = Maker::new(&Design::default());
        m.choose(t.clone());
        m
    }
    fn choose(&mut self, t: MyTheme) {
        self.base = t.recipe;
        self.mine = Some(t.name);
        self.picked = 0;
    }
    /// The one that's chosen, as it was saved.
    fn saved(&self) -> Option<&MyTheme> {
        mytheme::find(&self.themes, self.mine.as_ref()?).map(|k| &self.themes[k])
    }

    /// Changes the list and keeps it. It's read again first, in case another
    /// window or tab has saved one.
    fn change(&mut self, did: String, how: impl FnOnce(&mut Vec<MyTheme>)) {
        self.themes = kept();
        how(&mut self.themes);
        self.note = if platform::keep_themes(&mytheme::to_text(&self.themes)) {
            did
        } else if platform::IS_WEB {
            "This browser won't keep it. Save it to a file instead, in My Themes.".into()
        } else {
            "Couldn't save your themes on this computer.".into()
        };
    }

    /// Adds the themes in a file, and shows the first.
    pub fn take_in(&mut self, file: &str, text: &str) {
        self.asking = Asking::Nothing;
        let Some((list, bad)) = mytheme::from_text(text) else {
            self.note = format!("{file} isn't a Bunch-a-Knots theme.");
            return;
        };
        if list.is_empty() {
            self.note = format!("No theme in {file} could be read. It may be from a newer version.");
            return;
        }
        let mut names = vec![];
        self.change(String::new(), |all| {
            names = list.into_iter().map(|t| mytheme::bring_in(all, t)).collect();
        });
        if let Some(k) = mytheme::find(&self.themes, &names[0]) {
            self.choose(self.themes[k].clone());
        }
        if self.note.is_empty() {
            self.note = match names.len() {
                1 => format!("Added {} to My Themes.", names[0]),
                n => format!("Added {n} themes to My Themes."),
            };
            if bad > 0 {
                self.note += &format!(" {bad} couldn't be read.");
            }
        }
    }

    /// The hanging, named after their own theme if it's from one.
    fn design(&self, r: &Recipe) -> Box<Design> {
        let mut d = r.design();
        if let Some(t) = self.saved().filter(|t| same(&t.recipe, r)) {
            d.name = format!("{} {}", t.name, r.seed);
        }
        Box::new(d)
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
                    did = Did::Use(self.design(&self.shown[self.picked].0));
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
            ui.add_space(2.0);
            self.my_themes(ui);
        });
        if r.should_close() && matches!(did, Did::Nothing) {
            did = Did::Close;
        }
        did
    }

    /// The line for saving the choices as a theme, and looking after them.
    fn my_themes(&mut self, ui: &mut egui::Ui) {
        let mut asking = std::mem::replace(&mut self.asking, Asking::Nothing);
        let renaming = matches!(asking, Asking::Rename(_));
        ui.horizontal_wrapped(|ui| {
            let next = match &mut asking {
                Asking::Nothing => self.theme_buttons(ui),
                Asking::Name(name) | Asking::Rename(name) => self.ask_name(ui, name, renaming),
                Asking::Delete => self.ask_delete(ui),
            };
            if let Some(next) = next {
                asking = next;
            }
        });
        self.asking = asking;
        // Always there, so that the box doesn't jump.
        ui.label(&self.note);
    }

    fn theme_buttons(&mut self, ui: &mut egui::Ui) -> Option<Asking> {
        let mut next = None;
        if ui
            .button("Save as My Theme…")
            .on_hover_text("Keep these choices under a name of your own")
            .clicked()
        {
            next = Some(Asking::Name(String::new()));
        }
        if let Some(t) = self.saved().cloned() {
            let changed = !same(&t.recipe, &self.base);
            if ui
                .add_enabled(changed, egui::Button::new("Save Changes"))
                .on_hover_text(format!("Keep the changes in {}", t.name))
                .clicked()
            {
                let new = MyTheme {
                    recipe: self.base.clone(),
                    name: t.name.clone(),
                };
                self.change(format!("Saved the changes in {}.", t.name), |all| {
                    mytheme::put(all, new)
                });
            }
            if ui.button("Rename…").clicked() {
                next = Some(Asking::Rename(t.name.clone()));
            }
            if ui.button("Delete…").clicked() {
                next = Some(Asking::Delete);
            }
            if ui
                .button("Save to a File…")
                .on_hover_text("To send to someone, or to keep a copy")
                .clicked()
            {
                self.to_file(&t);
            }
        }
        if ui
            .button("Open a Theme File…")
            .on_hover_text("Add a theme that someone sent you")
            .clicked()
        {
            platform::ask_open(ui.ctx(), platform::Want::Theme);
        }
        if next.is_some() {
            self.note.clear();
        }
        next
    }

    fn ask_name(&mut self, ui: &mut egui::Ui, name: &mut String, renaming: bool) -> Option<Asking> {
        ui.label("Name");
        let r = ui.add(
            egui::TextEdit::singleline(name)
                .char_limit(mytheme::LONGEST)
                .hint_text("Such as Cabin colors")
                .desired_width(190.0),
        );
        let entered = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let tidy = mytheme::tidy_name(name);
        let there = mytheme::find(&self.themes, &tidy).map(|k| &self.themes[k].name);
        // A theme may have its own name again, with other capitals.
        let taken = there.is_some() && !(renaming && there == self.mine.as_ref());
        let word = if taken { "Replace" } else { "Save" };
        let ok = ui.add_enabled(!tidy.is_empty(), egui::Button::new(word)).clicked();
        let cancel = ui.button("Cancel").clicked();
        if taken {
            ui.label("You already have one with that name.");
        }
        // Return is enough for a new name, but not to replace one.
        if ok || entered && !taken && !tidy.is_empty() {
            let old = self.mine.clone().filter(|_| renaming);
            let t = MyTheme {
                name: tidy.clone(),
                recipe: match self.saved().filter(|_| renaming) {
                    Some(t) => t.recipe.clone(),
                    None => self.base.clone(),
                },
            };
            self.change(format!("Saved {tidy} in My Themes."), |all| {
                if let Some(k) = old.and_then(|o| mytheme::find(all, &o)) {
                    all.remove(k);
                }
                mytheme::put(all, t);
            });
            self.mine = Some(tidy);
            return Some(Asking::Nothing);
        }
        if name.is_empty() && !r.has_focus() && !cancel {
            r.request_focus();
        }
        cancel.then_some(Asking::Nothing)
    }

    fn ask_delete(&mut self, ui: &mut egui::Ui) -> Option<Asking> {
        let name = self.mine.clone().unwrap_or_default();
        ui.label(format!("Delete {name}? Patterns made from it stay."));
        if ui.button("Delete").clicked() {
            self.change(format!("Deleted {name}."), |all| {
                if let Some(k) = mytheme::find(all, &name) {
                    all.remove(k);
                }
            });
            self.mine = None;
            return Some(Asking::Nothing);
        }
        ui.button("Keep It").clicked().then_some(Asking::Nothing)
    }

    fn to_file(&mut self, t: &MyTheme) {
        let plain = |c: char| {
            if c.is_alphanumeric() || " -_".contains(c) {
                c
            } else {
                ' '
            }
        };
        let name: String = t.name.chars().map(plain).collect();
        let name = if name.trim().is_empty() { "Theme" } else { name.trim() };
        let at = platform::ask_save(&format!("{name}.knottheme"), "Bunch-a-Knots theme", "knottheme");
        if let Some(p) = at {
            let text = mytheme::to_text(std::slice::from_ref(t));
            self.note = match platform::write(&p, text.as_bytes()) {
                Ok(()) => format!("{} {}.", platform::SAVED, platform::name_of(&p)),
                Err(e) => format!("Couldn't save: {e}"),
            };
        }
    }

    /// The pictures, to click on. Clicking twice uses one.
    fn gallery(&mut self, ui: &mut egui::Ui, tall: f32, did: &mut Did) {
        let across = 3.0;
        let w = ((ui.available_width() - 30.0) / across).max(60.0);
        // All the same size, in the shape they're woven.
        let shape = self.base.rows as f32 * 4.0 / 201.6;
        let w = w.min((tall / 2.0 - 34.0).max(70.0) / shape);
        let mut pick = self.picked;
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
                        pick = k;
                    }
                    if resp.double_clicked() {
                        *did = Did::Use(self.design(r));
                    }
                    ui.small(format!("No. {}", r.seed));
                });
                if (k + 1) % across as usize == 0 {
                    ui.end_row();
                }
            }
        });
        self.picked = pick;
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
        let own = self.saved().is_some();
        let (mut choose, mut leave, mut build) = (None, false, false);
        if self.icons.is_empty() {
            self.icons = Motif::ALL.iter().map(|&m| load_icon(ui.ctx(), m)).collect();
        }
        let icons = &self.icons;
        let b = &mut self.base;
        let was = b.theme;
        egui::Grid::new("choices")
            .num_columns(2)
            .spacing(Vec2::new(8.0, 7.0))
            .show(ui, |ui| {
                let group = GROUPS.iter().position(|g| g.1.contains(&b.theme)).unwrap_or(0);
                ui.label("Kind");
                egui::ComboBox::from_id_salt("group")
                    .width(170.0)
                    .selected_text(match b.theme {
                        _ if own => "My Themes",
                        Theme::Own => Theme::Own.label(),
                        _ => GROUPS[group].0,
                    })
                    .show_ui(ui, |ui| {
                        if let Some(t) = self.themes.first() {
                            if ui.selectable_label(own, "My Themes").clicked() && !own {
                                choose = Some(t.clone());
                            }
                        }
                        let on = b.theme == Theme::Own && !own;
                        let it = ui.selectable_label(on, Theme::Own.label());
                        if it.on_hover_text("Mix pictures from any theme").clicked() && !on {
                            build = true;
                        }
                        ui.separator();
                        for (k, (name, themes)) in GROUPS.iter().enumerate() {
                            let on = k == group && !own && b.theme != Theme::Own;
                            if ui.selectable_label(on, *name).clicked() && !on {
                                if own {
                                    // None of their own choices are left.
                                    *b = Recipe::new(themes[0], b.seed);
                                    leave = true;
                                }
                                b.theme = themes[0];
                            }
                        }
                    });
                ui.end_row();
                if own || b.theme != Theme::Own {
                    ui.label("Theme");
                    let shown = self.mine.as_deref().filter(|_| own).unwrap_or(b.theme.label());
                    egui::ComboBox::from_id_salt("theme")
                        .width(170.0)
                        .height(420.0)
                        .truncate()
                        .selected_text(shown)
                        .show_ui(ui, |ui| {
                            if own {
                                for t in &self.themes {
                                    let on = self.mine.as_ref() == Some(&t.name);
                                    if ui.selectable_label(on, &t.name).clicked() {
                                        choose = Some(t.clone());
                                    }
                                }
                                return;
                            }
                            for &t in GROUPS[group].1 {
                                ui.selectable_value(&mut b.theme, t, t.label());
                            }
                        });
                    ui.end_row();
                }
                if own && b.theme != Theme::Own {
                    ui.label("Based on");
                    ui.label(b.theme.label());
                    ui.end_row();
                }
                if b.theme != was {
                    // Its own colors and things. The rest stays as it was set.
                    b.paint = b.theme.palettes()[0].to_vec();
                    b.motif = None;
                    b.build = None;
                    if b.arrange == Arrange::Pair {
                        b.arrange = Arrange::Auto;
                    }
                }
                let (paint, k) = (b.paint.clone(), b.colors.min(b.paint.len()));
                if let Some(x) = &mut b.build {
                    things(ui, x, icons, &paint[1..k]);
                    pick(ui, "Layout", &mut b.arrange, Arrange::ALL, |a| match a {
                        Arrange::Auto => "Surprise me",
                        a => a.label(),
                    });
                    pick(ui, "Background", &mut x.ground, Ground::ALL, Ground::label);
                    if b.arrange == Arrange::Bands
                        && matches!(x.ground, Ground::Hills | Ground::Mountains | Ground::Sea | Ground::Sky)
                    {
                        ui.label("");
                        ui.small("Bands leave this background out.");
                        ui.end_row();
                    }
                    pick(ui, "Around them", &mut x.extra, Extra::ALL, Extra::label);
                    pick(ui, "Picture size", &mut x.size, Size::ALL, Size::label);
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
                    let some: Vec<Arrange> = Arrange::ALL.iter().copied().filter(|a| *a != Arrange::Pair).collect();
                    pick(ui, "Layout", &mut b.arrange, &some, Arrange::label);
                }
                ui.label("Colors");
                ui.vertical(|ui| {
                    // The theme's own palettes, and then each color to change.
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for p in b.theme.palettes() {
                            let resp = swatch(ui, &p[..p.len().min(4)], b.paint == *p);
                            if resp.on_hover_text("Use these colors").clicked() {
                                b.paint = p.to_vec();
                            }
                        }
                    });
                    ui.menu_button("More Colors", |ui| {
                        ui.set_width(250.0);
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            for (group, themes) in GROUPS {
                                ui.strong(group);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(7.0, 7.0);
                                    for t in themes {
                                        for p in t.palettes() {
                                            if swatch(ui, p, b.paint == *p).on_hover_text(t.label()).clicked() {
                                                b.paint = p.to_vec();
                                                ui.close_menu();
                                            }
                                        }
                                    }
                                });
                            }
                        });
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
                if let Some(x) = b
                    .build
                    .as_mut()
                    .filter(|_| !matches!(b.border, Border::Auto | Border::None))
                {
                    pick(ui, "Border style", &mut x.edging, Edging::ALL, Edging::label);
                }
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
        if build {
            // Starts as what was there, with its colors.
            if b.theme != Theme::Own {
                *b = b.to_build();
            }
            leave = true;
        }
        if leave {
            self.mine = None;
        }
        if let Some(t) = choose {
            self.note.clear();
            self.choose(t);
        }
    }
}

fn load_icon(ctx: &egui::Context, m: Motif) -> egui::TextureHandle {
    const N: usize = 64;
    let px = icon(m, N);
    let pixels = px
        .iter()
        .map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
        .collect();
    let image = egui::ColorImage { size: [N, N], pixels };
    ctx.load_texture(format!("thing-{}", m.label()), image, egui::TextureOptions::LINEAR)
}

/// What a built theme shows: a line for each thing, and a way to add more.
fn things(ui: &mut egui::Ui, x: &mut Build, icons: &[egui::TextureHandle], paint: &[[u8; 3]]) {
    ui.label("Pictures");
    ui.vertical(|ui| {
        ui.menu_button("Choose Pictures…", |ui| {
            ui.set_width(286.0);
            ui.label(format!("Click to add or take away, up to {MOST}."));
            egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(5.0);
                for (r, line) in Motif::ALL.chunks(6).enumerate() {
                    ui.horizontal(|ui| {
                        for (c, &m) in line.iter().enumerate() {
                            let at = x.items.iter().position(|i| i.motif == m);
                            let full = at.is_none() && x.items.len() >= MOST;
                            let sense = if full { Sense::hover() } else { Sense::click() };
                            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(40.0), sense);
                            picture_button(ui, rect, &icons[r * 6 + c], at.is_some(), resp.hovered());
                            if resp.on_hover_text(m.label()).clicked() {
                                match at {
                                    Some(k) => {
                                        x.items.remove(k);
                                    }
                                    None => x.items.push(Item::new(m)),
                                }
                            }
                        }
                    });
                }
            });
            if ui.button("Done").clicked() {
                ui.close_menu();
            }
        });
        if x.items.is_empty() {
            ui.small("None: only the background.");
        }
        let mut gone = None;
        for (k, i) in x.items.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                let n = Motif::ALL.iter().position(|m| *m == i.motif).unwrap_or(0);
                picture_button(ui, rect, &icons[n], false, false);
                resp.on_hover_text(i.motif.label());
                egui::ComboBox::from_id_salt(("often", k))
                    .width(92.0)
                    .selected_text(often(i.often))
                    .show_ui(ui, |ui| {
                        for &a in Amount::ALL {
                            ui.selectable_value(&mut i.often, a, often(a));
                        }
                    })
                    .response
                    .on_hover_text(format!("How often there's a {}", i.motif.label().to_lowercase()));
                let now = i.color.and_then(|c| paint.get(c - 1));
                let button = match now {
                    Some(c) => egui::Button::new("      ").fill(Color32::from_rgb(c[0], c[1], c[2])),
                    None => egui::Button::new("Color"),
                };
                let tip = "Its main color. Left alone, it's the nearest to its usual one.";
                egui::menu::menu_custom_button(ui, button, |ui| {
                    if ui.selectable_label(now.is_none(), "The usual color").clicked() {
                        i.color = None;
                        ui.close_menu();
                    }
                    ui.horizontal(|ui| {
                        for (c, p) in paint.iter().enumerate() {
                            if swatch(ui, &[*p], i.color == Some(c + 1)).clicked() {
                                i.color = Some(c + 1);
                                ui.close_menu();
                            }
                        }
                    });
                })
                .response
                .on_hover_text(tip);
                if ui.small_button("×").on_hover_text("Take it away").clicked() {
                    gone = Some(k);
                }
            });
        }
        if let Some(k) = gone {
            x.items.remove(k);
        }
    });
    ui.end_row();
}

fn picture_button(ui: &egui::Ui, rect: egui::Rect, t: &egui::TextureHandle, on: bool, over: bool) {
    // Gray enough for the white things to show.
    let back = if over {
        Color32::from_gray(185)
    } else {
        Color32::from_gray(205)
    };
    ui.painter().rect_filled(rect, 3.0, back);
    let all = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    ui.painter().image(t.id(), rect.shrink(2.0), all, Color32::WHITE);
    if on {
        let ring = Stroke::new(2.5_f32, Color32::from_rgb(40, 90, 200));
        ui.painter().rect_stroke(rect, 3.0, ring, StrokeKind::Outside);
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
