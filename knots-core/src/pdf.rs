//! The printed design sheet: the picture beside the cut list and the steps,
//! with knot charts drawn in color. Written by hand like the one in
//! Bunch-a-Beads (PDF is plain structured text); the picture is a JPEG, which
//! PDF readers decode themselves. Long designs run on to more pages.

use crate::build::Model;
use crate::design::Design;
use crate::friendship::Knot;
use crate::report::{size, total_text, Report};
use std::fmt::Write;

const MARGIN: f64 = 40.0;
const GAP: f64 = 22.0;

/// Text for a PDF: Western letters as they are, the rest replaced.
fn pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let c = match c {
            '–' | '—' | '−' => '-',
            '‘' | '’' => '\'',
            '“' | '”' => '"',
            '…' => {
                out.push_str("...");
                continue;
            }
            c => c,
        };
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            ' '..='~' => out.push(c),
            '\u{a1}'..='\u{ff}' => {
                let _ = write!(out, "\\{:03o}", c as u32);
            }
            _ => out.push('?'),
        }
    }
    out
}

/// Widths of Helvetica's letters from the space on, in thousandths.
const WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556,
    556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833,
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556,
    556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334,
    260, 334, 584,
];

fn width(s: &str, pt: f64, bold: bool) -> f64 {
    let w: f64 = s
        .chars()
        .map(|c| *WIDTHS.get((c as usize).wrapping_sub(32)).unwrap_or(&600) as f64)
        .sum();
    w / 1000.0 * pt * if bold { 1.07 } else { 1.0 }
}

/// Breaks text into lines that fit.
fn wrap(s: &str, pt: f64, bold: bool, room: f64) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in s.split(' ') {
        let line = out.last_mut().unwrap();
        let longer = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || width(&longer, pt, bold) <= room {
            *line = longer;
        } else {
            out.push(word.to_string());
        }
    }
    out
}

/// A column to fill, from the top down.
#[derive(Clone, Copy)]
struct Column {
    page: usize,
    x: f64,
    y: f64,
    w: f64,
}

struct Writer {
    size: (f64, f64),
    pages: Vec<String>,
    /// Columns still to come on the pages there are.
    free: Vec<Column>,
    now: Column,
}

impl Writer {
    /// Makes sure there's room for something `h` tall.
    fn room(&mut self, h: f64) {
        if self.now.y - h >= MARGIN + 14.0 {
            return;
        }
        if self.free.is_empty() {
            self.pages.push(String::new());
            let w = (self.size.0 - 2.0 * MARGIN - GAP) / 2.0;
            for k in 0..2 {
                self.free.push(Column {
                    page: self.pages.len() - 1,
                    x: MARGIN + k as f64 * (w + GAP),
                    y: self.size.1 - MARGIN,
                    w,
                });
            }
        }
        self.now = self.free.remove(0);
    }
    fn put(&mut self, s: &str) {
        self.pages[self.now.page].push_str(s);
        self.pages[self.now.page].push('\n');
    }
    fn text_at(&mut self, x: f64, y: f64, s: &str, pt: f64, bold: bool) {
        let f = if bold { "F2" } else { "F1" };
        self.put(&format!("BT /{f} {pt} Tf {x:.1} {y:.1} Td ({}) Tj ET", pdf_text(s)));
    }
    fn fill(&mut self, c: [u8; 3]) {
        let [r, g, b] = c.map(|v| v as f64 / 255.0);
        self.put(&format!("{r:.3} {g:.3} {b:.3} rg"));
    }
    fn heading(&mut self, s: &str) {
        self.room(50.0); // never alone at the foot of a column
        self.now.y -= 22.0;
        let (x, y) = (self.now.x, self.now.y);
        self.text_at(x, y, s, 13.0, true);
        self.now.y -= 4.0;
    }
    /// A paragraph, with `lead` hanging to the left of it.
    fn para(&mut self, lead: &str, s: &str, pt: f64) {
        let hang = if lead.is_empty() { 0.0 } else { 18.0 };
        let lines = wrap(s, pt, false, self.now.w - hang);
        let high = pt * 1.28;
        self.room(high * (lines.len().min(3) as f64) + 3.0);
        for (i, l) in lines.iter().enumerate() {
            self.room(high);
            self.now.y -= high;
            let (x, y) = (self.now.x, self.now.y);
            if i == 0 && !lead.is_empty() {
                self.text_at(x, y, lead, pt, true);
            }
            self.text_at(x + hang, y, l, pt, false);
        }
        self.now.y -= 3.0;
    }
    /// A color, an amount in bold, and what it is.
    fn item(&mut self, rgb: [u8; 3], amount: &str, what: &str, dot: bool) {
        let room = self.now.w - 74.0;
        let lines = wrap(what, 10.0, false, room);
        self.room(13.5 * lines.len() as f64);
        for (i, l) in lines.iter().enumerate() {
            self.now.y -= 13.5;
            let (x, y) = (self.now.x, self.now.y);
            if i == 0 {
                self.put("0.6 G 0.4 w");
                self.fill(rgb);
                if dot {
                    self.circle(x + 4.5, y + 3.5, 4.5);
                } else {
                    self.put(&format!("{x:.1} {:.1} 9 9 re B", y - 1.0));
                }
                self.put("0 g 0 G");
                self.text_at(x + 15.0, y, amount, 10.0, true);
            }
            self.text_at(x + 74.0, y, l, 10.0, false);
        }
    }
    fn circle(&mut self, x: f64, y: f64, r: f64) {
        let k = 0.5523 * r;
        self.put(&format!(
            "{:.2} {y:.2} m {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c \
             {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c B",
            x + r,
            x + r,
            y + k,
            x + k,
            y + r,
            y + r,
            x - k,
            y + r,
            x - r,
            y + k,
            x - r,
            x - r,
            y - k,
            x - k,
            y - r,
            y - r,
            x + k,
            y - r,
            x + r,
            y - k,
            x + r
        ));
    }
}

