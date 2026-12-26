use crate::{out::{Out, Seen}, people::People, zones};
use anyhow::{Context, Result};
use jiff::civil::DateTime;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};
use tripview_core::{Files, Moment, Source, airports::airport, kinds::ME};

/// Left out on purpose. They are all still in the raw original.
pub const ON_PURPOSE: &[(&str, &str)] = &[
    ("urlType", "how to read the address beside it"), ("localizedPrice", "the price again, as text"),
    ("isSaved", "about KAYAK itself"), ("isInCart", "about KAYAK itself"), ("isWhisky", "about KAYAK itself"), ("whiskyUpdated", "about KAYAK itself"), ("isBooked", "true for all"),
    ("showReportInaccuracies", "about KAYAK itself"), ("isBookingDetailPhoneRedundant", "about KAYAK itself"), ("hasSupportedWhiskyUpdates", "about KAYAK itself"), ("showWhiskyBooking", "about KAYAK itself"),
    ("isPublicAccessEnabled", "about KAYAK itself"), ("tripUser", "about KAYAK itself"), ("sharingItems", "the user's own KAYAK account"), ("ownerId", "the user's own KAYAK account"), ("createdId", "the user's own KAYAK account"),
    ("expiresInDays", "about KAYAK itself"), ("wishlist", "about KAYAK itself"), ("isGroupEvent", "false for all"), ("eventStats", "can be counted"), ("isPast", "follows from the dates"),
    ("tripDateRange", "the dates again, as text"), ("shortTripDateRange", "the dates again, as text"), ("tripUrl", "the public link again, shorter"),
    ("locationId", "KAYAK's own number"), ("cityId", "KAYAK's own number"), ("countryId", "KAYAK's own number"), ("hotelId", "KAYAK's own number"),
    ("isExpectedStartDateSet", "its meaning is not clear"), ("isExpectedEndDateSet", "its meaning is not clear"), ("isRoundTrip", "in Ways"), ("isMultiCity", "in Ways"),
    ("flightNumber", "the same as code"), ("useStarRating", "says whether to show the stars"), ("localizedAirportDisplayName", "city and code again"),
    ("smallHotelImageUrl", "the hotel's picture again, smaller"),
];

pub struct Leg { pub flight: String, pub trip: String, pub booking: String, pub from: String, pub to: String, pub date: String }
pub struct Trip { pub id: String, pub start: String, pub end: String }
#[derive(Default)]
pub struct Found { pub legs: Vec<Leg>, pub trips: Vec<Trip>, pub people: BTreeMap<String, String> }

