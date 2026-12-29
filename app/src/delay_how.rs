//! How the delay of a flight is worked out, in drawings with its own numbers: what is not known is drawn empty, never made up. Every reason that is looked at is there, also those that cannot apply to this flight, which say so. The sums are in `delays.rs`.
use super::*;
use crate::delays::{self, AHEAD, ANOTHER, LEAST, NEAR, OLD};
use serde_json::Value;
use tripview_core::airports::{self, Airport};

/// The room for the sign on the left of a lane, and for the number on its right.
const LEFT: f32 = 26.;
const RIGHT: f32 = 64.;
const LANE: f32 = 38.;

fn clock(t: i64, zone: &str) -> String { jiff::Timestamp::from_second(t).ok().zip(jiff::tz::TimeZone::get(zone).ok()).map(|(t, z)| t.to_zoned_datetime(z).strftime("%H:%M").to_string()).unwrap_or_default() }
fn amber(look: Look) -> Hsla { late_colour(5, look) }
fn green(look: Look) -> Hsla { late_colour(0, look) }
fn at_(f: f32) -> gpui::DefiniteLength { relative(f.clamp(0., 1.)) }

/// A time line: from when until when it goes.
#[derive(Clone, Copy)]
struct Axis { from: i64, to: i64 }
impl Axis {
    /// With some room on both sides.
    fn of(times: impl Iterator<Item = i64>, plan: i64) -> Self {
        let (a, z) = times.fold((plan, plan), |x, t| (x.0.min(t), x.1.max(t)));
        let room = ((z - a) / 12).max(600);
        Self { from: a - room, to: z + room }
    }
    fn at(&self, t: i64) -> f32 { ((t - self.from) as f32 / (self.to - self.from).max(1) as f32).clamp(0., 1.) }
    fn bar(&self, a: i64, z: i64, colour: Hsla) -> Div { bar(self.at(a), self.at(z), colour) }
}
fn bar(a: f32, z: f32, colour: Hsla) -> Div { div().absolute().bottom(px(5.)).h(px(10.)).left(at_(a)).w(at_((z - a).max(0.008))).rounded(px(4.)).bg(colour) }
/// One line of a drawing: a sign, what lies on the track with words over it, and a number. `plan`: where the plan is.
fn lane(sign: &'static str, words: &str, plan: Option<f32>, on: Vec<Div>, right: (String, Hsla), look: Look) -> Div { lane_of(icon(sign, 17., look.soft).into_any_element(), words, plan, on, right, look) }
fn lane_of(sign: AnyElement, words: &str, plan: Option<f32>, on: Vec<Div>, right: (String, Hsla), look: Look) -> Div {
    div().h(px(LANE)).flex().items_center()
        .child(div().flex_none().w(px(LEFT)).child(sign))
        .child(div().relative().flex_1().min_w_0().h_full()
            .child(div().absolute().left_0().right_0().bottom(px(9.5)).h(px(1.)).bg(look.line))
            .children(plan.map(|p| div().absolute().top_0().bottom_0().left(at_(p)).w(px(2.)).bg(rgba(BLUE)).opacity(0.7)))
            .children(on)
            .when(!words.is_empty(), |e| e.child(div().absolute().top(px(3.)).left(px(6.)).right_0().text_xs().text_color(look.soft).truncate().child(words.to_string()))))
        .child(div().flex_none().w(px(RIGHT)).pl_2().flex().justify_end().text_sm().font_weight(FontWeight::BOLD).text_color(right.1).child(right.0))
}
/// The hour of the plan, under its line.
fn foot(p: f32, text: String, look: Look) -> Div {
    div().h(px(18.)).flex().child(div().flex_none().w(px(LEFT))).child(div().relative().flex_1().child(div().absolute().left(at_(p)).w(px(0.)).flex().justify_center().child(div().flex_none().whitespace_nowrap().text_xs().text_color(mix(BLUE, 0x8db4ffff, look.night)).child(text)))).child(div().flex_none().w(px(RIGHT)))
}
/// What a source comes to: minutes, "+?" where it speaks for a delay but not for how long, a tick where it does not, a dash where it is silent.
fn worth(of: &[&delays::Reason], known: bool, look: Look) -> Div {
    let e = div().flex_none().flex().items_center().text_sm().font_weight(FontWeight::BOLD);
    if let Some(m) = of.iter().filter_map(|r| r.least).max() { return e.text_color(late_colour(m, look)).child(format!("+{}", length(m as u64))) }
    if !of.is_empty() { return e.text_color(amber(look)).child("+?") }
    if known { e.child(icon("check", 18., green(look))) } else { e.text_color(look.soft).child("–") }
}
fn part(sign: &'static str, name: &str, who: &str, worth: Div, inside: Vec<Div>, look: Look) -> AnyElement {
    div().mt_4().pt_3().border_t_1().border_color(look.line).flex().flex_col()
        .child(div().pb_1().flex().items_center().gap_2().child(icon(sign, 18., look.text)).child(div().font_weight(FontWeight::BOLD).child(name.to_string())).child(div().flex_1().min_w_0().truncate().text_xs().text_color(look.soft).child(who.to_string())).child(worth))
        .children(inside).into_any_element()
}
/// A rule: what counts, or what does not.
fn chip(text: String, counts: bool, look: Look) -> Div {
    div().flex_none().h(px(22.)).px_2().rounded_full().border_1().border_color(look.line).flex().items_center().gap_1().text_xs().text_color(look.soft).child(icon(if counts { "check" } else { "close" }, 12., if counts { green(look) } else { late_colour(15, look) })).child(text)
}
fn chips(all: Vec<Div>) -> Div { div().pt_2().flex().flex_wrap().gap_1().children(all) }

/// What it is called, and that it cannot be for this flight.
fn not_for(name: &str) -> String { format!("{name} · {}", tr("not applicable")) }

/// The weather that counts: its sign, its name, and by which words of `delays.rs` and `weather.rs` it is told.
const SKY: [(&str, &str, &[&str]); 7] = [("bolt", "Thunderstorm", &["Thunderstorm"]), ("snow", "Freezing rain", &["Freezing rain", "Drizzle"]), ("snow", "Snow", &["Snow", "Snow showers"]), ("cloud", "Fog", &["Fog"]), ("cloud", "Very low clouds", &["Very low clouds"]), ("wind", "Strong wind", &["Strong wind"]), ("drop", "Heavy rain", &["Rain", "Showers"])];

impl App_ {
    pub(super) fn how_late(&self, item: &str, look: Look, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let d = self.data.as_ref().ok()?;
        let (r, now) = (d.get(item)?, jiff::Timestamp::now());
        let (from, to) = (d.airport(r.text("from")?)?, d.airport(r.text("to")?)?);
        let plan = |k: &str| r.moment(k).filter(|m| !m.day_only).and_then(|m| m.instant()).map(|t| t.as_second());
        let (leaves, lands) = (plan("departs"), plan("arrives"));
        let why = delays::reasons(d, r, now);
        let of = |p: &[&str]| why.iter().filter(|w| p.contains(&w.part)).collect::<Vec<_>>();
        let said = d.get(&delays::id(item)).and_then(|a| a.get("answer")).cloned().unwrap_or_default();
        let fresh = |what: &str| Some(&said[what]).filter(|v| v["asked"].as_i64().is_some_and(|t| now.as_second() - t < OLD));
        let mut out = vec![Self::together(&why, ["plane", "boards", "notices", "held", "forecast", "warnings"].iter().any(|w| fresh(w).is_some()), look)];

        let plane = fresh("plane").filter(|p| p["tail"].as_str() == r.text("registration"));
        out.push(part("flight", tr("The plane"), "adsb.lol", worth(&of(&["plane"]), plane.is_some(), look), self.plane_way(plane, leaves, from, look, cx), look));

        let boards = fresh("boards");
        let both = div().flex().gap_4().children([("from", from, "takeoff"), ("to", to, "landing")].map(|(end, port, sign)| Self::queue(boards.map(|b| &b[end]), end == "from", port, sign, look)));
        out.push(part("clock", tr("Queues"), "SkyLink", worth(&of(&["boards"]), boards.is_some_and(|b| b["from"].is_object() || b["to"].is_object()), look), vec![both], look));

        let on = weather::wanted(d);
        let notices = fresh("notices");
        let ends = [("from", from, leaves, "takeoff"), ("to", to, lands, "landing")].into_iter().filter_map(|(end, port, at, sign)| Some(Self::closures(notices.map(|n| &n[end]), &said, port, at?, sign, on, look))).flatten().collect();
        out.push(part("warning", tr("Notices"), "NOTAM · SkyLink", worth(&of(&["notices"]), notices.is_some(), look), ends, look));

        if !(delays::american(from) || delays::american(to)) {
            let none = div().flex_none().text_xs().text_color(look.soft).child(tr("not applicable"));
            out.push(part("person", tr("Air traffic"), "FAA", none, vec![lane("flight", &not_for(&format!("{} → {}", from.code, to.code)), None, vec![], (String::new(), look.soft), look)], look));
        } else {
            let held = fresh("held");
            let mut lanes = vec![];
            for h in held.and_then(|h| h["all"].as_array()).into_iter().flatten() {
                let at = h["at"].as_str().unwrap_or_default();
                let right = h["average"].as_i64().or(h["least"].as_i64()).map(|m| length(m as u64)).unwrap_or_default();
                match (leaves, h["until"].as_i64()) {
                    (Some(l), Some(u)) => { let x = Axis::of([now.as_second(), u].into_iter(), l); lanes.push(lane("warning", at, Some(x.at(l)), vec![x.bar(now.as_second(), u.min(l), look.soft), x.bar(l.min(u), u, late_colour((u - l) / 60, look))], (clock(u, from.zone), look.text), look)); lanes.push(foot(x.at(l), clock(l, from.zone), look)) }
                    _ => lanes.push(lane("warning", at, None, vec![bar(0., 1., amber(look).opacity(0.5))], (right, look.text), look)),
                }
            }
            if lanes.is_empty() { lanes.push(lane("flight", &format!("{} → {}", from.code, to.code), None, held.map(|_| bar(0., 1., green(look).opacity(0.5))).into_iter().collect(), (String::new(), look.soft), look)) }
            out.push(part("person", tr("Air traffic"), "FAA", worth(&of(&["held"]), held.is_some(), look), lanes, look));
        }

        let known = on && (fresh("forecast").is_some() || fresh("warnings").is_some());
        let sky = of(&["here", "there", "way"]);
        // Each kind of weather at both ends, and the two that lie on the way. The forecast for airports knows low clouds, the other one heavy rain.
        let taf = |port: &Airport| fresh("forecast").is_some_and(|f| f["all"][port.code].is_array());
        let other = |k: &str, when: [&str; 2]| r.text(k).zip(when.iter().find_map(|w| r.moment(w))).is_some_and(|(p, m)| weather::is_told(d, p, &m, now));
        let ends = [("here", taf(from), other("from", ["departs_expected", "departs"])), ("there", taf(to), other("to", ["arrives_expected", "arrives"]))];
        let cell = |inside: AnyElement| div().flex_none().w(px(64.)).h(px(26.)).flex().items_center().justify_center().child(inside);
        let word = |w: &'static str| div().text_xs().text_color(look.soft).child(w).into_any_element();
        let mark = |bad: bool, known: bool| if bad { icon("warning", 18., amber(look)).into_any_element() } else if known { icon("check", 16., green(look)).into_any_element() } else { word("–") };
        let line = |sign: &'static str, name: &str, cells: [AnyElement; 3]| div().flex().items_center().border_t_1().border_color(look.line).child(div().flex_none().w(px(LEFT)).child(icon(sign, 16., look.soft))).child(div().flex_1().min_w_0().truncate().text_sm().child(name.to_string())).children(cells.map(cell));
        let head = |port: &Airport, t: Option<i64>| div().flex_none().w(px(64.)).flex().flex_col().items_center().text_sm().font_weight(FontWeight::BOLD).child(port.code).child(div().text_xs().font_weight(FontWeight::NORMAL).text_color(look.soft).child(t.map(|t| clock(t, port.zone)).unwrap_or_default()));
        let mut way = vec![div().pb_1().flex().items_center().child(div().flex_1()).child(head(from, leaves)).child(cell(icon("flight", 18., look.soft).into_any_element())).child(head(to, lands))];
        for (sign, name, words) in SKY {
            let [a, z] = ends.map(|(p, taf, other)| {
                let bad = sky.iter().any(|w| w.part == p && words.iter().any(|n| w.text.starts_with(tr(n))) && !(name == "Heavy rain" && w.text.starts_with(tr("Snow showers"))));
                let silent = taf && name == "Heavy rain" || !taf && other && name == "Very low clouds";
                if silent && !bad { word("·") } else { mark(bad, on && (taf || other)) }
            });
            way.push(line(sign, tr(name), [a, word("·"), z]));
        }
        let aloft = fresh("warnings").filter(|_| on);
        for (name, kind) in [("Volcanic ash", "VA"), ("Tropical cyclone", "TC")] {
            let bad = aloft.and_then(|w| w["all"].as_array()).is_some_and(|a| a.iter().any(|w| w["kind"] == kind));
            way.push(line("warning", tr(name), [word("·"), mark(bad, aloft.is_some()), word("·")]));
        }
        let who = if on { "Aviation Weather Center · Open-Meteo" } else { tr("off") };
        out.push(part("cloud", tr("Weather"), who, worth(&sky, known, look), way, look));

        // How late one's own flights left from there, against the quarter of an hour from which on it is said.
        let usual = r.text("from").and_then(|p| d.usually_late(p, true));
        let most = usual.unwrap_or(0).max(30) as f32;
        let mine = lane("person", from.code, Some(15. / most), usual.map(|m| bar(0., m.max(0) as f32 / most, if m >= 15 { amber(look) } else { green(look).opacity(0.6) })).into_iter().collect(), (usual.map(|m| length(m.max(0) as u64)).unwrap_or("–".into()), look.text), look);
        out.push(part("person", tr("Your flights"), "TripView", worth(&of(&["own"]), usual.is_some(), look), vec![mine, foot(15. / most, length(15), look), chips(vec![chip(format!("≥ {}", count(3, "flight")), true, look)])], look));
        out.push(Self::rhythm(delays::left(r, now), delays::american(from) || delays::american(to), on, look));
        Some(out)
    }
    /// All reasons side by side, from the plan on: they are not added up, the longest counts.
    fn together(why: &[delays::Reason], known: bool, look: Look) -> AnyElement {
        let most = why.iter().filter_map(|w| w.least).max();
        let whole = most.unwrap_or(30).max(1) as f32 * 1.08;
        let mut first = true;
        let lanes: Vec<Div> = why.iter().map(|w| {
            let wins = w.least.is_some() && w.least == most && std::mem::take(&mut first);
            let ink = if wins { late_colour(w.least.unwrap_or(0), look) } else { look.soft };
            lane(w.sign, &w.text, Some(0.), w.least.map(|m| bar(0., m as f32 / whole, if wins { ink } else { ink.opacity(0.4) })).into_iter().collect(), (w.least.map_or("+?".into(), |m| format!("+{}", length(m as u64))), ink), look)
        }).collect();
        let sum = match most { Some(m) => div().text_2xl().text_color(late_colour(m, look)).child(format!("≥ {}", length(m as u64))), None if why.is_empty() && !known => div().text_2xl().text_color(look.soft).child("–"), None if why.is_empty() => div().child(icon("check", 26., green(look))), None => div().text_2xl().text_color(amber(look)).child("+?") };
        div().flex().flex_col()
            .child(div().pb_1().flex().items_center().justify_between().font_weight(FontWeight::BOLD).child(tr("The longest counts")).child(sum))
            .children(lanes).child(chips(vec![chip(format!("< {}", length(LEAST as u64)), false, look), chip("A + B".into(), false, look), chip("max(A, B)".into(), true, look)])).into_any_element()
    }
    /// What the plane has to do before it can leave: each step begins where the one before it ends.
    fn plane_way(&self, p: Option<&Value>, leaves: Option<i64>, from: &Airport, look: Look, cx: &mut Context<Self>) -> Vec<Div> {
        let steps: Vec<(&str, &str, &str, i64, i64)> = p.and_then(|p| p["way"].as_array()).into_iter().flatten().filter_map(|s| Some((s[0].as_str()?, s[1].as_str()?, s[2].as_str()?, s[3].as_i64()?, s[4].as_i64()?))).collect();
        // `n`: which step, for the same may come twice. `here`: at the airport the flight leaves from.
        let mut sign = |n: usize, s: &str, here: bool| {
            let (sign, text) = match s {
                "fly" => ("flight", tr("The flight of the plane before yours. It cannot land sooner: a straight line, at 900 km/h or more.")),
                "turn" if here => ("sync", tr("Turnaround: passengers off, cleaning, fuel, passengers on, and out to the runway. Counted as fast as it usually gets for this type of plane.")),
                "turn" => ("sync", tr("It goes elsewhere first: it has to turn around there before it flies to you.")),
                "taxi" => ("takeoff", tr("From the gate to the runway. It is taken off again, for your time is that of leaving the gate.")),
                _ => ("clock", tr("When it can leave the gate, at the earliest. What lies past the blue line is the delay.")),
            };
            self.hint(&format!("{n} {s}"), sign, text, look, cx)
        };
        let rules = chips(vec![chip(format!("> {}", length(ANOTHER as u64)), false, look), chip(format!("< {}", length(LEAST as u64)), false, look)]);
        let (Some(plan), Some(last)) = (leaves, steps.last()) else {
            // The same steps, empty.
            let mut n = 0;
            let empty = [("fly", 0.05, 0.4), ("turn", 0.4, 0.8), ("taxi", 0.68, 0.8), ("ready", 0.5, 0.68)].map(|(s, a, z)| lane_of({ n += 1; sign(n, s, true) }, if s == "ready" { tr("Ready") } else { "" }, Some(0.5), vec![bar(a, z, look.line)], ("–".into(), look.soft), look));
            return empty.into_iter().chain([foot(0.5, leaves.map(|t| clock(t, from.zone)).unwrap_or_default(), look), rules]).collect();
        };
        let ready = last.3;
        // What lies long before is cut: only its end matters.
        let x = Axis::of(steps.iter().flat_map(|s| [s.3.max(plan - 6 * 3600), s.4]), plan);
        let blue: Hsla = mix(BLUE, 0x8db4ffff, look.night);
        let mut out: Vec<Div> = steps.iter().enumerate().map(|(n, (s, a, b, t, z))| {
            let (words, colour, right) = match *s {
                "fly" => (format!("{a} → {b}"), blue, clock(*z, from.zone)),
                "turn" => (a.to_string(), look.soft, format!("+{}", length(((z - t) / 60) as u64))),
                _ => (a.to_string(), look.soft.opacity(0.45), format!("−{}", length(((z - t) / 60) as u64))),
            };
            lane_of(sign(n + 1, s, *a == from.code), &words, Some(x.at(plan)), vec![x.bar(*t, *z, colour)], (right, look.text), look)
        }).collect();
        let late = (ready - plan).div_euclid(60);
        let counts = (LEAST..=ANOTHER).contains(&late);
        let ink = if counts { late_colour(late, look) } else if late > ANOTHER { look.soft } else { green(look) };
        let gap = x.bar(plan.min(ready), plan.max(ready), if late > 0 { ink } else { ink.opacity(0.35) });
        let dot = div().absolute().bottom(px(3.)).left(at_(x.at(ready))).ml(px(-7.)).size(px(14.)).rounded_full().bg(ink);
        out.push(lane_of(sign(0, "ready", true), tr("Ready"), Some(x.at(plan)), vec![gap, dot], (clock(ready, from.zone), ink), look));
        out.push(foot(x.at(plan), format!("{} {}", tr("Planned"), clock(plan, from.zone)), look));
        out.push(rules);
        out
    }
    /// How late the flights of the last two hours are, a bar for each tenth of them, from the least late on. The first tenth is left out: from the second on they wait at least so much.
    /// `q`: empty where fewer than ten flights say nothing, none where nobody was asked.
    fn queue(q: Option<&Value>, leaving: bool, port: &Airport, sign: &'static str, look: Look) -> Div {
        const HIGH: f32 = 72.;
        let few = q.is_some_and(|q| q.is_null());
        let q = q.filter(|q| q.is_object());
        let number = |k: &str| q.and_then(|q| q[k].as_i64());
        let tenths: Vec<i64> = q.and_then(|q| q["tenths"].as_array()).into_iter().flatten().filter_map(Value::as_i64).collect();
        let (least, average) = (number("least"), number("average"));
        // A few very late ones are cut at the top.
        let most = [30, average.unwrap_or(0) * 5 / 4, least.unwrap_or(0) * 5 / 4, tenths.get(8).copied().unwrap_or(0)].into_iter().max().unwrap_or(30).max(1) as f32;
        let up = |m: i64| HIGH * (m as f32 / most).clamp(0., 1.);
        let (by_least, by_average) = (leaving && least.is_some_and(|m| m >= LEAST), average.is_some_and(|m| m >= 30));
        let bars = (0..10).map(|n| { let m = tenths.get(n).copied(); div().flex_1().h(px(m.map_or(6. + 5. * n as f32, up).max(2.))).rounded_t(px(2.)).bg(match m { None => look.line, Some(_) if n == 0 && leaving => look.line, Some(m) => late_colour(m, look).opacity(0.75) }) });
        let line = |m: i64, c: Hsla| div().absolute().left_0().right_0().bottom(px(up(m))).h(px(2.)).bg(c);
        let fact = |text: String, on: bool| div().flex().items_center().justify_between().text_xs().text_color(if on { look.text } else { look.soft }).when(on, |e| e.font_weight(FontWeight::BOLD)).child(text);
        let show = |m: Option<i64>| m.map_or("–".into(), |m| length(m as u64));
        div().flex_1().min_w_0().flex().flex_col().gap_1()
            .child(div().flex().items_center().gap_1().text_sm().font_weight(FontWeight::BOLD).child(icon(sign, 16., look.soft)).child(port.code).child(div().flex_1()).child(div().text_xs().text_color(look.soft).child(number("flights").map_or(if few { "< 10" } else { "–" }.to_string(), |n| n.to_string()))).child(icon("flight", 12., look.soft)))
            .child(div().relative().h(px(HIGH)).flex().items_end().gap(px(3.)).overflow_hidden().border_b_1().border_color(look.line).children(bars)
                .children(least.filter(|_| leaving).map(|m| line(m, rgba(BLUE).into()))).children(average.map(|m| line(m, look.soft))))
            .when(leaving, |e| e.child(fact(format!("9/10 ≥ {}", show(least)), by_least).child(div().size(px(8.)).rounded_full().bg(rgba(BLUE)))))
            .child(fact(format!("{} {}", tr("Average"), show(average)), by_average).child(div().size(px(8.)).rounded_full().bg(look.soft)))
            .child(chips(if leaving { vec![chip(format!("9/10 ≥ {}", length(LEAST as u64)), true, look)] } else { vec![chip(format!("{} ≥ {}", tr("Average"), length(30)), true, look)] }))
    }
    /// The airport and its long runways around the hour of the plan: open, or closed from when until when.
    fn closures(all: Option<&Value>, said: &Value, port: &Airport, plan: i64, sign: &'static str, weather: bool, look: Look) -> Vec<Div> {
        let all: Option<Vec<&Value>> = all.map(|a| a.as_array().into_iter().flatten().collect());
        let x = Axis { from: plan - 3 * 3600, to: plan + 3 * 3600 };
        let red = late_colour(15, look);
        let row = |sign: &'static str, name: String, kind: &str, only: Option<&str>| {
            let Some(all) = &all else { return lane(sign, &name, Some(0.5), vec![bar(0., 1., look.line)], ("–".into(), look.soft), look) };
            let mine: Vec<(i64, i64, bool)> = all.iter().filter(|n| n["kind"] == kind && only.is_none_or(|o| n["name"] == o)).filter_map(|n| Some((n["from"].as_i64()?, n["until"].as_i64()?, n["sure"] == true))).collect();
            let vague = all.iter().any(|n| n["kind"] == kind && n["at_times"] == true);
            let shut = mine.iter().filter(|n| n.0 <= plan && n.1 > plan).max_by_key(|n| if n.2 { n.1 } else { i64::MAX });
            let mut on = vec![bar(0., 1., green(look).opacity(0.35))];
            on.extend(mine.iter().filter(|n| n.0 < x.to && n.1 > x.from).map(|n| x.bar(n.0, n.1, if n.2 { red } else { red.opacity(0.55) })));
            let right = match shut { Some(n) if n.2 => (format!("→ {}", clock(n.1, port.zone)), red), Some(_) => ("→ ?".into(), red), None if vague => ("?".into(), amber(look)), None => (tr("Open").to_string(), look.soft) };
            lane(sign, &name, Some(0.5), on, right, look)
        };
        let mut out = vec![row(sign, port.code.into(), "closed", None)];
        out.extend(airports::about(port.code).into_iter().flat_map(|a| a.runways).filter(|w| w.metres >= 1500).map(|w| row("more", w.name.into(), "runway", Some(w.name))));
        let leaving = sign == "takeoff";
        // What else could be announced, each with its line: green where nothing is, amber where it matters for this flight, pale where the weather makes it harmless.
        let foreseen = said["forecast"]["all"][port.code].is_array();
        for (kind, sign, called) in [("strike", "person", "Strike")].into_iter().chain(delays::OTHERS) {
            let called = tr(called);
            let Some(all) = &all else { out.push(row(sign, called.into(), kind, None)); continue };
            // One lands by an ILS, and is freed of ice before one leaves.
            if kind == "ils" && leaving || kind == "deice" && !leaving { out.push(lane(sign, &not_for(called), Some(0.5), vec![], (String::new(), look.soft), look)); continue }
            let mut names: Vec<&str> = all.iter().filter(|n| n["kind"] == kind).map(|n| n["name"].as_str().unwrap_or_default()).collect(); names.sort(); names.dedup();
            if names.is_empty() { out.push(lane(sign, called, Some(0.5), vec![bar(0., 1., green(look).opacity(0.35))], ("OK".into(), look.soft), look)) }
            for name in names {
                let mine: Vec<&Value> = all.iter().copied().filter(|n| n["kind"] == kind && n["name"] == name).collect();
                let then = mine.iter().any(|n| n["at_times"] == true || n["from"].as_i64().is_some_and(|a| a <= plan) && n["until"].as_i64().is_some_and(|z| z > plan));
                let counts = delays::counts(said, kind, leaving, port.code, plan);
                let words = format!("{called} {name}").trim().to_string();
                let (words, right, ink) = if !then { (words, "OK", look.soft.opacity(0.4)) } else if counts { (words, "+?", amber(look)) } else if foreseen { (not_for(&words), "", look.soft.opacity(0.4)) } else if !weather { (format!("{words} · {}: {}", tr("Weather"), tr("off")), "–", look.soft.opacity(0.4)) } else { (words, "–", look.soft.opacity(0.4)) };
                let bars = mine.iter().map(|n| x.bar(n["from"].as_i64().unwrap_or(x.from), n["until"].as_i64().unwrap_or(x.to), ink)).collect();
                out.push(lane(sign, &words, Some(0.5), bars, (right.into(), if right == "+?" { ink } else { look.soft }), look))
            }
        }
        out.push(foot(0.5, clock(plan, port.zone), look));
        out
    }
    /// When each source is looked at, in the six hours before, and where one is now.
    fn rhythm(left: Option<i64>, american: bool, sky: bool, look: Look) -> AnyElement {
        let f = |before: i64| 1. - before as f32 / AHEAD as f32;
        let here = left.filter(|l| (0..=AHEAD).contains(l)).map(f);
        let blue: Hsla = mix(BLUE, 0x8db4ffff, look.night);
        let ticks = |from: i64, every: i64| (0..=from / every).map(|n| f(from - n * every)).filter(|t| *t < 0.999).collect::<Vec<_>>();
        let row = |sign, name: &str, ticks: Vec<f32>, right: String| lane(sign, name, here, ticks.into_iter().map(|t| div().absolute().bottom(px(5.)).left(at_(t)).w(px(4.)).h(px(10.)).rounded(px(2.)).bg(blue)).collect(), (right, look.soft), look);
        let mark = |t: f32, s: String| div().absolute().left(at_(t)).w(px(0.)).flex().justify_center().child(div().flex_none().whitespace_nowrap().text_xs().text_color(look.soft).child(s));
        let marks = |all: Vec<Div>| div().h(px(18.)).flex().child(div().flex_none().w(px(LEFT))).child(div().relative().flex_1().children(all)).child(div().flex_none().w(px(RIGHT)));
        let mut all: Vec<Div> = here.map(|h| marks(vec![mark(h.clamp(0.05, 0.95), tr("Now").into())])).into_iter().collect();
        all.push(row("flight", "adsb.lol", ticks(AHEAD, 900), length(15)));
        all.push(if american { row("person", "FAA", ticks(AHEAD, 1200), length(20)) } else { row("person", &not_for("FAA"), vec![], String::new()) });
        all.push(if sky { row("cloud", "Aviation Weather Center", ticks(AHEAD, 3600), length(60)) } else { row("cloud", &format!("Aviation Weather Center · {}", tr("off")), vec![], String::new()) });
        all.push(row("warning", "SkyLink · NOTAM", vec![0., f(NEAR)], "2 ×".into()));
        all.push(row("clock", "SkyLink", ticks(NEAR, 3600), length(60)));
        all.push(marks(vec![mark(0.03, "−6 h".into()), mark(f(NEAR), "−2 h".into()), div().absolute().left(at_(1.)).ml(px(-9.)).child(icon("takeoff", 16., look.soft))]));
        part("calendar", tr("When it is looked at"), "", div(), all, look)
    }
}