/// Everything on the sheet.
pub struct Sheet<'a> {
    pub design: &'a Design,
    pub model: &'a Model,
    pub report: &'a Report,
    pub inches: bool,
    /// The picture as a JPEG, and its size in pixels.
    pub jpeg: &'a [u8],
    pub pixels: (u32, u32),
    pub version: &'a str,
}

/// Makes the PDF: US Letter for inches, A4 for centimeters.
pub fn design_sheet(s: &Sheet) -> Vec<u8> {
    let (d, r) = (s.design, s.report);
    let page = if s.inches { (612.0, 792.0) } else { (595.0, 842.0) };
    let top = page.1 - MARGIN;
    let mut w = Writer {
        size: page,
        pages: vec![String::new()],
        free: vec![],
        now: Column {
            page: 0,
            x: MARGIN,
            y: top,
            w: page.0 - 2.0 * MARGIN,
        },
    };
    let mut pt = 20.0;
    while width(&d.name, pt, true) > w.now.w && pt > 9.0 {
        pt -= 1.0;
    }
    w.text_at(MARGIN, top - 16.0, &d.name, pt, true);
    let sub = format!(
        "{}.  {} mm cord, {}.",
        r.finished(s.inches).replacen("a band", "A band", 1),
        d.cord_mm,
        d.look.label().to_lowercase()
    );
    w.put("0.35 g");
    w.text_at(MARGIN, top - 32.0, &sub, 10.0, false);
    w.put(&format!(
        "0 g 0.75 G 0.6 w {MARGIN} {:.1} m {:.1} {:.1} l S 0 G",
        top - 40.0,
        page.0 - MARGIN,
        top - 40.0
    ));

    // The picture down the left side, as big as fits; the words beside it.
    let (iw, ih) = (s.pixels.0.max(1) as f64, s.pixels.1.max(1) as f64);
    let (most_w, most_h) = ((page.0 - 2.0 * MARGIN) * 0.42, top - 52.0 - MARGIN - 14.0);
    let k = (most_w / iw).min(most_h / ih);
    let (pw, ph) = (iw * k, ih * k);
    let head = top - 52.0;
    w.put(&format!("q {pw:.2} 0 0 {ph:.2} {MARGIN} {:.2} cm /Im1 Do Q", head - ph));
    let left = MARGIN + pw.max(120.0) + GAP;
    w.now = Column {
        page: 0,
        x: left,
        y: head + 10.0,
        w: page.0 - MARGIN - left,
    };
    // Room under a short picture is used too.
    if head - ph > MARGIN + 160.0 {
        w.free.push(Column {
            page: 0,
            x: MARGIN,
            y: head - ph - 6.0,
            w: left - GAP - MARGIN,
        });
    }

    w.heading("Cut");
    for c in &r.cuts {
        w.item(c.rgb, &c.size(s.inches), &c.what, false);
    }
    w.now.y -= 3.0;
    w.para(
        "",
        &format!(
            "Total: {}, with {}% spare and {} loose at each end.",
            total_text(r.total_mm, s.inches),
            d.extra_pct,
            size(d.ends_mm, s.inches)
        ),
        10.0,
    );
    if !r.bead_counts.is_empty() {
        w.heading("Beads and buttons");
        for (n, rgb, what) in &r.bead_counts {
            w.item(*rgb, &n.to_string(), what, true);
        }
        w.now.y -= 3.0;
        for b in &r.beads {
            w.para("", b, 9.0);
        }
    }
    w.heading("Steps");
    for (i, t) in r.steps.iter().enumerate() {
        w.para(&format!("{}.", i + 1), t, 10.0);
    }
    if !r.notes.is_empty() {
        w.heading("Notes");
        r.notes.iter().for_each(|n| w.para("", n, 9.0));
    }

    let mut charts = s.model.charts.iter();
    let mut drawn = false;
    for line in &r.charts {
        if let Some(i) = line.strip_prefix("Weaving chart for section ") {
            drawn = true;
            if let Some(s) = i.parse::<usize>().ok().and_then(|i| d.sections.get(i - 1)) {
                weaving_chart(&mut w, line, s);
            }
        } else if line.starts_with("How many cords") {
            // The drawn chart shows that.
        } else if line.starts_with("Knot chart") {
            w.heading(line);
            drawn = false;
        } else if !line.starts_with("Row ") {
            w.para("", line, 10.0);
        } else if !drawn {
            drawn = true;
            if let Some((i, chart)) = charts.next() {
                knot_chart(&mut w, d, *i, chart);
            }
        }
    }

    let n = w.pages.len();
    for (i, p) in w.pages.iter_mut().enumerate() {
        let foot = if n > 1 {
            format!("Bunch-a-Knots {}    Page {} of {n}", s.version, i + 1)
        } else {
            format!("Bunch-a-Knots {}", s.version)
        };
        let _ = writeln!(
            p,
            "BT /F1 8 Tf 0.5 g {MARGIN} {:.1} Td ({}) Tj ET 0 g",
            MARGIN - 16.0,
            pdf_text(&foot)
        );
    }
    assemble(&w.pages, page, s.jpeg, s.pixels)
}

