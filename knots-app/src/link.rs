//! Share links: a whole design packed into the end of a web address. Nothing is
//! stored anywhere; the design is in the link itself.

use knots_core::Design;

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// Before the packed design in an address.
pub const MARK: &str = "#d=";
/// The most a link may unpack to, so a bad one can't fill the memory.
const LIMIT: usize = 200_000;

pub fn pack(d: &Design) -> String {
    // Your own bead pictures are far too big for a link: those beads are
    // sent as plain ones in about the same color.
    let mut d = d.clone();
    for s in &mut d.sections {
        if s.photo.as_ref().is_some_and(|p| !p.data.is_empty()) {
            s.photo = None;
        }
    }
    to_letters(&miniz_oxide::deflate::compress_to_vec_zlib(d.to_text().as_bytes(), 9))
}

/// Bytes as letters that are safe in links and design files.
pub fn to_letters(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for b in bytes.chunks(3) {
        let v = (b[0] as u32) << 16 | (*b.get(1).unwrap_or(&0) as u32) << 8 | *b.get(2).unwrap_or(&0) as u32;
        for k in 0..=b.len() {
            out.push(LETTERS[(v >> (18 - 6 * k) & 63) as usize] as char);
        }
    }
    out
}

pub fn from_letters(text: &str) -> Option<Vec<u8>> {
    let codes: Vec<u32> = text
        .bytes()
        .map(|b| LETTERS.iter().position(|l| *l == b).map(|i| i as u32))
        .collect::<Option<_>>()?;
    let mut out = Vec::with_capacity(codes.len() * 3 / 4);
    for c in codes.chunks(4) {
        let v = c.iter().enumerate().fold(0, |v, (i, x)| v | x << (18 - 6 * i));
        out.extend_from_slice(&v.to_be_bytes()[1..c.len().max(1)]);
    }
    Some(out)
}

/// Reads a design from a whole link, or just the packed part of one.
pub fn unpack(link: &str) -> Result<Design, String> {
    let bad = || "That isn't a whole Bunch-a-Knots link. Copy it again, right to its end.".to_string();
    let text = link.trim();
    let text = text.split_once(MARK).map_or(text, |x| x.1);
    let z = from_letters(text).ok_or_else(bad)?;
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&z, LIMIT).map_err(|_| bad())?;
    let raw = String::from_utf8(raw).map_err(|_| bad())?;
    Design::from_text(&raw).map(|x| x.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_bring_back_the_same_design() {
        for d in Design::samples() {
            let p = pack(&d);
            println!("{}: {} letters", d.name, p.len());
            assert_eq!(unpack(&format!("  https://example.com/knots/{MARK}{p}\n")).unwrap(), d);
            assert!(p.len() < 1500);
            // A link that lost its end is turned down, not half opened.
            assert!(unpack(&p[..p.len() - 5]).is_err());
        }
        assert!(unpack("").is_err() && unpack("https://example.com/").is_err() && unpack("é#d=!!").is_err());
    }
}
