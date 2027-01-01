//! People's own themes: a name, and the choices in Make a Pattern.
//!
//! A theme file and the list the program keeps are written the same way:
//!
//! ```text
//! bunch-a-knots themes 1
//! name = Cabin
//! recipe = woodland 12 4 50 0 fox 0 1 1 0 eee2c8,2e743e,68422a,e27624
//! ```

use crate::generate::Recipe;

const MARK: &str = "bunch-a-knots themes";
/// The longest name, in letters.
pub const LONGEST: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub struct MyTheme {
    pub name: String,
    pub recipe: Recipe,
}

/// A name on one line, without spaces round it, and not too long.
pub fn tidy_name(name: &str) -> String {
    let words: Vec<&str> = name
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect();
    words
        .join(" ")
        .chars()
        .take(LONGEST)
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// Names that differ only in capitals are the same.
pub fn find(list: &[MyTheme], name: &str) -> Option<usize> {
    let name = tidy_name(name).to_lowercase();
    list.iter().position(|t| t.name.to_lowercase() == name)
}

/// Puts one in the list, in place of any with its name. The list stays in
/// order of name.
pub fn put(list: &mut Vec<MyTheme>, mut t: MyTheme) {
    t.name = tidy_name(&t.name);
    if t.name.is_empty() {
        return;
    }
    if let Some(k) = find(list, &t.name) {
        list.remove(k);
    }
    list.push(t);
    list.sort_by_key(|t| t.name.to_lowercase());
}

/// Puts in one from somewhere else. If there's another with its name, it gets
/// a number after its own. Gives the name it has now.
pub fn bring_in(list: &mut Vec<MyTheme>, mut t: MyTheme) -> String {
    let plain = tidy_name(&t.name);
    t.name = plain.clone();
    let mut n = 2;
    while let Some(k) = find(list, &t.name) {
        if list[k].recipe == t.recipe {
            return list[k].name.clone();
        }
        let end = format!(" {n}");
        t.name = plain
            .chars()
            .take(LONGEST - end.len())
            .collect::<String>()
            .trim_end()
            .to_string()
            + &end;
        n += 1;
    }
    let name = t.name.clone();
    put(list, t);
    name
}

pub fn to_text(list: &[MyTheme]) -> String {
    let mut t = format!("{MARK} 1\n");
    for m in list {
        t += &format!("\nname = {}\nrecipe = {}\n", m.name, m.recipe.to_text());
    }
    t
}

/// The themes in a text, and how many couldn't be understood. None if it isn't
/// a list of themes at all.
pub fn from_text(text: &str) -> Option<(Vec<MyTheme>, usize)> {
    let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim);
    if !lines.find(|l| !l.is_empty())?.starts_with(MARK) {
        return None;
    }
    let (mut list, mut bad) = (vec![], 0);
    let mut name = String::new();
    for l in lines {
        let Some((key, val)) = l.split_once('=') else { continue };
        match key.trim() {
            "name" => name = tidy_name(val),
            "recipe" => match Recipe::from_text(val) {
                Some(recipe) if !name.is_empty() => {
                    bring_in(
                        &mut list,
                        MyTheme {
                            name: std::mem::take(&mut name),
                            recipe,
                        },
                    );
                }
                _ => bad += 1,
            },
            _ => {}
        }
    }
    Some((list, bad))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::Theme;

    fn one(name: &str, theme: Theme, seed: u32) -> MyTheme {
        MyTheme {
            name: name.into(),
            recipe: Recipe::new(theme, seed),
        }
    }

    #[test]
    fn they_come_back_as_they_were() {
        let mut list = vec![];
        for (k, &t) in Theme::ALL.iter().enumerate() {
            put(&mut list, one(&format!("Mine é = {k}"), t, k as u32 + 1));
        }
        assert_eq!(list.len(), Theme::ALL.len());
        assert_eq!(from_text(&to_text(&list)), Some((list.clone(), 0)));
        // As Notepad on Windows might save it.
        let notepad = format!("\u{feff}{}", to_text(&list).replace('\n', "\r\n"));
        assert_eq!(from_text(&notepad), Some((list, 0)));
    }

    #[test]
    fn names_are_kept_apart() {
        let mut list = vec![];
        put(&mut list, one("  Cabin \n in the  woods ", Theme::Woodland, 1));
        assert_eq!(list[0].name, "Cabin in the woods");
        put(&mut list, one("cabin in the WOODS", Theme::Desert, 2));
        assert_eq!((list.len(), list[0].recipe.seed), (1, 2));
        put(&mut list, one("   ", Theme::Desert, 2));
        assert_eq!(list.len(), 1);
        // The same one again isn't a second one. Another one is.
        assert_eq!(
            bring_in(&mut list, one("Cabin in the woods", Theme::Desert, 2)),
            "cabin in the WOODS"
        );
        assert_eq!(
            bring_in(&mut list, one("Cabin in the woods", Theme::Beach, 2)),
            "Cabin in the woods 2"
        );
        let long = "x".repeat(90);
        let a = bring_in(&mut list, one(&long, Theme::Beach, 1));
        let b = bring_in(&mut list, one(&long, Theme::Beach, 3));
        assert!(a.len() == LONGEST && b.len() == LONGEST && a != b);
        assert_eq!(list.len(), 4);
    }

    #[test]
    fn other_texts_are_told_apart() {
        assert_eq!(from_text(""), None);
        assert_eq!(from_text(&crate::Design::default().to_text()), None);
        // One from a later version is left out, and the rest still come.
        let t = to_text(&[one("A", Theme::Beach, 1)]) + "\nname = B\nrecipe = moonbase 1 2 3\n";
        let (list, bad) = from_text(&t).unwrap();
        assert_eq!((list.len(), bad), (1, 1));
    }
}