/// A woven picture: a box for each cord of each row, in its color. The row's
/// number is beside every fifth.
fn weaving_chart(w: &mut Writer, title: &str, s: &crate::Section) {
    let across = s.grid.first().map_or(1, Vec::len) as f64;
    let cell = |w: &Writer| {
        let cell = ((w.now.w - 20.0) / across).min(14.0);
        (cell, (cell * 0.5).max(4.0))
    };
    // All in one column if it can be, or else from the top of one.
    while w.now.y - 32.0 - cell(w).1 * (s.grid.len() as f64) < MARGIN + 14.0 && w.now.y < w.size.1 - MARGIN {
        w.room(f64::MAX);
    }
    w.heading(title);
    w.now.y -= 4.0;
    for (r, row) in s.grid.iter().enumerate() {
        w.room(cell(w).1 + 1.0);
        let (cell, tall) = cell(w);
        w.now.y -= tall;
        let (x0, y) = (w.now.x + 18.0, w.now.y);
        if (r + 1) % 5 == 0 || r == 0 {
            w.put("0.4 g");
            w.text_at(w.now.x, y, &(r + 1).to_string(), 7.0, false);
        }
        w.put("0.6 G 0.3 w");
        for (k, &c) in row.iter().enumerate() {
            w.fill(s.paint[c as usize]);
            w.put(&format!("{:.1} {y:.1} {cell:.2} {tall:.2} re b", x0 + cell * k as f64));
        }
        w.put("0 g 0 G");
    }
    w.now.y -= 6.0;
}

