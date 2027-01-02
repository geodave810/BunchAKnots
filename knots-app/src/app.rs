//! The program's window: cords on the left, the piece in the middle, sections
//! and the cut list on the right.

use crate::color_box;
use crate::help::{self, Help};
use crate::platform::{self, IS_WEB};
use crate::{beads, library, link, loom_box, maker};
use eframe::egui::{self, Color32, RichText};
use knots_core::gif::GifWriter;
use knots_core::mytheme::MyTheme;
use knots_core::render::render;
use knots_core::report::{size, total_text, Report};
use knots_core::{Colors, CordLook, Design, Dir, Kind, Model, Preset, Rgba, Section, Shape, Top, View};
use std::f64::consts::PI;
use std::time::Duration;
use web_time::Instant;

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub const TITLE: &str = "Bunch-a-Knots Macramé & Weaving Designer";
/// From Cargo.toml, the one place to change it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const BG: [u8; 3] = [250, 247, 242];

/// What the picture is showing.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Piece,
    /// The whole piece being made.
    Making,
    /// A short sample of one section being made.
    HowTo(usize),
}

/// On a narrow screen, one part of the window at a time.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Picture,
    Cords,
    Sections,
}

/// The share link boxes.
enum Share {
    Give(String),
    Take(String, String),
}

/// How long the picture has to be still before it's drawn smoothly.
const PAUSE: Duration = Duration::from_millis(250);

/// Something that would lose unsaved changes, waiting for an answer.
#[derive(Clone)]
enum Pending {
    Start(Box<Design>),
    Open,
    Quit,
}

pub struct KnotApp {
    design: Design,
    model: Model,
    report: Report,
    selected: usize,
    inches: bool,
    want_len: f64,

    show: Show,
    demo: Option<(Design, Model)>,
    t: f64,
    playing: bool,
    speed: f64,

    yaw: f64,
    pitch: f64,
    zoom: f64,
    pan: egui::Vec2,
    picture: Option<egui::TextureHandle>,
    /// What the picture was drawn from: the view, its size, quality and moment.
    drawn: Option<(View, [usize; 2], u32, f64)>,
    /// When it last moved, when it was last drawn and how long that took, and
    /// how much of the full detail is quick enough while it moves.
    moved: Instant,
    drew: (Instant, Duration),
    detail: f32,
    /// The design that the model was made from.
    built: Design,

