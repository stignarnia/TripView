//! What a Cloudreve can do beyond sync, where the user meets it: assistants and the private link in the settings, a trip shared by link on its page. And `tend`, which carries out what they asked for.
use super::*;
use crate::{cloud::Token, compare::{self, MINE}, links::{self, CHANGES, LINKS, SHARED}};
use serde_json::{Value, json};

/// What the settings know of the keys for assistants.
#[derive(Default)]
pub(super) struct Assistants { /** None: not asked yet. */ all: Option<Result<Vec<Token>, String>>, asking: bool, /** One just made: its secret is told only now. */ fresh: Option<String> }

/// A trip for the private link: where its copy lies, what is to be in it, and its link if it has one. `due`: it says something else than when it was last written.
struct Copy { id: String, path: String, text: String, print: u64, link: Option<String>, due: bool }
fn print(v: &Value) -> u64 { let mut h = DefaultHasher::new(); v.to_string().hash(&mut h); h.finish() }

impl App_ {
    pub(super) fn cloud_now(&self) -> Option<std::sync::Arc<crate::cloud::Cloud>> { self.sync.server.as_ref()?.cloud().cloned() }
    pub(super) fn wish(&mut self, id: &str, fields: Vec<(String, Value)>, window: &Window, cx: &mut Context<Self>) {
        let steps: Vec<Step> = fields.into_iter().map(|(k, v)| Step::Set(id.into(), k, v)).collect();
        if let Some(s) = &mut self.store && let Err(e) = edit::apply(s, &steps) { log::error!("{e:#}") }
        self.reload(window, cx);
    }

