//! The words of a PDF. Read by the app itself, so that it is the same on every device.
use pdf_extract::{Document, MediaBox, OutputDev, OutputError, Transform, output_doc};

pub fn text(b: &[u8]) -> Option<String> {
    // The library stops short at a document it does not expect. That is no reason for the app to.
    let read = || {
        let mut d = Document::load_mem(b).ok()?;
        if d.is_encrypted() { d.decrypt("").ok()?; }
        let mut l = Letters::default();
        // The pages before a broken one are still good.
        if let Err(e) = output_doc(&d, &mut l) { log::warn!("a page of a PDF: {e}") }
        Some(l.out.replace('\0', "")).filter(|t| !t.trim().is_empty())
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).ok().flatten()
}

/// Letters come one by one, with their place on the page. Spaces and lines are often not written, only left empty.
#[derive(Default)]
struct Letters { out: String, high: f64, end: f64, y: f64 }
/// Narrower than this, in parts of the size of the letters, it is no space.
const GAP: f64 = 0.15;
impl OutputDev for Letters {
    fn begin_page(&mut self, _: u32, b: &MediaBox, _: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> { (self.high, self.end, self.y) = (b.ury - b.lly, 0., f64::MIN); Ok(()) }
    fn end_page(&mut self) -> Result<(), OutputError> { self.out.push('\n'); Ok(()) }
    fn output_character(&mut self, at: &Transform, width: f64, _: f64, size: f64, c: &str) -> Result<(), OutputError> {
        let (x, y) = (at.m31, self.high - at.m32);
        let v = ((at.m11 + at.m21) * size * (at.m12 + at.m22) * size).abs().sqrt();
        let em = if v > 0. { v } else { size };
        let down = (y - self.y).abs();
        if down > em * 1.5 || down > em * 0.5 && x < self.end { if !self.out.ends_with('\n') { self.out.push('\n') } }
        else if x > self.end + em * GAP && !self.out.ends_with([' ', '\n']) { self.out.push(' ') }
        self.out.push_str(c);
        (self.end, self.y) = (x + width * em, y);
        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn end_word(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn end_line(&mut self) -> Result<(), OutputError> { Ok(()) }
}

#[cfg(test)]
mod tests {
    /// A page as small as it can be, with a line whose spaces are only left empty.
    fn page(widths: &str) -> Vec<u8> {
        let words = "BT /F 10 Tf 50 700 Td (Train) Tj 40 0 Td (120) Tj -40 -20 Td (Oslo) Tj ET";
        let parts = ["<</Type/Catalog/Pages 2 0 R>>".into(), "<</Type/Pages/Kids[3 0 R]/Count 1/MediaBox[0 0 600 800]>>".into(), "<</Type/Page/Parent 2 0 R/Contents 4 0 R/Resources<</Font<</F 5 0 R>>>>>>".into(), format!("<</Length {}>>stream\n{words}\nendstream", words.len()), format!("<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding{widths}>>")];
        let (mut out, mut at) = ("%PDF-1.4\n".to_string(), vec![]);
        for (i, p) in parts.iter().enumerate() { at.push(out.len()); out += &format!("{} 0 obj\n{p}\nendobj\n", i + 1) }
        let x = out.len(); out += &format!("xref\n0 {}\n0000000000 65535 f \n", parts.len() + 1);
        for a in at { out += &format!("{a:010} 00000 n \n") }
        (out + &format!("trailer<</Size {}/Root 1 0 R>>\nstartxref\n{x}\n%%EOF", parts.len() + 1)).into_bytes()
    }
    #[test]
    fn spaces_and_lines_are_found_and_broken_files_do_no_harm() {
        assert_eq!(super::text(&page("")).unwrap().trim(), "Train 120\nOslo");
        for n in [0, 9, 60, 200, 300] { let _ = super::text(&page("")[..n]); }
        assert_eq!(super::text(b"%PDF-1.4 nothing"), None);
    }
}
