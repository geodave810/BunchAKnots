//! Other colors for a finished design. Nothing but the colors changes.

use crate::design::{Design, Kind, Section};

type Rgb = [u8; 3];

/// The colors of a section that show: its yarn's, or its picture's.
fn shown(s: &mut Section) -> Vec<&mut Rgb> {
    if s.kind == Kind::Friendship {
        s.paint.iter_mut().collect()
    } else {
        s.yarns()
    }
}

/// How unlike two colors look, about 0 to 765.
pub fn apart(a: Rgb, b: Rgb) -> f64 {
    let d = |i: usize| (a[i] as f64 - b[i] as f64).powi(2);
    let red = (a[0] as f64 + b[0] as f64) / 2.0;
    ((2.0 + red / 256.0) * d(0) + 4.0 * d(1) + (2.0 + (255.0 - red) / 256.0) * d(2)).sqrt()
}

/// The first two colors that are hard to tell apart, by their places.
pub fn alike(v: &[Rgb]) -> Option<(usize, usize)> {
    (0..v.len())
        .flat_map(|a| (a + 1..v.len()).map(move |b| (a, b)))
        .find(|&(a, b)| apart(v[a], v[b]) < 50.0)
}

impl Design {
    /// Every color of cord and yarn, once each. A woven picture's come first,
    /// in its own order, so the first is usually the background.
    pub fn palette(&self) -> Vec<Rgb> {
        let mut v: Vec<Rgb> = vec![];
        let mut d = self.clone();
        d.sections.sort_by_key(|s| !s.pictured());
        let all = d
            .sections
            .iter_mut()
            .flat_map(shown)
            .map(|c| *c)
            .chain(self.cords.iter().copied());
        for c in all {
            if !v.contains(&c) {
                v.push(c);
            }
        }
        v
    }

    /// Changes each color of `from` into the one at the same place in `to`,
    /// everywhere at once.
    pub fn recolor(&mut self, from: &[Rgb], to: &[Rgb]) {
        let change = |c: &mut Rgb| {
            if let Some(new) = from.iter().position(|f| f == c).and_then(|k| to.get(k)) {
                *c = *new;
            }
        };
        self.cords.iter_mut().for_each(change);
        self.sections.iter_mut().flat_map(shown).for_each(change);
        // So that Make a Pattern goes on with the new colors.
        if let Some(mut r) = crate::generate::Recipe::from_text(&self.recipe) {
            let spare = from.iter().filter(|c| !to.contains(c));
            let mut spare = spare
                .filter(|c| r.paint.contains(c))
                .copied()
                .collect::<Vec<_>>()
                .into_iter();
            for c in &mut r.paint {
                if from.contains(c) {
                    change(c);
                } else if to.contains(c) {
                    // One that isn't in the picture would now be there twice.
                    *c = spare.next().unwrap_or(*c);
                }
            }
            self.recipe = r.to_text();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::{collections, Theme};

    /// All the designs there are: the loom's and the rest.
    fn designs() -> Vec<Design> {
        let samples = Design::samples().into_iter();
        samples.chain(collections().into_iter().flat_map(|g| g.1)).collect()
    }

    #[test]
    fn only_the_colors_change() {
        for d in designs() {
            let from = d.palette();
            let to: Vec<Rgb> = (0..from.len()).map(|k| [k as u8 * 9, 200 - k as u8 * 7, 1]).collect();
            let mut new = d.clone();
            new.recolor(&from, &to);
            assert_eq!(new.palette(), to, "{}", d.name);
            for (a, b) in d.sections.iter().zip(&new.sections) {
                assert!(a.grid == b.grid && a.kind == b.kind && a.count == b.count, "{}", d.name);
            }
            // And back again, just as it was.
            new.recolor(&to, &from);
            new.recipe = d.recipe.clone();
            assert!(new == d, "{}", d.name);
        }
    }

    #[test]
    fn two_colors_can_trade_places() {
        let mut d = collections().remove(0).1.remove(0);
        let from = d.palette();
        let mut to = from.clone();
        to.swap(0, 1);
        d.recolor(&from, &to);
        assert_eq!(d.palette(), to);
    }

    #[test]
    fn the_themes_colors_can_be_told_apart() {
        for t in Theme::ALL {
            for p in t.palettes() {
                let k = alike(p);
                assert!(
                    k.is_none(),
                    "{}: {:?}",
                    t.label(),
                    k.map(|(a, b)| (p[a], p[b], apart(p[a], p[b])))
                );
            }
        }
        assert_eq!(alike(&[[0, 0, 0], [200, 0, 0], [0, 10, 10]]), Some((0, 2)));
    }
}
