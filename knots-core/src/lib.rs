//! Bunch-a-Knots: designing macramé, braids and flat weaves.
//!
//! - `design`: the piece as a list of sections, plus saving and opening
//! - `build`: turns the sections into the 3D path of every cord
//! - `friendship`: works out the knots for a picture
//! - `mat`: the path of a Celtic mat's or Turk's head's cord
//! - `relax`: pulls the cords snug without letting them pass through each other
//! - `render`: draws the cords, with a depth for every pixel
//! - `report`: finished size, cords to cut, and the written steps
//! - `generate`: patterns for wall hangings, from a theme and a number
//! - `motif`: the little pictures they're made with
//! - `mytheme`: people's own themes, and the file they're kept in
//! - `recolor`: other colors for a finished design
//! - `loom`: a hanging as passes for the loom machine
//! - `machine`: the loom machine's own settings, its times and its G-code
//! - `pdf`: the printed design sheet
//! - `gif`: the animated GIF writer from Bunch-a-Beads

pub mod build;
pub mod design;
pub mod friendship;
pub mod generate;
pub mod gif;
pub mod loom;
pub mod machine;
pub mod mat;
pub mod motif;
pub mod mytheme;
pub mod pdf;
pub mod recolor;
pub mod relax;
pub mod render;
pub mod report;

pub use build::{Bead, Model, Step, Strand};
pub use design::{Bag, Basket, Colors, CordLook, Design, Dir, Hanger, Kind, Photo, Section, Shape, Top};
pub use friendship::{Chart, Knot, Preset};
pub use mat::Mat;
pub use render::{Rgba, View};
