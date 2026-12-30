//! What the last days of a flight say, on its page: its usual gate, and how late it was. Asked only by the button, which says how often that can still be done this month.
use super::*;
use crate::days;

impl App_ {
    /// The part of the page. It is there for every flight that is still to come, asked for or not.
    pub(super) fn last_days(&mut self, item: &str, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now();
        let Some(d) = self.data.as_ref().ok() else { return };
        let Some(r) = d.get(item).filter(|r| d.has_last_days(r, now)) else { return };
        let month = jiff::ZonedDateTime::now().strftime("%Y-%m").to_string();
        let (known, left) = (d.last_days(r), d.times_left(days::UNITS, &month, now));
        let small = |t: String| div().text_xs().text_color(look.soft).child(t);
        let n = out.len(); out.push(self.heading(n, tr("The last days of this flight"), look));
        let mut all = card(look).flex().flex_col().gap_3();
        // Within a day nothing new is to be had.
        let again = known.as_ref().is_none_or(|(asked, _)| now.duration_since(*asked).as_hours() >= 24 && crate::data::leaves(r).is_some_and(|t| t > now));
        let why = left.as_ref().filter(|l| l.0 == 0).map(|l| d.why_not(l.1.shop(), &month, now));
        let renewed = live::SHOPS.iter().filter(|s| s.service == "aerodatabox").filter_map(|s| d.told(s, now)?.2).min().map(|t| say("Renewed on {}", &[&date(t.to_zoned_datetime(jiff::tz::TimeZone::system()).date())]));
        if let Some((asked, rows)) = &known {
            let flown: Vec<_> = rows.iter().filter(|x| !x.cancelled).collect();
            if rows.is_empty() { all = all.child(div().text_sm().child(tr("In those days it did not fly between these airports."))) }
            else {
                let mut signs = div().flex().flex_wrap().items_start().gap_3();
                for (key, name, none, gates) in [("days from gate", "Gate, usually", "No gate was said for where it leaves", flown.iter().filter_map(|x| x.gate.as_ref()).collect::<Vec<_>>()), ("days to gate", "Arrival gate, usually", "No gate was said for where it lands", flown.iter().filter_map(|x| x.gate_there.as_ref()).collect())] {
                    signs = match days::usual(gates.into_iter()) {
                        Some((g, times, of, kinds)) => {
                            let sign = self.sign(key, tr(name).into(), g.map_or_else(|| tr("It changes").into(), String::from), look, cx);
                            signs.child(div().flex().flex_col().gap_1().child(sign).child(small(if g.is_some() { say("{} of {} days", &[&times.to_string(), &of.to_string()]) } else { say("{} different gates in {} days", &[&kinds.to_string(), &of.to_string()]) })))
                        }
                        None => signs.child(div().w_full().child(small(tr(none).into()))),
                    }
                }
                let cell = |t: String, c: Hsla| div().flex_1().min_w_0().text_right().text_color(c).font_weight(FontWeight::BOLD).child(t);
                let late = |m: Option<i64>, star: bool| match m { Some(m) => cell(format!("{}{}{}", match m { 0 => "", 1.. => "+", _ => "−" }, length(m.unsigned_abs()), if star { " *" } else { "" }), late_colour(m, look)), None => cell("–".into(), look.soft) };
                let head = div().flex().gap_2().text_xs().text_color(look.soft).child(div().w(px(60.)).child(tr("Day"))).child(div().w(px(70.)).child(tr("Gate"))).child(div().flex_1().text_right().child(tr("Departure"))).child(div().flex_1().text_right().child(tr("Arrival")));
                let table = div().flex().flex_col().gap_1().child(head).children(rows.iter().map(|x| {
                    let line = div().flex().gap_2().text_sm().child(div().w(px(60.)).child(day(x.day))).child(div().w(px(70.)).font_weight(FontWeight::BOLD).truncate().child(x.gate.clone().unwrap_or("–".into())));
                    if x.cancelled { line.child(cell(tr("Cancelled").into(), late_colour(15, look))) } else { line.child(late(x.left, x.wheels)).child(late(x.came, false)) }
                }));
                let bad = |all: Vec<i64>| [all.iter().filter(|m| **m >= 15).count().to_string(), all.len().to_string()];
                let ([a, b], [c, e]) = (bad(flown.iter().filter_map(|x| x.left).collect()), bad(flown.iter().filter_map(|x| x.came).collect()));
                all = all.child(signs).child(table).child(div().text_sm().child(say("15 minutes late or more: leaving {} of {}, landing {} of {}", &[&a, &b, &c, &e])))
                    .when(flown.iter().any(|x| x.wheels && x.left.is_some()), |e| e.child(small(tr("* Only the take-off is known: the way to the runway is in it").into())));
            }
            all = all.child(small(say("AeroDataBox, asked on {}. The gate of your day may be another.", &[&date(asked.to_zoned_datetime(jiff::tz::TimeZone::system()).date())])));
        }
        else { all = all.child(div().child(div().text_sm().font_weight(FontWeight::BOLD).child(tr("Gates and delays of the last 7 days"))).child(small(say("Asked of AeroDataBox only if you press. It counts as {}.", &[&days::UNITS.to_string()])))) }
        if again {
            let words = tr(if self.shown.days { "Looking…" } else if known.is_some() { "Look again" } else { "Look at the last days" });
            all = match left {
                None => { let to = self.pill(Button::LastDays, tr("Settings"), false, look, |a, w, cx| a.go(Page::Settings, w, cx), cx); all.child(small(tr("This needs the key of AeroDataBox.").into())).child(div().flex().child(to)) }
                Some((times, _, told)) => {
                    let item = item.to_string();
                    let button = if times == 0 || self.shown.days { div().h(px(32.)).px_4().rounded(px(16.)).flex().items_center().text_sm().font_weight(FontWeight::BOLD).bg(look.line).text_color(look.soft).child(words).into_any_element() }
                        else { self.pill(Button::LastDays, words, true, look, move |a, w, cx| a.ask_last_days(&item, w, cx), cx) };
                    let count = if told { say("{} left this month", &[&times.to_string()]) } else { tr("How many are left is known once AeroDataBox answers.").into() };
                    all.child(div().flex().flex_wrap().items_center().gap_3().child(button).child(div().text_sm().font_weight(FontWeight::BOLD).text_color(if times == 0 { late_colour(5, look) } else { look.text }).child(count)))
                        .children(why.map(|w| small(match renewed { Some(r) => format!("{w}. {r}."), None => w })))
                }
            }
        }
        let n = out.len(); out.push(self.come(n, all));
    }
    fn ask_last_days(&mut self, item: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown.days { return }
        let (now, month) = (jiff::Timestamp::now(), jiff::ZonedDateTime::now().strftime("%Y-%m").to_string());
        let Ok(d) = &self.data else { return };
        let (Some(r), Some((1.., key, _))) = (d.get(item), d.times_left(days::UNITS, &month, now)) else { return };
        let Some(number) = d.known_as(r, key.shop()).into_iter().next() else { return };
        self.shown.days = true; cx.notify();
        let (runtime, shop, today) = (self.runtime.clone(), key.shop(), jiff::ZonedDateTime::now().date());
        cx.spawn_in(window, async move |this, cx| {
            let asked = number.clone();
            let (got, left) = runtime.spawn(async move { let mut left = None; let got = days::ask(key, asked, today, &mut left).await; (got, left) }).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), None));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.days = false; a.heard(shop, left);
                let failed = got.is_err();
                if let Err(e) = &got { log::warn!("the last days of a flight: {e:?}") }
                if let Some(s) = &mut a.store {
                    // It is counted even if it failed: they count it too.
                    let (id, mine) = (live::budget_id(shop, &month), format!("calls/{}", s.device()));
                    let before = s.get(&id).ok().flatten().and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
                    let kept = s.edit(|e| { e.set(&id, &mine, before + days::UNITS)?; if let Ok(v) = &got { e.set(&days::id(&number), "answer", days::read(v, now))? } Ok(()) });
                    if let Err(e) = kept { log::error!("the last days of a flight: {e:#}") }
                }
                a.reload(window, cx);
                if failed { a.say_so(tr("AeroDataBox did not answer"), cx) }
            });
        }).detach();
    }
    /// `TRIP_SCRIPT=days:<flight>`: its page, down at its last days, or that of a trip by its id. It asks nothing. `TRIP_DOWN=1200`: how far down.
    pub(super) fn play_days(&mut self, one: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        let page = if one.starts_with("trip:") { Page::Trip(one.into()) } else { Page::Item(one.into()) };
        if self.page != page { self.go(page, window, cx) }
        let down = std::env::var("TRIP_DOWN").ok().and_then(|d| d.parse().ok()).unwrap_or(900.);
        if t > 3. { self.scroll.set_offset(point(px(0.), -px(down).min(self.scroll.max_offset().y))) }
        if t > 14. { cx.quit() }
    }
}
