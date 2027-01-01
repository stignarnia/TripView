//! The page that adds a flight: a line or a whole confirmation goes in, what was understood is shown, and can be put right before it is kept.
use super::*;
use crate::{add::{self, Checked, Draft, New}, pick::Rich, rides::Ride, stays::Stay};
use tripview_core::kinds::UNNAMED;

/// What is on the page. It stays until it is kept, even if one looks elsewhere in between.
pub struct Adding {
    pub text: Entity<Field>,
    /// In the order of `New::parts`.
    pub form: [Entity<Field>; 8],
    all: Vec<New>,
    /// By hand: which of `BY_HAND`.
    what: usize,
    at: usize,
    /// The files they were read from, kept with them, and which flight is from which.
    papers: Vec<(String, Vec<u8>)>,
    source: Vec<usize>,
    /// Chosen by the user: a trip, or a new one. Until then the page proposes.
    trip: Option<Option<String>>,
    bad: Option<String>,
    _listening: Vec<Subscription>,
}

const BY_HAND: [&str; 4] = ["Flight", "Train", "Bus", "Stay"];
impl Adding {
    pub fn new(window: &mut Window, cx: &mut Context<App_>) -> Self {
        let field = |cx: &mut Context<App_>| cx.new(|cx| Field::new("", "", false, cx));
        let (text, form) = (field(cx), std::array::from_fn(|_| field(cx)));
        let mut listening = vec![cx.subscribe_in(&text, window, |a, f, e: &Said, w, cx| match e { Said::Changed => { let t = f.read(cx).text().to_string(); if crate::follow::address(&t).is_some() { f.update(cx, |f, cx| f.set("", cx)); a.open_link(&t, cx) } else { a.understand(&t, cx) } } Said::Here => { a.fold_help(cx); } Said::Enter => a.add_flights(w, cx), Said::Escape => a.back(w, cx) })];
        for f in &form {
            listening.push(cx.subscribe_in(f, window, |a, f, e: &Said, w, cx| match e { Said::Changed => { a.picked_typing(f.entity_id()); a.corrected(cx) } Said::Here => a.pick_at(f.entity_id(), cx), Said::Enter => a.add_flights(w, cx), Said::Escape => if !a.fold_help(cx) { a.back(w, cx) } }));
        }
        Self { text, form, all: vec![], what: 0, at: 0, papers: vec![], source: vec![], trip: None, bad: None, _listening: listening }
    }
}