    /// The design as last settled, and the ones before and after it.
    settled: Design,
    undo: Vec<Design>,
    redo: Vec<Design>,
    saved: Design,
    /// The section a bead photo is being picked for, and the small pictures.
    picking: Option<usize>,
    thumbs: Vec<egui::TextureHandle>,
    path: Option<platform::Place>,
    pending: Option<Pending>,
    quitting: bool,
    /// A GIF being made, and where it goes.
    gif: Option<(platform::Job<Vec<u8>>, platform::Place)>,
    page: Page,
    kept: String,
    /// The ready-made designs. Working out their patterns takes a moment, so
    /// it's done once.
    samples: Vec<(&'static str, Vec<Design>)>,
    share: Option<Share>,
    help: Option<Help>,
    /// The Save for Loom box is open.
    loom: Option<loom_box::LoomBox>,
    colors: Option<color_box::ColorBox>,
    /// The last theme that was being built.
    building: Option<knots_core::generate::Recipe>,
    /// The color being painted with, and whether the picture is out of date
    /// (big pieces wait until the mouse is let go).
    brush: u8,
    /// Painting a woven picture does both sides at once.
    both_sides: bool,
    /// The Make a Pattern box.
    maker: Option<maker::Maker>,
    stale: bool,
    waiting: Option<Design>,
    status: String,
    title: String,
}

impl KnotApp {
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<platform::Place>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Light);
        cc.egui_ctx.all_styles_mut(|s| {
            for (kind, font) in s.text_styles.iter_mut() {
                font.size += if *kind == egui::TextStyle::Small { 2.0 } else { 1.0 };
            }
            let ink = Color32::from_rgb(38, 38, 42);
            s.visuals.widgets.noninteractive.fg_stroke.color = ink;
            s.visuals.widgets.inactive.fg_stroke.color = ink;
        });
        let mut samples = Design::sample_groups();
        samples.extend(knots_core::generate::collections());
        let mut design = samples
            .iter()
            .flat_map(|g| &g.1)
            .find(|d| d.name.starts_with("Square"))
            .cloned()
            .unwrap_or_default();
        library::fill(&mut design);
        let model = design.build();
        let report = design.report(&model, true);
        let mut a = KnotApp {
            settled: design.clone(),
            saved: design.clone(),
            design,
            model,
            report,
            selected: 0,
            inches: true,
            want_len: 7.0 * 25.4,
            show: Show::Piece,
            demo: None,
            t: 0.0,
            playing: false,
            speed: 1.0,
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
            picture: None,
            drawn: None,
            moved: Instant::now(),
            drew: (Instant::now(), Duration::ZERO),
            detail: 1.0,
            built: Design::default(),
            undo: vec![],
            redo: vec![],
            picking: None,
            thumbs: vec![],
            path: None,
            pending: None,
            quitting: false,
            gif: None,
            page: Page::Picture,
            kept: String::new(),
            samples,
            share: None,
            help: None,
            loom: None,
            colors: None,
            building: None,
            brush: 0,
            both_sides: false,
            maker: None,
            stale: false,
            waiting: None,
            status: "Drag the picture to turn it. The Patterns menu has more designs.".into(),
            title: String::new(),
        };
        if let Some(f) = file {
            match platform::read(&f) {
                Ok(t) if knots_core::mytheme::from_text(&t).is_some() => {
                    let mut m = maker::Maker::new(&a.design);
                    m.take_in(&platform::name_of(&f), &t);
                    a.maker = Some(m);
                }
                Ok(t) => a.open_text(&t, Some(f)),
                Err(e) => a.status = format!("Couldn't open the file: {e}"),
            }
        } else {
            let kept = platform::kept().and_then(|t| Design::from_text(&t).ok()).map(|x| x.0);
            let linked = platform::linked().map(|l| link::unpack(&l));
            match (linked, kept) {
                (Some(Ok(d)), kept) => {
                    if let Some(k) = kept.filter(|k| *k != d) {
                        platform::put_aside(&k.to_text());
                    }
                    a.start(d);
                    a.status = "Opened the design from the link. Your own last design is under File.".into();
                }
                (bad, Some(d)) => {
                    a.start(d);
                    a.status = match bad {
                        Some(Err(e)) => e,
                        _ => "Here is your design from last time. The Patterns menu has more to try.".into(),
                    };
                }
                (Some(Err(e)), None) => a.status = e,
                (None, None) => {}
            }
        }
        a
    }

    fn rebuild(&mut self) {
        self.stale = false;
        self.waiting = None;
        self.model = self.design.rebuild(&self.built, &self.model);
        self.built = self.design.clone();
        self.report = self.design.report(&self.model, self.inches);
        self.selected = self.selected.min(self.design.sections.len().saturating_sub(1));
        if let Show::HowTo(i) = self.show {
            self.demo = self.design.demo(i).map(|d| (d.clone(), d.build()));
            if self.demo.is_none() {
                self.show = Show::Piece;
            }
        }
        self.drawn = None;
        // Drawn quickly first, for when one change follows another.
        self.moved = Instant::now();
    }

    fn start(&mut self, d: Design) {
        self.design = d;
        library::fill(&mut self.design);
        // A hanger looks best turned a little, seen from just above.
        let hanger = self
            .design
            .sections
            .iter()
            .any(|s| matches!(s.kind, Kind::Hanger | Kind::NetBag));
        // So does a bracelet, to see it's a ring.
        let worn = self
            .design
            .sections
            .first()
            .is_some_and(|s| s.kind == Kind::TurksHead && s.mat.worn);
        // And a basket shows its inside too.
        let basket = self
            .design
            .sections
            .first()
            .is_some_and(|s| s.kind.family() == "Baskets");
        (self.yaw, self.pitch) = match (hanger, worn) {
            _ if basket => (0.3, -0.5),
            (true, _) => (0.4, -0.2),
            (_, true) => (0.0, -0.4),
            _ => (0.0, 0.0),
        };
        self.selected = 0;
        self.picking = None;
        self.saved = self.design.clone();
        self.settled = self.design.clone();
        self.undo.clear();
        self.redo.clear();
        self.path = None;
        self.selected = 0;
        self.show = Show::Piece;
        self.playing = false;
        self.fit();
        self.rebuild();
    }

    fn fit(&mut self) {
        self.zoom = 1.0;
        self.pan = egui::Vec2::ZERO;
        self.drawn = None;
    }

    /// Does `p` now, or asks first when there are unsaved changes.
    fn ask(&mut self, p: Pending, ctx: &egui::Context) {
        if self.design == self.saved {
            self.go(p, ctx);
        } else {
            self.pending = Some(p);
        }
    }

    fn go(&mut self, p: Pending, ctx: &egui::Context) {
        match p {
            Pending::Start(d) => self.start(*d),
            Pending::Open => platform::ask_open(ctx, platform::Want::Design),
            Pending::Quit => {
                self.quitting = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn open_text(&mut self, text: &str, from: Option<platform::Place>) {
        match Design::from_text(text) {
            Ok((d, skipped)) => {
                self.start(d);
                self.status = if skipped > 0 {
                    format!("Opened. Lines not understood and left out: {skipped}.")
                } else {
                    "Opened.".into()
                };
                self.path = from;
            }
            Err(e) => self.status = format!("Couldn't open the file: {e}"),
        }
    }

    /// Saves; false if it was cancelled or failed.
    fn save(&mut self, new_name: bool) -> bool {
        let path = match &self.path {
            Some(p) if !new_name => p.clone(),
            _ => {
                let Some(p) = self.pick("Bunch-a-Knots design", "knots") else {
                    return false;
                };
                p
            }
        };
        match platform::write(&path, self.design.to_text().as_bytes()) {
            Ok(()) => {
                self.saved = self.design.clone();
                self.status = format!("{} {}.", platform::SAVED, platform::name_of(&path));
                self.path = Some(path);
                true
            }
            Err(e) => {
                self.status = format!("Couldn't save: {e}");
                false
            }
        }
    }

    fn pick(&self, what: &str, ext: &str) -> Option<platform::Place> {
        let name: String = self
            .design
            .name
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_".contains(c) {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        let name = if name.trim().is_empty() { "Design" } else { name.trim() };
        platform::ask_save(&format!("{name}.{ext}"), what, ext)
    }

    fn write(&mut self, p: &platform::Place, data: &[u8]) {
        self.status = match platform::write(p, data) {
            Ok(()) => format!("{} {}.", platform::SAVED, platform::name_of(p)),
            Err(e) => format!("Couldn't save: {e}"),
        };
    }

    /// The design and model in the picture.
    fn shown(&self) -> (&Design, &Model) {
        match (&self.show, &self.demo) {
            (Show::HowTo(_), Some((d, m))) => (d, m),
            _ => (&self.design, &self.model),
        }
    }

    /// The picture as it's turned now, `most` pixels along its longer side.
    fn picture_of(&self, d: &Design, m: &Model, t: f64, most: f64, bg: [u8; 3]) -> Rgba {
        let (_, e) = m.extent();
        let (sy, cy) = (self.yaw.sin().abs(), self.yaw.cos().abs());
        let hw = e[0] * cy + e[2] * sy;
        let hh = e[1] * self.pitch.cos() + e[2].max(e[0] * sy) * self.pitch.sin().abs();
        let (w, h) = if hh > hw {
            ((most * hw / hh).max(most / 5.0), most)
        } else {
            (most, (most * hh / hw).max(most / 5.0))
        };
        let view = View::fit(m, w, h, self.yaw, self.pitch);
        render(&m.partly(t), d.look, view, w as u32, h as u32, 2, bg)
    }

    /// The printed design sheet, as a PDF.
    fn save_sheet(&mut self) {
        let im = self.picture_of(&self.design, &self.model, f64::MAX, 2000.0, [255; 3]);
        let rgb: Vec<u8> = im.pixels.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        let mut jpeg = Vec::new();
        let made = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90).encode(
            &rgb,
            im.width,
            im.height,
            image::ExtendedColorType::Rgb8,
        );
        if let Err(e) = made {
            self.status = format!("Couldn't make the sheet: {e}");
            return;
        }
        let pdf = knots_core::pdf::design_sheet(&knots_core::pdf::Sheet {
            design: &self.design,
            model: &self.model,
            report: &self.report,
            inches: self.inches,
            jpeg: &jpeg,
            pixels: (im.width, im.height),
            version: VERSION,
        });
        let Some(p) = self.pick("PDF", "pdf") else { return };
        self.write(&p, &pdf);
        platform::show(&p);
    }

    /// Puts a photo on the beads it was picked for.
    fn use_photo(&mut self, p: knots_core::Photo) {
        let i = self.picking.take().unwrap_or(self.selected);
        if let Some(s) = self.design.sections.get_mut(i).filter(|s| s.kind == Kind::Beads) {
            s.rgb = library::color(&p);
            s.photo = library::shared(p);
            self.stale = true;
        }
    }

    /// The box of bead photos to choose from.
    fn photo_box(&mut self, ctx: &egui::Context) {
        let Some(i) = self.picking else { return };
        if self.thumbs.is_empty() {
            for b in beads::BEADS {
                let im = library::find(b.0, "").unwrap_or(Rgba::filled(1, 1, [0; 4]));
                let im = egui::ColorImage::from_rgba_unmultiplied([im.width as usize, im.height as usize], &im.pixels);
                self.thumbs
                    .push(ctx.load_texture(b.0, im, egui::TextureOptions::LINEAR));
            }
        }
        let room = ctx.screen_rect().size();
        let tall = (room.y - 190.0).clamp(150.0, 520.0);
        let (mut close, mut chosen) = (false, None);
        egui::Modal::new("photos".into()).show(ctx, |ui| {
            ui.set_width((room.x - 50.0).clamp(220.0, 640.0));
            ui.heading("Bead photos");
            ui.label("From Bunch-a-Beads. Set the size after you choose one.");
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                // One height from the start, or the box would grow as it's used.
                .max_height(tall)
                .min_scrolled_height(tall)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                        for (k, t) in self.thumbs.iter().enumerate() {
                            let (r, resp) = ui.allocate_exact_size(egui::vec2(82.0, 96.0), egui::Sense::click());
                            let shade = if resp.hovered() { 214 } else { 236 };
                            ui.painter().rect_filled(r, 5.0, Color32::from_gray(shade));
                            let size = t.size_vec2();
                            let size = size * (46.0 / size.x.max(size.y));
                            let at = egui::Rect::from_center_size(r.center() - egui::vec2(0.0, 18.0), size);
                            ui.painter().image(
                                t.id(),
                                at,
                                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                            let text = ui.painter().layout(
                                beads::BEADS[k].1.into(),
                                egui::FontId::proportional(10.5),
                                Color32::from_gray(30),
                                78.0,
                            );
                            let x = r.center().x - text.size().x / 2.0;
                            ui.painter()
                                .galley(egui::pos2(x, r.bottom() - 40.0), text, Color32::BLACK);
                            if resp.clicked() {
                                chosen = library::built_in(beads::BEADS[k].0);
                            }
                        }
                    });
                });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button("My Own Picture…")
                    .on_hover_text("A PNG or JPEG of one bead, with its hole from side to side")
                    .clicked()
                {
                    platform::ask_open(ctx, platform::Want::Picture);
                }
                if ui.button("Plain Color").clicked() {
                    if let Some(s) = self.design.sections.get_mut(i) {
                        s.photo = None;
                        self.stale = true;
                    }
                    close = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        if let Some(p) = chosen {
            self.use_photo(p);
        } else if close {
            self.picking = None;
        }
    }

    fn save_image(&mut self) {
        let (d, m) = self.shown();
        let im = self.picture_of(d, m, self.time(), 2400.0, BG);
        let Some(p) = self.pick("PNG picture", "png") else {
            return;
        };
        let mut png = Vec::new();
        let made = image::ImageEncoder::write_image(
            image::codecs::png::PngEncoder::new(&mut png),
            &im.pixels,
            im.width,
            im.height,
            image::ExtendedColorType::Rgba8,
        );
        match made {
            Ok(()) => self.write(&p, &png),
            Err(e) => self.status = format!("Couldn't make the picture: {e}"),
        }
    }

    fn save_gif(&mut self) {
        if self.gif.is_some() {
            self.status = "Still making the last GIF.".into();
            return;
        }
        let Some(p) = self.pick("Animated GIF", "gif") else {
            return;
        };
        let (d, m) = self.shown();
        let mut g = GifMaker::new(d.clone(), m.clone(), self.yaw, self.pitch);
        self.gif = Some((platform::Job::new(move || g.step()), p));
        self.status = "Making the GIF… this can take a minute. You can carry on.".into();
    }

    fn time(&self) -> f64 {
        if self.show == Show::Piece {
            f64::MAX
        } else {
            self.t
        }
    }

    fn play(&mut self, show: Show) {
        self.show = show;
        self.t = 0.0;
        self.playing = true;
        self.fit();
        self.rebuild();
        if self.show == Show::Piece {
            self.status = "This section needs more cords.".into();
            self.playing = false;
        }
    }

    fn menus(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut, Modifiers};
        let cmd = |k| KeyboardShortcut::new(Modifiers::COMMAND, k);
        let hit = |k| ctx.input_mut(|i| i.consume_shortcut(&cmd(k)));
        if hit(Key::S) {
            self.save(false);
        }
        if hit(Key::O) {
            self.ask(Pending::Open, ctx);
        }
        if hit(Key::P) {
            self.save_sheet();
        }
        if hit(Key::N) {
            self.ask(Pending::Start(Box::default()), ctx);
        }
        if !IS_WEB && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.help = Some(Help::HowTo);
        }
        let (mut undo, mut redo) = (false, false);
        // Leave Ctrl+Z to a text box while typing in it.
        if ctx.memory(|m| m.focused()).is_none() {
            undo = hit(Key::Z);
            redo = hit(Key::Y);
        }
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    let item = |ui: &mut egui::Ui, t: &str, k: &str| {
                        let b = ui.add(egui::Button::new(t).shortcut_text(k)).clicked();
                        if b {
                            ui.close_menu();
                        }
                        b
                    };
                    if item(ui, "New", "Ctrl+N") {
                        self.ask(Pending::Start(Box::default()), ctx);
                    }
                    if item(ui, "Open…", "Ctrl+O") {
                        self.ask(Pending::Open, ctx);
                    }
                    if item(ui, "Save", "Ctrl+S") {
                        self.save(false);
                    }
                    if !IS_WEB && item(ui, "Save As…", "") {
                        self.save(true);
                    }
                    ui.separator();
                    if let Some(page) = platform::page_address() {
                        if item(ui, "Share as a Link…", "") {
                            self.share = Some(Share::Give(format!("{page}{}{}", link::MARK, link::pack(&self.design))));
                        }
                        if let Some(d) = platform::put_aside_earlier().and_then(|t| Design::from_text(&t).ok()) {
                            if item(ui, "My Design From Before the Link", "") {
                                self.ask(Pending::Start(Box::new(d.0)), ctx);
                            }
                        }
                    }
                    if item(ui, "Open a Share Link…", "") {
                        self.share = Some(Share::Take(String::new(), String::new()));
                    }
                    ui.separator();
                    if item(ui, "Design Sheet to Print (PDF)…", "Ctrl+P") {
                        self.save_sheet();
                    }
                    if item(ui, "Save for Loom…", "") {
                        self.loom = Some(loom_box::LoomBox::new());
                    }
                    if item(ui, "Save Image…", "") {
                        self.save_image();
                    }
                    if item(ui, "Save GIF of It Being Made…", "") {
                        self.save_gif();
                    }
                    if item(ui, "Save Cut List and Steps…", "") {
                        if let Some(p) = self.pick("Text", "txt") {
                            let t = self.report.text(&self.design.name, self.inches);
                            self.write(&p, t.as_bytes());
                        }
                    }
                    if !IS_WEB && item(ui, "Quit", "") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(!self.undo.is_empty(), egui::Button::new("Undo").shortcut_text("Ctrl+Z"))
                        .clicked()
                    {
                        undo = true;
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(!self.redo.is_empty(), egui::Button::new("Redo").shortcut_text("Ctrl+Y"))
                        .clicked()
                    {
                        redo = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    let colors = ui
                        .button("Change Colors…")
                        .on_hover_text("Other colors for the whole piece. The pattern stays as it is.");
                    if colors.clicked() {
                        self.colors = Some(color_box::ColorBox::new(&self.design));
                        ui.close_menu();
                    }
                });
                ui.menu_button("Patterns", |ui| {
                    let make = ui.button("Make a Pattern…").on_hover_text(
                        "New wall hangings from a theme: seasons, holidays, nature, the coast and shapes",
                    );
                    if make.clicked() {
                        self.maker = Some(maker::Maker::new(&self.design));
                        ui.close_menu();
                    }
                    let own = ui
                        .button("Build Your Own Theme…")
                        .on_hover_text("Mix pictures from any theme, with your own background and colors");
                    if own.clicked() {
                        self.maker = Some(maker::Maker::builder(&self.design, self.building.as_ref()));
                        ui.close_menu();
                    }
                    // Read when the menu is opened, and not on every frame.
                    let mine = ui.menu_button("My Themes", |ui| {
                        let key = egui::Id::new("my themes");
                        let list = ui.data(|d| d.get_temp::<std::sync::Arc<Vec<MyTheme>>>(key));
                        let list = list.unwrap_or_else(|| {
                            let l = std::sync::Arc::new(maker::kept());
                            ui.data_mut(|d| d.insert_temp(key, l.clone()));
                            l
                        });
                        if list.is_empty() {
                            ui.label("None yet. Save one in Make a Pattern.");
                        }
                        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                            for t in list.iter() {
                                if ui.button(&t.name).clicked() {
                                    self.maker = Some(maker::Maker::with(t));
                                    ui.close_menu();
                                }
                            }
                        });
                    });
                    if mine.inner.is_none() {
                        ui.data_mut(|d| d.remove::<std::sync::Arc<Vec<MyTheme>>>(egui::Id::new("my themes")));
                    }
                    ui.separator();
                    let mut chosen = None;
                    for (group, list) in &self.samples {
                        // The themes come after the kinds of things to make.
                        if *group == knots_core::generate::GROUPS[0].0 {
                            ui.separator();
                        }
                        ui.menu_button(*group, |ui| {
                            for d in list {
                                if ui.button(&d.name).clicked() {
                                    chosen = Some(d.clone());
                                    ui.close_menu();
                                }
                            }
                        });
                    }
                    if let Some(d) = chosen {
                        self.ask(Pending::Start(Box::new(d)), ctx);
                    }
                });
                ui.menu_button("Help", |ui| {
                    let how = egui::Button::new("How to Use Bunch-a-Knots…");
                    // Browsers keep F1 for themselves.
                    let how = if IS_WEB { how } else { how.shortcut_text("F1") };
                    if ui.add(how).clicked() {
                        self.help = Some(Help::HowTo);
                        ui.close_menu();
                    }
                    if ui.button("About Bunch-a-Knots…").clicked() {
                        self.help = Some(Help::About);
                        ui.close_menu();
                    }
                });
                ui.separator();
                if ui.ctx().screen_rect().width() > 450.0 {
                    ui.label("Units:");
                }
                let was = self.inches;
                ui.selectable_value(&mut self.inches, true, "inches");
                ui.selectable_value(&mut self.inches, false, "cm");
                if was != self.inches {
                    self.report = self.design.report(&self.model, self.inches);
                }
            });
        });
        let step = |from: &mut Vec<Design>, to: &mut Vec<Design>, d: &mut Design| {
            from.pop().is_some_and(|x| {
                to.push(std::mem::replace(d, x));
                true
            })
        };
        if (undo && step(&mut self.undo, &mut self.redo, &mut self.design))
            || (redo && step(&mut self.redo, &mut self.undo, &mut self.design))
        {
            self.settled = self.design.clone();
            self.rebuild();
        }
    }

    fn cords(&mut self, ui: &mut egui::Ui) {
        ui.heading("Cords");
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut self.design.name);
        });
        ui.add_space(6.0);
        let mut n = self.design.cords.len();
        // On a dowel, cords come in pairs: each is a long one folded in half.
        let hanger = self.design.sections.iter().any(|s| s.kind == Kind::Hanger);
        let mat = self.design.sections.iter().any(|s| s.kind.whole());
        let most = if mat {
            knots_core::mat::MAX_PASSES
        } else {
            knots_core::design::MAX_CORDS
        };
        let basket = self.design.on_basket() || self.design.sections.iter().any(|s| s.kind.basket());
        let bowl = self.design.sections.iter().any(|s| s.kind == Kind::RopeBowl);
        let bag = basket || self.design.sections.iter().any(|s| s.kind == Kind::NetBag);
        // A pot hanger's arms take 4 cords each, and a net bag's knots go
        // round in pairs.
        let by = if bag {
            8
        } else if hanger {
            4
        } else if mat {
            1
        } else if self.design.top == Top::Loose {
            1
        } else {
            2
        };
        ui.horizontal(|ui| {
            ui.label(if bowl {
                "Colors"
            } else if basket {
                "Side stakes"
            } else if mat {
                "Side by side"
            } else {
                "How many"
            });
            if ui
                .add(egui::DragValue::new(&mut n).range(if mat { 1 } else { 2 }..=most))
                .changed()
            {
                self.design.set_cords(n.next_multiple_of(by));
            }
            if ui.button("−").clicked() && n > by {
                self.design.set_cords((n - 1) / by * by);
            }
            if ui.button("+").clicked() && n < most {
                self.design.set_cords((n / by + 1) * by);
            }
        });
        self.yarn_colors(ui, basket);
        ui.label(if bowl {
            "Rope, from the middle out (click to change):"
        } else if basket {
            "Stakes, going round (click to change):"
        } else if mat {
            "Colors, one for each pass (click to change):"
        } else {
            "Colors, from the left at the top (click to change):"
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            ui.spacing_mut().interact_size = egui::vec2(26.0, 22.0);
            for i in 0..n.min(self.design.cords.len()) {
                let old = self.design.cords[i];
                let r = ui.color_edit_button_srgb(&mut self.design.cords[i]);
                if r.changed() {
                    let new = self.design.cords[i];
                    recolor(&mut self.design, old, new);
                }
                if let Some(b) = self.design.partner(i).filter(|_| r.changed()) {
                    // Both halves of a folded cord are the same piece.
                    self.design.cords[b] = self.design.cords[i];
                }
                r.on_hover_text(format!("Cord {}", i + 1));
            }
        });
        ui.horizontal(|ui| {
            if !basket
                && ui
                    .button("Mirror")
                    .on_hover_text("Copy the left half's colors to the right half")
                    .clicked()
            {
                let c = &mut self.design.cords;
                for i in 0..c.len() / 2 {
                    let k = c.len() - 1 - i;
                    c[k] = c[i];
                }
            }
            if !basket
                && self.design.top != Top::Loop
                && ui
                    .button("Shift")
                    .on_hover_text("Move every color one cord to the right")
                    .clicked()
            {
                let by = if self.design.partner(0).is_some() { 2 } else { 1 };
                self.design.cords.rotate_right(by);
            }
            if ui.button("All like the first").clicked() {
                let c = self.design.cords[0];
                self.design.cords.fill(c);
            }
        });
        if ui
            .button("Change Colors…")
            .on_hover_text("Other colors for the whole piece. The pattern stays as it is.")
            .clicked()
        {
            self.colors = Some(color_box::ColorBox::new(&self.design));
        }
        ui.add_space(8.0);
        egui::Grid::new("cord")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label("Thickness");
                ui.add(
                    egui::DragValue::new(&mut self.design.cord_mm)
                        .range(0.3..=12.0)
                        .speed(0.05)
                        .max_decimals(2)
                        .suffix(" mm"),
                );
                ui.end_row();
                ui.label("Kind");
                egui::ComboBox::from_id_salt("look")
                    .selected_text(self.design.look.label())
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        for l in CordLook::ALL {
                            ui.selectable_value(&mut self.design.look, l, l.label());
                        }
                    });
                ui.end_row();
                if mat || basket {
                    return;
                }
                ui.label("Starts");
                let was = self.design.top;
                egui::ComboBox::from_id_salt("top")
                    .selected_text(top_label(self.design.top))
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        for t in [Top::Loose, Top::Loop, Top::Dowel, Top::Ring, Top::Handles] {
                            ui.selectable_value(&mut self.design.top, t, top_label(t));
                        }
                    });
                if was != self.design.top && self.design.top != Top::Loose {
                    let n = self.design.cords.len();
                    self.design.set_cords(n + n % 2);
                    for a in 0..self.design.cords.len() {
                        if let Some(b) = self.design.partner(a).filter(|b| *b > a) {
                            self.design.cords[b] = self.design.cords[a];
                        }
                    }
                }
                if matches!(self.design.top, Top::Ring | Top::Handles) {
                    ui.end_row();
                    ui.label(if self.design.top == Top::Ring {
                        "Ring, inside"
                    } else {
                        "Rings, inside"
                    });
                    length(ui, &mut self.design.ring_mm, 15.0, 200.0, self.inches);
                }
                if self.design.top == Top::Loop {
                    ui.end_row();
                    ui.label("Loop opening");
                    ui.add(
                        egui::DragValue::new(&mut self.design.loop_mm)
                            .range(3.0..=60.0)
                            .speed(0.1)
                            .max_decimals(1)
                            .suffix(" mm"),
                    );
                }
                ui.end_row();
            });
        ui.add_space(10.0);
        ui.heading("Cutting");
        egui::Grid::new("cutting")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label("Loose at each end");
                length(ui, &mut self.design.ends_mm, 0.0, 2000.0, self.inches);
                ui.end_row();
                ui.label("Spare cord");
                ui.add(
                    egui::DragValue::new(&mut self.design.extra_pct)
                        .range(0.0..=200.0)
                        .suffix(" %"),
                );
                ui.end_row();
                ui.label("My tying adjustment");
                ui.add(
                    egui::DragValue::new(&mut self.design.adjust_pct)
                        .range(-50.0..=200.0)
                        .suffix(" %"),
                );
                ui.end_row();
            });
        ui.label(
            RichText::new("Everyone ties a little tighter or looser. Tie a short test piece, compare the cord you used with the list, and put the difference here.")
                .small(),
        );
        ui.add_space(10.0);
        ui.heading("Cut list");
        ui.label(format!("Finished: {}", self.report.finished(self.inches)));
        for c in &self.report.cuts {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(r, 3.0, Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2]));
                ui.label(RichText::new(c.size(self.inches)).strong());
                ui.label(&c.what);
            });
        }
        ui.label(format!("Total: {}", total_text(self.report.total_mm, self.inches)));
        for (n, c, mm) in &self.report.bead_counts {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                ui.painter()
                    .circle_filled(r.center(), 6.0, Color32::from_rgb(c[0], c[1], c[2]));
                ui.label(RichText::new(n.to_string()).strong());
                ui.label(mm);
            });
        }
        for b in &self.report.beads {
            ui.label(b);
        }
        for t in &self.report.notes {
            ui.colored_label(Color32::from_rgb(160, 70, 20), t);
        }
    }

    fn sections(&mut self, ui: &mut egui::Ui) {
        // A woven basket only takes basket sections, and they only go on one.
        let basket = self.design.on_basket();
        ui.heading(if basket {
            "Sections, from the base up"
        } else {
            "Sections, top to bottom"
        });
        let mat = self.design.sections.iter().any(|s| s.kind.whole());
        // A ready-made piece to start afresh with.
        let mut fresh: Option<Design> = None;
        ui.horizontal(|ui| {
            ui.menu_button("+ Add a section", |ui| {
                let mut families: Vec<&str> = Vec::new();
                for k in Kind::ALL {
                    if !families.contains(&k.family()) {
                        families.push(k.family());
                    }
                }
                for family in families {
                    ui.menu_button(family, |ui| {
                        for k in Kind::ALL.into_iter().filter(|k| k.family() == family) {
                            // A mat is a whole piece, so nothing else goes with it.
                            let free = if basket {
                                k.whole() || k.basket() && k != Kind::BasketBase
                            } else {
                                !mat || k.whole() || k.basket()
                            };
                            let r = ui.add_enabled(free, egui::Button::new(k.label()));
                            if r.on_hover_text(k.about()).clicked() {
                                if k.whole() || (k.basket() && !basket) {
                                    let mut all = self.samples.iter().flat_map(|g| &g.1);
                                    fresh = all.find(|d| d.sections.iter().any(|s| s.kind == k)).cloned();
                                    ui.close_menu();
                                    continue;
                                }
                                let mut s = Section::new(k);
                                s.bead_mm = s.bead_mm.max((4.0 * self.design.cord_mm).ceil()).min(40.0);
                                if matches!(k, Kind::Hanger | Kind::NetBag) {
                                    if self.design.sections.is_empty() {
                                        // A whole one to start from.
                                        let mut all = self.samples.iter().flat_map(|g| &g.1);
                                        let has = |d: &&Design| d.sections.iter().any(|s| s.kind == k);
                                        if let Some(d) = all.find(has).cloned() {
                                            self.selected = d.sections.iter().position(|s| s.kind == k).unwrap_or(0);
                                            self.design = Design {
                                                name: self.design.name.clone(),
                                                ..d
                                            };
                                            (self.yaw, self.pitch) = (0.4, -0.2);
                                            ui.close_menu();
                                            continue;
                                        }
                                    }
                                    if let Some((lo, hi, by, _)) = k.cord_rule() {
                                        let n = self.design.cords.len().clamp(lo, hi);
                                        self.design.set_cords(n.next_multiple_of(by));
                                    }
                                }
                                if k.with_yarn() && self.design.sections.is_empty() {
                                    // Something to weave on: a dowel full of cords.
                                    if self.design.cords.len() < 12 {
                                        self.design.set_cords(24);
                                        self.design.cords.fill(knots_core::design::CREAM);
                                        self.design.cord_mm = 4.0;
                                    }
                                    let n = self.design.cords.len();
                                    self.design.set_cords(n + n % 2);
                                    self.design.top = Top::Dowel;
                                }
                                if k == Kind::Friendship {
                                    if self.design.sections.is_empty() && self.design.cords.len() < 8 {
                                        self.design.set_cords(8);
                                    }
                                    // Start with the colors already in the piece.
                                    let mut paint: Vec<[u8; 3]> = Vec::new();
                                    for c in &self.design.cords {
                                        if !paint.contains(c) && paint.len() < 4 {
                                            paint.push(*c);
                                        }
                                    }
                                    if paint.len() < 2 {
                                        paint = s.paint.clone();
                                    }
                                    s = Section::friendship(Preset::Chevron, self.design.cords.len().min(24), paint, 4);
                                }
                                let at = if self.design.sections.is_empty() {
                                    0
                                } else {
                                    self.selected + 1
                                };
                                self.design.sections.insert(at, s);
                                self.design.suit_cords(at);
                                self.selected = at;
                                ui.close_menu();
                            }
                        }
                    });
                }
            });
            if !mat {
                let where_to = if basket {
                    "goes above the chosen one"
                } else {
                    "goes below the chosen one"
                };
                ui.label(RichText::new(where_to).small());
            }
        });
        if let Some(d) = fresh {
            let ctx = ui.ctx().clone();
            self.ask(Pending::Start(Box::new(d)), &ctx);
            return;
        }
        if mat {
            ui.label(RichText::new("This is a whole piece by itself. For anything else, start with New.").small());
        }
        ui.add_space(4.0);
        for (i, s) in self.design.sections.iter().enumerate() {
            let t = if s.kind == Kind::Button {
                format!("{}. Button, {} mm", i + 1, s.bead_mm)
            } else if s.kind == Kind::Mat {
                format!("{}. {}, {} × {}", i + 1, s.kind.label(), s.mat.across, s.mat.along)
            } else if s.kind == Kind::TurksHead {
                format!("{}. {}, {} × {}", i + 1, s.kind.label(), s.mat.leads, s.mat.bights)
            } else if s.kind == Kind::BasketBase || s.kind == Kind::RopeBowl {
                format!("{}. {}, {}", i + 1, s.kind.label(), size(s.basket.wide_mm, self.inches))
            } else if s.kind == Kind::BasketBorder {
                format!("{}. {}", i + 1, s.kind.label())
            } else if s.kind == Kind::NetBag {
                format!("{}. {}, {} rows", i + 1, s.kind.label(), s.count)
            } else if s.kind == Kind::Loose {
                format!("{}. {}, {}", i + 1, s.kind.label(), size(s.length_mm, self.inches))
            } else {
                format!("{}. {}, {}", i + 1, s.kind.label(), s.kind.counted(s.count))
            };
            let t = if self.model.skipped.contains(&i) {
                format!(
                    "{t} ({})",
                    if mat || s.groups(self.design.cords.len()).1 > 0 {
                        "left out"
                    } else {
                        "wrong number of cords"
                    }
                )
            } else {
                t
            };
            if ui.selectable_label(self.selected == i, t).clicked() {
                self.selected = i;
            }
        }
        let i = self.selected;
        let last = self.design.sections.len();
        if i >= last {
            ui.label("No sections yet. Add one to begin.");
            return;
        }
        ui.horizontal(|ui| {
            if mat {
                if last > 1 && ui.button("Delete").clicked() {
                    self.design.sections.remove(i);
                    self.selected = i.saturating_sub(1);
                }
                return;
            }
            if ui.add_enabled(i > 0, egui::Button::new("Up")).clicked() {
                self.design.sections.swap(i, i - 1);
                self.selected -= 1;
            }
            if ui.add_enabled(i + 1 < last, egui::Button::new("Down")).clicked() {
                self.design.sections.swap(i, i + 1);
                self.selected += 1;
            }
            if ui.button("Copy").clicked() {
                let s = self.design.sections[i].clone();
                self.design.sections.insert(i + 1, s);
                self.selected += 1;
            }
            if ui.button("Delete").clicked() {
                self.design.sections.remove(i);
                self.selected = i.saturating_sub(1);
            }
        });
        ui.separator();
        let i = self.selected;
        let n = self.design.cords.len();
        let Some(s) = self.design.sections.get_mut(i) else {
            return;
        };
        ui.label(RichText::new(s.kind.label()).strong());
        ui.label(s.kind.about());
        ui.add_space(4.0);
        egui::Grid::new("section")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                if matches!(s.kind, Kind::RopeBowl | Kind::BasketBase) {
                    let b = &mut s.basket;
                    ui.label("Base, across");
                    length(ui, &mut b.wide_mm, 30.0, 600.0, self.inches);
                    ui.end_row();
                    if s.kind == Kind::RopeBowl {
                        ui.label("Height");
                        length(ui, &mut b.tall_mm, 0.0, 600.0, self.inches);
                        ui.end_row();
                    }
                    ui.label("Sides lean out");
                    ui.add(
                        egui::DragValue::new(&mut b.lean)
                            .range(0.0..=50.0)
                            .speed(0.3)
                            .max_decimals(0)
                            .suffix("°"),
                    );
                    ui.end_row();
                } else if s.kind == Kind::BasketBorder {
                    // Nothing to set: it uses the stakes themselves.
                } else if s.kind.whole() {
                    let was = s.mat.worn;
                    mat_rows(ui, s, self.inches);
                    if was != s.mat.worn {
                        // Seen from a little above, a bracelet shows it's a ring.
                        (self.yaw, self.pitch) = (0.0, if s.mat.worn { -0.4 } else { 0.0 });
                    }
                } else if s.kind == Kind::Button {
                    // Its size and color are below.
                } else if s.kind == Kind::Loose {
                    ui.label("Length");
                    length(ui, &mut s.length_mm, 2.0, 1000.0, self.inches);
                    ui.end_row();
                } else {
                    let unit = s.kind.unit();
                    ui.label(format!("{}{}", unit[..1].to_uppercase(), &unit[1..]));
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut s.count).range(1..=knots_core::design::MAX_COUNT));
                        if ui.button("−").clicked() {
                            s.count = (s.count - 1).max(1);
                        }
                        if ui.button("+").clicked() {
                            s.count = (s.count + 1).min(knots_core::design::MAX_COUNT);
                        }
                    });
                    ui.end_row();
                }
                if s.kind.grouped() {
                    ui.label("Cords");
                    let all = s.group == 0 || s.group >= n;
                    let text = if all {
                        "All together".into()
                    } else {
                        format!("Groups of {}", s.group)
                    };
                    egui::ComboBox::from_id_salt("group")
                        .selected_text(text)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut s.group, 0, "All together");
                            let by = if s.kind == Kind::RoundBraid { 2 } else { 1 };
                            for g in (s.min_cords()..n).step_by(by) {
                                ui.selectable_value(&mut s.group, g, format!("Groups of {g}"));
                            }
                        });
                    ui.end_row();
                }
                if s.kind.woven() {
                    ui.label("Colors");
                    egui::ComboBox::from_id_salt("colors")
                        .selected_text(s.colors.label())
                        .show_ui(ui, |ui| {
                            for c in Colors::ALL {
                                ui.selectable_value(&mut s.colors, c, c.label());
                            }
                        });
                    ui.end_row();
                    let what = match s.colors {
                        Colors::Bands => "Rows in a stripe",
                        Colors::Checks => "Check size",
                        _ => "",
                    };
                    if !what.is_empty() {
                        ui.label(what);
                        ui.add(egui::DragValue::new(&mut s.band).range(1..=50));
                        ui.end_row();
                    }
                }
                if s.kind == Kind::HitchBar {
                    ui.label("Direction");
                    egui::ComboBox::from_id_salt("dir")
                        .selected_text(s.dir.label())
                        .show_ui(ui, |ui| {
                            for d in Dir::ALL {
                                ui.selectable_value(&mut s.dir, d, d.label());
                            }
                        });
                    ui.end_row();
                    ui.label("");
                    ui.checkbox(&mut s.slanted, "Slanting");
                    ui.end_row();
                }
                if matches!(s.kind, Kind::Beads | Kind::Button) {
                    ui.label(if s.kind == Kind::Button {
                        "Button size"
                    } else {
                        "Bead size"
                    });
                    ui.add(
                        egui::DragValue::new(&mut s.bead_mm)
                            .range(2.0..=40.0)
                            .speed(0.1)
                            .max_decimals(1)
                            .suffix(" mm"),
                    );
                    ui.end_row();
                }
                if s.kind == Kind::Beads {
                    ui.label("Look");
                    let text = s.photo.as_ref().map_or("Plain color".into(), |p| {
                        let known = beads::BEADS.iter().find(|b| b.0 == p.name && p.data.is_empty());
                        known.map_or(p.name.replace('_', " "), |b| b.1.to_string())
                    });
                    if ui
                        .button(format!("{text}…"))
                        .on_hover_text("Choose a bead photo")
                        .clicked()
                    {
                        self.picking = Some(i);
                    }
                    ui.end_row();
                }
                if s.kind == Kind::Hanger {
                    let h = &mut s.hanger;
                    ui.label("Arms");
                    egui::ComboBox::from_id_salt("arms")
                        .selected_text(if h.spiral { "Spiral" } else { "Square knots" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut h.spiral, true, "Spiral");
                            ui.selectable_value(&mut h.spiral, false, "Square knots");
                        });
                    ui.end_row();
                    ui.label("Loose, each end");
                    length(ui, &mut h.loose_mm, 5.0, 1000.0, self.inches);
                    ui.end_row();
                    ui.label("Pot, across top");
                    length(ui, &mut h.pot_mm, 40.0, 500.0, self.inches);
                    ui.end_row();
                    ui.label("Pot height");
                    length(ui, &mut h.tall_mm, 30.0, 500.0, self.inches);
                    ui.end_row();
                    ui.label("Rows in the net");
                    ui.add(egui::DragValue::new(&mut h.net).range(1..=4));
                    ui.end_row();
                    ui.label("");
                    ui.checkbox(&mut h.show_pot, "Show the pot");
                    ui.end_row();
                }
                if s.kind == Kind::NetBag {
                    ui.label("Width, lying flat");
                    length(ui, &mut s.bag.wide_mm, 80.0, 1000.0, self.inches);
                    ui.end_row();
                    ui.label("Height of the net");
                    length(ui, &mut s.bag.tall_mm, 80.0, 1000.0, self.inches);
                    ui.end_row();
                }
                if s.kind == Kind::Yarn {
                    ui.label("Shape");
                    egui::ComboBox::from_id_salt("shape")
                        .selected_text(s.shape.label())
                        .show_ui(ui, |ui| {
                            for x in Shape::ALL {
                                if ui.selectable_label(s.shape == x, x.label()).clicked() && s.shape != x {
                                    // A picture starts from the shape there was,
                                    // or is the one from before.
                                    if x == Shape::Picture && (s.grid.is_empty() || s.paint.is_empty()) {
                                        s.start_picture(s.shape, n);
                                    }
                                    s.shape = x;
                                }
                            }
                        });
                    ui.end_row();
                }
                if s.kind == Kind::Fringe {
                    ui.label("Hangs down");
                    length(ui, &mut s.length_mm, 10.0, 1000.0, self.inches);
                    ui.end_row();
                    ui.label("Trimmed");
                    egui::ComboBox::from_id_salt("shape")
                        .selected_text(s.shape.trim())
                        .show_ui(ui, |ui| {
                            for x in [Shape::Plain, Shape::Down, Shape::Up, Shape::Slope] {
                                ui.selectable_value(&mut s.shape, x, x.trim());
                            }
                        });
                    ui.end_row();
                }
                let weavers = s.kind.basket() && s.kind != Kind::BasketBorder;
                if weavers {
                    for (t, c) in [("First weaver", &mut s.rgb), ("Second weaver", &mut s.rgb2)] {
                        ui.label(t);
                        ui.color_edit_button_srgb(c);
                        ui.end_row();
                    }
                }
                if s.kind == Kind::RopeBowl {
                    ui.label("Rope");
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.spacing_mut().interact_size.x = 26.0;
                        for (i, c) in self.design.cords.iter_mut().enumerate() {
                            ui.color_edit_button_srgb(c)
                                .on_hover_text(format!("Rope {} from the middle", i + 1));
                        }
                    });
                    ui.end_row();
                    ui.label("Thread");
                    ui.color_edit_button_srgb(&mut s.rgb);
                    ui.end_row();
                }
                let plain = s.kind == Kind::Beads && s.photo.is_none() || s.kind.with_yarn() && !s.pictured();
                if plain || matches!(s.kind, Kind::Wrap | Kind::Button | Kind::Sliding | Kind::Hanger) {
                    ui.label(if s.kind == Kind::Hanger { "Pot color" } else { "Color" });
                    ui.color_edit_button_srgb(&mut s.rgb);
                    ui.end_row();
                }
                if s.kind == Kind::Yarn && !matches!(s.shape, Shape::Plain | Shape::Picture) {
                    ui.label("Second color");
                    ui.color_edit_button_srgb(&mut s.rgb2);
                    ui.end_row();
                }
            });
        if s.two_wefts() {
            ui.label("The two outside cords do the weaving. Set their colors in Cords.");
        }
        let kind = s.kind;
        let few = !kind.whole() && s.groups(n).1 == 0;

        if few {
            let rule = kind.cord_rule();
            let need = rule.map_or(s.min_cords(), |(lo, hi, by, _)| n.next_multiple_of(by).clamp(lo, hi));
            ui.colored_label(
                Color32::from_rgb(160, 70, 20),
                match rule {
                    Some(r) => format!("This needs {}.", r.3),
                    None => format!("This needs at least {need} cords."),
                },
            );
            if ui.button(format!("Use {need} cords")).clicked() {
                let by = if self.design.top == Top::Loose { 1 } else { 2 };
                self.design.set_cords(need + need % by);
            }
        }
        ui.add_space(4.0);
        if kind == Kind::Friendship && !few {
            self.picture_editor(ui, i);
        }
        let pictured = self.design.sections[i].pictured();
        if pictured {
            self.weaving_editor(ui, i);
        }
        let how = ui
            .button("Show Me How")
            .on_hover_text("Watch this section being made, a step at a time")
            .clicked();
        if !matches!(kind, Kind::Button | Kind::BasketBase | Kind::BasketBorder) && !kind.whole() && !pictured {
            ui.horizontal(|ui| {
                ui.label(if kind.basket() {
                    "Make the basket"
                } else {
                    "Make the piece"
                });
                length(ui, &mut self.want_len, 10.0, 3000.0, self.inches);
                if ui
                    .button(if kind.basket() { "tall" } else { "long" })
                    .on_hover_text("Repeats this section as often as it takes to come close to that length")
                    .clicked()
                {
                    self.design.fit_length(i, self.want_len);
                }
            });
        }
        if how {
            self.page = Page::Picture;
            self.play(Show::HowTo(i));
        }
        ui.separator();
        ui.heading("Steps");
        for (k, t) in self.report.steps.iter().enumerate() {
            ui.label(format!("{}. {t}", k + 1));
        }
        if !self.report.charts.is_empty() {
            ui.add_space(6.0);
        }
        for t in &self.report.charts {
            ui.label(t);
        }
    }

    /// The grid of a friendship pattern: one dot for each knot.
    fn picture_editor(&mut self, ui: &mut egui::Ui, i: usize) {
        let n = self.design.cords.len();
        let wrong: Vec<(usize, usize)> = self
            .model
            .charts
            .iter()
            .find(|c| c.0 == i)
            .map_or(vec![], |c| c.1.wrong.clone());
        let mut suit = false;
        let mut swap = None;
        let s = &mut self.design.sections[i];
        ui.horizontal(|ui| {
            ui.label("Picture");
            let was = s.preset;
            egui::ComboBox::from_id_salt("preset")
                .selected_text(s.preset.label())
                .show_ui(ui, |ui| {
                    for p in Preset::ALL {
                        ui.selectable_value(&mut s.preset, p, p.label());
                    }
                });
            // Going to your own keeps the picture there is, to change.
            if was != s.preset && s.preset != Preset::Custom {
                s.grid = s.preset.grid(n, s.paint.len());
                suit = true;
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Paint with");
            for k in 0..s.paint.len() {
                let c = s.paint[k];
                let (r, resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                ui.painter()
                    .circle_filled(r.center(), 10.0, Color32::from_rgb(c[0], c[1], c[2]));
                if self.brush as usize == k {
                    ui.painter().circle_stroke(
                        r.center(),
                        12.0,
                        egui::Stroke::new(2.0_f32, Color32::from_rgb(40, 90, 200)),
                    );
                }
                if resp.clicked() {
                    self.brush = k as u8;
                }
            }
            self.brush = self.brush.min(s.paint.len() as u8 - 1);
            let old = s.paint[self.brush as usize];
            let mut new = old;
            ui.spacing_mut().interact_size = egui::vec2(26.0, 22.0);
            if ui
                .color_edit_button_srgb(&mut new)
                .on_hover_text("Change this color")
                .changed()
                && !s.paint.contains(&new)
            {
                swap = Some((old, new));
            }
            if s.paint.len() < knots_core::friendship::MAX_PAINT
                && ui.button("+").on_hover_text("Add a color").clicked()
            {
                let more = [
                    [46, 118, 126],
                    [232, 218, 190],
                    [190, 92, 54],
                    [48, 66, 110],
                    [214, 164, 66],
                    [132, 152, 116],
                    [150, 70, 96],
                ];
                if let Some(c) = more.into_iter().find(|c| !s.paint.contains(c)) {
                    s.paint.push(c);
                    self.brush = s.paint.len() as u8 - 1;
                    if s.preset != Preset::Custom {
                        s.grid = s.preset.grid(n, s.paint.len());
                        suit = true;
                    }
                }
            }
            if s.paint.len() > 2 && ui.button("−").on_hover_text("Take this color out").clicked() {
                let k = self.brush;
                s.paint.remove(k as usize);
                for c in s.grid.iter_mut().flatten() {
                    *c = if *c == k { 0 } else { *c - (*c > k) as u8 };
                }
                self.brush = 0;
                if s.preset != Preset::Custom {
                    s.grid = s.preset.grid(n, s.paint.len());
                }
                suit = true;
            }
        });
        let across = n as f32 / 2.0;
        let cell = (ui.available_width() / (across + 0.2)).min(26.0);
        let step = cell * 0.62;
        let size = egui::vec2(cell * across, step * s.grid.len() as f32 + cell * 0.4);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        let place = |r: usize, k: usize| {
            rect.min
                + egui::vec2(
                    cell * (k as f32 + 0.5 + 0.5 * (r % 2) as f32),
                    step * r as f32 + cell * 0.5,
                )
        };
        ui.painter().rect_filled(rect, 4.0, Color32::from_rgb(228, 226, 222));
        if let Some(p) = resp.interact_pointer_pos() {
            let mut near = (f32::MAX, 0, 0);
            for (r, row) in s.grid.iter().enumerate() {
                for k in 0..row.len() {
                    let d = place(r, k).distance(p);
                    if d < near.0 {
                        near = (d, r, k);
                    }
                }
            }
            if near.0 < cell && s.grid[near.1][near.2] != self.brush {
                s.grid[near.1][near.2] = self.brush;
                s.preset = Preset::Custom;
            }
        }
        for (r, row) in s.grid.iter().enumerate() {
            for (k, &c) in row.iter().enumerate() {
                let c = s.paint[(c as usize).min(s.paint.len() - 1)];
                let (at, q) = (place(r, k), cell * 0.47);
                let pts = vec![
                    at + egui::vec2(0.0, -q),
                    at + egui::vec2(q, 0.0),
                    at + egui::vec2(0.0, q),
                    at + egui::vec2(-q, 0.0),
                ];
                let line = egui::Stroke::new(1.0_f32, Color32::from_black_alpha(60));
                ui.painter().add(egui::Shape::convex_polygon(
                    pts,
                    Color32::from_rgb(c[0], c[1], c[2]),
                    line,
                ));
                if wrong.iter().any(|w| w.0 % s.grid.len() == r && w.1 == k) {
                    for sg in [-1.0, 1.0] {
                        let v = egui::vec2(q * 0.4, sg * q * 0.4);
                        ui.painter()
                            .line_segment([at - v, at + v], egui::Stroke::new(3.0_f32, Color32::WHITE));
                        ui.painter().line_segment(
                            [at - v, at + v],
                            egui::Stroke::new(1.5_f32, Color32::from_rgb(200, 0, 0)),
                        );
                    }
                }
            }
        }
        if !wrong.is_empty() {
            ui.colored_label(
                Color32::from_rgb(160, 70, 20),
                "Knots marked × will be another color: no cord of that color can get there. More cords, or a smaller change, may help.",
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} rows", s.grid.len()));
            if ui.button("− 2").clicked() && s.grid.len() > 2 {
                s.grid.truncate(s.grid.len() - 2);
                s.preset = Preset::Custom;
            }
            if ui.button("+ 2").clicked() && s.grid.len() < knots_core::friendship::MAX_ROWS {
                for r in s.grid.len()..s.grid.len() + 2 {
                    s.grid
                        .push(vec![self.brush; knots_core::friendship::knots_in_row(n, r)]);
                }
                s.preset = Preset::Custom;
            }
            if ui
                .button("Fill")
                .on_hover_text("Paint the whole picture this color")
                .clicked()
            {
                s.grid.iter_mut().flatten().for_each(|c| *c = self.brush);
                s.preset = Preset::Custom;
            }
            if ui
                .button("Suit cords")
                .on_hover_text("Choose the cord colors and their order to fit the picture")
                .clicked()
            {
                suit = true;
            }
        });
        if let Some((old, new)) = swap {
            recolor(&mut self.design, old, new);
        }
        if suit {
            self.design.suit_cords(i);
        }
    }

    /// The grid of a woven picture: a box for each cord of each row, about the
    /// shape it is when it's woven.
    fn weaving_editor(&mut self, ui: &mut egui::Ui, i: usize) {
        let s = &mut self.design.sections[i];
        let fill = |c: [u8; 3]| Color32::from_rgb(c[0], c[1], c[2]);
        ui.horizontal_wrapped(|ui| {
            ui.label("Paint with");
            for (k, &c) in s.paint.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                ui.painter().circle_filled(r.center(), 10.0, fill(c));
                if self.brush as usize == k {
                    let ring = egui::Stroke::new(2.0_f32, Color32::from_rgb(40, 90, 200));
                    ui.painter().circle_stroke(r.center(), 12.0, ring);
                }
                if resp.clicked() {
                    self.brush = k as u8;
                }
            }
            self.brush = self.brush.min(s.paint.len() as u8 - 1);
            ui.spacing_mut().interact_size = egui::vec2(26.0, 22.0);
            ui.color_edit_button_srgb(&mut s.paint[self.brush as usize])
                .on_hover_text("Change this color");
            if s.paint.len() < knots_core::design::MAX_YARNS && ui.button("+").on_hover_text("Add a color").clicked() {
                let more = [
                    [190, 34, 44],
                    [222, 168, 48],
                    [30, 132, 136],
                    [246, 243, 234],
                    [34, 48, 92],
                    [46, 116, 62],
                    [226, 118, 36],
                    [108, 62, 142],
                ];
                if let Some(c) = more.into_iter().find(|c| !s.paint.contains(c)) {
                    s.paint.push(c);
                    self.brush = s.paint.len() as u8 - 1;
                }
            }
            if s.paint.len() > 1 && ui.button("−").on_hover_text("Take this color out").clicked() {
                let k = self.brush;
                s.paint.remove(k as usize);
                for c in s.grid.iter_mut().flatten() {
                    *c = if *c == k { 0 } else { *c - (*c > k) as u8 };
                }
                self.brush = 0;
            }
        });
        let (rows, n) = (s.grid.len(), s.grid[0].len());
        let cell = egui::vec2((ui.available_width() / n as f32).min(18.0), 0.0);
        let cell = egui::vec2(cell.x, (cell.x * 0.48).max(5.0));
        let size = egui::vec2(cell.x * n as f32, cell.y * rows as f32);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        if let Some(p) = resp.interact_pointer_pos() {
            // All the way from where the mouse was, so a quick stroke has no gaps.
            let from = p - if resp.drag_started() {
                egui::Vec2::ZERO
            } else {
                resp.drag_delta()
            };
            for k in 0..=24 {
                let q = (from + (p - from) * (k as f32 / 24.0) - rect.min) / cell;
                if q.x < 0.0 || q.y < 0.0 {
                    continue;
                }
                let (c, r) = (q.x as usize, q.y as usize);
                if let Some(row) = s.grid.get_mut(r).filter(|_| c < n) {
                    row[c] = self.brush;
                    if self.both_sides {
                        row[n - 1 - c] = self.brush;
                    }
                }
            }
        }
        let paint = ui.painter();
        paint.rect_filled(rect, 0.0, Color32::from_rgb(120, 118, 114));
        for (r, row) in s.grid.iter().enumerate() {
            for (k, &c) in row.iter().enumerate() {
                let at = rect.min + egui::vec2(cell.x * k as f32, cell.y * r as f32);
                let b = egui::Rect::from_min_size(at, cell);
                paint.rect_filled(b.shrink(0.35), 0.0, fill(s.paint[(c as usize).min(s.paint.len() - 1)]));
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.both_sides, "Both sides")
                .on_hover_text("Paint the left and right halves alike");
            if ui
                .button("Fill")
                .on_hover_text("Paint the whole picture this color")
                .clicked()
            {
                s.grid.iter_mut().flatten().for_each(|c| *c = self.brush);
            }
            if ui.button("Flip").on_hover_text("Turn it upside down").clicked() {
                s.grid.reverse();
            }
        });
        ui.add_space(4.0);
    }

    /// The colors of the weavers or yarn, each once. Changing one changes it in
    /// every section that has it.
    fn yarn_colors(&mut self, ui: &mut egui::Ui, basket: bool) {
        let mut found: Vec<[u8; 3]> = Vec::new();
        for c in self.design.sections.iter_mut().flat_map(|s| s.yarns()) {
            if !found.contains(c) {
                found.push(*c);
            }
        }
        if found.is_empty() {
            return;
        }
        ui.label(if basket {
            "Weavers, stripes and bands (click to change):"
        } else {
            "Yarn and fringe (click to change):"
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            ui.spacing_mut().interact_size = egui::vec2(44.0, 22.0);
            for &old in &found {
                let mut new = old;
                let r = ui.color_edit_button_srgb(&mut new).on_hover_text(
                    "Changes this color in every section. To change one section, choose it on the right.",
                );
                // Two colors that became the same couldn't be told apart again.
                if r.changed() && !found.contains(&new) {
                    let all = self.design.sections.iter_mut().flat_map(|s| s.yarns());
                    all.filter(|c| **c == old).for_each(|c| *c = new);
                }
            }
        });
        ui.add_space(4.0);
    }

    /// After a change: pictures fit the number of cords, and if a pattern's
    /// colors no longer reach their knots, the cords are chosen again (unless
    /// it was the cords' colors that were changed).
    fn tidy_patterns(&mut self, before: &Design) {
        let n = self.design.cords.len();
        self.design.sections.iter_mut().for_each(|s| s.fit_picture(n));
        let Some(i) = self.design.sections.iter().position(|s| s.kind == Kind::Friendship) else {
            return;
        };
        let more_cords = before.cords.len() != n;
        if !more_cords && before.cords != self.design.cords {
            return;
        }
        let now = self.design.missed_knots();
        if now > 0 || more_cords {
            let mut d = self.design.clone();
            d.suit_cords(i);
            if more_cords || d.missed_knots() < now {
                self.design = d;
            }
        }
    }

    fn share_box(&mut self, ctx: &egui::Context) {
        let Some(mut share) = self.share.take() else { return };
        let mut open = true;
        let mut start = None;
        let width = (ctx.screen_rect().width() - 60.0).clamp(200.0, 520.0);
        egui::Modal::new("share".into()).show(ctx, |ui| {
            ui.set_width(width);
            match &mut share {
                Share::Give(l) => {
                    ui.heading("Share this design");
                    ui.label("Send this link to anyone. It opens your design in their browser, and what they change doesn't affect yours. The design is in the link itself; nothing is stored on the web site. Bead pictures of your own are left out; the built-in ones are fine.");
                    egui::ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut l.as_str()).desired_width(width - 12.0).font(egui::TextStyle::Small));
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Copy Link").clicked() {
                            ctx.copy_text(l.clone());
                            self.status = "Link copied. Paste it into an email or message.".into();
                            open = false;
                        }
                        if ui.button("Close").clicked() {
                            open = false;
                        }
                    });
                }
                Share::Take(l, problem) => {
                    ui.heading("Open a share link");
                    ui.label("Paste the whole link here:");
                    ui.add(egui::TextEdit::multiline(l).desired_width(width - 12.0).desired_rows(3).font(egui::TextStyle::Small));
                    if !problem.is_empty() {
                        ui.colored_label(Color32::from_rgb(160, 70, 20), problem.as_str());
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Open").clicked() {
                            match link::unpack(l) {
                                Ok(d) => {
                                    start = Some(d);
                                    open = false;
                                }
                                Err(e) => *problem = e,
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            open = false;
                        }
                    });
                }
            }
        });
        if let Some(d) = start {
            self.ask(Pending::Start(Box::new(d)), ctx);
        }
        if open {
            self.share = Some(share);
        }
    }

    fn player(&mut self, ui: &mut egui::Ui) {
        let steps = self.shown().1.steps.len();
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(self.show == Show::Piece, "Finished piece")
                .clicked()
            {
                self.show = Show::Piece;
                self.playing = false;
                self.fit();
            }
            if ui
                .selectable_label(self.show == Show::Making, "Watch it being made")
                .clicked()
            {
                self.play(Show::Making);
            }
            if let Show::HowTo(i) = self.show {
                let label = self.design.sections.get(i).map_or("", |s| s.kind.label());
                let _ = ui.selectable_label(true, format!("How to: {label}"));
            }
            ui.separator();
            for (t, yaw) in [("Front", 0.0), ("Back", PI)] {
                if ui.button(t).clicked() {
                    (self.yaw, self.pitch) = (yaw, 0.0);
                }
            }
            if ui.button("Fit").clicked() {
                self.fit();
            }
        });
        if self.show == Show::Piece || steps == 0 {
            return;
        }
        ui.horizontal(|ui| {
            let end = steps as f64;
            if ui.button(if self.playing { "Pause" } else { "Play" }).clicked() {
                self.playing = !self.playing;
                if self.playing && self.t >= end {
                    self.t = 0.0;
                }
            }
            if ui.button("< Step").clicked() {
                self.t = (self.t - 1e-6).floor().max(0.0);
                self.playing = false;
            }
            if ui.button("Step >").clicked() {
                self.t = (self.t.floor() + 1.0).min(end);
                self.playing = false;
            }
            for (v, t) in [(0.5, "Slow"), (1.0, "Normal"), (3.0, "Fast")] {
                ui.selectable_value(&mut self.speed, v, t);
            }
            ui.spacing_mut().slider_width = (ui.available_width() - 20.0).max(60.0);
            if ui
                .add(egui::Slider::new(&mut self.t, 0.0..=end).show_value(false))
                .changed()
            {
                self.playing = false;
            }
        });
        let k = ((self.t.ceil() as usize).max(1) - 1).min(steps - 1);
        let text = format!("Step {} of {steps}: {}", k + 1, self.shown().1.steps[k].caption);
        // Room for two lines, so the picture doesn't jump.
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 40.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_min_height(40.0);
                ui.label(RichText::new(text).size(15.0));
            },
        );
    }

    fn piece(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_size().max(egui::vec2(50.0, 50.0));
        let (rect, resp) = ui.allocate_exact_size(full, egui::Sense::click_and_drag());
        let d = resp.drag_delta();
        let moving = d != egui::Vec2::ZERO;
        if resp.dragged_by(egui::PointerButton::Primary) {
            self.yaw += d.x as f64 * 0.01;
            self.pitch = (self.pitch + d.y as f64 * 0.006).clamp(-1.3, 1.3);
        } else if moving {
            self.pan += d;
        }
        let mut zoomed = false;
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y + 120.0 * (i.zoom_delta() - 1.0));
            if scroll != 0.0 {
                zoomed = true;
                let z = (self.zoom * (scroll as f64 * 0.003).exp()).clamp(0.5, 20.0);
                // Keep the place under the pointer where it is.
                if let Some(p) = resp.hover_pos() {
                    let from = p - rect.center() - self.pan;
                    self.pan -= from * (z / self.zoom - 1.0) as f32;
                }
                self.zoom = z;
            }
        }
        // Very sharp screens get a slightly softer picture, so it stays quick.
        let most = if IS_WEB { 1100.0 } else { 2200.0 };
        let ppp = ui
            .ctx()
            .pixels_per_point()
            .min(most / rect.width().max(rect.height()))
            .max(0.5);
        // Quick while it moves, smooth once it stops.
        if moving || resp.is_pointer_button_down_on() || zoomed || self.playing {
            self.moved = Instant::now();
        }
        let hurry = self.moved.elapsed() < PAUSE;
        let ss = if hurry { 1 } else { 2 };
        let ppp = if hurry { ppp * self.detail } else { ppp };
        let px = [(rect.width() * ppp) as usize, (rect.height() * ppp) as usize];
        let (design, model) = self.shown();
        let mut view = View::fit(model, px[0] as f64, px[1] as f64, self.yaw, self.pitch);
        view.scale *= self.zoom;
        view.centre[0] -= self.pan.x as f64 * ppp as f64 / view.scale;
        view.centre[1] -= self.pan.y as f64 * ppp as f64 / view.scale;
        let drawn = Some((view, px, ss, self.time()));
        // A big piece can take longer to draw than the time between two moves
        // of the mouse. Then some are skipped, so the picture keeps up.
        let (at, took) = self.drew;
        let rest = if hurry { took.min(PAUSE) } else { Duration::ZERO };
        if self.drawn != drawn && (self.drawn.is_none() || at.elapsed() >= rest) {
            let start = Instant::now();
            let part;
            let m = if self.show == Show::Piece {
                model
            } else {
                part = model.partly(self.t);
                &part
            };
            let im = render(m, design.look, view, px[0] as u32, px[1] as u32, ss, BG);
            let im = egui::ColorImage::from_rgba_unmultiplied(px, &im.pixels);
            match &mut self.picture {
                Some(t) => t.set(im, egui::TextureOptions::LINEAR),
                None => self.picture = Some(ui.ctx().load_texture("piece", im, egui::TextureOptions::LINEAR)),
            }
            self.drawn = drawn;
            self.drew = (Instant::now(), start.elapsed());
            if hurry {
                // Less detail if that was slow, and more again if it was quick.
                let good = (0.035 / start.elapsed().as_secs_f32().max(0.001)).sqrt();
                if !(0.85..1.3).contains(&good) {
                    self.detail = (self.detail * good.clamp(0.7, 1.15)).clamp(0.4, 1.0);
                }
            }
        }
        if hurry {
            // Look again soon, to catch up or to draw it smoothly.
            ui.ctx().request_repaint_after(Duration::from_millis(40));
        }
        if let Some(t) = &self.picture {
            ui.painter().image(
                t.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        let sel = self.selected;
        if self.show == Show::Piece && self.model.spans.len() > 1 && self.pitch.abs() < 0.5 {
            // A bar down the side shows which section is chosen.
            if let Some(&(a, b)) = self.model.spans.get(sel) {
                let y = |v: f64| {
                    rect.center().y + (((v * self.pitch.cos() - view.centre[1]) * view.scale) / ppp as f64) as f32
                };
                let (a, b) = (y(a).max(rect.top()), y(b).min(rect.bottom()));
                if b > a {
                    let x = rect.left() + 10.0;
                    ui.painter().line_segment(
                        [egui::pos2(x, a), egui::pos2(x, b)],
                        egui::Stroke::new(4.0_f32, Color32::from_rgb(46, 118, 126)),
                    );
                }
            }
        }
    }
}

