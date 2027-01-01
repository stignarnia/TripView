//! What the user is reminded of, and when: one line in `RULES` for each thing, whatever kind it is of.
//! A phone is given the whole list and keeps its own clock for it (`notify.rs`), so the words hold whenever they are read: an hour on the clock, never "in 20 minutes".
use crate::{data::Data, words::{day, say, t}};
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use tripview_core::{Moment, Record, kinds::{ME, Shape}};

/// `key` is the same for the same thing, even if its hour moves, so that it is said once. Said late rather than not at all, but never after `until`.
#[derive(Debug, Clone, PartialEq)]
pub struct Reminder { pub key: String, pub item: String, pub at: Timestamp, pub until: Timestamp, pub title: String, pub text: String }

struct Rule {
    /// Goes into the key: never change one.
    what: &'static str,
    of: fn(&Record) -> bool,
    /// The field with the hour it is about: the first that is known.
    hour: &'static [&'static str],
    /// Said so many minutes before that hour, and until so many before it.
    from: i64, until: i64,
    /// With the hour in it, and the day too where there are two places.
    text: &'static str,
    /// What to have at hand then, with its name.
    with: &'static [(&'static str, &'static str)],
    unless: fn(&Data, &Record) -> bool,
}
const LEAVES: &[&str] = &["departs_expected", "departs"];
const RULES: &[Rule] = &[
    // By the timetable: a delay does not move check-in. From three hours before, the one that it leaves says enough.
    Rule { what: "check-in", of: |r| r.kind() == "flight", hour: &["departs"], from: 1440, until: 180, text: "Leaves on {} at {}. Checked in?", with: &[], unless: has_the_pass },
    Rule { what: "boarding", of: |r| r.kind() == "flight", hour: &["boarding"], from: 30, until: 0, text: "Boarding at {}", with: &[("from_gate", "Gate"), ("seat", "Seat")], unless: |_, _| false },
    Rule { what: "leaves", of: |r| r.kind() == "flight", hour: LEAVES, from: 180, until: 0, text: "Leaves at {}", with: &[("from_terminal", "Terminal"), ("from_gate", "Gate")], unless: |_, r| r.moment("boarding").is_some() },
    Rule { what: "leaves", of: |r| r.kind() != "flight", hour: LEAVES, from: 60, until: 0, text: "Leaves at {}", with: &[("from_platform", "Platform"), ("seat", "Seat")], unless: |_, _| false },
];
/// Who has the boarding pass has checked in.
fn has_the_pass(d: &Data, r: &Record) -> bool {
    r.members("files").filter_map(|f| d.get(f)).any(|f| f.text("sort") == Some("boarding")) || r.text(&format!("people/{ME}/boarding_pass")).is_some()
}

impl Data {
    /// All there is to be reminded of from now on, on the user's own trips, the first one first. What is due already has its `at` behind it.
    pub fn reminders(&self, now: Timestamp) -> Vec<Reminder> {
        let mut out = vec![];
        for r in self.trips.iter().filter(|t| t.people.iter().any(|p| p == ME)).flat_map(|t| &t.items).filter_map(|i| self.get(i)) {
            if self.shape(r) != Shape::Journey || r.get("cancelled") == Some(&Value::Bool(true)) || r.get(&format!("people/{ME}")) == Some(&Value::Bool(false)) { continue }
            // Whatever has happened is behind, even if it happened early.
            if ["departed", "took_off", "arrived", "landed"].iter().any(|k| r.moment(k).is_some()) { continue }
            out.extend(RULES.iter().filter(|w| (w.of)(r) && !(w.unless)(self, r)).filter_map(|w| self.reminder(r, w)).filter(|w| w.until > now));
        }
        out.sort_by(|a, b| (a.at, &a.key).cmp(&(b.at, &b.key)));
        out
    }
    fn reminder(&self, r: &Record, w: &Rule) -> Option<Reminder> {
        let hour: Moment = w.hour.iter().find_map(|k| r.moment(k)).filter(|m| !m.day_only)?;
        let before = |minutes| hour.instant()?.checked_sub(SignedDuration::from_mins(minutes)).ok();
        let clock = hour.local.strftime("%H:%M").to_string();
        let mut text = if w.text.matches("{}").count() == 2 { say(w.text, &[&day(hour.local.date()), &clock]) } else { say(w.text, &[&clock]) };
        for (key, name) in w.with {
            let own = (*key == "seat").then(|| format!("people/{ME}/seat"));
            if let Some(v) = r.text(own.as_deref().unwrap_or(key)) { text += &format!(" · {} {v}", t(name)) }
        }
        Some(Reminder { key: format!("{} {}", r.id, w.what), item: r.id.clone(), at: before(w.from)?, until: before(w.until)?, title: if r.kind() == "flight" { crate::live::titled(self, r) } else { self.title(r) }, text })
    }
}