impl App_ {
    pub(super) fn go_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Add { return self.back(window, cx) }
        self.go(Page::Add, window, cx);
        window.focus(&self.adding.text.read(cx).focus.clone(), cx);
        window.request_virtual_keyboard();
    }
    fn understand(&mut self, text: &str, cx: &mut Context<Self>) {
        // Emptied by the app itself, after a file was read.
        if text.is_empty() && (!self.adding.papers.is_empty() || self.adding.all.is_empty()) { return }
        (self.adding.papers, self.adding.source) = (vec![], vec![]);
        self.found_flights(add::read_all(text, self.today), cx);
    }
    pub(super) fn pick_flights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            let paths = match picked.await { Ok(Ok(Some(p))) => p, Ok(Err(e)) => { log::error!("choosing a file: {e:#}"); return } _ => return };
            let _ = this.update_in(cx, |a, w, cx| a.read_files(paths, w, cx));
        }).detach();
    }
    /// Flights in emails, pages and documents, dropped here or chosen.
    pub(super) fn read_files(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) { self.read_then(paths, || (), window, cx) }
    /// What another app shared: the same, and then the folder with the copies goes.
    #[cfg(target_os = "android")]
    pub(super) fn read_shared(&mut self, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.read_then(crate::door::files(&folder), move || if let Err(e) = std::fs::remove_dir_all(&folder) { log::warn!("shared files: {e}") }, window, cx)
    }
    fn read_then(&mut self, paths: Vec<PathBuf>, then: impl FnOnce() + Send + 'static, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Add { self.go(Page::Add, window, cx) }
        let today = self.today;
        let reading = cx.background_executor().spawn(async move {
            let (mut papers, mut all, mut source) = (vec![], vec![], vec![]);
            for p in paths {
                if !std::fs::metadata(&p).is_ok_and(|m| m.is_file() && m.len() <= 50 << 20) { continue }
                let Ok(bytes) = std::fs::read(&p) else { continue };
                let found = add::read_file(&bytes, today);
                if found.is_empty() { continue }
                source.extend(found.iter().map(|_| papers.len())); all.extend(found);
                papers.push((p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), bytes));
            }
            then();
            (papers, all, source)
        });
        cx.spawn(async move |this, cx| {
            let (papers, all, source) = reading.await;
            let _ = this.update(cx, |a, cx| {
                let none = all.is_empty();
                (a.adding.papers, a.adding.source) = (papers, source);
                a.adding.text.update(cx, |f, cx| if !f.text().is_empty() { f.set("", cx) });
                a.found_flights(all, cx);
                if none { a.adding.bad = Some(tr("No bookings found.").into()) }
            });
        }).detach();
    }
    fn found_flights(&mut self, mut all: Vec<New>, cx: &mut Context<Self>) {
        // A number the user has flown before says where it goes.
        if let Ok(d) = &self.data { for f in &mut all { if let New::Flight(f) = f && f.from.is_empty() && f.to.is_empty() && !f.number.is_empty() && let Some((a, b)) = add::route(d, &f.number) { (f.from, f.to) = (a, b) } } }
        (self.adding.all, self.adding.at, self.adding.trip, self.adding.bad) = (all, 0, None, None);
        self.fill_form(cx);
    }
    fn blank(&self) -> New { match self.adding.what { 0 => New::Flight(Draft::default()), 3 => New::Stay(Stay::default()), w => New::Ride(Ride { bus: w == 2, ..Default::default() }) } }
    fn fill_form(&mut self, cx: &mut Context<Self>) {
        let mut d = self.adding.all.get(self.adding.at).cloned().unwrap_or_else(|| self.blank());
        for (f, t) in self.adding.form.iter().zip(d.parts()) { if f.read(cx).text() != t { f.update(cx, |f, cx| f.set(t, cx)) } }
        cx.notify();
    }
    fn corrected(&mut self, cx: &mut Context<Self>) {
        let blank = self.blank();
        let mut d = self.adding.all.get(self.adding.at).cloned().unwrap_or(blank.clone());
        for (f, t) in self.adding.form.iter().zip(d.parts()) { *t = f.read(cx).text().trim().to_string() }
        let a = &mut self.adding;
        if a.all.get(a.at) == Some(&d) || a.all.is_empty() && d == blank { return }
        // On another day it also arrives on another one than the ticket said.
        if let (New::Ride(new), Some(New::Ride(old))) = (&mut d, a.all.get(a.at)) && new.date != old.date { new.lands_on.clear() }
        match a.all.get_mut(a.at) { Some(x) => *x = d, None => a.all.push(d) }
        a.bad = None;
        // A friend was joined for what stood here before.
        if let (Some(Some(t)), Ok(d)) = (&a.trip, &self.data) && d.trip(t).is_some_and(|t| t.owner != ME) { a.trip = None }
        cx.notify();
    }
    /// The trip they go to: the chosen one, else one of those days.
    fn trip_for_new(&self) -> Option<String> {
        if let Some(t) = &self.adding.trip { return t.clone() }
        let d = self.data.as_ref().ok()?;
        let first = self.adding.all.iter().find_map(|n| n.check(d, self.today).ok().filter(|c| c.owner(d) == ME))?;
        add::trips(d, first.first()).into_iter().next()
    }
    /// All of them, or none.
    pub(super) fn add_flights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut ready = vec![];
        let Ok(d) = &self.data else { return };
        for (i, f) in self.adding.all.iter().enumerate() {
            match f.check(d, self.today) { Ok(r) => ready.push((r, self.adding.source.get(i).copied())), Err(e) => { (self.adding.at, self.adding.bad) = (i, Some(tr(e).to_string())); return self.fill_form(cx) } }
        }
        // Each belongs to a trip of its owner: the friends whose tickets the user bought have their own.
        let mut trips: BTreeMap<String, Option<String>> = [(ME.to_string(), self.trip_for_new())].into();
        let chosen = self.adding.trip.is_some();
        let mut before: BTreeMap<String, Date> = BTreeMap::new();
        let Some(s) = &mut self.store else { return };
        if ready.is_empty() { self.adding.bad = Some(tr("Enter something to add.").to_string()); return cx.notify() }
        let (mut undo, mut last): (Vec<Step>, _) = (vec![], None);
        // Those that are new, and those that only told more of one that was there.
        let (mut added, mut filled) = (vec![], 0);
        let done = ready.iter().try_for_each(|(r, from)| {
            // Read again each time: the second flight finds the trip and the booking of the first.
            let d = Data::from(s, self.folder.clone())?;
            let owner = r.owner(&d);
            let paper = |to: &str| -> Result<Vec<Step>> { match from.and_then(|i| self.adding.papers.get(i)) { Some((name, bytes)) => Ok(edit::add_paper(&d, to, &d.keep(bytes)?, name, bytes)), None => Ok(vec![]) } };
            // There already: it only gets what it lacks, and the document.
            if let Some(keep) = r.there(&d) {
                let mut steps = r.news(&d, keep)?;
                let to = steps.iter().find_map(|x| match x { Step::Set(i, f, v) if *i == keep.id && f == "booking" => v.as_str(), _ => None }).or(keep.text("booking")).unwrap_or(&keep.id).to_string();
                steps.extend(paper(&to)?.into_iter().filter(|x| !matches!(x, Step::Set(i, f, v) if d.get(i).and_then(|r| r.get(f)) == Some(v))));
                if steps.is_empty() { return Ok(()) }
                let mut back = edit::apply(s, &steps)?; back.append(&mut undo); undo = back;
                (filled, last) = (filled + 1, Some(keep.id.clone()));
                return Ok(())
            }
            // Tickets from long before or after are of another trip, unless the user has chosen one for all.
            if before.insert(owner.clone(), r.first()).is_some_and(|b| add::apart(b, r.first())) && !(chosen && owner == ME) { trips.insert(owner.clone(), (owner == ME).then(|| add::trips(&d, r.first()).into_iter().next()).flatten()); }
            let trip = trips.entry(owner).or_default();
            // The user joins a friend: on the same flight, or with one more in their trip.
            let with = trip.clone().filter(|t| d.trip(t).is_some_and(|t| t.owner != ME) && r.owner(&d) == ME);
            let friend = r.of_a_friend(&d).filter(|f| with.as_ref() == Some(&f.1.id));
            let (mut steps, id) = match (friend, &with) { (Some((f, t)), _) => r.join(&d, f, &t.id)?, (None, Some(t)) => { let mut x = r.steps(&d, Some(t))?; x.0.push(add::set(t, &format!("people/{ME}"), true.into())); x } _ => r.steps(&d, trip.as_deref())? };
            {
                // With the booking, for it is about all its flights. The friend's own booking is not the user's.
                let to = steps.iter().find_map(|x| match x { Step::Set(i, f, v) if *i == id && f == "booking" => v.as_str().map(String::from), _ => None }).unwrap_or(id.clone());
                steps.extend(paper(&to)?);
            }
            if with.is_none() { *trip = steps.iter().find_map(|x| match x { Step::Set(i, f, v) if *i == id && f == "trip" => v.as_str().map(String::from), _ => None }); }
            let mut back = edit::apply(s, &steps)?; back.append(&mut undo); undo = back;
            last = Some(id); added.push(r);
            anyhow::Ok(())
        });
        if let Err(e) = done {
            if let Err(e) = edit::apply(s, &undo) { log::error!("{e:#}") }
            self.adding.bad = Some(say("Something went wrong: {}", &[&format!("{e:#}")]));
            return self.reload(window, cx)
        }
        if last.is_none() { self.adding.bad = Some(tr("Already in your trips.").to_string()); return cx.notify() }
        let text = match added[..] { [] => tr("Missing details added.").to_string(), [r] => match r { Checked::Stay(_) => tr("Stay added."), Checked::Ride(_) => tr("Journey added."), _ => tr("Flight added.") }.into(), _ => say("{} items added.", &[&added.len().to_string()]) };
        let one = added.len() + filled == 1;
        (self.adding.all, self.adding.at, self.adding.trip, self.adding.bad, self.adding.papers, self.adding.source) = (vec![], 0, None, None, vec![], vec![]);
        self.adding.text.update(cx, |f, cx| f.set("", cx));
        self.fill_form(cx);
        window.focus(&self.focus.clone(), cx);
        self.reload(window, cx);
        // One flight is shown, several as their trip. Going back leads to where one was before adding.
        let to = match (one, last, trips.into_values().flatten().next()) { (true, Some(i), _) => Page::Item(i), (_, _, Some(t)) => Page::Trip(t), _ => Page::Trips };
        let before = self.past.pop();
        self.go(to, window, cx);
        self.past = before.into_iter().collect();
        self.say_done(text, undo, cx);
    }
    pub(super) fn add_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let a = &self.adding;
        let what = match a.all.get(a.at) { Some(New::Flight(_)) => 0, Some(New::Ride(r)) => if r.bus { 2 } else { 1 }, Some(New::Stay(_)) => 3, None => a.what };
        let staying = what == 3;
        let (names, hints) = if staying {
            ([tr("Name"), tr("City"), tr("Check-in"), tr("From (hour)"), tr("Check-out"), tr("Until (hour)"), tr("Address"), tr("Booking code")], ["", "", tr("1 March"), "15:00", tr("4 March"), "11:00", "", ""])
        } else if what > 0 {
            ([tr("Number"), tr("Day"), tr("From"), tr("To"), tr("Leaves at"), tr("Arrives at"), tr("Coach"), tr("Seat")], ["9600", tr("1 March"), "Milano Centrale", "Roma Termini", "9:05", "12:40", "3", "12A"])
        } else {
            ([tr("Flight number"), tr("Day"), tr("From"), tr("To"), tr("Leaves at"), tr("Lands at"), tr("Booking code"), tr("Seat")], ["AZ1234", tr("1 March"), "LIN", "JFK", "9:05", "12:40", "ABC123", "12A"])
        };
        for (f, h) in a.form.iter().zip(hints) { f.update(cx, |f, _| { f.ink = look.text; f.hint(h) }) }
        a.text.update(cx, |f, _| { f.ink = look.text; f.hint(tr("AZ1234 on 1 March, or a full email")) });
        let a_text_is_empty = a.text.read(cx).text().is_empty() && a.papers.is_empty();
        let (at, bad, all) = (a.at, a.bad.clone(), a.all.clone());
        let Ok(d) = &self.data else { return vec![] };
        let ready: Vec<_> = all.iter().map(|f| f.check(d, self.today)).collect();
        // Tickets are often bought for others.
        let whose = ready.get(at).and_then(|r| r.as_ref().ok()).map(|r| r.owner(d)).filter(|o| o != ME).map(|o| if o == UNNAMED { tr("Your name is not on this booking. It will be added to Friends and family.").to_string() } else { say("Your name is not on this booking. It will be added as a trip of {}.", &[&d.person(&o)]) });
        let mine = ready.iter().flatten().any(|r| r.owner(d) == ME);
        // Whether each is there already, and if so whether it tells anything new.
        let news: Vec<Option<bool>> = ready.iter().map(|r| { let r = r.as_ref().ok()?; let keep = r.there(d)?; Some(!a.papers.is_empty() || r.news(d, keep).is_ok_and(|s| !s.is_empty())) }).collect();
        let there: Vec<bool> = news.iter().map(Option::is_some).collect();
        let trips = ready.iter().flatten().find(|r| r.owner(d) == ME).filter(|_| mine).zip(self.data.as_ref().ok()).map(|(r, d)| add::trips(d, r.first()).into_iter().filter_map(|t| Some((t.clone(), d.trip(&t)?.name.clone()))).collect::<Vec<_>>()).unwrap_or_default();
        let chosen = self.trip_for_new();
        let friend = ready.iter().flatten().find_map(|r| { let (_, t) = r.of_a_friend(d)?; let who = std::iter::once(&t.owner).chain(&t.people).find(|p| *p != UNNAMED).map(|p| d.person(p)).unwrap_or_default(); Some((t.id.clone(), who, matches!(r, Checked::Flight(_)))) });
        let paste = self.pill(Button::Paste, tr("Paste"), false, look, |a, _, cx| if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) { a.adding.text.update(cx, |f, cx| f.set(&t, cx)) }, cx);
        let file = self.pill(Button::FromFile, tr("From a file"), false, look, |a, w, cx| a.pick_flights(w, cx), cx);
        let names_of = (!self.adding.papers.is_empty()).then(|| div().pt_2().flex().flex_col().text_xs().text_color(look.soft).children(self.adding.papers.iter().map(|p| div().truncate().child(p.0.clone()))));
        let say_it = card(look).child(self.input(tr("Enter a flight or paste a confirmation"), &self.adding.text, look)).child(div().pt_3().child(button_rows(None, vec![paste, file]))).children(names_of);
        let mut out = vec![self.come(0, say_it)];
        // Several flights in one text: one is on show, all are kept.
        if all.len() > 1 {
            out.push(self.heading(1, say("{} items", &[&all.len().to_string()]), look));
            let mut rows = vec![];
            for (i, f) in all.iter().enumerate() {
                let (called, route) = match f { New::Flight(f) => (f.number.clone(), if f.from.is_empty() { String::new() } else { format!("{} → {}", f.from, f.to) }), New::Ride(r) => (format!("{} {}", r.service, r.number).trim().into(), format!("{} → {}", r.from, r.to)), New::Stay(s) => (s.name.clone(), s.city.clone()) };
                let id = id_of(&Button::Pick(format!("new {i}")));
                let level = self.level(id);
                let note = match &ready[i] { _ if there[i] => tr("Already there").to_string(), Ok(r) => long_day(r.first()), Err(_) => tr("Something is missing").into() };
                rows.push(div().id(id).relative().px_3().py_2().rounded(px(12.)).border_1().border_color(mix_h(look.line, rgba(ORANGE).into(), if i == at { 1. } else { 0.6 * level.max(0.) })).bg(look.card).flex().items_center().gap_3().text_sm()
                    .child(touchable(id, cx.entity(), 12., look.wave)).child(div().relative().font_weight(FontWeight::BOLD).child(called)).child(div().relative().flex_1().min_w_0().truncate().child(route)).child(div().relative().text_color(look.soft).child(note))
                    .on_click(cx.listener(move |a, _, _, cx| { a.adding.at = i; a.fill_form(cx) })));
            }
            out.push(self.come(2, div().flex().flex_col().gap_2().children(rows)));
        }
        let helps = match what { 0 => [None, Some(Rich::Day), Some(Rich::Port), Some(Rich::Port), Some(Rich::Hour), Some(Rich::Hour), None, None], 3 => [Some(Rich::Place("stay")), None, Some(Rich::Day), Some(Rich::Hour), Some(Rich::Day), Some(Rich::Hour), None, None], w => { let at = Some(Rich::Place(if w == 1 { "train" } else { "bus" })); [None, Some(Rich::Day), at, at, Some(Rich::Hour), Some(Rich::Hour), None, None] } };
        let fields = self.adding.form.clone();
        let mut both = |i: usize, cx: &mut Context<Self>| { let ((a, x), (b, y)) = (self.rich(names[i], &fields[i], helps[i], look, cx), self.rich(names[i + 1], &fields[i + 1], helps[i + 1], look, cx)); div().child(div().flex().gap_3().child(a.flex_1().min_w_0()).child(b.flex_1().min_w_0())).children(x).children(y) };
        let [one, two, three, four] = [both(0, cx), both(2, cx), both(4, cx), both(6, cx)];
        // Codes are not for everyone: the airport is named below them.
        let named = all.get(at).and_then(|f| match f { New::Flight(f) => Some([&f.from, &f.to].map(|c| tripview_core::airports::airport(&c.to_uppercase()).map(|a| format!("{}, {}", a.city, a.name)).unwrap_or_default())), _ => None }).filter(|n| n.iter().any(|n| !n.is_empty()));
        let ends = named.map(|n| div().pt_1().flex().gap_3().text_xs().text_color(look.soft).children(n.map(|n| div().flex_1().min_w_0().child(n))));
        // The day with its year and weekday, for a text often says neither.
        let on = ready.get(at).and_then(|r| r.as_ref().ok()).map(|r| { let year = |d: Date| format!("{} {}", long_day(d), d.year()); match r { Checked::Flight(r) => year(r.date), Checked::Ride(r) => year(r.first), Checked::Stay(r) => format!("{} – {} · {}", year(r.first), year(r.last), count((r.last - r.first).get_days() as usize, "night")) } }).map(|t| div().pt_1().text_xs().text_color(look.soft).child(t));
        // What was read besides, and is kept too.
        let besides = all.get(at).and_then(|n| match n { New::Stay(s) => Some([(s.guests > 0).then(|| count(s.guests as usize, "guest")), (s.rooms > 0).then(|| count(s.rooms as usize, "room")), (!s.phone.is_empty()).then(|| s.phone.clone()), s.price.as_ref().map(|p| format!("{} {}", p.0, p.1))].into_iter().flatten().collect::<Vec<_>>().join(" · ")),
            New::Ride(r) => Some([r.company.clone(), r.service.clone(), r.code.clone(), r.price.as_ref().map(|p| format!("{} {}", p.0, p.1)).unwrap_or_default(), r.riders.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", ")].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ")),
            New::Flight(f) => Some((!f.boarding.is_empty()).then(|| say("Boarding at {}", &[&f.boarding])).into_iter().chain(f.riders.iter().map(|(n, s)| format!("{n} {}", if f.riders.len() > 1 { s.as_str() } else { "" }).trim().to_string())).collect::<Vec<_>>().join(" · ")) }).filter(|t| !t.is_empty())
            .map(|t| div().pt_2().text_xs().text_color(look.soft).child(t));
        let form = card(look).on_key_down(cx.listener(|a, k: &KeyDownEvent, w, cx| if k.keystroke.key == "tab" {
            let n = a.adding.form.len();
            if let Some(i) = a.adding.form.iter().position(|f| f.read(cx).focus.is_focused(w)) { let to = if k.keystroke.modifiers.shift { (i + n - 1) % n } else { (i + 1) % n }; let to = a.adding.form[to].clone(); w.focus(&to.read(cx).focus.clone(), cx); a.pick_at(to.entity_id(), cx); cx.stop_propagation() }
        }));
        let form = if staying { form.child(one).child(two).child(three).children(on).child(four).children(besides) }
            else { form.child(one).children(on).child(two).children(ends).child(three).child(four).children(besides) };
        // What was read says itself what it is. By hand, one chooses.
        if all.is_empty() || all.len() == 1 && a_text_is_empty {
            let which = self.choice(BY_HAND.iter().enumerate().map(|(i, n)| (*n, i == what)).collect(), look, |a, i, _, cx| { a.adding.what = i; (a.adding.all, a.adding.at, a.adding.trip, a.adding.bad) = (vec![], 0, None, None); a.fill_form(cx) }, cx);
            out.push(self.come(3, div().pt_3().child(which)));
        } else { out.push(self.heading(3, tr(BY_HAND[what]).to_string(), look)) }
        out.push(self.come(4, form));
        // A friend is on it too: one flight for both, or each their own.
        let joined = friend.as_ref().is_some_and(|f| chosen.as_ref() == Some(&f.0));
        if let Some((trip, name, flight)) = friend {
            let known = !name.is_empty();
            let who = if known { name } else { tr("A friend").to_string() };
            let own = self.pill(Button::Pick("keep my own".into()), tr("Keep my own trip"), !joined, look, |a, _, cx| { a.adding.trip = None; cx.notify() }, cx);
            let join = self.pill(Button::Pick("join them".into()), &if known { say("Join {}'s trip", &[&who]) } else { tr("Join their trip").to_string() }, joined, look, move |a, _, cx| { a.adding.trip = Some(Some(trip.clone())); cx.notify() }, cx);
            let text = say(if flight { "{} is on this flight too" } else { "{} is on this journey too" }, &[&who]);
            out.push(self.come(8, card(look).mt_3().child(div().pb_3().font_weight(FontWeight::BOLD).child(text)).child(button_rows(None, vec![own, join]))));
        }
        if !trips.is_empty() && !joined {
            out.push(self.heading(5, tr("Trip").to_string(), look));
            let mut picks = vec![];
            for (id, name) in trips.into_iter().map(|(i, n)| (Some(i), n)).chain([(None, tr("A new trip").to_string())]) {
                let on = chosen == id;
                picks.push(self.pill(Button::Pick(format!("trip {id:?}")), &name, on, look, move |a, _, cx| { a.adding.trip = Some(id.clone()); cx.notify() }, cx));
            }
            out.push(self.come(6, button_rows(None, picks)));
        }
        let new = there.iter().filter(|t| !**t).count();
        let text = if new == 0 && !there.is_empty() { tr("Add missing details").to_string() } else if new > 1 { say("Add {} items", &[&new.to_string()]) } else { match what { 0 => tr("Add the flight"), 3 => tr("Add the stay"), _ => tr("Add the journey") }.to_string() };
        let keep = self.pill(Button::AddFlights, &text, true, look, |a, w, cx| a.add_flights(w, cx), cx);
        let bad = bad.or_else(|| there.get(at).is_some_and(|t| *t).then(|| tr(if news[at] == Some(true) { "Already in your trips. Only missing details will be added." } else { "Already in your trips." }).to_string()));
        out.push(self.come(7, div().pt_2().flex().flex_col().gap_2().children(whose.map(|w| div().text_sm().text_color(look.soft).child(w))).children(bad.map(|b| div().text_sm().text_color(rgb(0xe11d48)).child(b))).child(keep)));
        out
    }
}