    /// Does on the server what the user asked for: links for the files, trips for other people kept fresh, and what is over taken away. After each good round, and at once when something is pressed.
    pub(super) fn tend(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.cloud.tending || self.script.is_some() { return }
        let (Some(c), Some(s), Ok(d)) = (self.cloud_now(), &self.store, &self.data) else { return };
        let (Ok(all), today, now) = (s.records(), crate::sync::today(), jiff::Timestamp::now()) else { return };
        let of = |id: &str| all.iter().find(|r| r.id == id);
        let told = |f: &str, what: &str| links::told(of(LINKS), f, what).map(String::from);
        // Turned off: every copy goes, and its link with it.
        let off: Vec<String> = of(LINKS).filter(|r| !links::is_on(Some(r))).map(|r| r.fields().filter(|f| *f != "on").map(Into::into).collect()).unwrap_or_default();
        let mut seen: serde_json::Map<String, Value> = s.here("shared_seen").ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        // Once a day each link is looked at again.
        let every = seen.get("checked").and_then(|x| x.as_i64()).is_none_or(|t| now.as_second() - t > 86400);
        let (mut copies, mut gone) = (vec![], vec![]);
        if links::is_on(of(LINKS)) {
            let (Ok(entries), Ok(held)) = (s.entries(), s.held()) else { return };
            let (texts, there) = match links::copies(&all, &entries, |p| p == tripview_core::parcels::NOW || held.contains(p), today) { Ok(c) => c, Err(e) => return log::error!("the copies: {e:#}") };
            gone = of(LINKS).into_iter().flat_map(|r| r.fields()).filter(|f| !links::NO_TRIPS.contains(f) && !there.contains(*f)).filter_map(|f| Some((f.to_string(), told(f, "path")?))).collect();
            for (id, text) in texts {
                let (p, link) = (print(&json!(text)), told(&id, "link"));
                let due = link.is_none() || seen.get(&format!("copy:{id}")).and_then(|x| x[0].as_u64()) != Some(p);
                if !due && !every { continue }
                let Some(path) = told(&id, "path").or_else(|| links::secret_name().ok()) else { return };
                copies.push(Copy { id, path, text, print: p, link, due });
            }
        }
        // The files that stay when the private link goes.
        let keep: std::collections::BTreeSet<String> = of(SHARED).into_iter().flat_map(|r| r.fields()).filter_map(|f| links::told(of(SHARED), f, "file").map(Into::into)).chain(links::told(of(MINE), "share", "file").map(Into::into)).collect();
        let (mut write, mut end, mut mine) = (vec![], vec![], None);
        let shared = of(SHARED);
        for id in shared.iter().flat_map(|r| r.fields()) {
            let Some(file) = links::told(shared, id, "file") else { continue };
            let over = shared.and_then(|r| r.get(id)).is_some_and(|v| v["over"] == true) || of(id).is_some_and(|t| t.is_deleted());
            if over { end.push((SHARED, id.to_string(), file.to_string())); continue }
            // One that is not on this device is kept fresh by those that have it.
            let Some(t) = d.trip(id).filter(|t| t.away.is_none()) else { continue };
            let mut v = match links::for_others(d, t) { Ok(v) => v, Err(e) => { log::error!("a shared trip: {e:#}"); continue } }; let p = print(&v);
            let (before, linked) = (seen.get(id).and_then(|x| Some((x[0].as_u64()?, x[1].as_i64()?))), links::told(shared, id, "link").map(String::from));
            if linked.is_some() && !every && !links::is_due(before, p, now, t, today) { continue }
            v["updated"] = json!(now.to_string());
            write.push((SHARED, id.to_string(), file.to_string(), v.to_string(), p, linked));
        }
        // The user's statistics, where they are all here. Else a device that has them all keeps them fresh.
        if let Some(file) = links::told(of(MINE), "share", "file") {
            if of(MINE).and_then(|r| r.get("share")).is_some_and(|v| v["over"] == true) { end.push((MINE, "share".into(), file.into())) }
            else if let (own, true) = compare::own(d, self.today) {
                let linked = links::told(of(MINE), "share", "link").map(String::from);
                // The name of the user is the one they gave for this, and is in the totals.
                let names: crate::format::Names = crate::format::names(&all).into_iter().filter(|n| !n.0.starts_with("person:")).collect();
                let flown = match links::flights(d, d.flown(ME, self.today)) { Ok(f) => f, Err(e) => return log::error!("the statistics: {e:#}") };
                let totals = compare::file(&own); let p = match links::statistics(totals.clone(), &flown, &[], &names) { Ok(v) => print(&v), Err(e) => return log::error!("the statistics: {e:#}") };
                if linked.is_none() || every || seen.get("share").and_then(|x| x[0].as_u64()) != Some(p) {
                    let away = d.trips.iter().filter(|t| t.away.is_some()).map(|t| t.id.clone()).collect::<std::collections::BTreeSet<_>>();
                    mine = Some((file.to_string(), totals, flown, names, away, p, linked));
                }
            }
        }
        // The copies of a link that was replaced.
        let old: Vec<String> = of(LINKS).filter(|r| links::is_on(Some(r))).and_then(|r| r.get("old")?.as_array().cloned()).into_iter().flatten().filter_map(|p| p.as_str().map(Into::into)).collect();
        // The way in for changes: open while the private link edits. One that is over is closed first.
        let share = of(CHANGES).and_then(|r| r.get("share")).cloned();
        let wants = links::edits(of(LINKS)); let way_in = links::way_in(of(LINKS), of(CHANGES));
        let (close, open) = (share.filter(|_| way_in.is_none()), wants && way_in.is_none());
        // The list behind the private link, once each trip in it has its own, and there is a way in if there is to be one.
        let mut list = None;
        if links::is_on(of(LINKS)) && !open && copies.iter().all(|c| c.link.is_some()) && let (Some(path), Ok(text)) = (told("list", "path"), crate::format::list(&all, &crate::format::names(&all), true, true, today)) {
            let (p, link) = (print(&json!(text)), told("list", "link"));
            if link.is_none() || seen.get("list").and_then(|x| x[0].as_u64()) != Some(p) || every { list = Some((path, text, p, link)) }
        }
        if close.is_none() && !open && old.is_empty() && list.is_none() && copies.is_empty() && gone.is_empty() && off.is_empty() && write.is_empty() && end.is_empty() && mine.is_none() { return }
        self.cloud.tending = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let done = runtime.spawn(async move {
                let (mut steps, mut fresh, mut bad): (Vec<(&'static str, String, Value)>, Vec<(String, u64)>, Option<dav::Problem>) = (vec![], vec![], None);
                let work = async {
                    for (of, id, file) in end { c.remove(&file).await?; steps.push((of, id, Value::Null)) }
                    if !off.is_empty() {
                        // Also what another device made at the same moment, and nobody remembers.
                        for f in c.list("shared").await?.unwrap_or_default() { let p = format!("shared/{}", f.name); if !keep.contains(&p) { c.remove(&p).await? } }
                        steps.extend(off.into_iter().map(|f| (LINKS, f, Value::Null)));
                    }
                    if !old.is_empty() { for p in old { c.remove(&p).await? } steps.push((LINKS, "old".into(), Value::Null)) }
                    if let Some(x) = close { if let Some(id) = x["id"].as_str() { c.close_changes(id).await? } steps.push((CHANGES, "share".into(), Value::Null)) }
                    if open {
                        match c.open_changes().await {
                            Ok((id, link)) => steps.push((CHANGES, "share".into(), json!({ "id": id, "link": link }))),
                            // A server that cannot do it never will: no link then, rather than one that does less than was asked for.
                            Err(e) => { if e.0 == crate::cloud::NO_CHANGES { steps.push((LINKS, "on".into(), Value::Null)) } return Err(e) }
                        }
                    }
                    if let Some((path, text, p, linked)) = list {
                        c.write(&path, text.into_bytes()).await?;
                        let l = c.link(std::slice::from_ref(&path)).await?;
                        if linked.as_ref() != Some(&l[0]) { steps.push((LINKS, "list".into(), json!({ "path": path, "link": l[0] }))) }
                        fresh.push(("list".into(), p));
                    }
                    if let Some((file, totals, flown, names, away, p, linked)) = mine {
                        // Flights of years that are not here stay as another device wrote them. Where none did yet, it is left to one that has them all.
                        let more = if away.is_empty() { Some(vec![]) } else { c.read(&file).await?.and_then(|b| links::flights_of(&b, &away)) };
                        if let Some(more) = more { match links::statistics(totals, &flown, &more, &names) { Ok(mut v) => { v["updated"] = json!(now.to_string()); write.push((MINE, "share".into(), file, v.to_string(), p, linked)) } Err(e) => log::error!("the statistics: {e:#}") } }
                    }
                    for (of, id, file, text, p, linked) in write {
                        c.write(&file, text.into_bytes()).await?;
                        let l = c.link(std::slice::from_ref(&file)).await?;
                        if linked.as_ref() != Some(&l[0]) { steps.push((of, id.clone(), json!({ "file": file, "link": l[0] }))) }
                        fresh.push((id, p));
                    }
                    let there: std::collections::BTreeSet<String> = if every && !copies.is_empty() { c.list("shared").await?.unwrap_or_default().into_iter().map(|f| format!("shared/{}", f.name)).collect() } else { Default::default() };
                    for part in copies.chunks(20) {
                        for x in part { if x.due || !there.contains(&x.path) { c.write(&x.path, x.text.clone().into_bytes()).await?; } }
                        let l = c.link(&part.iter().map(|x| x.path.clone()).collect::<Vec<_>>()).await?;
                        for (x, link) in part.iter().zip(l) {
                            if x.link.as_ref() != Some(&link) { steps.push((LINKS, x.id.clone(), json!({ "path": x.path, "link": link }))) }
                            fresh.push((format!("copy:{}", x.id), x.print));
                        }
                    }
                    for (f, path) in gone { c.remove(&path).await?; steps.push((LINKS, f, Value::Null)) }
                    Ok(())
                };
                if let Err(e) = work.await { bad = Some(e) }
                (steps, fresh, bad)
            }).await;
            let _ = this.update_in(cx, |a, w, cx| {
                a.cloud.tending = false;
                let Ok((steps, fresh, bad)) = done else { return };
                if every && bad.is_none() { seen.insert("checked".into(), json!(now.as_second())); }
                for (id, p) in fresh { seen.insert(id, json!([p, now.as_second()])); }
                if let Some(s) = &a.store && let Err(e) = s.set_here("shared_seen", &Value::Object(seen).to_string()) { log::error!("{e:#}") }
                a.cloud.trouble = bad.map(|p| if p.1.is_empty() { tr(p.0).to_string() } else { format!("{} ({})", tr(p.0), p.1) });
                if let Some(b) = &a.cloud.trouble { log::warn!("links: {b}") }
                if !steps.is_empty() {
                    let steps: Vec<Step> = steps.into_iter().map(|(r, f, v)| Step::Set(r.into(), f, v)).collect();
                    if let Some(s) = &mut a.store && let Err(e) = edit::apply(s, &steps) { log::error!("{e:#}") }
                    a.reload(w, cx);
                }
                cx.notify();
            });
        }).detach();
    }