/// A color used in a friendship pattern changes everywhere at once: in the
/// picture and on all the cords that have it.
fn recolor(d: &mut Design, old: [u8; 3], new: [u8; 3]) {
    let mut found = false;
    for p in d
        .sections
        .iter_mut()
        .filter(|s| s.kind == Kind::Friendship)
        .flat_map(|s| &mut s.paint)
    {
        if *p == old {
            *p = new;
            found = true;
        }
    }
    if found {
        d.cords.iter_mut().filter(|c| **c == old).for_each(|c| *c = new);
    }
}

fn top_label(t: Top) -> &'static str {
    match t {
        Top::Loose => "With loose ends",
        Top::Loop => "With a loop",
        Top::Dowel => "Folded over a dowel",
        Top::Ring => "Through a hanging ring",
        Top::Handles => "On two ring handles (net bag)",
    }
}

/// Makes an animated GIF of the piece being made, a frame at a time (at most
/// about 20 seconds long).
struct GifMaker {
    d: Design,
    m: Model,
    view: View,
    size: (u32, u32),
    frame: usize,
    frames: usize,
    gif: Option<GifWriter>,
}

impl GifMaker {
    fn new(d: Design, m: Model, yaw: f64, pitch: f64) -> Self {
        let (_, e) = m.extent();
        let hw = (e[0] * yaw.cos().abs() + e[2] * yaw.sin().abs()).max(0.2 * e[1]);
        let (w, h) = if e[1] > hw {
            (600.0 * hw / e[1], 600.0)
        } else {
            (600.0, 600.0 * e[1] / hw)
        };
        let (w, h) = (w.round().max(120.0), h.round().max(120.0));
        let view = View::fit(&m, w, h, yaw, pitch);
        let frames = (m.steps.len() * 10).clamp(1, 200);
        GifMaker {
            d,
            m,
            view,
            size: (w as u32, h as u32),
            frame: 0,
            frames,
            gif: None,
        }
    }
    fn at(&self, t: f64) -> Rgba {
        render(
            &self.m.partly(t),
            self.d.look,
            self.view,
            self.size.0,
            self.size.1,
            2,
            BG,
        )
    }
    /// Draws the next frame; the finished GIF after the last one.
    fn step(&mut self) -> Option<Vec<u8>> {
        let steps = self.m.steps.len() as f64;
        if self.gif.is_none() {
            let samples = [self.at(steps * 0.5), self.at(steps)];
            self.gif = Some(GifWriter::new(self.size.0, self.size.1, &samples));
        }
        let done = self.frame >= self.frames;
        let im = self.at(steps * self.frame as f64 / self.frames as f64);
        let mut g = self.gif.take()?;
        g.frame(&im, if done { 300 } else { 10 });
        self.frame += 1;
        if done {
            return Some(g.finish());
        }
        self.gif = Some(g);
        None
    }
}