fn json(path: &Path) -> Result<Value> { serde_json::from_slice(&fs::read(path).with_context(|| path.display().to_string())?).with_context(|| path.display().to_string()) }
fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], Vec::as_slice) }
fn sorted(dir: &Path) -> Result<Vec<PathBuf>> { let mut v: Vec<_> = fs::read_dir(dir).with_context(|| dir.display().to_string())?.map(|e| Ok(e?.path())).collect::<Result<_>>()?; v.sort(); Ok(v) }
fn slug(text: &str) -> String { text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-") }
fn day(text: String) -> String { text.chars().take(10).collect() }
fn point(v: Option<Value>) -> Option<Value> { let v = v?; let (x, y) = (v.get("lng")?.as_f64()?, v.get("lat")?.as_f64()?); Some(json!([x, y])) }

struct Reader<'a> { out: &'a mut Out, seen: &'a mut Seen, people: People, kind: String, me: Source, zone: Option<String>, pictures: BTreeMap<String, String> }

impl Reader<'_> {
    fn text(&mut self, at: &str, v: &Value, path: &str) -> Option<String> { let k = self.kind.clone(); self.seen.text(&k, at, v, path) }
    fn take(&mut self, at: &str, v: &Value, path: &str) -> Option<Value> { let k = self.kind.clone(); self.seen.take(&k, at, v, path) }
    fn say(&mut self, record: &str, field: &str, value: impl Into<Value>) { let s = self.me.clone(); self.out.say(&s, record, field, value) }
    /// Copies plain fields: (theirs, ours).
    fn copy(&mut self, record: &str, at: &str, v: &Value, pairs: &[(&str, &str)]) { for (theirs, ours) in pairs { if let Some(x) = self.take(at, v, theirs) { self.say(record, ours, x) } } }
    /// Numbers for which KAYAK writes 0 when it does not know.
    fn count(&mut self, record: &str, v: &Value, pairs: &[(&str, &str)]) { for (theirs, ours) in pairs { if let Some(x) = self.take("", v, theirs).filter(|x| x.as_f64() != Some(0.)) { self.say(record, ours, x) } } }

    /// Pictures are links to KAYAK's site. They were downloaded beside the rest, with a list of which is which.
    fn picture(&mut self, record: &str, at: &str, v: &Value, field: &str, ours: &str) {
        let Some(url) = self.text(at, v, &format!("{field}.url")) else { return };
        match self.pictures.get(&url).cloned() { Some(file) => self.say(record, ours, file), None => self.out.note(format!("No picture behind a link of a {}: {field}", self.kind)) }
    }

    fn moment(&mut self, at: &str, v: &Value, time: &str, zone: &str, place: Option<[f64; 2]>) -> Option<Value> {
        let local: DateTime = self.text(at, v, time)?.parse().ok()?;
        let said = self.text(at, v, zone);
        let here = place.map(|p| zones::at(p));
        // KAYAK names some zones after another city with the same time. The place knows better, unless the times differ.
        let zone = match (said, here) {
            (Some(s), Some(h)) => if Moment::new(local, Some(&s)).instant() == Moment::new(local, Some(&h)).instant() { Some(h) } else { self.out.note(format!("KAYAK's time zone {s} does not fit the place, which is in {h}, on {local}: KAYAK's is kept")); Some(s) },
            (None, None) if self.zone.is_some() => { self.out.note(format!("No time zone for a {} on {local}: that of the trip's destination is used", self.kind)); self.zone.clone() }
            (s, h) => s.or(h),
        };
        if zone.is_none() { self.out.note(format!("No time zone for a {} on {local}", self.kind)) }
        serde_json::to_value(Moment::new(local, zone.as_deref())).ok()
    }

    /// An airport, a station or a town, as a place of its own.
    fn place(&mut self, at: &str, v: &Value) -> Option<(String, Option<[f64; 2]>)> {
        let name = self.text(at, v, "name");
        let code = self.text(at, v, "airportCode").filter(|c| airport(c).is_some());
        let id = match &code { Some(c) => format!("place:airport-{c}"), None => format!("place:kayak-{}", slug(name.as_deref()?)) };
        let shown = self.text(at, v, "airportName").or(name.clone());
        if let Some(n) = shown { self.say(&id, "name", n) }
        if let Some(c) = code { self.say(&id, "code", c); if let Some(n) = name { self.say(&id, "city", n) } }
        self.say(&id, "type", if id.starts_with("place:airport") { "airport" } else { "station" });
        self.copy(&id, at, v, &[("localizedDisplayName", "full_name"), ("localizedCityName", "city_name")]);
        let p = point(self.take(at, v, "coordinates"));
        if let Some(p) = &p { self.say(&id, "at", p.clone()) }
        let xy = p.as_ref().and_then(|p| Some([p[0].as_f64()?, p[1].as_f64()?]));
        if let Some(xy) = xy { self.say(&id, "zone", zones::at(xy)) }
        Some((id, xy))
    }

    fn address(&mut self, id: &str, at: &str, v: &Value) -> Option<[f64; 2]> {
        self.copy(id, at, v, &[("longAddress", "address"), ("address", "full_name"), ("shortAddress", "short_address")]);
        if self.out.get(&self.me, id, "address").is_none() { self.copy(id, at, v, &[("address", "address")]) }
        let p = point(self.take(at, v, "coordinates"))?;
        self.say(id, "at", p.clone());
        let xy = [p[0].as_f64()?, p[1].as_f64()?];
        self.say(id, "zone", zones::at(xy));
        Some(xy)
    }

    /// "Voiture: 11 Place: 62", "Carrozza: 1 Posto: 2A", "30F"
    fn seat(text: &str) -> (Option<String>, Option<String>) {
        let w: Vec<_> = text.split([':', ' ']).filter(|w| !w.is_empty()).collect();
        match w[..] { [seat] => (None, Some(seat.into())), [_, coach, _, seat] => (Some(coach.into()), Some(seat.into())), _ => (None, None) }
    }

    fn event(&mut self, e: &Value, trip: &str, legs: &mut Vec<Leg>) -> Result<()> {
        let kind = e["eventType"].as_str().context("an event without a type")?.to_string();
        self.kind = kind.clone(); self.seen.all(&kind, e);
        let id = self.text("", e, "eventId").context("an event without an id")?; self.take("", e, "eventType");
        let booking = format!("booking:kayak-{id}");
        self.say(&booking, "raw", e.clone());
        self.copy(&booking, "", e, &[("confirmationNumber", "code"), ("bookingDetail.bookingReferenceNumber", "reference"), ("bookingDetail.siteName", "site"), ("bookingDetail.siteUrl.url", "website"), ("bookingDetail.phoneNumber", "phone"),
            ("bookingDetail.providerCode", "site_code"), ("bookingDetail.paymentInfo", "payment"), ("created.date", "added"), ("created.type", "added_by"), ("modified.date", "changed"), ("modified.type", "changed_by")]);
        self.picture(&booking, "", e, "bookingDetail.providerLogo", "logo");
        if let Some(d) = self.text("", e, "bookingDetail.bookingDate") { self.say(&booking, "booked", day(d)) }
        if let (Some(p), Some(c)) = (self.take("", e, "bookingDetail.price.price"), self.text("", e, "bookingDetail.price.currency")) { self.say(&booking, "price", json!({ "amount": p, "currency": c })) }
        for (theirs, ours) in [("isBusiness", "business"), ("isCancelled", "cancelled"), ("bookingDetail.isSplitBooking", "split")] { if self.take("", e, theirs) == Some(Value::Bool(true)) { self.say(&booking, ours, true) } }
        let ways = if e["isOneWay"] == true { "one way" } else if e["isRoundTrip"] == true { "out and back" } else if e["isMultiCity"] == true { "several cities" } else { "" };
        self.take("", e, "isOneWay"); self.say(&booking, "ways", ways);
        let policies: Vec<_> = list(&e["policies"]).iter().filter_map(|p| p["type"].as_str()).collect(); self.say(&booking, "policies", policies.join(", ")); self.take("", e, "policies.type");

        // Who, and what is said of each on every item of the booking.
        let mut people: Vec<(String, Vec<(&str, Value)>)> = Vec::new();
        for t in list(&e["travelers"]) {
            let name = format!("{} {}", self.text("travelers", t, "firstName").unwrap_or_default(), self.text("travelers", t, "lastName").unwrap_or_default());
            let more = [("loyalty", self.text("travelers", t, "frequentTravelerNumber")), ("ticket", self.text("travelers", t, "reservationNumber"))];
            let Some((who, title)) = self.people.find(&name).map(|(w, t)| (w.to_string(), t)) else { self.out.note(format!("Not a person, left out: {name}")); continue };
            let mut facts: Vec<_> = more.into_iter().filter_map(|(k, v)| Some((k, Value::from(v?)))).collect();
            if let Some(t) = title { facts.push(("title", t.into())) }
            self.say(&booking, &format!("people/{who}"), true);
            people.push((who, facts));
        }
        if people.is_empty() { people.push((ME.into(), vec![])) } // their own booking, on their own account

        let mut items: Vec<String> = Vec::new();
        match kind.as_str() {
            "flight" | "train" | "bus" => for (l, leg) in list(&e["legs"]).iter().enumerate() {
                let parts = list(&leg["segments"]);
                let took = self.text("legs", leg, "duration");
                for (n, s) in parts.iter().enumerate() {
                    let at = "legs.segments";
                    let item = format!("{kind}:kayak-{id}-{l}-{n}");
                    let from = self.place("legs.segments.departureLocation", &s["departureLocation"]); let to = self.place("legs.segments.arrivalLocation", &s["arrivalLocation"]);
                    for (field, p, time, zone) in [("departs", &from, "departureDate", "departureTimezone"), ("arrives", &to, "arrivalDate", "arrivalTimezone")] { if let Some(m) = self.moment(at, s, time, zone, p.as_ref().and_then(|p| p.1)) { self.say(&item, field, m) } }
                    for (field, p) in [("from", &from), ("to", &to)] { if let Some(p) = p { self.say(&item, field, p.0.clone()) } }
                    let (mut carrier, code) = (self.text(at, s, "carrier"), self.text(at, s, "code"));
                    // Once it says "Name (XX)" instead of a code.
                    let short = self.text(at, s, "airlineCode"); if kind == "flight" && carrier.as_ref().is_some_and(|c| c.len() > 3) && short.is_some() { carrier = short }
                    if kind == "flight" {
                        self.say(&item, "number", format!("{}{}", carrier.clone().unwrap_or_default(), code.unwrap_or_default()));
                        self.picture(&item, at, s, "airlineIconUrl", "logo"); self.picture(&item, at, s, "operatingAirlineIconUrl", "operator_logo");
                        if let Some(c) = &carrier { self.say(&item, "airline_code", c.clone()) }
                        self.copy(&item, at, s, &[("airline", "airline"), ("airlinePhone", "phone"), ("operatingAirline", "operator"), ("operatingAirlineCode", "operator_code")]);
                        if let (Some(f), Some(t)) = (s["departureLocation"]["airportCode"].as_str(), s["arrivalLocation"]["airportCode"].as_str()) {
                            legs.push(Leg { flight: item.clone(), trip: trip.into(), booking: booking.clone(), from: f.into(), to: t.into(), date: s["departureDate"].as_str().unwrap_or_default().chars().take(10).collect() })
                        }
                        for (who, facts) in &people { for (_, n) in facts.iter().filter(|f| f.0 == "loyalty") { if let Some(c) = &carrier { self.say(who, &format!("loyalty/{c}"), n.clone()) } } }
                    } else {
                        self.picture(&item, at, s, "carrierLogo", "logo");
                        if let Some(c) = code { self.say(&item, "number", c) }
                        self.copy(&item, at, s, &[("carrier", "company"), ("carrierCode", "company_code")]);
                    }
                    if let Some(c) = self.text("", e, "cabinClass.display") { self.say(&item, "cabin", c) } self.take("", e, "cabinClass.code");
                    match (&took, parts.len()) { (Some(t), 1) => self.say(&item, "minutes", minutes(t)), (Some(_), _) if n == 0 => self.out.note("KAYAK gives one duration for a connection of several flights: it is worked out from the times instead"), _ => {} }
                    if let Some(seats) = self.text(at, s, "seatNumber") {
                        match (&people[..], Self::seat(&seats)) {
                            ([(who, _)], (coach, Some(seat))) => { let who = who.clone(); if let Some(c) = coach { self.say(&item, &format!("people/{who}/coach"), c) } self.say(&item, &format!("people/{who}/seat"), seat) }
                            _ => { self.say(&item, "seats", seats.clone()); self.out.note(format!("Whose seat is whose? {} on {}: {seats}", kind, s["departureDate"].as_str().unwrap_or_default())) }
                        }
                    }
                    items.push(item);
                }
            },
            "hotel" => {
                let (item, place) = (format!("stay:kayak-{id}"), format!("place:kayak-hotel-{}", e["hotelId"].as_str().unwrap_or(&id)));
                let xy = self.address(&place, "address", &e["address"]);
                self.copy(&place, "", e, &[("hotelName", "name"), ("hotelPhone", "phone"), ("location.name", "city"), ("location.localizedDisplayName", "city_name"), ("location.localizedCityName", "city_name"), ("location.airportCode", "nearest_airport")]);
                // The town, not the hotel: only of use if the hotel's own spot is not known.
                let town = self.take("location", &e["location"], "coordinates"); if xy.is_none() { if let Some(p) = point(town) { self.say(&place, "at", p) } }
                self.say(&place, "type", "hotel"); self.say(&item, "place", place);
                self.copy(&item, "", e, &[("hotelName", "name"), ("hotelPhone", "phone"), ("hotelDescription", "summary"), ("fullHotelDescription", "about"), ("roomNumber", "room"), ("roomDescription", "room_type"), ("numberOfNights", "nights")]);
                self.count(&item, e, &[("numberOfRooms", "rooms"), ("numberOfGuests", "guests"), ("averageScore", "score"), ("reviewCount", "reviews"), ("numberOfStars", "stars")]);
                self.picture(&item, "", e, "hotelImageUrl", "picture");
                if let Some(u) = self.text("", e, "hotelWebsite.url") { self.say(&item, "website", whole(&u)) }
                for (field, t, z) in [("arrives", "startDate", "startTimezone"), ("departs", "endDate", "endTimezone")] { if let Some(m) = self.moment("", e, t, z, xy) { self.say(&item, field, m) } }
                items.push(item)
            }
            "car" => {
                let item = format!("car:kayak-{id}");
                self.picture(&item, "", e, "agencyLogoUrl", "logo");
                for (field, time, a, t, z) in [("from", "departs", "pickUpAddress", "startDate", "startTimezone"), ("to", "arrives", "dropOffAddress", "endDate", "endTimezone")] {
                    let mut xy = None;
                    if let Some(name) = e[a]["address"].as_str() { let p = format!("place:kayak-{}", slug(name)); xy = self.address(&p, a, &e[a]); self.say(&p, "name", name); self.say(&p, "type", "car rental"); self.say(&item, field, p) }
                    if let Some(m) = self.moment("", e, t, z, xy) { self.say(&item, time, m) }
                }
                self.copy(&item, "", e, &[("agencyName", "name"), ("agencyPhone", "phone"), ("agencySymbol", "company_code"), ("carType", "car_type"), ("carDetails", "details"), ("location.name", "town"), ("location.localizedDisplayName", "town_name"), ("location.localizedCityName", "town_name"), ("location.airportCode", "nearest_airport")]);
                items.push(item)
            }
            "custom" => {
                let item = format!("activity:kayak-{id}");
                let near = self.place("location", &e["location"]).and_then(|p| p.1);
                if let Some(a) = self.text("", e, "eventAddress") { let p = format!("place:kayak-{}", slug(&a)); self.say(&p, "name", a.clone()); self.say(&p, "address", a); if let Some(n) = near { self.say(&p, "zone", zones::at(n)) } self.say(&item, "place", p) }
                self.copy(&item, "", e, &[("eventTitle", "name"), ("subType", "type")]);
                for (field, t, z) in [("arrives", "startDate", "startTimezone"), ("departs", "endDate", "endTimezone")] { if let Some(m) = self.moment("", e, t, z, near) { self.say(&item, field, m) } }
                items.push(item)
            }
            other => self.out.note(format!("A kind of event that is not known: {other}")),
        }
        for t in ["startDate", "startTimezone", "endDate", "endTimezone"] { self.take("", e, t); } // of the whole, when it has parts
        for item in items {
            self.say(&item, "trip", trip); self.say(&item, "booking", booking.clone());
            if e["isCancelled"] == true { self.say(&item, "cancelled", true) }
            for (who, facts) in &people { self.say(&item, &format!("people/{who}"), true); for (k, v) in facts { self.say(&item, &format!("people/{who}/{k}"), v.clone()) } }
        }
        for (who, _) in &people { self.say(trip, &format!("people/{who}"), true) }
        Ok(())
    }
}