    /// On the page of a trip: the button, and once it is shared, the link and what can be done with it.
    pub(super) fn share_pill(&mut self, trip: &str, look: Look, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.data.as_ref().ok()?.get(SHARED).is_some_and(|r| r.get(trip).is_some()) { return None }
        let id = trip.to_string();
        Some(self.pill(Button::Stat("share by link".into()), tr("Share link"), false, look, move |a, w, cx| {
            if a.cloud_now().is_none() { return a.say_so(tr("Sharing with a link requires Cloudreve. Set it up in Settings."), cx) }
            let Ok(file) = links::secret_name() else { return };
            a.wish(SHARED, vec![(id.clone(), json!({ "file": file }))], w, cx); a.tend(w, cx);
        }, cx))
    }
    pub(super) fn shared_card(&mut self, trip: &str, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let name = self.data.as_ref().ok().and_then(|d| d.trip(trip)).map(|t| t.name.clone()).unwrap_or_default();
        self.link_card(SHARED, trip, tr("Shared with a link"), tr("Anyone with this link can see the route, times, gates and delays on a map, with live updates. Names, seats, bookings, prices, notes and documents are not included."), name, look, cx)
    }
    /// What is shared, by the field that says so: its link, and what can be done with it. `about`: what others see. `words`: what is sent with the link.
    pub(super) fn link_card(&mut self, of: &'static str, field: &str, title: &str, about: &str, words: String, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let said = self.data.as_ref().ok()?.get(of)?.get(field)?.clone();
        let mut pills = (None, vec![]);
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        let mut out = card(look).p_4().flex().flex_col().gap_2().child(div().font_weight(FontWeight::BOLD).child(title.to_string()));
        let trouble = self.cloud.trouble.clone();
        if said["over"] == true { out = out.child(soft(tr("Revoking link. It keeps working until TripView can reach your server."))) }
        else if let Some(link) = said["link"].as_str() {
            match links::page_for(link) {
                Some(page) => {
                    out = out.child(soft(about));
                    let inside = div().py_1().text_sm().child(page.clone());
                    out = out.child(self.copyable("shared link", page.clone(), look, inside, cx));
                    let copy = { let p = page.clone(); self.pill(Button::Stat("copy shared".into()), tr("Copy link"), true, look, move |a, _, cx| { cx.write_to_clipboard(ClipboardItem::new_string(p.clone())); a.say_so(tr("Link copied."), cx) }, cx) };
                    // The system asks which app gets it. A desktop has no such thing: there the link is copied.
                    #[cfg(target_os = "android")]
                    let send = { let text = format!("{words}: {page}"); Some(self.pill(Button::Stat("send shared".into()), tr("Share"), false, look, move |a, _, cx| if let Err(e) = crate::share_text(&text) { a.say_so(&say("Something went wrong: {}", &[&e]), cx) }, cx)) };
                    #[cfg(not(target_os = "android"))]
                    let send = { let _ = &words; None };
                    let see = self.pill(Button::Stat("see shared".into()), tr("Preview"), false, look, move |_, _, cx| cx.open_url(&page), cx);
                    pills = (Some(copy), send.into_iter().chain([see]).collect());
                }
                None => out = out.child(soft(tr("Sharing requires a server with HTTPS."))),
            }
        } else { out = out.child(soft(tr("Creating link…"))) }
        if let Some(t) = trouble { out = out.child(div().text_sm().text_color(rgb(0xe11d48)).child(t)) }
        if said["over"] != true {
            let (id, file) = (field.to_string(), said["file"].clone());
            pills.1.push(self.pill(Button::Stat("stop sharing".into()), tr("Stop sharing"), false, look, move |a, w, cx| { a.wish(of, vec![(id.clone(), json!({ "file": file, "over": true }))], w, cx); a.tend(w, cx) }, cx));
            out = out.child(button_rows(pills.0, pills.1));
        }
        Some(out)
    }