/// A length box in the units chosen.
fn length(ui: &mut egui::Ui, mm: &mut f64, lo: f64, hi: f64, inches: bool) {
    let (k, unit) = if inches { (25.4, " in") } else { (10.0, " cm") };
    let mut v = *mm / k;
    if ui
        .add(
            egui::DragValue::new(&mut v)
                .range(lo / k..=hi / k)
                .speed(0.05)
                .max_decimals(2)
                .suffix(unit),
        )
        .changed()
    {
        *mm = v * k;
    }
}

impl eframe::App for KnotApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some((job, _)) = &mut self.gif {
            match job.poll() {
                platform::Poll::Working => ctx.request_repaint_after(std::time::Duration::from_millis(30)),
                platform::Poll::Done(data) => {
                    let (_, p) = self.gif.take().unwrap();
                    self.write(&p, &data);
                }
                platform::Poll::Failed => {
                    self.gif = None;
                    self.status = "Something went wrong making the GIF.".into();
                }
            }
        }
        if let Some(f) = platform::opened() {
            let text = String::from_utf8_lossy(&f.bytes);
            if f.want == platform::Want::Theme || knots_core::mytheme::from_text(&text).is_some() {
                // Into Make a Pattern, whichever way it was opened.
                let design = &self.design;
                self.maker
                    .get_or_insert_with(|| maker::Maker::new(design))
                    .take_in(&f.name, &text);
            } else if f.want == platform::Want::Picture {
                match library::own(&f.name, &f.bytes) {
                    Ok(p) => self.use_photo(p),
                    Err(e) => self.status = e,
                }
            } else {
                self.open_text(&text, f.from);
            }
        }
        // Small screens: draw everything a little smaller, and below that
        // show one part at a time.
        let points = ctx.screen_rect().width() * ctx.zoom_factor();
        let zoom = (points / 1000.0).clamp(if points < 700.0 { 0.95 } else { 0.8 }, 1.0);
        if (zoom - ctx.zoom_factor()).abs() > 0.01 {
            ctx.set_zoom_factor(zoom);
        }
        let narrow = points / zoom < 900.0;
        // Fingers drag the lists; a mouse has the wheel, and paints.
        let touch = ctx.input(|i| i.any_touches());
        let before = self.design.clone();
        self.menus(ctx);
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| ui.label(&self.status));
        if narrow {
            egui::TopBottomPanel::top("pages").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (p, t) in [
                        (Page::Picture, "Picture"),
                        (Page::Sections, "Sections"),
                        (
                            Page::Cords,
                            if points / zoom > 450.0 {
                                "Cords, cutting"
                            } else {
                                "Cords"
                            },
                        ),
                    ] {
                        ui.selectable_value(&mut self.page, p, RichText::new(t).size(17.0));
                    }
                });
            });
            if self.page != Page::Picture {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .drag_to_scroll(touch)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.page == Page::Cords {
                                self.cords(ui)
                            } else {
                                self.sections(ui)
                            }
                        });
                });
            }
        } else {
            egui::SidePanel::left("cords").default_width(300.0).show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .drag_to_scroll(touch)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.cords(ui));
            });
            egui::SidePanel::right("sections").default_width(320.0).show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .drag_to_scroll(touch)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.sections(ui));
            });
        }
        let held = ctx.input(|i| i.pointer.any_down());
        if self.design != before {
            self.stale = true;
            // A big piece takes a moment to pull snug, so it waits until the
            // mouse is let go.
            // Colors change at once.
            let big = !self.design.same_shape(&self.built);
            if held && big && self.model.strands.iter().map(|s| s.pts.len()).sum::<usize>() > 8000 {
                self.waiting.get_or_insert(before);
            } else {
                let from = self.waiting.take().unwrap_or(before);
                self.tidy_patterns(&from);
                self.rebuild();
            }
        } else if self.stale && !held {
            if let Some(from) = self.waiting.take() {
                self.tidy_patterns(&from);
            }
            self.rebuild();
        }
        if !narrow || self.page == Page::Picture {
            egui::TopBottomPanel::bottom("player").show(ctx, |ui| {
                ui.add_space(4.0);
                self.player(ui);
                ui.add_space(4.0);
            });
            let bg = Color32::from_rgb(BG[0], BG[1], BG[2]);
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(bg))
                .show(ctx, |ui| self.piece(ui));
        }

        // One undo step for each change, once the mouse is let go.
        if self.design != self.settled && !ctx.input(|i| i.pointer.any_down()) {
            self.undo
                .push(std::mem::replace(&mut self.settled, self.design.clone()));
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        // The web page remembers the design for the next visit.
        if IS_WEB && !ctx.input(|i| i.pointer.any_down()) {
            let t = self.design.to_text();
            if t != self.kept {
                platform::keep(&t);
                self.kept = t;
            }
        }
        if self.playing {
            let steps = self.shown().1.steps.len() as f64;
            // A whole piece has many steps, so it goes faster.
            let pace = if self.show == Show::Making {
                (steps / 40.0).max(1.0)
            } else {
                0.6
            };
            self.t += ctx.input(|i| i.stable_dt).min(0.1) as f64 * self.speed * pace;
            if self.t >= steps {
                self.t = steps;
                self.playing = false;
            }
            ctx.request_repaint();
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting && self.design != self.saved {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }
        self.help = self.help.and_then(|h| help::show(ctx, h));
        self.share_box(ctx);
        if let Some(mut b) = self.loom.take() {
            let did = b.show(ctx, &mut self.design, self.inches);
            if !matches!(did, loom_box::Did::Close) {
                self.loom = Some(b);
            }
            if matches!(did, loom_box::Did::Changed) {
                self.rebuild();
            }
            if let loom_box::Did::Save(what, ext, text) = did {
                if let Some(p) = self.pick(what, ext) {
                    self.write(&p, text.as_bytes());
                    self.loom = None;
                }
            }
        }
        if let Some(mut b) = self.colors.take() {
            let (open, changed) = b.show(ctx, &mut self.design);
            if changed {
                self.rebuild();
            }
            self.colors = open.then_some(b);
        }
        self.photo_box(ctx);
        if let Some(mut m) = self.maker.take() {
            let did = m.show(ctx, self.inches);
            self.building = m.building().or(self.building.take());
            match did {
                maker::Did::Nothing => self.maker = Some(m),
                maker::Did::Close => {}
                maker::Did::Use(d) => self.ask(Pending::Start(d), ctx),
            }
        }
        if let Some(p) = self.pending.clone() {
            egui::Modal::new("unsaved".into()).show(ctx, |ui| {
                ui.heading("Save your changes first?");
                ui.label(format!("\"{}\" has changes that aren't saved.", self.design.name));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() && self.save(false) {
                        self.pending = None;
                        self.go(p.clone(), ctx);
                    }
                    if ui.button("Don't Save").clicked() {
                        self.pending = None;
                        self.go(p.clone(), ctx);
                    }
                    if ui.button("Cancel").clicked() {
                        self.pending = None;
                    }
                });
            });
        }
        let file = self.path.as_ref().map(platform::name_of);
        let title = format!(
            "Bunch-a-Knots {VERSION} - {}{}",
            file.unwrap_or_else(|| self.design.name.clone()),
            if self.design == self.saved { "" } else { "*" }
        );
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gif_of_a_demo() {
        let d = Design::samples().pop().unwrap().demo(0).unwrap();
        let m = d.build();
        let mut maker = GifMaker::new(d, m, 0.0, 0.0);
        let g = loop {
            if let Some(g) = maker.step() {
                break g;
            }
        };
        assert!(g.starts_with(b"GIF89a") && g.len() > 10_000);
        if let Ok(p) = std::env::var("KNOT_GIF") {
            std::fs::write(p, g).unwrap();
        }
    }
}

