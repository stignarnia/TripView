//! Flights by their number, from the search of the first page: those that are there already, those on the boards at hand, and any other for a question or two to SkyLink, only once it is pressed.
use super::{*, board_page::airports_town};
use crate::board::{self, Row};

const MOST: usize = 5;
fn plain(t: &str) -> String { t.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase() }

impl App_ {
    /// The number that is typed, if it is one.
    fn typed_number(&self, cx: &App) -> Option<String> { board::flight_number(self.search.read(cx).text()) }
    /// The flights with that number, or one that begins so: the last ones first.
    fn numbered(&self, typed: &str) -> Vec<String> {
        let Ok(d) = &self.data else { return vec![] };
        let is = |r: &Record| [r.text("number").map(plain), d.number(r).map(|n| plain(&n))].into_iter().flatten().any(|n| n.starts_with(typed));
        let mut all: Vec<_> = d.flights().filter(|r| is(r)).collect();
        all.sort_by_key(|r| std::cmp::Reverse(d.begins(r).or_else(|| d.ends(r)).map(|m| m.order())));
        all.into_iter().take(MOST).map(|r| r.id.clone()).collect()
    }
    /// Whether it is there already, for today or later: then nobody need be asked.
    fn is_there(&self, id: &str, number: &str) -> bool {
        self.data.as_ref().ok().and_then(|d| { let r = d.get(id)?; Some([r.text("number").map(plain), d.number(r).map(|n| plain(&n))].into_iter().flatten().any(|n| n == number) && d.begins(r).or_else(|| d.ends(r))?.local.date() >= self.today) }).unwrap_or(false)
    }
    pub(super) fn flights_found(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(number) = self.typed_number(cx) else { return vec![] };
        let here = self.numbered(&number);
        let mut there = here.iter().any(|id| self.is_there(id, &number));
        let mut out = vec![];
        for id in here {
            let Some((logo, inside)) = self.data.as_ref().ok().and_then(|d| { let r = d.get(&id)?; Some((r.text("airline").and_then(|a| d.logo_of(a.strip_prefix("company:")?)), (d.begins(r).or_else(|| d.ends(r)).map_or(String::new(), |m| day(m.local.date())), d.title(r), d.called_by(r)))) }) else { continue };
            let n = out.len(); out.push(self.row(n + 1, Page::Item(id), look, line(logo, inside.0, inside.1, inside.2, look), cx));
        }
        for (place, arrivals, r) in self.on_boards(&number) {
            there |= r.number == number || r.also.contains(&number);
            let Ok(d) = &self.data else { continue };
            let (a, b) = (d.airport_town(&place), airports_town(d, &r));
            let inside = line(d.logo_of(r.carrier()), format!("{} · {}", day(r.plan.date()), r.plan.strftime("%H:%M")), if arrivals { format!("{b} → {a}") } else { format!("{a} → {b}") }, format!("{} · {}", r.number, r.airline), look);
            let n = out.len();
            out.push(self.press_row(n + 1, id_of(&("found", &r.number, r.plan.to_string(), &place)), look, inside, cx.listener(move |a, _, w, cx| a.open_from_board(&r, &place, arrivals, w, cx)), cx));
        }
        if !there {
            let text = if self.asking_more(&number) { tr("Asking…").to_string() } else if self.sky_key().is_none() { tr("To find any flight by its number, put the key of SkyLink into the settings: it is free.").to_string() } else { say("Look for {} today", &[&number]) };
            let inside = div().px_3().py_3().flex().items_center().gap_3().text_sm().child(icon("search", 18., look.soft)).child(div().flex_1().min_w_0().child(text));
            let n = out.len(); out.push(self.press_row(n + 1, id_of(&"look for a number"), look, inside, cx.listener(|a, _, w, cx| a.ask_for_the_number(w, cx)), cx));
        }
        let head = self.heading(0, tr("Flights"), look); out.insert(0, head);
        out
    }
    /// Lines of the boards at hand, of flights that are not among the records.
    fn on_boards(&self, typed: &str) -> Vec<(String, bool, Row)> {
        let mut out: Vec<(String, bool, Row)> = vec![];
        for (code, arrivals, r) in self.board_lines() {
            if out.len() == MOST { break }
            let place = format!("place:{code}");
            // The same flight stands on the boards of both its airports.
            if std::iter::once(&r.number).chain(&r.also).any(|n| n.starts_with(typed)) && self.known(r, &place, arrivals).is_none() && !out.iter().any(|o| o.2.number == r.number && o.2.plan.date() == r.plan.date()) { out.push((place, arrivals, r.clone())) }
        }
        out
    }
    /// The enter key: the flight if it is there, else it is asked for.
    pub(super) fn enter_the_number(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(number) = self.typed_number(cx) else { return };
        if let Some(id) = self.numbered(&number).into_iter().find(|id| self.is_there(id, &number)) { return self.go(Page::Item(id), window, cx) }
        if let Some((place, arrivals, r)) = self.on_boards(&number).into_iter().find(|b| b.2.number == number || b.2.also.contains(&number)) { return self.open_from_board(&r, &place, arrivals, window, cx) }
        self.ask_for_the_number(window, cx)
    }
    fn ask_for_the_number(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(number) = self.typed_number(cx) else { return };
        let Some(key) = self.sky_key() else { return self.go(Page::Settings, window, cx) };
        if self.boards_busy() { return }
        let now = jiff::Timestamp::now();
        if !self.data.as_ref().is_ok_and(|d| d.spare(key.shop(), &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), now)) { return self.say_so(tr("The questions of this month are used up"), cx) }
        self.boards.asking = Some(number.clone()); cx.notify();
        let (runtime, asked_for) = (self.runtime.clone(), number.clone());
        cx.spawn_in(window, async move |this, cx| {
            let (got, asked) = runtime.spawn(board::find(key, asked_for, now)).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), 1));
            // One question a second, and the page of the flight may ask the next.
            cx.background_executor().timer(Duration::from_millis(1100)).await;
            let _ = this.update_in(cx, |a, window, cx| {
                a.boards.asking = None; a.asked_sky(asked); cx.notify();
                // Meanwhile the user may have gone elsewhere, or typed another.
                let still = a.page == Page::Trips && a.typed_number(cx).as_deref() == Some(&*number);
                match got {
                    Ok(Some(f)) => if still { a.open_found(f, window, cx) },
                    Ok(None) => a.say_so(&say("SkyLink knows no flight {} today.", &[&number]), cx),
                    Err(e) => { let why = match e { live::Trouble::Key => tr("The key is refused.").to_string(), live::Trouble::Enough => tr("The service says it was asked too often.").to_string(), live::Trouble::Other(e) => say("The service cannot be reached: {}", &[&e]) }; a.say_so(&format!("SkyLink: {why}"), cx) }
                }
            });
        }).detach();
    }
    fn open_found(&mut self, f: board::Found, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        let Some(from) = tripview_core::airports::airport(f.from) else { return };
        // One's own, or one that was opened before.
        let place = format!("place:{}", from.code);
        let number = f.fields.iter().find(|x| x.0 == "number").and_then(|x| x.1.as_str()).map(plain);
        let there = d.near_in_time(&place, f.leaves).find(|r| [r.text("number").map(plain), d.number(r).map(|n| plain(&n))].contains(&number)).map(|r| r.id.clone());
        if let Some(id) = there { return self.go(Page::Item(id), window, cx) }
        let mut steps = vec![];
        for a in [Some(from), tripview_core::airports::airport(&f.to)].into_iter().flatten() { crate::add::port(d, a, &mut steps); }
        steps.extend(f.fields.into_iter().map(|(k, v)| Step::Set(f.id.clone(), k, v)));
        if let Some(answer) = f.answer {
            steps.push(Step::Set(board::asked_id(&f.id), "answer".into(), serde_json::json!({ "asked": jiff::Timestamp::now().as_second() })));
            steps.push(Step::Set(live::answer_id(&f.id, "skylink"), "answer".into(), answer));
        }
        if self.keep_steps(&steps, window, cx) { self.go(Page::Item(f.id), window, cx) }
    }
}
/// A flight in the list: its logo, from where to where, its number and the day.
fn line(logo: Option<PathBuf>, when: String, way: String, name: String, look: Look) -> Div {
    let mark = div().size(px(34.)).flex_none().rounded(px(8.)).bg(if logo.is_some() { white() } else { look.line }).overflow_hidden().flex().items_center().justify_center();
    let mark = match logo { Some(p) => mark.child(crisp(p, 34.).size_full().object_fit(ObjectFit::Contain)), None => mark.child(icon("takeoff", 18., look.soft)) };
    div().px_3().py_2().flex().items_center().gap_3().child(mark)
        .child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).truncate().child(way)).child(div().text_xs().text_color(look.soft).truncate().child(name)))
        .child(div().flex_none().text_xs().text_color(look.soft).child(when))
}
