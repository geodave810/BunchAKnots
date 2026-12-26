//! Draws every kind of section, front and back: cargo run --release -p knots-core --example sheet -- folder
use knots_core::{render::render, *};
use std::io::Write;
fn save(path: String, im: &Rgba) {
    let mut f = std::fs::File::create(path).unwrap();
    write!(f, "P6 {} {} 255\n", im.width, im.height).unwrap();
    f.write_all(&im.pixels.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>())
        .unwrap();
}
fn main() {
    let dir = std::env::args().nth(1).unwrap_or(".".into());
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        let mut d = Design {
            cord_mm: 4.0,
            sections: vec![Section::new(k)],
            ..Design::default()
        };
        d.set_cords(match k {
            Kind::Friendship
            | Kind::AltSquare
            | Kind::RoundBraid
            | Kind::Twill
            | Kind::Basket
            | Kind::Herringbone
            | Kind::Diamond => 8,
            Kind::Weave | Kind::HitchBar | Kind::FlatBraid => 5,
            Kind::Hanger => 12,
            Kind::NetBag | Kind::BasketBase => 16,
            k if k.basket() => 16,
            Kind::RopeBowl => 1,
            Kind::Yarn | Kind::Soumak | Kind::Fringe => 8,
            Kind::Overhand => 3,
            _ => 4,
        });
        d.suit_cords(0);
        if k.basket() && k != Kind::BasketBase {
            d.sections.insert(0, Section::new(Kind::BasketBase));
        }
        let d = d.demo(d.sections.len() - 1).unwrap();
        let m = d.build();
        for (j, yaw) in [0.0, std::f64::consts::PI].into_iter().enumerate() {
            save(
                format!("{dir}/k{i:02}_{j}.ppm"),
                &render(
                    &m,
                    CordLook::Twisted,
                    View::fit(&m, 260.0, 400.0, yaw, 0.0),
                    260,
                    400,
                    2,
                    [250, 247, 242],
                ),
            );
        }
    }
    for (i, d) in Design::samples().into_iter().enumerate() {
        let t = std::time::Instant::now();
        let m = d.build();
        let b = t.elapsed();
        let im = render(
            &m,
            d.look,
            View::fit(&m, 260.0, 900.0, 0.0, 0.0),
            260,
            900,
            2,
            [250, 247, 242],
        );
        println!(
            "{}: build {b:?}, draw {:?}, {:.0} x {:.0} mm",
            d.name,
            t.elapsed() - b,
            m.length(),
            m.width()
        );
        save(format!("{dir}/s{i:02}.ppm"), &im);
    }
}
