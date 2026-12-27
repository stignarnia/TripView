//! A line of text one can type in.
use gpui::{prelude::*, *};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub enum Said { Changed, Enter, Escape, /** It was touched. */ Here }
const ROW: Pixels = px(22.);

pub struct Field {
    pub focus: FocusHandle, text: String, hint: SharedString, secret: bool,
    /// Where the cursor is, and where the selection began.
    at: usize, from: usize,
    /// What an input method is still composing.
    marked: Option<Range<usize>>,
    /// Several lines: where each begins, what is in it, and how many rows they take in all.
    tall: bool, lines: Vec<(usize, WrappedLine)>, rows: usize, /** How many it shows by now, and since when. */ grown: (f32, Option<std::time::Instant>),
    line: Option<ShapedLine>, bounds: Bounds<Pixels>, scroll: Pixels, dragging: bool, pub ink: Hsla,
}
impl EventEmitter<Said> for Field {}

impl Field {
    pub fn new(text: &str, hint: &str, secret: bool, cx: &mut Context<Self>) -> Self {
        Self { focus: cx.focus_handle(), text: text.into(), hint: hint.to_string().into(), secret, at: text.len(), from: 0, marked: None, tall: false, lines: vec![], rows: 1, grown: (0., None), line: None, bounds: Bounds::default(), scroll: px(0.), dragging: false, ink: black() }
    }
    /// A box of several lines, as high as what is in it.
    pub fn tall(text: &str, cx: &mut Context<Self>) -> Self { Self { tall: true, rows: 3, ..Self::new(text, "", false, cx) } }
    pub fn text(&self) -> &str { &self.text }
    /// Where a letter stands in a box, from its corner.
    fn spot(&self, i: usize) -> Point<Pixels> {
        let mut y = px(0.);
        for (from, l) in &self.lines {
            if i <= from + l.len() { return l.position_for_index(i - from, ROW).unwrap_or_default() + point(px(0.), y) }
            y += l.size(ROW).height;
        }
        point(px(0.), y)
    }
    /// The letter that is nearest to a spot in a box.
    fn at_spot(&self, p: Point<Pixels>) -> usize {
        let (mut y, p) = (px(0.), point(p.x.max(px(0.)), p.y.max(px(0.))));
        for (from, l) in &self.lines {
            let high = l.size(ROW).height;
            if p.y < y + high { let i = from + l.closest_index_for_position(point(p.x, p.y - y), ROW).unwrap_or_else(|i| i); return if self.text.is_char_boundary(i) { i } else { self.before(i) } }
            y += high;
        }
        self.text.len()
    }
    /// Where it was drawn last.
    pub fn bounds(&self) -> Bounds<Pixels> { self.bounds }
    pub fn set(&mut self, text: &str, cx: &mut Context<Self>) { self.text = text.into(); (self.at, self.from, self.marked) = (text.len(), text.len(), None); cx.emit(Said::Changed); cx.notify() }
    pub fn hint(&mut self, hint: &str) { self.hint = hint.to_string().into() }

    fn selected(&self) -> Range<usize> { self.at.min(self.from)..self.at.max(self.from) }
    fn before(&self, i: usize) -> usize { self.text.grapheme_indices(true).rev().map(|g| g.0).find(|g| *g < i).unwrap_or(0) }
    fn after(&self, i: usize) -> usize { self.text.grapheme_indices(true).map(|g| g.0).find(|g| *g > i).unwrap_or(self.text.len()) }
    fn word(&self, i: usize, back: bool) -> usize {
        let starts = self.text.split_word_bound_indices().filter(|w| !w.1.trim().is_empty());
        if back { starts.map(|w| w.0).take_while(|w| *w < i).last().unwrap_or(0) } else { starts.map(|w| w.0 + w.1.len()).find(|w| *w > i).unwrap_or(self.text.len()) }
    }
    /// A password shows as dots, three bytes for each character typed.
    fn shown(&self) -> String { if self.secret { "•".repeat(self.text.chars().count()) } else { self.text.clone() } }
    fn to_shown(&self, i: usize) -> usize { if self.secret { self.text[..i].chars().count() * 3 } else { i } }
    fn of_shown(&self, i: usize) -> usize { if self.secret { self.text.char_indices().nth(i / 3).map_or(self.text.len(), |c| c.0) } else { i } }
    fn to_16(&self, i: usize) -> usize { self.text[..i].encode_utf16().count() }
    fn of_16(&self, n: usize) -> usize { let mut k = 0; for (i, c) in self.text.char_indices() { if k >= n { return i } k += c.len_utf16() } self.text.len() }
    fn range_of_16(&self, r: &Range<usize>) -> Range<usize> { self.of_16(r.start)..self.of_16(r.end) }

