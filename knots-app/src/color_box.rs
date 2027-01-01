//! The box that gives a finished design other colors, all at once.

use eframe::egui::{self, Color32, Sense, Stroke, StrokeKind, Vec2};
use knots_core::{generate::GROUPS, recolor::alike, Design};

type Rgb = [u8; 3];

pub struct ColorBox {
    /// The colors it had, and the ones it has now.
    start: Vec<Rgb>,
    now: Vec<Rgb>,
    /// The design it was opened for.
    name: String,
}

/// As many of `now` as there are in `p` become those. The rest stay, or get
/// darker if they'd be the same as one that's there.
fn dressed(now: &[Rgb], p: &[Rgb]) -> Vec<Rgb> {
    let mut v: Vec<Rgb> = p.iter().copied().take(now.len()).collect();
    for &c in now.iter().skip(v.len()) {
        let mut c = c;
        while v.contains(&c) {
            // Black goes the other way.
            c = if c.iter().all(|&x| x < 20) {
                c.map(|x| x + 60)
            } else {
                c.map(|x| (x as f32 * 0.8) as u8)
            };
        }
        v.push(c);
    }
    v
}

impl ColorBox {
    pub fn new(d: &Design) -> ColorBox {
        ColorBox {
            start: d.palette(),
            now: d.palette(),
            name: d.name.clone(),
        }
    }

    /// Changes the design as colors are picked, so the big picture shows them.
    /// Whether it's still open, and whether anything changed.
    pub fn show(&mut self, ctx: &egui::Context, d: &mut Design) -> (bool, bool) {
        // Another design, or more or fewer colors, starts it again. After an
        // undo it can still go back to the beginning.
        let is = d.palette();
        if d.name != self.name || is.len() != self.start.len() {
            *self = ColorBox::new(d);
        }
        self.now = is;
        let mut new = self.now.clone();
        let mut open = true;
        let mut close = false;
        let room = ctx.screen_rect().size();
        let small = room.x < 600.0;
        // Over the cords, which leaves the picture in sight.
        let at = egui::pos2(6.0, if small { room.y * 0.5 } else { 34.0 });
        egui::Window::new("Change Colors")
            .open(&mut open)
            .default_pos(at)
            .resizable(false)
            .collapsible(true)
            .show(ctx, |ui| {
                ui.set_width((room.x - 30.0).min(276.0));
                ui.label("Only the colors change. The pattern stays as it is.");
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().interact_size = Vec2::new(30.0, 24.0);
                    for k in 0..new.len() {
                        let mut c = new[k];
                        let r = ui
                            .color_edit_button_srgb(&mut c)
                            .on_hover_text(format!("Color {}: change it everywhere", k + 1));
                        // Two the same could never be told apart again.
                        if r.changed() && !new.contains(&c) {
                            new[k] = c;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    let more = new.len() > 2;
                    if ui
                        .add_enabled(more, egui::Button::new("Shift"))
                        .on_hover_text("Each color moves one place along. The first stays.")
                        .clicked()
                    {
                        new[1..].rotate_right(1);
                    }
                    if ui
                        .button("Swap First Two")
                        .on_hover_text("Often the background and the main color")
                        .clicked()
                        && new.len() > 1
                    {
                        new.swap(0, 1);
                    }
                    if ui
                        .add_enabled(self.now != self.start, egui::Button::new("Put Back"))
                        .on_hover_text("The colors it had when this box was opened")
                        .clicked()
                    {
                        new = self.start.clone();
                    }
                });
                // Always there, so that the box doesn't jump.
                match alike(&self.now) {
                    Some((a, b)) => ui.colored_label(
                        Color32::from_rgb(170, 80, 0),
                        format!("Colors {} and {} are hard to tell apart.", a + 1, b + 1),
                    ),
                    None => ui.label(""),
                };
                ui.separator();
                ui.label("Or take a theme's colors:");
                let tall = (room.y * if small { 0.2 } else { 0.5 }).clamp(90.0, 420.0);
                egui::ScrollArea::vertical()
                    .max_height(tall)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        // Only those with enough colors to go round.
                        let need = self.now.len().min(6);
                        for (group, themes) in GROUPS {
                            ui.strong(group);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(7.0, 7.0);
                                for t in themes {
                                    for p in t.palettes().iter().filter(|p| p.len() >= need) {
                                        let on = self.now.iter().take(p.len()).eq(p.iter().take(self.now.len()));
                                        if swatch(ui, &p[..need], on).on_hover_text(t.label()).clicked() {
                                            new = dressed(&self.now, p);
                                        }
                                    }
                                }
                            });
                            ui.add_space(4.0);
                        }
                    });
                ui.add_space(4.0);
                close = ui.button("Done").clicked();
            });
        let changed = new != self.now;
        if changed {
            d.recolor(&self.now, &new);
            self.now = new;
            ctx.request_repaint();
        }
        (open && !close, changed)
    }
}

/// A few colors side by side, to click on.
pub fn swatch(ui: &mut egui::Ui, colors: &[Rgb], on: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(44.0, 18.0), Sense::click());
    for (k, c) in colors.iter().enumerate() {
        let w = r.width() / colors.len() as f32;
        let at = egui::pos2(r.left() + w * k as f32, r.top());
        let at = egui::Rect::from_min_size(at, Vec2::new(w, r.height()));
        ui.painter().rect_filled(at, 0.0, Color32::from_rgb(c[0], c[1], c[2]));
    }
    let line = if on {
        Stroke::new(2.5_f32, Color32::from_rgb(40, 90, 200))
    } else {
        Stroke::new(1.0_f32, Color32::from_gray(150))
    };
    ui.painter().rect_stroke(r, 2.0, line, StrokeKind::Outside);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_stay_different() {
        let now = [[0, 0, 0], [9, 9, 9], [200, 10, 10], [50, 50, 50]];
        let v = dressed(&now, &[[200, 10, 10], [50, 50, 50]]);
        assert_eq!(v.len(), 4);
        assert!((0..4).all(|a| (0..a).all(|b| v[a] != v[b])), "{v:?}");
        assert_eq!(dressed(&now[..1], &[[1, 2, 3], [4, 5, 6]]), [[1, 2, 3]]);
        let black = dressed(&[[1, 1, 1], [0, 0, 0]], &[[0, 0, 0]]);
        assert_eq!(black, [[0, 0, 0], [60, 60, 60]]);
    }
}
