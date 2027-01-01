//! The Help menu's two boxes: how to use the program, and what it is.

use crate::platform::IS_WEB;
use eframe::egui::{self, RichText};
use knots_core::Kind;

#[derive(Clone, Copy, PartialEq)]
pub enum Help {
    HowTo,
    About,
}

const START: &[&str] = &[
    "Pick a type from the Patterns menu, and then a pattern. Each one is a complete piece that you can follow as it is or change. For an empty page, use File > New.",
    "Patterns > Make a Pattern makes new wall hangings from a theme, such as a season or a holiday. Click the one you like and press Use This One. To change it, paint on the grid under Woven yarn.",
    "Under Cords, set how many cords there are and their colors, thickness and kind. The colors of weavers and yarn are there too; to change them in one section only, choose that section.",
    "Under Sections, press + Add a section to put in a weave, knot or bead. Sections are worked from the top down, and baskets from the base up. Click one to change its size, move it, copy it or delete it.",
    "Press Show Me How to see the chosen section being made, or Watch it being made to see the whole piece.",
    "Follow the cut list and the steps. They keep up with every change. File > Design Sheet to Print puts them on paper with the picture.",
];
const PICTURE: &[&str] = &[
    "Drag to turn the piece round. Front, Back and Fit put it straight again.",
    "Use the mouse wheel to zoom, and drag with the right button to move it.",
    "The bar beside the picture shows which section is chosen.",
];
const LENGTHS: &[&str] = &[
    "The cord lengths are estimates. They have not been checked against tied pieces, so cut extra.",
    "Everyone ties a little tighter or looser. Tie a short test piece, compare the cord you used with the cut list, and put the difference in My tying adjustment.",
    "Make the piece … long repeats the chosen section until the length is as close as it can get.",
];
const SAVING: &[&str] = &[
    "File > Save keeps your design in a small .knots file, and File > Open brings it back.",
    "File > Open a Share Link opens a design that someone sent you as a link.",
    "File > Save Image, Save GIF of It Being Made, and Save Cut List and Steps make files to show or send to others.",
    "File > Save for Loom turns a woven hanging into passes for the 24-cord loom machine. You can go through it a pass at a time, see the back, and save the passes or G-code.",
];
const SAVING_WEB: &[&str] = &[
    "Saved files go to your Downloads folder. This browser also remembers your last design for the next visit.",
    "File > Share as a Link makes a link that opens your design in someone else's browser.",
];

fn lines(ui: &mut egui::Ui, list: &[&str], numbered: bool) {
    for (i, t) in list.iter().enumerate() {
        ui.horizontal_top(|ui| {
            ui.label(if numbered { format!("{}.", i + 1) } else { "•".into() });
            ui.add(egui::Label::new(*t).wrap());
        });
    }
}

/// Shows the box. False once it's closed.
pub fn show(ctx: &egui::Context, which: Help) -> bool {
    let room = ctx.screen_rect().size();
    let mut open = true;
    let r = egui::Modal::new("help".into()).show(ctx, |ui| {
        match which {
            Help::HowTo => {
                ui.set_width((room.x - 50.0).clamp(220.0, 560.0));
                ui.heading("How to use Bunch-a-Knots");
                ui.add_space(4.0);
                let tall = (room.y - 130.0).clamp(120.0, 520.0);
                egui::ScrollArea::vertical()
                    // One height from the start, so the box doesn't jump about.
                    .max_height(tall)
                    .min_scrolled_height(tall)
                    .auto_shrink([false, false])
                    .show(ui, how_to);
            }
            Help::About => {
                ui.set_width((room.x - 50.0).clamp(220.0, 400.0));
                about(ui);
            }
        }
        ui.add_space(6.0);
        if ui.button("Close").clicked() {
            open = false;
        }
    });
    open && !r.should_close()
}

fn how_to(ui: &mut egui::Ui) {
    let part = |ui: &mut egui::Ui, title: &str, open: bool, body: &mut dyn FnMut(&mut egui::Ui)| {
        egui::CollapsingHeader::new(RichText::new(title).strong())
            .default_open(open)
            .show(ui, |ui| body(ui));
    };
    part(ui, "Getting started", true, &mut |ui| lines(ui, START, true));
    part(ui, "The picture", false, &mut |ui| lines(ui, PICTURE, false));
    part(ui, "How much cord", false, &mut |ui| lines(ui, LENGTHS, false));
    part(ui, "The weaves and knots", false, &mut |ui| {
        let mut family = "";
        for k in Kind::ALL {
            if k.family() != family {
                family = k.family();
                ui.add_space(4.0);
                ui.label(RichText::new(family).strong());
            }
            ui.label(format!("{}: {}", k.label(), k.about()));
        }
    });
    part(ui, "Saving and sharing", false, &mut |ui| {
        lines(ui, SAVING, false);
        if IS_WEB {
            lines(ui, SAVING_WEB, false);
        }
    });
}

fn about(ui: &mut egui::Ui) {
    ui.heading("Bunch-a-Knots");
    ui.label("Macramé & Weaving Designer");
    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
    ui.add_space(6.0);
    ui.label(
        "Design macramé, braids, wall hangings, net bags, baskets and Celtic mats on screen before you cut any cord.",
    );
    ui.add_space(6.0);
    ui.label("By David Bunch, who also wrote Bunch-a-Beads.");
    ui.hyperlink_to("zewind.com", "https://www.zewind.com/");
    ui.add_space(6.0);
    ui.label("Free to use, under the MIT License. Built with Rust and egui.");
}