    fn put(&mut self, range: Range<usize>, new: &str, cx: &mut Context<Self>) {
        let new = if self.tall { new.replace("\r\n", "\n").replace(['\r', '\t'], " ") } else { new.replace(['\n', '\r', '\t'], " ") };
        self.text.replace_range(range.clone(), &new);
        self.at = range.start + new.len(); self.from = self.at; self.marked = None;
        cx.emit(Said::Changed); cx.notify();
    }
    fn go(&mut self, to: usize, select: bool, cx: &mut Context<Self>) { self.at = to; if !select { self.from = to } cx.notify() }

    fn key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let (k, m) = (&e.keystroke, e.keystroke.modifiers);
        let (command, picked) = (m.secondary(cx), self.selected());
        match k.key.as_str() {
            "backspace" | "delete" => {
                let back = k.key == "backspace";
                let r = if !picked.is_empty() { picked } else if back { (if command { self.word(self.at, true) } else { self.before(self.at) })..self.at } else { self.at..(if command { self.word(self.at, false) } else { self.after(self.at) }) };
                if !r.is_empty() { self.put(r, "", cx) }
            }
            "left" => { let to = if !picked.is_empty() && !m.shift { picked.start } else if command { self.word(self.at, true) } else { self.before(self.at) }; self.go(to, m.shift, cx) }
            "right" => { let to = if !picked.is_empty() && !m.shift { picked.end } else if command { self.word(self.at, false) } else { self.after(self.at) }; self.go(to, m.shift, cx) }
            "up" | "down" if self.tall => { let p = self.spot(self.at) + point(px(0.), if k.key == "up" { -ROW / 2. } else { ROW * 1.5 }); let to = if p.y < px(0.) { 0 } else { self.at_spot(p) }; self.go(to, m.shift, cx) }
            "home" if self.tall => { let y = self.spot(self.at).y; let to = self.at_spot(point(px(0.), y)); self.go(to, m.shift, cx) }
            "end" if self.tall => { let y = self.spot(self.at).y; let to = self.at_spot(point(px(9999.), y)); self.go(to, m.shift, cx) }
            "enter" if self.tall && !command => self.put(picked, "\n", cx),
            "home" | "up" => self.go(0, m.shift, cx),
            "end" | "down" => self.go(self.text.len(), m.shift, cx),
            "a" if command => { self.from = 0; self.at = self.text.len(); cx.notify() }
            // A password does not leave its field.
            "c" | "x" if command => if !picked.is_empty() && !self.secret { cx.write_to_clipboard(ClipboardItem::new_string(self.text[picked.clone()].into())); if k.key == "x" { self.put(picked, "", cx) } },
            "v" if command => if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) { self.put(picked, t.trim_end_matches(['\n', '\r']), cx) },
            "enter" => cx.emit(Said::Enter),
            "escape" => cx.emit(Said::Escape),
            _ => return, // letters come by way of the input method
        }
        cx.stop_propagation();
    }
    fn under(&self, p: Point<Pixels>) -> usize { if self.text.is_empty() { return 0 } if self.tall { return self.at_spot(p - self.bounds.origin) } self.line.as_ref().map_or(0, |l| self.of_shown(l.closest_index_for_x(p.x - self.bounds.left() + self.scroll))) }
}