/// "16 h 40 min"
fn minutes(text: &str) -> u64 {
    let w: Vec<_> = text.split_whitespace().collect();
    w.chunks(2).filter_map(|c| Some(c[0].parse::<u64>().ok()? * match *c.get(1)? { "g" | "d" => 1440, "h" => 60, _ => 1 })).sum()
}
fn whole(url: &str) -> String { if url.starts_with('/') { format!("https://www.kayak.it{url}") } else { url.into() } }

pub fn read(raw: &Path, files: &Files, out: &mut Out, seen: &mut Seen) -> Result<Found> {
    let trips = sorted(&raw.join("trips"))?;
    let mut names = Vec::new();
    for t in &trips { for e in list(&json(&t.join("events.json"))?) { for p in list(&e["travelers"]) { names.push(format!("{} {}", p["firstName"].as_str().unwrap_or_default(), p["lastName"].as_str().unwrap_or_default())) } } }
    let people = People::new(&names);
    let mut found = Found { people: people.names().clone(), ..Default::default() };
    let mut pictures = BTreeMap::new();
    let folder = raw.join("images");
    if folder.exists() { for (url, name) in json(&folder.join("index.json"))?.as_object().context("the list of pictures")? {
        let bytes = fs::read(folder.join(name.as_str().unwrap_or_default()))?; let file = files.put(&bytes)?;
        if let Some((kind, _)) = what(&bytes) { out.say(&Source::kayak(), &file, "type", kind); out.say(&Source::kayak(), &file, "bytes", bytes.len()); pictures.insert(url.clone(), file); }
    } }
    let mut r = Reader { out, seen, people, kind: String::new(), me: Source::kayak(), zone: None, pictures };
    for (id, name) in &found.people { r.say(id, "name", name.clone()) }

    let mut mails: BTreeMap<String, String> = BTreeMap::new(); // KAYAK's id of an email -> its number here
    for f in sorted(&raw.join("emails"))? { if f.to_string_lossy().ends_with(".meta.json") { mails.insert(json(&f)?["id"].as_str().context("an email without an id")?.into(), f.file_name().unwrap().to_string_lossy().split('.').next().unwrap().into()); } }
    let mut attached: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for f in sorted(&raw.join("attachments"))? { attached.entry(f.file_name().unwrap().to_string_lossy().split('-').next().unwrap().into()).or_default().push(f) }

    for dir in trips {
        let t = json(&dir.join("trip.json"))?;
        r.kind = "trip".into(); r.seen.all("trip", &t);
        let id = format!("trip:kayak-{}", r.text("", &t, "tripId").context("a trip without an id")?);
        r.say(&id, "raw", t.clone()); r.say(&id, "owner", ME);
        r.copy(&id, "", &t, &[("tripName", "name"), ("startDate", "start"), ("endDate", "end"), ("tripShareUrl.url", "link")]);
        if r.take("", &t, "isBusiness") == Some(Value::Bool(true)) { r.say(&id, "business", true) }
        // KAYAK mixes a town with its airport here: the spot is the town's.
        let d = &t["destination"];
        r.zone = d["timezone"].as_str().map(Into::into);
        if let Some(name) = r.text("destination", d, "name") {
            let p = format!("place:kayak-town-{}", slug(&name));
            r.say(&p, "type", "town"); r.copy(&p, "destination", d, &[("name", "name"), ("localizedDisplayName", "full_name"), ("timezone", "zone"), ("airportCode", "nearest_airport"), ("airportName", "nearest_airport_name")]);
            if let Some(at) = point(r.take("destination", d, "coordinates")) { r.say(&p, "at", at) }
            r.say(&id, "destination", p)
        }
        found.trips.push(Trip { id: id.clone(), start: t["startDate"].as_str().unwrap_or_default().into(), end: t["endDate"].as_str().unwrap_or_default().into() });
        for e in list(&json(&dir.join("events.json"))?) { r.event(e, &id, &mut found.legs)? }
        for extra in ["notes.json", "orderDetails.json", "sharing.json"] { let v = json(&dir.join(extra))?; if !crate::out::empty(&v) { r.out.note(format!("{extra} is not empty, and was not read")) } }
        let summary = json(&dir.join("flightSummary.json"))?; if list(&summary["bookedFlightNotes"]).iter().any(|n| !crate::out::empty(n)) { r.out.note("KAYAK has notes on the state of booked flights, and they were not read") }

        let links = json(&dir.join("parsedEmails.json"))?; r.kind = "email".into(); r.seen.all("email", &links);
        for l in list(&links) {
            let booking = format!("booking:kayak-{}", r.text("", l, "eventId").unwrap_or_default());
            for m in list(&l["parsedEmails"]) {
                let Some(number) = r.text("parsedEmails", m, "id").and_then(|i| mails.remove(&i)) else { r.out.note("An email is named but was not found"); continue };
                let bytes = fs::read(raw.join("emails").join(format!("{number}.viewbody.html")))?;
                let mail = files.put(&bytes)?;
                r.say(&mail, "type", "text/html"); r.say(&mail, "bytes", bytes.len()); r.say(&booking, &format!("files/{mail}"), true);
                r.copy(&mail, "parsedEmails", m, &[("subject", "subject"), ("subject", "name"), ("fromEmail", "from")]);
                if let Some(t) = r.text("parsedEmails", m, "receivedDate") { if let Ok(t) = t.parse() { r.say(&mail, "received", serde_json::to_value(Moment::new(t, None))?) } }
                for f in attached.remove(&number).unwrap_or_default() {
                    let bytes = fs::read(&f)?;
                    let Some((kind, end)) = what(&bytes) else { r.out.note(format!("A kind of attachment that is not known: {}", f.file_name().unwrap().to_string_lossy())); continue };
                    if bytes.len() < 100 && kind == "image/gif" { r.out.note("Pictures of 1 x 1 dot in emails, used to track the reader, are left out"); continue }
                    let file = files.put(&bytes)?;
                    r.say(&file, "type", kind); r.say(&file, "bytes", bytes.len()); r.say(&mail, &format!("files/{file}"), true);
                    // Logos and drawings stay with the email. Documents belong to the booking as well.
                    if !kind.starts_with("image/") { r.say(&file, "name", format!("{}.{end}", m["subject"].as_str().unwrap_or("Document").trim_end_matches(&format!(".{end}")))); r.say(&booking, &format!("files/{file}"), true) }
                }
            }
        }
    }
    for n in mails.values() { r.out.note(format!("Email {n} belongs to no booking")) }
    for n in attached.keys() { r.out.note(format!("The attachments of email {n} belong to no booking")) }
    Ok(found)
}

fn what(b: &[u8]) -> Option<(&'static str, &'static str)> {
    Some(if b.starts_with(b"%PDF") { ("application/pdf", "pdf") } else if b.starts_with(b"\x89PNG") { ("image/png", "png") } else if b.starts_with(b"GIF8") { ("image/gif", "gif") }
        else if b.starts_with(b"\xff\xd8") { ("image/jpeg", "jpg") } else if b.starts_with(b"BEGIN:VCALENDAR") { ("text/calendar", "ics") } else { return None })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_texts_are_read() {
        assert_eq!((minutes("16 h 40 min"), minutes("45 min"), minutes("2 h"), minutes("1 g 1 h")), (1000, 45, 120, 1500));
        assert_eq!(Reader::seat("Voiture: 11 Place: 62"), (Some("11".into()), Some("62".into())));
        assert_eq!(Reader::seat("Carrozza : 2 Posto : 1C"), (Some("2".into()), Some("1C".into())));
        assert_eq!(Reader::seat("30F"), (None, Some("30F".into())));
        assert_eq!(Reader::seat("Carrozza: 1 Posto: 2A,Carrozza: 1 Posto: 2B"), (None, None));
    }
}
