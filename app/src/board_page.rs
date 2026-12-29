//! Departures and arrivals on the screen: how late things run, the next few on the page of the airport, all of them on a page of their own.
use super::*;
use crate::board::{self, Board, Row};

/// The boards at hand. They are kept on this device too, and never synced.
#[derive(Default)]
pub(super) struct Boards { all: BTreeMap<String, Board>, busy: Option<String>, bad: Option<(String, String)>, /** Not before. */ rest: Option<Instant>, arrivals: bool,
    /** The flight more is being asked about, and when that was done for each. */ pub(super) asking: Option<String>, asked: BTreeMap<String, Instant> }

impl App_ {
    pub(super) fn sky_key(&self) -> Option<live::Key> { self.live.keys.iter().find(|k| k.shop().service == "skylink").cloned() }
    fn board_of(&self) -> Option<(String, String)> { match &self.page { Page::Airport(p) | Page::Board(p) => Some((p.clone(), self.data.as_ref().ok()?.airport(p)?.code.to_string())), _ => None } }
    pub(super) fn boards_busy(&self) -> bool { self.boards.busy.is_some() || self.boards.asking.is_some() }
    /// Why this service is not asked now, if so.
    pub(super) fn spared(&self, shop: &live::Shop) -> Option<String> {
        let (d, now, month) = (self.data.as_ref().ok()?, jiff::Timestamp::now(), jiff::ZonedDateTime::now().strftime("%Y-%m").to_string());
        (!d.spare(shop, &month, now)).then(|| d.why_not(shop, &month, now))
    }
    pub(super) fn asking_more(&self, flight: &str) -> bool { self.boards.asking.as_deref() == Some(flight) }
    fn boards_folder(&self) -> Option<PathBuf> { Some(self.cache.as_ref()?.parent()?.join("boards")) }
    /// Questions that were asked count, those that failed too.
    pub(super) fn asked_sky(&mut self, n: u64) {
        let (Some(s), Some(shop)) = (&mut self.store, live::SHOPS.iter().find(|s| s.service == "skylink")) else { return };
        let (id, mine) = (live::budget_id(shop, &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string()), format!("calls/{}", s.device()));
        let before = s.get(&id).ok().flatten().and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
        if let Err(e) = s.edit(|e| e.set(&id, &mine, before + n)) { log::error!("board: {e:#}") }
    }
    /// Asks for the boards of the airport on the page, if they are not there or old.
    pub(super) fn look_at_the_board(&mut self, cx: &mut Context<Self>) {
        let Some((_, code)) = self.board_of() else { return };
        let now = jiff::Timestamp::now();
        // `TRIP_BOARD=file`: boards out of a file, for photographs.
        if self.script.is_some() {
            let v = std::env::var_os("TRIP_BOARD").and_then(|f| serde_json::from_slice::<serde_json::Value>(&std::fs::read(f).ok()?).ok());
            if let Some(b) = v.and_then(|v| board::read(&v["departures"], &v["arrivals"], &code, now)) { self.boards.all.entry(code).or_insert(b); }
            return
        }
        let pressed = self.round.is_some();
        if self.boards.busy.is_some() || !pressed && self.boards.rest.is_some_and(|t| t > Instant::now()) { return }
        if !self.boards.all.contains_key(&code) && let Some(b) = self.boards_folder().and_then(|f| board::kept(&f, &code, now)) { self.boards.all.insert(code.clone(), b); }
        let old = self.boards.all.get(&code).map(|b| now.duration_since(b.asked).as_secs());
        if old.is_some_and(|s| s < if pressed { board::PRESSED } else { board::FRESH }) { return }
        let Some(key) = self.sky_key() else { return };
        // The flights to come go before: a third of the month is theirs.
        let spare = self.data.as_ref().is_ok_and(|d| d.spare(key.shop(), &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), now));
        if !spare { self.boards.bad = Some((code, tr("The questions of this month are used up").into())); return }
        (self.boards.busy, self.boards.bad) = (Some(code.clone()), None);
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let (got, asked) = runtime.spawn(board::ask(key, code.clone(), now)).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), 1));
            let _ = this.update(cx, |a, cx| {
                a.boards.busy = None; a.asked_sky(asked);
                match got {
                    Ok(said) => {
                        if let Some(Err(e)) = a.boards_folder().map(|f| board::keep(&f, &code, &said, now)) { log::warn!("the board is not kept: {e}") }
                        a.boards.all.retain(|_, b| now.duration_since(b.asked).as_secs() < board::KEPT);
                        if let Some(b) = board::read(&said[0], &said[1], &code, now) { a.boards.all.insert(code, b); }
                    }
                    Err(e) => {
                        let why = match e { live::Trouble::Key => tr("The key is refused.").to_string(), live::Trouble::Enough => tr("The service says it was asked too often.").to_string(), live::Trouble::Other(e) => say("The service cannot be reached: {}", &[&e]) };
                        a.boards.rest = Some(Instant::now() + Duration::from_secs(60)); a.trouble(format!("SkyLink: {why}")); a.boards.bad = Some((code, why));
                    }
                }
                // Meanwhile another airport may have been opened.
                if a.round.is_none() { a.look_at_the_board(cx) }
                cx.notify();
            });
        }).detach();
    }
    /// Every line of the boards at hand: airport, whether of arrivals.
    pub(super) fn board_lines(&self) -> impl Iterator<Item = (&str, bool, &Row)> { self.boards.all.iter().flat_map(|(c, b)| [false, true].into_iter().flat_map(move |on| b.sides[on as usize].iter().map(move |r| (c.as_str(), on, r)))) }
    /// Those kept on this device, for the search.
    pub(super) fn take_kept_boards(&mut self) {
        let Some(folder) = self.boards_folder() else { return };
        for f in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Some(code) = f.path().file_stem().and_then(|s| s.to_str()).map(String::from) else { continue };
            if !self.boards.all.contains_key(&code) && let Some(b) = board::kept(&folder, &code, jiff::Timestamp::now()) { self.boards.all.insert(code, b); }
        }
    }
    /// The user's own flight goes to its page. Another is saved, in no trip, and has the same page.
    pub(super) fn open_from_board(&mut self, row: &Row, place: &str, arrivals: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((id, _)) = self.known(row, place, arrivals) { return self.go(Page::Item(id), window, cx) }
        let Some(d) = self.data.as_ref().ok() else { return };
        let Some(here) = d.airport(place) else { return };
        let (id, mut steps) = (board::id(row, here.code), vec![]);
        for a in [Some(here), tripview_core::airports::airport(&row.code)].into_iter().flatten() { crate::add::port(d, a, &mut steps); }
        steps.extend(board::fields(row, here.code, arrivals).into_iter().map(|(k, v)| Step::Set(id.clone(), k, v)));
        if self.keep_steps(&steps, window, cx) { self.go(Page::Item(id), window, cx) }
    }
    pub(super) fn keep_steps(&mut self, steps: &[Step], window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(s) = &mut self.store else { return false };
        match edit::apply(s, steps) { Ok(_) => { self.reload(window, cx); true } Err(e) => { log::error!("a flight of the board: {e:#}"); self.say_so(&say("That did not work: {}", &[&format!("{e:#}")]), cx); false } }
    }
    /// The number and the plan of a flight that was found by its plane, from the board of the airport it left: the one at hand, else for one question.
    fn look_for_its_line(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Page::Item(id), Ok(d)) = (&self.page, &self.data) else { return };
        let (id, now) = (id.clone(), jiff::Timestamp::now());
        let Some(r) = d.get(&id) else { return };
        let (Some(up), Some(from)) = (board::lacks_its_plan(r, now), r.text("from").and_then(|p| d.airport(p))) else { return };
        let Some(moment) = r.moment("took_off").and_then(|m| m.instant()) else { return };
        let code = from.code.to_string();
        let at_hand = self.boards.all.get(&code).cloned().or_else(|| board::kept(&self.boards_folder()?, &code, now));
        if let Some(line) = at_hand.and_then(|b| self.its_line(&id, &b.sides[0], up)) {
            // Not while the page is being drawn up.
            return cx.spawn_in(window, async move |this, cx| { let _ = this.update_in(cx, |a, window, cx| a.it_is(&id, &line, window, cx)); }).detach()
        }
        // Where it goes is being looked up: with that the line is found sooner.
        if self.shown.rest.get(&format!("goal:{id}")).is_none() && self.data.as_ref().is_ok_and(|d| d.get(&id).is_some_and(|r| r.text("to").is_none())) { return }
        // By itself once, for all devices: what left then does not change.
        let before = self.data.as_ref().ok().and_then(|d| d.get(&board::asked_id(&id))?.get("answer")?["looked_there"].as_i64());
        if before.is_some_and(|t| self.round.is_none() || now.as_second() - t < board::PRESSED) { return }
        if self.script.is_some() && !std::env::var("TRIP_SCRIPT").is_ok_and(|s| s.starts_with("where:")) || self.boards.asking.is_some() || self.boards.asked.get(&id).is_some_and(|t| t.elapsed().as_secs() < board::PRESSED as u64) { return }
        let Some(key) = self.sky_key() else { return };
        if !self.data.as_ref().is_ok_and(|d| d.spare(key.shop(), &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), now)) { return }
        self.boards.asking = Some(id.clone()); self.boards.asked.insert(id.clone(), Instant::now()); cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(board::left(key, code, moment, now)).await.unwrap_or_else(|e| Err(live::Trouble::Other(e.to_string())));
            // One question a second, and the next may follow at once.
            cx.background_executor().timer(Duration::from_millis(1100)).await;
            let _ = this.update_in(cx, |a, window, cx| {
                a.boards.asking = None; a.asked_sky(1); cx.notify();
                match got {
                    Ok(rows) => {
                        if let Some(s) = &mut a.store && let Err(e) = s.edit(|e| e.set(&board::asked_id(&id), "answer", serde_json::json!({ "looked_there": now.as_second() }))) { log::error!("a flight on the board: {e:#}") }
                        match a.its_line(&id, &rows, up) { Some(line) => { a.boards.asked.remove(&id); a.it_is(&id, &line, window, cx) } None => a.reload(window, cx) }
                    }
                    Err(e) => { log::warn!("a flight on the board: {e:?}"); let text = tr("The service did not say more of this flight."); a.trouble(text.into()); a.say_so(text, cx) }
                }
            });
        }).detach();
    }
    fn its_line(&self, id: &str, rows: &[Row], up: jiff::civil::DateTime) -> Option<Row> {
        let d = self.data.as_ref().ok()?;
        let r = d.get(id)?;
        let to = r.text("to").and_then(|p| d.airport(p)).map(|a| a.code);
        board::line_of(rows, r.text("number")?, r.text("airline").and_then(|a| a.strip_prefix("company:")).unwrap_or_default(), to, up).cloned()
    }
    /// The flight of that line: from now on one like any other. One that was there already under its number is opened instead.
    fn it_is(&mut self, id: &str, line: &Row, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.data.as_ref().ok() else { return };
        let Some((r, here)) = d.get(id).and_then(|r| Some((r, d.airport(r.text("from")?)?))) else { return };
        let up = r.moment("took_off").and_then(|m| m.instant());
        let there = up.and_then(|up| d.near_in_time(r.text("from")?, up).find(|o| o.id != id && o.text("number") == Some(&line.number)));
        let mut steps = vec![];
        if let Some(o) = there {
            // What the plane said goes with it, but nothing is written into a flight of a trip.
            if board::looked_at(o) { steps.extend(["registration", "aircraft", "took_off", "landed"].into_iter().filter(|k| o.get(k).is_none_or(|v| v.is_null())).filter_map(|k| Some(Step::Set(o.id.clone(), k.into(), r.get(k)?.clone())))) }
            steps.push(Step::Delete(id.into()));
            let (o, shown) = (o.id.clone(), self.page == Page::Item(id.into()));
            if self.keep_steps(&steps, window, cx) && shown { self.go(Page::Item(o), window, cx) }
            return
        }
        if let Some(a) = tripview_core::airports::airport(&line.code) { crate::add::port(d, a, &mut steps); }
        steps.extend(board::fields(line, here.code, false).into_iter().filter(|(k, _)| k != "from").map(|(k, v)| Step::Set(id.into(), k, v)));
        if self.keep_steps(&steps, window, cx) { self.chart_map(window, cx); self.look_at_the_flight(window, cx) }
    }
    /// Asks for the hour that the board did not say. From then on it is a flight like any other.
    pub(super) fn look_at_the_flight(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Page::Item(id), Ok(d)) = (&self.page, &self.data) else { return };
        let now = jiff::Timestamp::now();
        if d.get(id).is_some_and(|r| board::lacks_its_plan(r, now).is_some()) { return self.look_for_its_line(window, cx) }
        let Some(r) = d.get(id).filter(|r| board::lacks_an_hour(r, now)).cloned() else { return };
        let wait = if self.round.is_some() { board::PRESSED } else { board::FRESH };
        // When it was asked last is in the data, so that neither another device nor this one, opened again, asks once more.
        if d.get(&board::asked_id(id)).and_then(|a| a.get("answer")?["asked"].as_i64()).is_some_and(|t| now.as_second() - t < wait) { return }
        if self.script.is_some() && !std::env::var("TRIP_SCRIPT").is_ok_and(|s| s.starts_with("board:") || s.starts_with("where:")) || self.boards.asking.is_some() || self.boards.asked.get(id).is_some_and(|t| t.elapsed().as_secs() < wait as u64) { return }
        let Some(key) = self.sky_key() else { return };
        if !d.spare(key.shop(), &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), now) { return }
        let id = id.clone();
        self.boards.asking = Some(id.clone()); self.boards.asked.insert(id.clone(), Instant::now());
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (got, asked) = runtime.spawn(async move {
                match board::ask_more(key.clone(), r.clone(), now).await {
                    // Of a flight with a stop it may speak of the other leg: the hour is on the board of the other airport.
                    Ok(None) => match crate::legs::other_hour(&key, &r, now).await { Ok((hour, n)) => (Ok(hour.map(|h| (vec![h], None))), 1 + n), Err(e) => (Err(e), 2) },
                    other => (other.map(|o| o.map(|(hours, answer)| (hours, Some(answer)))), 1),
                }
            }).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), 1));
            let _ = this.update_in(cx, |a, window, cx| {
                a.boards.asking = None; a.asked_sky(asked);
                if got.is_ok() && let Some(s) = &mut a.store && let Err(e) = s.edit(|e| e.set(&board::asked_id(&id), "answer", serde_json::json!({ "asked": now.as_second() }))) { log::error!("a flight of the board: {e:#}") }
                match got {
                    Ok(Some((hours, answer))) => {
                        if let (Some(s), Some(answer)) = (&mut a.store, answer) && let Err(e) = s.edit(|e| e.set(&live::answer_id(&id, "skylink"), "answer", answer)) { log::error!("a flight of the board: {e:#}") }
                        // Only what is new is written.
                        let steps: Vec<_> = match a.data.as_ref().ok().and_then(|d| d.get(&id)) { Some(r) => hours.into_iter().filter(|(k, v)| r.get(k) != Some(v)).map(|(k, v)| Step::Set(id.clone(), k, v)).collect(), None => vec![] };
                        if steps.is_empty() { a.reload(window, cx) } else { a.keep_steps(&steps, window, cx); }
                    }
                    Ok(None) => { a.reload(window, cx); a.say_so(tr("The service knows nothing more of this flight."), cx) }
                    Err(e) => { log::warn!("a flight of the board: {e:?}"); let text = tr("The service did not say more of this flight."); a.trouble(text.into()); a.say_so(text, cx) }
                }
                // Meanwhile another one may have been opened.
                if a.round.is_none() { a.look_at_the_flight(window, cx) }
                a.watch_flights(window, cx);
                cx.notify();
            });
        }).detach();
    }
    /// `TRIP_SCRIPT=board:<place>#number`: all departures, then that flight, saved and asked about. Only on a copy of the data.
    pub(super) fn play_board(&mut self, one: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        let (place, number) = one.split_once('#').unwrap_or((one, ""));
        let page = if t < 3. { Page::Airport(place.into()) } else { Page::Board(place.into()) };
        if t < 6. { if self.page != page { self.go(page, window, cx) } }
        else if self.page == page && let Some(r) = self.board_of().and_then(|(_, c)| self.boards.all.get(&c)?.sides[0].iter().find(|r| r.number == number).cloned()) { self.open_from_board(&r, place, false, window, cx) }
        if t > 18. { cx.quit() }
    }
    /// The flight of a line, if it is among the records, and whether it is the user's.
    pub(super) fn known(&self, row: &Row, place: &str, arrivals: bool) -> Option<(String, bool)> {
        let d = self.data.as_ref().ok()?;
        let plain = |n: &str| n.chars().filter(char::is_ascii_alphanumeric).collect::<String>();
        let (end, hour) = if arrivals { ("to", "arrives") } else { ("from", "departs") };
        d.at_airport(place).into_iter().chain(d.looked_at(place)).filter(|r| r.text(end) == Some(place) && r.moment(hour).is_some_and(|m| m.local.date() == row.plan.date()))
            .find(|r| [r.text("number").map(plain), d.number(r).map(|n| plain(&n))].into_iter().flatten().any(|n| std::iter::once(&row.number).chain(&row.also).any(|x| *x == n))).map(|r| (r.id.clone(), !board::looked_at(r)))
    }
    fn sides(&mut self, look: Look, cx: &mut Context<Self>) -> Div {
        let on = self.boards.arrivals;
        self.choice(vec![("Departures", !on), ("Arrivals", on)], look, |a, i, _, cx| { a.boards.arrivals = i == 1; cx.notify() }, cx)
    }
    /// How late things run, as five marks that fill up.
    fn index_card(&mut self, code: &str, look: Look) -> Option<Div> {
        let now = jiff::Timestamp::now();
        let b = self.boards.all.get(code)?;
        let (both, at) = ([b.index(false, now), b.index(true, now)], b.asked.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%H:%M").to_string());
        let mut out = div().flex().flex_col().gap_3();
        for (i, (name, sign)) in [("Departures", "takeoff"), ("Arrivals", "landing")].into_iter().enumerate() {
            let head = div().flex().items_center().gap_2().text_sm().child(icon(sign, 18., look.soft)).child(div().flex_1().font_weight(FontWeight::BOLD).child(tr(name).to_string()));
            let Some(x) = both[i] else { out = out.child(head.child(div().text_xs().text_color(look.soft).child(tr("Too few flights to tell").to_string()))); continue };
            let ink = late_colour(match x.value { v if v < 1. => 0, v if v < 2.5 => 5, _ => 15 }, look);
            let fill = self.springs.to(Kind::Sheet, id_of(&("index", code, i)), x.value as f32);
            let marks = div().flex().gap_1().children((0..5).map(|k| div().flex_1().h(px(7.)).rounded_full().overflow_hidden().bg(look.line).child(div().h_full().rounded_full().bg(ink).w(relative((fill - k as f32).clamp(0., 1.))))));
            let mut words = vec![if x.average < 5 { tr("On time").to_string() } else { say("{} late on average", &[&length(x.average as u64)]) }, say("{} of {} late", &[&x.late.to_string(), &count(x.flights, "flight")])];
            if x.cancelled > 0 { words.push(say("Cancelled: {}", &[&x.cancelled.to_string()])) }
            out = out.child(div().flex().flex_col().gap_1().child(head.child(div().text_lg().font_weight(FontWeight::BOLD).text_color(ink).child(stats_page::decimal(x.value)))).child(marks).child(div().text_xs().text_color(look.soft).child(words.join(" · "))));
        }
        Some(card(look).p_4().child(out).child(div().pt_3().text_xs().text_color(look.soft).child(say("From 0 to 5, of the last two hours · SkyLink, {}", &[&at]))))
    }
    fn board_row(&mut self, n: usize, r: Row, place: &str, arrivals: bool, look: Look, cx: &mut Context<Self>) -> AnyElement {
        use board::State::*;
        let own = self.known(&r, place, arrivals).is_some_and(|k| k.1);
        let Ok(d) = &self.data else { return div().into_any_element() };
        let logo = d.logo_of(r.carrier());
        let town = airports_town(d, &r);
        let hour = |t: jiff::civil::DateTime| t.strftime("%H:%M").to_string();
        let ink = match (r.state, r.late()) { (Cancelled | Diverted, _) => late_colour(60, look), (_, Some(m)) => late_colour(m, look), _ => look.soft };
        let word = match r.state { Planned => "", Expected => "Expected", Gone => "Left", Landed => "Landed", Cancelled => "Cancelled", Diverted => "Diverted" };
        let mark = match logo { Some(p) => div().size(px(34.)).flex_none().rounded(px(8.)).bg(white()).overflow_hidden().child(crisp(p, 34.).size_full().object_fit(ObjectFit::Contain)), None => div().size(px(34.)).flex_none().rounded(px(8.)).bg(look.line).flex().items_center().justify_center().text_xs().font_weight(FontWeight::BOLD).text_color(look.soft).child(r.carrier().to_string()) };
        // Where the time is the planned one, it is not said twice.
        let changed = r.at.filter(|a| *a != r.plan);
        let times = div().w(px(46.)).flex_none().child(div().text_sm().font_weight(FontWeight::BOLD).when(changed.is_some() || r.state == Cancelled, |e| e.text_color(look.soft).line_through()).child(hour(r.plan))).children(changed.map(|t| div().text_sm().font_weight(FontWeight::BOLD).text_color(ink).child(hour(t))));
        let inside = div().px_3().py_2().flex().items_center().gap_3().child(times).child(mark)
            .child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).truncate().child(town)).child(div().text_xs().text_color(look.soft).truncate().child(format!("{} · {}", r.number, r.airline))))
            .children(own.then(|| div().flex_none().px_2().rounded(px(8.)).bg(Hsla::from(rgba(ORANGE)).opacity(0.15)).text_xs().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(tr("Yours").to_string())))
            .children((!word.is_empty()).then(|| div().flex_none().text_xs().font_weight(FontWeight::BOLD).text_color(ink).child(tr(word).to_string())));
        let (id, place) = (id_of(&("board", arrivals, &r.number, r.plan.to_string())), place.to_string());
        self.press_row(n, id, look, inside, cx.listener(move |a, _, w, cx| a.open_from_board(&r, &place, arrivals, w, cx)), cx)
    }
    /// On the page of the airport: how late things run, and the next few.
    pub(super) fn board_part(&mut self, place: &str, code: &str, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        const FEW: usize = 6;
        let n = out.len(); out.push(self.heading(n, tr("How late things run now"), look));
        let Some(b) = self.boards.all.get(code) else {
            let bad = self.boards.bad.as_ref().filter(|b| b.0 == code).map(|b| b.1.clone());
            let (text, again) = if self.sky_key().is_none() { (tr("Departures, arrivals and delays come from SkyLink: its key goes into the settings, and is free.").to_string(), None) } else { match (self.sky_key().and_then(|k| self.spared(k.shop())), bad) { (Some(why), _) => (why, Some(())), (_, Some(b)) => (b, Some(())), _ => (tr("Asking…").to_string(), None) } };
            let mut inside = card(look).text_sm().text_color(look.soft).child(text);
            if again.is_some() { let go = self.pill(Button::Stat("board again".into()), tr("Try again"), false, look, |a, _, cx| { a.boards.rest = None; a.look_at_the_board(cx); cx.notify() }, cx); inside = inside.child(div().pt_2().flex().child(go)) }
            out.push(self.come(n + 1, inside));
            if self.sky_key().is_some() && again.is_none() { out.push(self.heading(n + 2, tr("Departures and arrivals"), look)); out.push(self.come(n + 3, card(look).text_sm().text_color(look.soft).child(tr("Asking…").to_string()))) }
            return
        };
        let on = self.boards.arrivals;
        let first = b.first(on, jiff::Timestamp::now());
        let few: Vec<Row> = b.sides[on as usize].iter().skip(first).take(FEW).cloned().collect();
        if let Some(c) = self.index_card(code, look) { out.push(self.come(n + 1, c)) }
        out.push(self.heading(n + 2, tr("Departures and arrivals"), look));
        let sides = self.sides(look, cx); out.push(self.come(n + 3, sides));
        if few.is_empty() { out.push(self.come(n + 4, card(look).text_sm().text_color(look.soft).child(tr("No flights in the next hours").to_string()))) }
        for r in few { let n = out.len(); out.push(self.board_row(n, r, place, on, look, cx)) }
        let inside = div().px_3().py_2().flex().items_center().justify_between().text_sm().child(tr("See them all").to_string()).child(icon("open", 16., look.soft));
        // It opens where the day is now: a line is 72 high, with the space below it.
        let (n, to) = (out.len(), place.to_string());
        out.push(self.press_row(n, id_of(&("all of the board", place)), look, inside, cx.listener(move |a, _, w, cx| { a.go(Page::Board(to.clone()), w, cx); a.scroll.set_offset(point(px(0.), px(-72. * first as f32))) }), cx));
    }
    /// All of them, from two hours ago on.
    pub(super) fn board_page(&mut self, place: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(code) = self.data.as_ref().ok().and_then(|d| d.airport(place)).map(|a| a.code) else { return vec![] };
        let sides = self.sides(look, cx);
        let mut out = vec![self.come(0, sides)];
        let on = self.boards.arrivals;
        let Some(b) = self.boards.all.get(code) else { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child(tr("Asking…").to_string()))); return out };
        let (rows, today) = (b.sides[on as usize].clone(), b.there(jiff::Timestamp::now()).date());
        let mut last = today;
        for r in rows { if r.plan.date() != last { last = r.plan.date(); let n = out.len(); out.push(self.heading(n, day(last), look)) } let n = out.len(); out.push(self.board_row(n, r, place, on, look, cx)) }
        out
    }
}
/// The town as the app calls it, with the airport where there are several. Else as the service does.
pub(super) fn airports_town(d: &Data, r: &Row) -> String { let p = format!("place:{}", r.code); if d.airport(&p).is_some() { d.airport_town(&p) } else { r.town.clone() } }
/// The moment of an hour that a board says.
pub(super) fn zoned_of(at: jiff::civil::DateTime, a: &tripview_core::airports::Airport) -> Option<jiff::Timestamp> { jiff::tz::TimeZone::get(a.zone).ok()?.to_timestamp(at).ok() }
