//! Draws the program icon: cargo run --release -p knots-core --example icon -- out.ppm
use knots_core::{render::render, *};
use std::io::Write;
fn main() {
    let d = Design {
        cords: vec![[46, 118, 126], [232, 214, 178], [190, 92, 54]],
        cord_mm: 4.0,
        sections: vec![Section {
            count: 9,
            ..Section::new(Kind::FlatBraid)
        }],
        ..Design::default()
    };
    let m = d.build();
    let mut v = View::fit(&m, 256.0, 256.0, 0.0, 0.0);
    v.scale *= 1.9;
    let im = render(&m, d.look, v, 256, 256, 3, [250, 247, 242]);
    let mut f = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    write!(f, "P6 256 256 255\n").unwrap();
    f.write_all(&im.pixels.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>())
        .unwrap();
}