impl EntityInputHandler for Field {
    fn text_for_range(&mut self, r: Range<usize>, actual: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> { let r = self.range_of_16(&r); *actual = Some(self.to_16(r.start)..self.to_16(r.end)); Some(if self.secret { String::new() } else { self.text[r].into() }) }
    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> { let r = self.selected(); Some(UTF16Selection { range: self.to_16(r.start)..self.to_16(r.end), reversed: self.at < self.from }) }
    fn set_selected_text_range(&mut self, r: Range<usize>, _: &mut Window, cx: &mut Context<Self>) { let r = self.range_of_16(&r); (self.from, self.at) = (r.start, r.end); cx.notify() }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> { Some(self.to_16(self.text.len())) }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> { self.marked.as_ref().map(|r| self.to_16(r.start)..self.to_16(r.end)) }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) { self.marked = None; cx.notify() }
    fn replace_text_in_range(&mut self, r: Option<Range<usize>>, new: &str, _: &mut Window, cx: &mut Context<Self>) { let r = r.map(|r| self.range_of_16(&r)).or(self.marked.clone()).unwrap_or(self.selected()); self.put(r, new, cx) }
    fn replace_and_mark_text_in_range(&mut self, r: Option<Range<usize>>, new: &str, picked: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        let r = r.map(|r| self.range_of_16(&r)).or(self.marked.clone()).unwrap_or(self.selected());
        let start = r.start;
        self.put(r, new, cx);
        let end = self.at;
        self.marked = (end > start).then_some(start..end);
        if let Some(p) = picked { let base = self.to_16(start); (self.from, self.at) = (self.of_16(base + p.start).min(end), self.of_16(base + p.end).min(end)) }
    }
    fn bounds_for_range(&mut self, r: Range<usize>, b: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        if self.tall { let p = b.origin + self.spot(self.of_16(r.start)); return Some(Bounds::new(p, size(px(2.), ROW))) }
        let (r, l) = (self.range_of_16(&r), self.line.as_ref()?);
        let x = |i| b.left() + l.x_for_index(self.to_shown(i)) - self.scroll;
        Some(Bounds::from_corners(point(x(r.start), b.top()), point(x(r.end), b.bottom())))
    }
    fn selection_bounds_for_range(&mut self, r: Range<usize>, b: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) -> Vec<Bounds<Pixels>> { self.bounds_for_range(r, b, w, cx).into_iter().collect() }
    fn character_index_for_point(&mut self, p: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> { Some(self.to_16(self.under(p))) }
}

impl Render for Field {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        // It grows line by line softly. As the page opens it has its height at once.
        let to = self.rows.max(3) as f32;
        let now = std::time::Instant::now();
        let passed = self.grown.1.map_or(0., |t| now.duration_since(t).as_secs_f32().min(0.05));
        if self.lines.is_empty() || (to - self.grown.0).abs() < 0.02 { self.grown = (to, None) } else { self.grown = (self.grown.0 + (to - self.grown.0) * (1. - (-16. * passed).exp()), Some(now)); window.request_animation_frame() }
        div().w_full().h(ROW * if self.tall { self.grown.0 } else { 1. }).line_height(ROW).cursor(CursorStyle::IBeam).track_focus(&self.focus).on_key_down(cx.listener(Self::key))
            .on_mouse_down(MouseButton::Left, cx.listener(|f, e: &MouseDownEvent, w, cx| {
                cx.emit(Said::Here); w.focus(&f.focus, cx); w.request_virtual_keyboard();
                let at = f.under(e.position);
                match e.click_count { 2 => { f.from = f.word(at + 1, true); f.at = f.word(at, false); cx.notify() } n if n > 2 => { f.from = 0; f.at = f.text.len(); cx.notify() } _ => { f.dragging = true; f.go(at, e.modifiers.shift, cx) } }
                cx.stop_propagation();
            }))
            .on_mouse_move(cx.listener(|f, e: &MouseMoveEvent, _, cx| if f.dragging { let at = f.under(e.position); f.go(at, true, cx) }))
            .on_mouse_up(MouseButton::Left, cx.listener(|f, _, _, _| f.dragging = false)).on_mouse_up_out(MouseButton::Left, cx.listener(|f, _, _, _| f.dragging = false))
            .child(canvas(|_, _, _| (), move |b, _, window, cx| {
                if me.read(cx).tall { return paint_tall(&me, b, window, cx) }
                let f = me.read(cx);
                let focused = f.focus.is_focused(window);
                let (empty, shown, ink) = (f.text.is_empty(), f.shown(), f.ink);
                let style = window.text_style();
                let run = |len, line: bool| TextRun { len, font: style.font(), color: if empty { ink.opacity(0.4) } else { ink }, background_color: None, underline: line.then_some(UnderlineStyle { color: Some(ink), thickness: px(1.), wavy: false }), strikethrough: None };
                let text: SharedString = if empty { f.hint.clone() } else { shown.into() };
                let runs = match &f.marked { Some(m) if !empty => { let (a, z) = (f.to_shown(m.start), f.to_shown(m.end)); vec![run(a, false), run(z - a, true), run(text.len() - z, false)] } _ => vec![run(text.len(), false)] };
                let runs: Vec<_> = runs.into_iter().filter(|r| r.len > 0).collect();
                let line = window.text_system().shape_line(text, style.font_size.to_pixels(window.rem_size()), &runs, None);
                let (picked, cursor) = (f.selected(), if empty { px(0.) } else { line.x_for_index(f.to_shown(f.at)) });
                let picked = (!picked.is_empty()).then(|| (line.x_for_index(f.to_shown(picked.start)), line.x_for_index(f.to_shown(picked.end))));
                // The cursor stays in sight.
                let scroll = f.scroll.min(cursor).max(cursor - b.size.width + px(3.)).max(px(0.));
                let focus = f.focus.clone();
                window.handle_input(&focus, ElementInputHandler::new(b, me.clone()), cx);
                window.with_content_mask(Some(ContentMask { bounds: b }), |window| {
                    if let Some((a, z)) = picked.filter(|_| focused) { window.paint_quad(fill(Bounds::from_corners(point(b.left() + a - scroll, b.top()), point(b.left() + z - scroll, b.bottom())), rgba(0x2563eb50))) }
                    let _ = line.paint(b.origin - point(scroll, px(0.)), window.line_height(), TextAlign::Left, None, window, cx);
                    if focused { window.paint_quad(fill(Bounds::new(b.origin + point(cursor - scroll, px(2.)), size(px(2.), b.size.height - px(4.))), rgba(0xff8a00ff))) }
                });
                me.update(cx, |f, _| (f.line, f.bounds, f.scroll) = (Some(line), b, scroll));
            }).size_full())
    }
}

