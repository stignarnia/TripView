//! What a Cloudreve can do beyond sync, where the user meets it: assistants and the private link in the settings, a trip shared by link on its page. And `tend`, which carries out what they asked for.
use super::*;
use crate::{cloud::Token, compare::{self, MINE}, links::{self, LINKS, SHARED}};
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
            gone = of(LINKS).into_iter().flat_map(|r| r.fields()).filter(|f| !["on", "list"].contains(f) && !there.contains(*f)).filter_map(|f| Some((f.to_string(), told(f, "path")?))).collect();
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
        let (mut write, mut end) = (vec![], vec![]);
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
                let mut v = compare::file(&own); let (p, linked) = (print(&v), links::told(of(MINE), "share", "link").map(String::from));
                if linked.is_none() || every || seen.get("share").and_then(|x| x[0].as_u64()) != Some(p) { v["updated"] = json!(now.to_string()); write.push((MINE, "share".into(), file.into(), v.to_string(), p, linked)) }
            }
        }
        // The list behind the private link, once each trip in it has its own.
        let mut list = None;
        if links::is_on(of(LINKS)) && copies.iter().all(|c| c.link.is_some()) && let (Some(path), Ok(text)) = (told("list", "path"), crate::format::list(&all, &crate::format::names(&all), true, true, today)) {
            let (p, link) = (print(&json!(text)), told("list", "link"));
            if link.is_none() || seen.get("list").and_then(|x| x[0].as_u64()) != Some(p) || every { list = Some((path, text, p, link)) }
        }
        if list.is_none() && copies.is_empty() && gone.is_empty() && off.is_empty() && write.is_empty() && end.is_empty() { return }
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
                    if let Some((path, text, p, linked)) = list {
                        c.write(&path, text.into_bytes()).await?;
                        let l = c.link(std::slice::from_ref(&path)).await?;
                        if linked.as_ref() != Some(&l[0]) { steps.push((LINKS, "list".into(), json!({ "path": path, "link": l[0] }))) }
                        fresh.push(("list".into(), p));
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

    /// Asks which assistants have a key. Before that, `what`: Some(None) makes one, Some(Some(id)) takes one back.
    fn with_tokens(&mut self, what: Option<Option<String>>, cx: &mut Context<Self>) {
        let Some(c) = self.cloud_now().filter(|_| !self.cloud.assistants.asking) else { return };
        self.cloud.assistants.asking = true;
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let done = runtime.spawn(async move {
                let fresh = match what { Some(None) => Some(c.make_token().await?), Some(Some(id)) => { c.drop_token(&id).await?; None } None => None };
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
        let title = |t: &str| div().pt_5().pb_1().font_weight(FontWeight::BOLD).child(t.to_string());
        let mut out = div().child(title(tr("AI assistants"))).child(soft(tr("Give an assistant such as Claude read-only access to your trips, people, places and documents, including booking codes and notes. Your settings and API keys are not shared.")));
        let mcp = c.base().join("api/v4/mcp").map(String::from).unwrap_or_default();
        match &self.cloud.assistants.all {
            None => out = out.child(div().pt_2().child(soft(tr("Loading…")))),
            Some(Err(e)) => { out = out.child(div().pt_2().text_color(rgb(0xe11d48)).child(e.clone())); out = out.child(div().pt_2().flex().child(self.pill(Button::Stat("ask tokens".into()), tr("Try again"), false, look, |a, _, cx| a.with_tokens(None, cx), cx))) }
            Some(Ok(all)) => {
                let all: Vec<(String, String)> = all.iter().map(|t| (t.id.clone(), say("Key created on {}", &[&crate::words::day(t.made.to_zoned_datetime(jiff::tz::TimeZone::system()).date())]))).collect();
                if let Some(key) = self.cloud.assistants.fresh.clone() {
                    out = out.child(div().pt_2().child(soft(tr("Add this MCP server to your assistant. The key is shown only once. Tap to copy."))));
                    for (n, v) in [(tr("Address"), mcp), (tr("Key"), format!("Bearer {key}"))] { let inside = div().py_1().child(div().text_xs().text_color(look.soft).child(if n == tr("Key") { "Authorization" } else { n })).child(div().text_xs().child(v.clone())); out = out.child(self.copyable(&format!("mcp {n}"), v, look, inside, cx)); }
                }
                for (id, name) in all { let gone = self.pill(Button::Stat(format!("drop {id}")), tr("Revoke"), false, look, move |a, _, cx| a.with_tokens(Some(Some(id.clone())), cx), cx); out = out.child(div().pt_2().flex().items_center().justify_between().child(name).child(gone)) }
                let more = self.pill(Button::Stat("make token".into()), tr("Create access key"), false, look, |a, _, cx| a.with_tokens(Some(None), cx), cx);
                out = out.child(div().pt_2().flex().child(more));
            }
        }
        let r = self.data.as_ref().ok().and_then(|d| d.get(LINKS)).cloned();
        let (on, link) = (links::is_on(r.as_ref()), links::told(r.as_ref(), "list", "link").map(String::from));
        out = out.child(title(tr("Private link"))).child(soft(tr("For apps that cannot sign in, such as Claude widgets. Anyone with this link can read all your trips, including booking codes and notes. Do not share it.")));
        if on { match link { Some(l) => { let inside = div().py_1().text_xs().child(l.clone()); out = out.child(self.copyable("private link", l, look, inside, cx)) } None => out = out.child(div().pt_2().child(soft(tr("Creating link…")))) } }
        else if link.is_some() { out = out.child(div().pt_2().child(soft(tr("Revoking link. It keeps working until TripView can reach your server.")))) }
        if let Some(t) = self.cloud.trouble.clone() { out = out.child(div().pt_2().text_color(rgb(0xe11d48)).child(t)) }
        Some(out.child(div().pt_2().flex().child(self.pill(Button::Stat("private link".into()), tr(if on { "Revoke" } else { "Create private link" }), false, look, move |a, w, cx| { let mut to = vec![("on".to_string(), if on { Value::Null } else { json!(true) })];
            if !on { let Ok(p) = links::secret_name() else { return }; to.push(("list".into(), json!({ "path": p }))) }
            a.wish(LINKS, to, w, cx); a.tend(w, cx)
        }, cx))))
    }
}
