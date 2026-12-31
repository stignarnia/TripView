//! The bar codes of boarding passes, in pictures and in PDFs. Read on this device: no picture leaves it.
//! Only the code that every airline writes the same way (IATA resolution 792) is taken. All others, such as those that lead to a web page, are passed over.
use pdf_extract::{ColorSpace, Document, MediaBox, Object, OutputDev, OutputError, Path, PathOp, Stream, Transform, output_doc};
use resvg::tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Transform as Turn};
#[cfg(not(target_family = "wasm"))]
use rxing::Reader;
use rxing::{BarcodeFormat, BinaryBitmap, DecodeHintValue, DecodeHints, Luma8Source, MultiFormatReader, common::HybridBinarizer, multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader}};
use std::{collections::HashSet, panic::{AssertUnwindSafe, catch_unwind}};

/// A picture in shades of grey.
struct Grey { wide: u32, high: u32, all: Vec<u8> }
/// Larger ones are no tickets, and would fill the memory of a phone.
const MOST: u64 = 60_000_000;
/// So many pictures and pages of a document are looked at.
const MANY: usize = 40;

/// The text of every boarding pass in a file.
pub fn passes(b: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    // The libraries stop short at what they do not expect. That is no reason for the app to.
    let mut look = |g: Grey| for t in catch_unwind(AssertUnwindSafe(|| read(g))).unwrap_or_default() { if !out.contains(&t) { out.push(t) } };
    if b.starts_with(b"%PDF-") { for g in catch_unwind(AssertUnwindSafe(|| in_pdf(b))).unwrap_or_default() { look(g) } }
    else if let Some(g) = catch_unwind(AssertUnwindSafe(|| picture(b))).ok().flatten() { look(g) }
    out
}
fn picture(b: &[u8]) -> Option<Grey> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?;
    let (w, h) = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?.into_dimensions().ok()?;
    if w as u64 * h as u64 > MOST { return None }
    r.limits(image::Limits::default());
    // What is see-through lies on white.
    let p = r.decode().ok()?.to_luma_alpha8();
    Some(Grey { wide: p.width(), high: p.height(), all: p.pixels().map(|p| ((p.0[0] as u32 * p.0[1] as u32 + 255 * (255 - p.0[1] as u32)) / 255) as u8).collect() })
}