/// The chart: a square on its corner for each knot, in its color, with the
/// kind of knot on it and the row's number beside it.
fn knot_chart(w: &mut Writer, d: &Design, section: usize, chart: &crate::Chart) {
    let Some(s) = d
        .sections
        .get(section)
        .filter(|s| !s.grid.is_empty() && !s.paint.is_empty())
    else {
        return;
    };
    let across = d.cords.len() as f64 / 2.0;
    let cell = ((w.now.w - 26.0) / (across + 0.1)).min(26.0);
    let step = cell * 0.62;
    w.now.y -= cell * 0.5;
    for (r, row) in chart.rows.iter().take(chart.period).enumerate() {
        w.room(cell);
        w.now.y -= step;
        let (x0, y) = (w.now.x + 24.0, w.now.y);
        w.put("0.4 g");
        w.text_at(w.now.x, y - 2.5, &(r + 1).to_string(), 7.5, false);
        for (k, knot) in row.iter().enumerate() {
            let c = s.grid[r % s.grid.len()]
                .get(k)
                .map_or([255; 3], |&c| s.paint[(c as usize).min(s.paint.len() - 1)]);
            let (x, q) = (x0 + cell * (k as f64 + 0.5 + 0.5 * (r % 2) as f64), cell * 0.47);
            w.put("0.5 G 0.4 w");
            w.fill(c);
            w.put(&format!(
                "{x:.1} {:.1} m {:.1} {y:.1} l {x:.1} {:.1} l {:.1} {y:.1} l b",
                y + q,
                x + q,
                y - q,
                x - q
            ));
            let light = c[0] as f64 * 0.3 + c[1] as f64 * 0.59 + c[2] as f64 * 0.11 > 140.0;
            w.put(if light { "0 g" } else { "1 g" });
            let (t, pt) = (knot.short(), if knot.swaps() { cell * 0.4 } else { cell * 0.32 });
            let pt = (pt * 10.0).round() / 10.0;
            w.text_at(x - width(t, pt, true) / 2.0, y - pt * 0.36, t, pt, true);
            if chart.wrong.contains(&(r, k)) {
                w.put(&format!(
                    "0.8 0 0 RG 1.4 w {:.1} {:.1} m {:.1} {:.1} l S 0 G",
                    x - q * 0.6,
                    y - q * 0.6,
                    x + q * 0.6,
                    y + q * 0.6
                ));
            }
        }
        w.put("0 g 0 G");
    }
    w.now.y -= cell * 0.6;
    if chart.rows.iter().flatten().all(|k| *k == Knot::F) {
        w.para("", "Every knot is the same, so the stripes always slant one way.", 9.0);
    }
}

/// Puts the pages, fonts and picture together with the table of contents that
/// PDF readers use.
fn assemble(pages: &[String], (w, h): (f64, f64), jpeg: &[u8], (iw, ih): (u32, u32)) -> Vec<u8> {
    let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut at = Vec::new();
    let mut add = |pdf: &mut Vec<u8>, head: &str, data: Option<&[u8]>| {
        at.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{head}", at.len()).as_bytes());
        if let Some(d) = data {
            pdf.extend_from_slice(b"\nstream\n");
            pdf.extend_from_slice(d);
            pdf.extend_from_slice(b"\nendstream");
        }
        pdf.extend_from_slice(b"\nendobj\n");
    };
    // 1 catalog, 2 pages, 3-4 fonts, 5 picture, then a page and its words in turn.
    let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 6 + 2 * i)).collect();
    add(&mut pdf, "<< /Type /Catalog /Pages 2 0 R >>", None);
    add(
        &mut pdf,
        &format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), pages.len()),
        None,
    );
    for f in ["Helvetica", "Helvetica-Bold"] {
        add(
            &mut pdf,
            &format!("<< /Type /Font /Subtype /Type1 /BaseFont /{f} /Encoding /WinAnsiEncoding >>"),
            None,
        );
    }
    add(&mut pdf, &format!("<< /Type /XObject /Subtype /Image /Width {iw} /Height {ih} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>", jpeg.len()), Some(jpeg));
    for (i, p) in pages.iter().enumerate() {
        add(&mut pdf, &format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Contents {} 0 R /Resources << /Font << /F1 3 0 R /F2 4 0 R >> /XObject << /Im1 5 0 R >> >> >>", 7 + 2 * i), None);
        add(&mut pdf, &format!("<< /Length {} >>", p.len()), Some(p.as_bytes()));
    }
    let table = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", at.len() + 1).as_bytes());
    for o in &at {
        pdf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n",
            at.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_fits_and_is_safe() {
        assert_eq!(pdf_text("Lark’s (café) × …"), "Lark's \\(caf\\351\\) \\327 ...");
        for l in wrap(
            "Tie the friendship pattern seven times, following the knot chart.",
            10.0,
            false,
            120.0,
        ) {
            assert!(width(&l, 10.0, false) <= 120.0, "{l}");
        }
    }

    #[test]
    fn every_sample_makes_a_sheet() {
        for d in Design::samples() {
            let m = d.build();
            for inches in [true, false] {
                let r = d.report(&m, inches);
                let pdf = design_sheet(&Sheet {
                    design: &d,
                    model: &m,
                    report: &r,
                    inches,
                    jpeg: &[0xFF, 0xD8, 0xFF, 0xD9],
                    pixels: (400, 2000),
                    version: "test",
                });
                let text = String::from_utf8_lossy(&pdf);
                assert!(text.starts_with("%PDF-1.4") && text.ends_with("%%EOF\n"));
                assert!(text.matches("/Type /Page ").count() <= 4, "{}", d.name);
            }
        }
    }
}