    /// Asks which assistants have a key. Before that, one is made, which writes too or not, or the one with this id is taken back.
    fn with_tokens(&mut self, what: Option<Result<bool, String>>, cx: &mut Context<Self>) {
        let Some(c) = self.cloud_now().filter(|_| !self.cloud.assistants.asking) else { return };
        self.cloud.assistants.asking = true;
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let done = runtime.spawn(async move {
                let fresh = match what { Some(Ok(write)) => Some(c.make_token(write).await?), Some(Err(id)) => { c.drop_token(&id).await?; None } None => None };
                Ok::<_, dav::Problem>((fresh, c.tokens().await?))
            }).await;
            let _ = this.update(cx, |a, cx| {
                let x = &mut a.cloud.assistants; x.asking = false;
                match done { Ok(Ok((fresh, all))) => { x.fresh = fresh; x.all = Some(Ok(all)) } Ok(Err(p)) => x.all = Some(Err(if p.1.is_empty() { tr(p.0).into() } else { format!("{} ({})", tr(p.0), p.1) })), Err(e) => x.all = Some(Err(e.to_string())) }
                cx.notify();
            });
        }).detach();
    }
    /// In the settings, once signed in to a Cloudreve: who else may read the trips.
    pub(super) fn readers(&mut self, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let c = self.cloud_now()?;
        if self.cloud.assistants.all.is_none() && !self.cloud.assistants.asking && self.script.is_none() { self.with_tokens(None, cx) }
        let soft = |t: &str| div().text_color(look.soft).child(t.to_string());
        let title = |t: &str| inner(t, look);
        let red = |t: String| div().pt_2().text_color(rgb(0xe11d48)).child(t);
        // Reading and editing are two lines of the same kind, each with what it allows and its own button.
        let line = |name: &str, does: &str, button: Option<AnyElement>| div().pt_3().flex().items_center().justify_between().gap_3().child(div().min_w_0().child(div().child(name.to_string())).child(soft(does))).children(button.map(|b| div().flex_none().child(b)));
        // The official Cloudreve has neither assistants nor a way to leave files without signing in.
        let plain = matches!(&self.cloud.assistants.all, Some(Err(e)) if e == tr(crate::cloud::NO_ASSISTANTS));
        let mut out = div().child(title(tr("AI assistants")));
        match &self.cloud.assistants.all {
            Some(Err(e)) if plain => out = out.child(soft(e)),
            None => out = out.child(soft(tr("Loading…"))),
            Some(Err(e)) => out = out.child(red(e.clone())).child(div().pt_2().flex().child(self.pill(Button::Stat("ask tokens".into()), tr("Try again"), false, look, |a, _, cx| a.with_tokens(None, cx), cx))),
            Some(Ok(all)) => {
                out = out.child(soft(tr("Let an assistant such as Claude work with your trips. It never sees your settings and API keys.")));
                let all: Vec<(bool, String, String)> = all.iter().map(|t| { let day = crate::words::day(t.made.to_zoned_datetime(jiff::tz::TimeZone::system()).date()); (t.write, t.id.clone(), say("Key created on {}", &[&day])) }).collect();
                for (write, name, does) in [(false, "Read only", "Sees trips, bookings, notes and documents."), (true, "Read and edit", "Can also add, change and delete trips.")] {
                    let make = self.pill(Button::Stat(format!("key {name}")), tr("Create key"), false, look, move |a, _, cx| a.with_tokens(Some(Ok(write)), cx), cx);
                    out = out.child(line(tr(name), tr(does), Some(make.into_any_element())));
                    for (_, id, when) in all.iter().filter(|k| k.0 == write).cloned() {
                        let gone = self.pill(Button::Stat(format!("drop {id}")), tr("Revoke"), false, look, move |a, _, cx| a.with_tokens(Some(Err(id.clone())), cx), cx);
                        out = out.child(div().pt_2().pl_3().flex().items_center().justify_between().gap_2().child(div().min_w_0().child(when)).child(gone))
                    }
                }
                let key = self.cloud.assistants.fresh.clone();
                if !all.is_empty() {
                    out = out.child(div().pt_3().child(soft(tr(if key.is_some() { "Add this MCP server to your assistant. The key is shown only once. Tap to copy." } else { "Add this MCP server to your assistant. Tap to copy." }))));
                    // What an assistant is told first. All else is in that file, so nothing has to be pasted again when it changes.
                    let (mcp, first) = (c.base().join("api/v4/mcp").map(String::from).unwrap_or_default(), format!("Read {}/{} first.", crate::cloud::FOLDER, crate::changes::GUIDE));
                    for (n, v) in [(tr("Address"), Some(mcp)), ("Authorization", key.map(|k| format!("Bearer {k}"))), (tr("Instructions"), Some(first))] { let Some(v) = v else { continue }; let inside = div().py_1().child(div().text_xs().text_color(look.soft).child(n)).child(div().text_xs().child(v.clone())); out = out.child(self.copyable(&format!("mcp {n}"), v, look, inside, cx)); }
                }
            }
        }
        out = out.child(title(tr("Link for other apps"))).child(soft(tr("For apps that cannot sign in, such as Claude widgets. Keep this link private.")));
        let r = self.data.as_ref().ok().and_then(|d| d.get(LINKS)).cloned();
        let (on, edits, link) = (links::is_on(r.as_ref()), links::edits(r.as_ref()), links::told(r.as_ref(), "list", "link").map(String::from));
        // One link, of one kind. Revoked, it is shown as such until the server has done it.
        if on { out = out.child(soft(tr("Switching creates a new link and revokes the current one."))) }
        else if link.is_some() { out = out.child(div().pt_2().child(soft(tr("Revoking link. It keeps working until TripView can reach your server.")))) }
        for (edit, name, does) in [(false, "Read only", "Anyone with this link sees all your trips, including booking codes and notes."), (true, "Read and edit", "Anyone with this link can also add, change and delete trips.")] {
            let (this, cannot) = (on && edits == edit, edit && plain);
            let button = (this || !cannot).then(|| self.pill(Button::Stat(format!("private link {name}")), tr(if this { "Revoke" } else if on { "Switch" } else { "Create link" }), false, look, move |a, w, cx| a.private_link((!this).then_some(edit), w, cx), cx).into_any_element());
            out = out.child(line(tr(name), tr(if cannot { "Not available on this server. Requires the Dvorinka edition of Cloudreve." } else { does }), button));
            if !this { continue }
            out = match &link { Some(l) => { let inside = div().py_1().text_xs().child(l.clone()); out.child(self.copyable("private link", l.clone(), look, inside, cx)) } None => out.child(div().pt_2().child(soft(tr("Creating link…")))) };
            // Cloudreve lets other pages read, but not send.
            if edit && link.is_some() {
                let set = "[CORS]\nAllowOrigins = https://example.com"; let inside = div().py_1().text_xs().child(set);
                out = out.child(div().pt_2().child(soft(tr("To let web pages edit too, add this to data/conf.ini on your Cloudreve server with the address of the page, then restart it. Tap to copy.")))).child(self.copyable("cors", set.into(), look, inside, cx));
            }
        }
        if let Some(t) = self.cloud.trouble.clone() { out = out.child(red(t)) }
        Some(out)
    }

    /// Makes the private link, which also edits or not, in place of the one there is, or ends it.
    fn private_link(&mut self, to: Option<bool>, window: &Window, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        let steps = match links::turn(d.get(LINKS), d.get(CHANGES), to) { Ok(s) => s, Err(e) => return log::error!("{e:#}") };
        let steps: Vec<Step> = steps.into_iter().map(|(r, f, v)| Step::Set(r.into(), f, v)).collect();
        if let Some(s) = &mut self.store && let Err(e) = edit::apply(s, &steps) { log::error!("{e:#}") }
        self.reload(window, cx); self.tend(window, cx)
    }

    /// Does what others left in `changes/`, before this round is sent.
    pub(super) fn do_changes(&mut self, left: Vec<crate::changes::Left>, window: &Window, cx: &mut Context<Self>) {
        use crate::changes::{Found, about, understand};
        let (mut undo, mut names, mut bad) = (vec![], std::collections::BTreeSet::new(), 0);
        for f in left {
            // Done already, and not taken away yet.
            if self.sync.came.iter().any(|c| c.0 == f.path) { continue }
            let (Ok(d), Some(s)) = (&self.data, &mut self.store) else { return };
            match understand(d, &|id| s.record(id).ok().flatten(), &f.bytes) {
                Found::Elsewhere => {}
                Found::Refused(why) => { log::warn!("{}: {why}", f.path); bad += 1; self.sync.came.push((f.path, Some(why))) }
                Found::Do(steps) if steps.is_empty() => self.sync.came.push((f.path, None)),
                Found::Do(steps) => {
                    names.insert(about(d, &steps));
                    match edit::apply(s, &steps) { Ok(back) => { undo.splice(0..0, back); self.sync.came.push((f.path, None)) } Err(e) => { log::error!("{}: {e:#}", f.path); self.sync.came.push((f.path, Some("it could not be written".into()))) } }
                    self.show_again(window, cx); self.sync.dirty = true;
                    if let Ok(d) = &self.data { names.insert(about(d, &steps)); }
                }
            }
        }
        names.remove("");
        if !undo.is_empty() { let all = names.into_iter().collect::<Vec<_>>().join(", "); self.say_done(if all.is_empty() { tr("Changed by another app.").into() } else { say("Changed by another app: {}", &[&all]) }, undo, cx) }
        else if bad > 0 { self.say_so(tr("Another app sent a change that TripView could not read."), cx) }
    }
    /// Once what was done is on the server, the files go. `again`: something is still to be sent.
    pub(super) fn clear_changes(&mut self, server: &dav::Server, again: bool, cx: &mut Context<Self>) {
        if again || self.sync.came.is_empty() { return }
        let (s, done, runtime) = (server.clone(), self.sync.came.clone(), self.runtime.clone());
        cx.spawn(async move |this, cx| {
            let all = done.clone();
            match runtime.spawn(async move { crate::sync::clear(&s, &all, jiff::Timestamp::now()).await }).await { Ok(Ok(())) => { let _ = this.update(cx, |a, _| a.sync.came.retain(|c| !done.contains(c))); } Ok(Err(e)) => log::warn!("changes: {e:?}"), Err(e) => log::warn!("changes: {e}") }
        }).detach();
    }
}