fn read(g: Grey) -> Vec<String> {
    if g.wide < 20 || g.high < 20 { return vec![] }
    let formats = HashSet::from([BarcodeFormat::AZTEC, BarcodeFormat::PDF_417, BarcodeFormat::QR_CODE, BarcodeFormat::DATA_MATRIX]);
    let hints = DecodeHints::default().with(DecodeHintValue::PossibleFormats(formats)).with(DecodeHintValue::TryHarder(true)).with(DecodeHintValue::AlsoInverted(true));
    let long = g.wide.max(g.high);
    let whole = image::GrayImage::from_raw(g.wide, g.high, g.all);
    let Some(whole) = whole else { return vec![] };
    // A photo is read best when it is not too large, and a small code when it is not too small.
    let mut sizes = vec![long.min(1200), long.min(2400), long.min(4000)];
    if long < 600 { sizes.push(long * 3) }
    sizes.dedup();
    for s in sizes {
        let part = |x: u32| ((x as u64 * s as u64 / long as u64) as u32).max(1);
        let small = if s == long { whole.clone() } else { image::imageops::resize(&whole, part(g.wide), part(g.high), image::imageops::FilterType::Triangle) };
        let mut found: Vec<String> = vec![];
        let mut keep = |all: Vec<String>| for t in all { if !found.contains(&t) { found.push(t) } };
        keep(decode(&small, &hints));
        // The library looks for some codes in the middle of a picture only: so each patch that may be one is looked at alone.
        for (x, y, w, h) in patches(&small) { keep(decode(&image::imageops::crop_imm(&small, x, y, w, h).to_image(), &hints)) }
        if !found.is_empty() { return found }
    }
    vec![]
}
fn decode(p: &image::GrayImage, hints: &DecodeHints) -> Vec<String> {
    // Some codes reach the edge of their picture, and need white around them.
    let edge = 24;
    let mut framed = image::GrayImage::from_pixel(p.width() + 2 * edge, p.height() + 2 * edge, image::Luma([255]));
    image::imageops::replace(&mut framed, p, edge as i64, edge as i64);
    let (w, h) = framed.dimensions();
    let Ok(source) = Luma8Source::new(framed.into_raw(), w, h) else { return vec![] };
    let mut reader = GenericMultipleBarcodeReader::new(MultiFormatReader::default());
    reader.decode_multiple_with_hints(&mut BinaryBitmap::new(HybridBinarizer::new(source)), hints).unwrap_or_default().iter().map(|r| r.getText().trim_end().to_string()).filter(|t| is_pass(t)).collect()
}
/// The secret of another device (`connect.rs`), in what a camera sees: shades of grey, line by line.
#[cfg(not(target_family = "wasm"))]
pub fn secret(wide: u32, high: u32, all: &[u8]) -> Option<String> {
    let hints = DecodeHints::default().with(DecodeHintValue::PossibleFormats(HashSet::from([BarcodeFormat::QR_CODE]))).with(DecodeHintValue::TryHarder(true));
    let source = Luma8Source::new(all.to_vec(), wide, high).ok()?;
    let found = catch_unwind(AssertUnwindSafe(|| MultiFormatReader::default().decode_with_hints(&mut BinaryBitmap::new(HybridBinarizer::new(source)), &hints).ok())).ok()??;
    Some(found.getText().to_string()).filter(|t| t.starts_with(crate::connect::MARK))
}
/// Where light and dark lie close together, with calm around it: x, y, width and height, the largest first.
fn patches(p: &image::GrayImage) -> Vec<(u32, u32, u32, u32)> {
    const CELL: u32 = 10;
    let (w, h) = (p.width().div_ceil(CELL), p.height().div_ceil(CELL));
    let mut ends = vec![(255u8, 0u8); (w * h) as usize];
    for (x, y, v) in p.enumerate_pixels() { let e = &mut ends[(y / CELL * w + x / CELL) as usize]; *e = (e.0.min(v.0[0]), e.1.max(v.0[0])) }
    let mut busy: Vec<bool> = ends.iter().map(|(a, b)| b - a > 60).collect();
    let (mut out, mut next) = (vec![], vec![]);
    for start in 0..busy.len() {
        if !std::mem::take(&mut busy[start]) { continue }
        next.push(start as u32);
        let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
        while let Some(i) = next.pop() {
            let (x, y) = (i % w, i / w);
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
            for y in y.saturating_sub(1)..(y + 2).min(h) { for x in x.saturating_sub(1)..(x + 2).min(w) { let j = y * w + x; if std::mem::take(&mut busy[j as usize]) { next.push(j) } } }
        }
        let (across, down) = (r - l + 1, b - t + 1);
        // A line of text is long and low. No code is.
        if across.min(down) < 4 || across.max(down) > across.min(down) * 8 || across * down * 10 > w * h * 9 { continue }
        let (x, y) = ((l * CELL).saturating_sub(4), (t * CELL).saturating_sub(4));
        out.push((x, y, (across * CELL + 8).min(p.width() - x), (down * CELL + 8).min(p.height() - y)));
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.2 * p.3)); out.truncate(24);
    out
}
fn is_pass(t: &str) -> bool { t.is_ascii() && t.len() >= 58 && t.starts_with('M') && t.as_bytes()[1].is_ascii_digit() }