/// A box: its lines are broken where it ends, and it grows with them.
fn paint_tall(me: &Entity<Field>, b: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let f = me.read(cx);
    let (focused, focus, ink, text) = (f.focus.is_focused(window), f.focus.clone(), f.ink, f.text.clone());
    let style = window.text_style();
    let run = |len, line: bool| TextRun { len, font: style.font(), color: ink, background_color: None, underline: line.then_some(UnderlineStyle { color: Some(ink), thickness: px(1.), wavy: false }), strikethrough: None };
    let runs: Vec<_> = match &f.marked { Some(m) => vec![run(m.start, false), run(m.end - m.start, true), run(text.len() - m.end, false)], None => vec![run(text.len(), false)] }.into_iter().filter(|r| r.len > 0).collect();
    let shaped = window.text_system().shape_text(text.into(), style.font_size.to_pixels(window.rem_size()), &runs, Some(b.size.width), None).unwrap_or_default();
    let (mut from, mut rows) = (0, 0);
    let lines: Vec<_> = shaped.into_iter().map(|l| { let at = from; from += l.len() + 1; rows += l.wrap_boundaries().len() + 1; (at, l) }).collect();
    let (picked, at) = me.update(cx, |f, cx| {
        (f.lines, f.bounds) = (lines, b);
        // As high as it has to be from the next picture on.
        if f.rows != rows.max(1) { f.rows = rows.max(1); cx.notify() }
        (f.selected(), f.spot(f.at))
    });
    window.handle_input(&focus, ElementInputHandler::new(b, me.clone()), cx);
    window.with_content_mask(Some(ContentMask { bounds: b }), |window| {
        let f = me.read(cx);
        if focused && !picked.is_empty() {
            let (a, z) = (f.spot(picked.start), f.spot(picked.end));
            let mut y = a.y;
            while y <= z.y { let (l, r) = (if y == a.y { a.x } else { px(0.) }, if y == z.y { z.x } else { b.size.width }); window.paint_quad(fill(Bounds::from_corners(b.origin + point(l, y), b.origin + point(r, y + ROW)), rgba(0x2563eb50))); y += ROW }
        }
        let (lines, mut y) = (me.update(cx, |f, _| std::mem::take(&mut f.lines)), px(0.));
        for (_, l) in &lines { let _ = l.paint(b.origin + point(px(0.), y), ROW, TextAlign::Left, None, window, cx); y += l.size(ROW).height }
        me.update(cx, |f, _| f.lines = lines);
        if focused { window.paint_quad(fill(Bounds::new(b.origin + at + point(px(0.), px(2.)), size(px(2.), ROW - px(4.))), rgba(0xff8a00ff))) }
    });
}