/// The size of a Celtic mat or a Turk's head. Only sizes that one cord can fill
/// are offered, so − and + step over the others.
fn mat_rows(ui: &mut egui::Ui, s: &mut Section, inches: bool) {
    use knots_core::mat::{near, step, BIGHTS, LEADS, SIDE};
    let m = &mut s.mat;
    let row = |ui: &mut egui::Ui, name: &str, v: &mut u32, other: u32, range: (u32, u32)| {
        ui.label(name);
        ui.horizontal(|ui| {
            let mut new = *v;
            if ui
                .add(egui::DragValue::new(&mut new).range(range.0..=range.1).speed(0.1))
                .changed()
            {
                *v = near(new, other, range);
            }
            if ui.button("−").clicked() {
                *v = step(*v, other, false, range);
            }
            if ui.button("+").clicked() {
                *v = step(*v, other, true, range);
            }
        });
        ui.end_row();
    };
    if s.kind == Kind::Mat {
        row(ui, "Loops across", &mut m.across, m.along, SIDE);
        row(ui, "Loops down", &mut m.along, m.across, SIDE);
        return;
    }
    row(ui, "Cords across", &mut m.leads, m.bights, LEADS);
    row(ui, "Loops round", &mut m.bights, m.leads, BIGHTS);
    ui.label("Made as");
    egui::ComboBox::from_id_salt("worn")
        .selected_text(if m.worn { "Bracelet" } else { "Flat coaster" })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut m.worn, false, "Flat coaster");
            ui.selectable_value(&mut m.worn, true, "Bracelet");
        });
    ui.end_row();
    if m.worn {
        ui.label("Wrist, round");
        length(ui, &mut m.wrist_mm, 100.0, 300.0, inches);
        ui.end_row();
    }
}