/// The pictures of a PDF, and its pages as far as they are drawn in dark shapes.
fn in_pdf(b: &[u8]) -> Vec<Grey> {
    let Ok(mut d) = Document::load_mem(b) else { return vec![] };
    if d.is_encrypted() && d.decrypt("").is_err() { return vec![] }
    let mut out: Vec<Grey> = d.objects.values().filter_map(|o| o.as_stream().ok()).filter(|s| s.dict.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Image")).filter_map(|s| drawn(&d, s)).take(MANY).collect();
    let mut shapes = Shapes::default();
    let _ = catch_unwind(AssertUnwindSafe(|| output_doc(&d, &mut shapes)));
    shapes.turn();
    out.extend(shapes.pages);
    out
}
fn drawn(d: &Document, s: &Stream) -> Option<Grey> {
    let get = |k: &[u8]| s.dict.get(k).ok().and_then(|o| d.dereference(o).ok()).map(|o| o.1);
    let (w, h) = (u32::try_from(get(b"Width")?.as_i64().ok()?).ok()?, u32::try_from(get(b"Height")?.as_i64().ok()?).ok()?);
    if w < 20 || h < 20 || w as u64 * h as u64 > MOST { return None }
    let filters = s.filters().unwrap_or_default();
    if filters.last().is_some_and(|f| *f == b"DCTDecode") { return if filters.len() == 1 { picture(&s.content) } else { None } }
    if filters.iter().any(|f| ![&b"FlateDecode"[..], b"LZWDecode", b"ASCII85Decode"].contains(f)) { return None }
    let raw = s.get_plain_content().ok()?;
    let mask = get(b"ImageMask").is_some_and(|o| matches!(o, Object::Boolean(true)));
    let bits = if mask { 1 } else { get(b"BitsPerComponent")?.as_i64().ok()? as usize };
    if ![1, 2, 4, 8].contains(&bits) { return None }
    let (parts, table) = if mask { (1, None) } else { colours(d, get(b"ColorSpace")?)? };
    let line = (w as usize * parts * bits).div_ceil(8);
    if raw.len() < line * h as usize { return None }
    let most = (1usize << bits) - 1;
    let mut all = Vec::with_capacity(w as usize * h as usize);
    for y in 0..h as usize { for x in 0..w as usize {
        let part = |i: usize| { let at = (x * parts + i) * bits; raw[y * line + at / 8] as usize >> (8 - bits - at % 8) & most };
        all.push(match &table { Some(t) => *t.get(part(0)).unwrap_or(&255), None => { let v: Vec<u8> = (0..parts).map(|i| (part(i) * 255 / most) as u8).collect(); grey(&v) } });
    } }
    Some(Grey { wide: w, high: h, all })
}
/// How many numbers a dot has, or the grey of each number where they stand for colours in a table.
fn colours(d: &Document, o: &Object) -> Option<(usize, Option<Vec<u8>>)> {
    let named = |n: &[u8]| match n { b"DeviceGray" | b"CalGray" | b"G" => Some(1), b"DeviceRGB" | b"CalRGB" | b"RGB" => Some(3), b"DeviceCMYK" | b"CMYK" => Some(4), _ => None };
    if let Ok(n) = o.as_name() { return Some((named(n)?, None)) }
    let a = o.as_array().ok()?;
    let at = |i: usize| a.get(i).and_then(|o| d.dereference(o).ok()).map(|o| o.1);
    match at(0)?.as_name().ok()? {
        b"ICCBased" => Some((at(1)?.as_stream().ok()?.dict.get(b"N").ok()?.as_i64().ok().filter(|n| [1, 3, 4].contains(n))? as usize, None)),
        b"Indexed" | b"I" => {
            let base = at(1)?;
            // A table in a table would go on for ever.
            if base.as_array().ok().and_then(|b| b.first()?.as_name().ok()).is_some_and(|n| n == b"Indexed" || n == b"I") { return None }
            let parts = colours(d, base)?.0;
            let table = match at(3)? { Object::String(s, _) => s.clone(), Object::Stream(s) => s.get_plain_content().ok()?, _ => return None };
            Some((1, Some(table.chunks_exact(parts).map(grey).collect())))
        }
        n => Some((named(n)?, None)),
    }
}
fn grey(c: &[u8]) -> u8 { match c { [g] => *g, [r, g, b] => ((*r as u32 * 3 + *g as u32 * 6 + *b as u32) / 10) as u8, [c, m, y, k] => 255 - (*k as u32 + (*c as u32 * 3 + *m as u32 * 6 + *y as u32) / 10).min(255) as u8, _ => 255 } }

/// Many airlines draw the code as hundreds of small squares.
#[derive(Default)]
struct Shapes { page: Option<Pixmap>, high: f64, left: f64, any: usize, pages: Vec<Grey> }
/// Dots for each point of the page: a line of a code is about one point wide.
const FINE: f64 = 3.;
impl Shapes {
    fn turn(&mut self) {
        let (page, any) = (self.page.take(), std::mem::take(&mut self.any));
        if let Some(p) = page && any >= 10 && self.pages.len() < MANY { self.pages.push(Grey { wide: p.width(), high: p.height(), all: p.pixels().iter().map(|p| p.green()).collect() }) }
    }
}
impl OutputDev for Shapes {
    fn begin_page(&mut self, _: u32, b: &MediaBox, _: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> {
        self.turn();
        (self.left, self.high) = (b.llx, b.ury);
        let size = |x: f64| (x.abs() * FINE).ceil().clamp(1., 6000.) as u32;
        self.page = if self.pages.len() < MANY { Pixmap::new(size(b.urx - b.llx), size(b.ury - b.lly)) } else { None };
        if let Some(p) = &mut self.page { p.fill(Color::WHITE) }
        Ok(())
    }
    fn end_page(&mut self) -> Result<(), OutputError> { self.turn(); Ok(()) }
    fn fill(&mut self, at: &Transform, space: &ColorSpace, colour: &[f64], path: &Path) -> Result<(), OutputError> {
        let Some(page) = &mut self.page else { return Ok(()) };
        let v: Vec<u8> = colour.iter().map(|c| (c.clamp(0., 1.) * 255.) as u8).collect();
        // One ink of its own: 1 is all of it.
        let shade = match space { ColorSpace::Separation(_) | ColorSpace::DeviceN => 255 - v.iter().copied().max().unwrap_or(255), ColorSpace::Pattern => return Ok(()), _ => if v.is_empty() { 0 } else { grey(&v) } };
        let mut b = PathBuilder::new();
        for o in &path.ops { match *o {
            PathOp::MoveTo(x, y) => b.move_to(x as f32, y as f32), PathOp::LineTo(x, y) => b.line_to(x as f32, y as f32),
            PathOp::CurveTo(a, c, d, e, x, y) => b.cubic_to(a as f32, c as f32, d as f32, e as f32, x as f32, y as f32),
            PathOp::Rect(x, y, w, h) => if let Some(r) = Rect::from_ltrb(x.min(x + w) as f32, y.min(y + h) as f32, x.max(x + w) as f32, y.max(y + h) as f32) { b.push_rect(r) },
            PathOp::Close => b.close(),
        } }
        let Some(p) = b.finish() else { return Ok(()) };
        let mut paint = Paint::default(); paint.set_color_rgba8(shade, shade, shade, 255);
        let f = FINE;
        let turn = Turn::from_row((at.m11 * f) as f32, (-at.m12 * f) as f32, (at.m21 * f) as f32, (-at.m22 * f) as f32, ((at.m31 - self.left) * f) as f32, ((self.high - at.m32) * f) as f32);
        page.fill_path(&p, &paint, FillRule::Winding, turn, None);
        self.any += path.ops.len();
        Ok(())
    }
    fn output_character(&mut self, _: &Transform, _: f64, _: f64, _: f64, _: &str) -> Result<(), OutputError> { Ok(()) }
    fn begin_word(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn end_word(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn end_line(&mut self) -> Result<(), OutputError> { Ok(()) }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rxing::{MultiFormatWriter, Writer};
    /// Invented: nobody of this name, and no such booking.
    pub const PASS: &str = "M1REED/ANN            EZZZZZZ LINLISXX 0012 060Y001A0001 100";
    pub fn code(f: BarcodeFormat, dot: u32) -> image::GrayImage {
        let m = MultiFormatWriter.encode(PASS, &f, 1, 1).unwrap();
        let (w, h) = (m.getWidth(), m.getHeight());
        image::GrayImage::from_fn(w * dot + 80, h * dot + 80, |x, y| image::Luma([if x >= 40 && y >= 40 && (x - 40) / dot < w && (y - 40) / dot < h && m.get((x - 40) / dot, (y - 40) / dot) { 0 } else { 255 }]))
    }
    pub fn png(p: &image::GrayImage) -> Vec<u8> { let mut o = std::io::Cursor::new(vec![]); p.write_to(&mut o, image::ImageFormat::Png).unwrap(); o.into_inner() }
    fn pdf(objects: Vec<Vec<u8>>) -> Vec<u8> {
        let (mut out, mut at) = (b"%PDF-1.4\n".to_vec(), vec![]);
        for (i, p) in objects.iter().enumerate() { at.push(out.len()); out.extend(format!("{} 0 obj\n", i + 1).bytes()); out.extend(p); out.extend(b"\nendobj\n") }
        let x = out.len(); out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
        for a in at { out.extend(format!("{a:010} 00000 n \n").bytes()) }
        out.extend(format!("trailer<</Size {}/Root 1 0 R>>\nstartxref\n{x}\n%%EOF", objects.len() + 1).bytes()); out
    }
    fn stream(head: &str, b: &[u8]) -> Vec<u8> { [format!("<<{head}/Length {}>>\nstream\n", b.len()).as_bytes(), b, b"\nendstream"].concat() }
    fn page(content: &[u8], more: Vec<Vec<u8>>) -> Vec<u8> {
        let mut all = vec![b"<</Type/Catalog/Pages 2 0 R>>".to_vec(), b"<</Type/Pages/Kids[3 0 R]/Count 1/MediaBox[0 0 600 800]>>".to_vec(), b"<</Type/Page/Parent 2 0 R/Contents 4 0 R/Resources<<>>>>".to_vec(), stream("", content)];
        all.extend(more); pdf(all)
    }
    #[test]
    fn codes_are_read_in_pictures() {
        for f in [BarcodeFormat::AZTEC, BarcodeFormat::PDF_417, BarcodeFormat::QR_CODE, BarcodeFormat::DATA_MATRIX] { for dot in [3, 7] { assert_eq!(passes(&png(&code(f, dot))), [PASS], "{f:?} {dot}") } }
        // Lying on its side, small in a large photo that is not evenly lit.
        let small = image::imageops::rotate90(&code(BarcodeFormat::AZTEC, 6));
        let mut photo = image::GrayImage::from_fn(3000, 2000, |x, y| image::Luma([(130 + x / 40 + y / 80) as u8]));
        image::imageops::replace(&mut photo, &small, 1500, 700);
        assert_eq!(passes(&png(&photo)), [PASS]);
    }
    #[test]
    fn codes_are_read_in_pdfs() {
        let p = code(BarcodeFormat::AZTEC, 4); let (w, h) = p.dimensions();
        assert_eq!(passes(&page(b"", vec![stream(&format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace/DeviceGray/BitsPerComponent 8"), p.as_raw())])), [PASS]);
        // One bit for each dot, with a table of two colours.
        let bits: Vec<u8> = (0..h).flat_map(|y| { let p = &p; (0..w.div_ceil(8)).map(move |x| (0..8).fold(0u8, |b, i| b << 1 | u8::from(x * 8 + i < w && p.get_pixel(x * 8 + i, y).0[0] == 0))) }).collect();
        assert_eq!(passes(&page(b"", vec![stream(&format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace[/Indexed/DeviceRGB 1<FFFFFF000000>]/BitsPerComponent 1"), &bits)])), [PASS]);
        // Drawn as squares.
        for f in [BarcodeFormat::AZTEC, BarcodeFormat::PDF_417] {
            let one = code(f, 1); let mut c = String::from("0 g\n");
            for (x, y, v) in one.enumerate_pixels() { if v.0[0] == 0 { c += &format!("{} {} 1.4 1.4 re\n", 60. + x as f32 * 1.4, 700. - y as f32 * 1.4) } }
            assert_eq!(passes(&page((c + "f").as_bytes(), vec![])), [PASS], "{f:?}");
        }
    }
    /// `TRIP_PASS=file.png cargo test --lib a_pass_to_try -- --ignored`: an invented one, to try the app with.
    #[test] #[ignore]
    fn a_pass_to_try() { std::fs::write(std::env::var_os("TRIP_PASS").unwrap(), png(&code(BarcodeFormat::AZTEC, 6))).unwrap() }
    #[test]
    fn what_is_no_pass_is_nothing() {
        let m = MultiFormatWriter.encode("https://example.com/a-page-of-the-shop-with-a-very-long-address-indeed", &BarcodeFormat::QR_CODE, 200, 200).unwrap();
        let p = image::GrayImage::from_fn(m.getWidth(), m.getHeight(), |x, y| image::Luma([if m.get(x, y) { 0 } else { 255 }]));
        assert!(passes(&png(&p)).is_empty());
        let good = png(&code(BarcodeFormat::AZTEC, 3));
        for n in [0, 5, 40, good.len() / 2] { let _ = passes(&good[..n]); }
        let doc = page(b"0 g 1 1 5 5 re f", vec![stream("/Subtype/Image/Width 99999/Height 99999/ColorSpace/DeviceGray/BitsPerComponent 8", b"x"), stream("/Subtype/Image/Width 50/Height 50/ColorSpace[/Indexed 5 0 R 1 5 0 R]/BitsPerComponent 3", b"x")]);
        for n in (0..doc.len()).step_by(37) { let _ = passes(&doc[..n]); }
        assert!(passes(&doc).is_empty());
    }
}
