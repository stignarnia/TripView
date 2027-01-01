//! What each kind of record is made of. The database does not read this: it is for the interface. A field that is not here still works, and is shown under "Other".

/// How a field is written, shown and edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Text, Long, Code, Number, Yes, Money, Link, Phone, Email, Date,
    /// [`crate::Moment`]
    Moment,
    /// `[longitude, latitude]`
    Point,
    /// The id of a record of this kind.
    Of(&'static str),
    /// Members as fields: `people/<id>`. What is said of one member is under it: `people/<id>/seat`.
    Set(&'static str),
}
use Type::*;

/// `shared`: whoever gets a trip by link sees it. Every field has to say `shared` or `private`, or nothing compiles: so a new one is neither forgotten there nor given away by mistake.
/// Private is what tells about people, what a booking could be changed with, and what was written for oneself.
pub struct Field { pub key: &'static str, pub name: &'static str, pub is: Type, pub section: &'static str, pub shared: bool }

pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    /// Belongs to a trip, and has a place on its timeline.
    pub item: bool,
    pub shape: Shape,
    pub fields: &'static [Field],
}

/// How an item looks on the map and in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape { None, Journey, Stay, Visit }

const fn f(section: &'static str, open: bool, key: &'static str, name: &'static str, is: Type) -> Field { Field { key, name, is, section, shared: open } }

macro_rules! open { (shared) => { true }; (private) => { false } }
macro_rules! fields { ($($section:literal: $($who:ident $key:literal $name:literal $is:expr),+;)+) => { &[$($(f($section, open!($who), $key, $name, $is)),+),+] } }

/// Things said of one traveller on one item, under `people/<id>/…`.
pub const TRAVELLER: &[Field] = fields! { "Travellers":
    private "seat" "Seat" Code, private "seat_type" "Seat type" Text, private "seat_special" "Special seat" Text, private "coach" "Coach" Code, private "cabin" "Class" Text, private "ticket" "Ticket" Code,
    private "loyalty" "Loyalty number" Code, private "boarding_pass" "Boarding pass" Of("file"), private "group" "Boarding group" Code;
};

pub static KINDS: &[Kind] = &[
    Kind { id: "trip", name: "Trip", item: false, shape: Shape::None, fields: fields! {
        "Trip": shared "name" "Name" Text, private "owner" "Traveller" Of("person"), shared "start" "From" Date, shared "end" "To" Date, shared "destination" "Destination" Of("place"),
            private "purpose" "Purpose" Text, private "note" "Notes" Long, private "cover" "Picture" Of("file");
        "Travellers": private "people" "Travellers" Set("person");
        "Documents": private "files" "Documents" Set("file");
    } },
    Kind { id: "flight", name: "Flight", item: true, shape: Shape::Journey, fields: fields! {
        "Flight": shared "number" "Flight" Code, shared "airline" "Airline" Of("company"), shared "operator" "Operated by" Of("company"),
            shared "codeshare" "Also sold as" Text, shared "status" "Status" Text, shared "cancelled" "Cancelled" Yes;
        "Departure": shared "from" "From" Of("place"), shared "from_terminal" "Terminal" Code, shared "from_gate" "Gate" Code, shared "check_in" "Check-in" Text, shared "boarding" "Boarding" Moment,
            shared "departs" "Scheduled" Moment, shared "departs_expected" "Expected" Moment, shared "departed" "Actual" Moment, shared "took_off" "Took off" Moment;
        "Arrival": shared "to" "To" Of("place"), shared "to_terminal" "Terminal" Code, shared "to_gate" "Gate" Code, shared "belt" "Baggage belt" Code,
            shared "arrives" "Scheduled" Moment, shared "arrives_expected" "Expected" Moment, shared "landed" "Landed" Moment, shared "arrived" "Actual" Moment;
        "Travellers": private "people" "Travellers" Set("person"),
            // Only where it is not the purpose of the whole trip.
            private "purpose" "Purpose" Text;
        "Aircraft": shared "aircraft" "Aircraft" Text, shared "registration" "Registration" Code, private "picture" "Picture" Of("file");
        "Booking": private "booking" "Booking" Of("booking");
        "More": private "note" "Notes" Long, private "files" "Documents" Set("file"), shared "trip" "Trip" Of("trip");
    } },
    Kind { id: "train", name: "Train", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "bus", name: "Bus", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "ferry", name: "Ferry", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "transfer", name: "Transfer", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "car", name: "Car", item: true, shape: Shape::Journey, fields: fields! {
        "Car": shared "company" "Company" Of("company"), private "car_type" "Type" Text, private "details" "Details" Long, shared "cancelled" "Cancelled" Yes;
        "Pick-up": shared "from" "Where" Of("place"), shared "departs" "When" Moment;
        "Return": shared "to" "Where" Of("place"), shared "arrives" "When" Moment;
        "Travellers": private "people" "Drivers and passengers" Set("person");
        "Booking": private "booking" "Booking" Of("booking");
        "More": private "note" "Notes" Long, private "files" "Documents" Set("file"), shared "trip" "Trip" Of("trip");
    } },
    Kind { id: "stay", name: "Stay", item: true, shape: Shape::Stay, fields: fields! {
        "Stay": shared "name" "Name" Text, shared "place" "Where" Of("place"), shared "arrives" "Check-in" Moment, shared "departs" "Check-out" Moment, shared "cancelled" "Cancelled" Yes;
        "Room": private "room" "Room" Code, private "room_type" "Room type" Text, private "rooms" "Rooms" Number, private "guests" "Guests" Number, private "door" "Door code" Code, private "wifi" "Wi-Fi" Text;
        "Hotel": private "phone" "Phone" Phone, private "website" "Website" Link, private "summary" "Summary" Text, private "about" "About" Long, private "stars" "Stars" Number, private "score" "Score" Number, private "reviews" "Reviews" Number, private "picture" "Picture" Of("file");
        "Travellers": private "people" "Guests" Set("person");
        "Booking": private "booking" "Booking" Of("booking");
        "More": private "note" "Notes" Long, private "files" "Documents" Set("file"), shared "trip" "Trip" Of("trip");
    } },
    Kind { id: "activity", name: "Activity", item: true, shape: Shape::Visit, fields: fields! {
        "Activity": shared "name" "Name" Text, shared "type" "Type" Text, shared "place" "Where" Of("place"), shared "arrives" "Starts" Moment, shared "departs" "Ends" Moment, private "phone" "Phone" Phone, private "website" "Website" Link, shared "cancelled" "Cancelled" Yes;
        "Travellers": private "people" "Who" Set("person");
        "Booking": private "booking" "Booking" Of("booking");
        "More": private "note" "Notes" Long, private "files" "Documents" Set("file"), private "picture" "Picture" Of("file"), shared "trip" "Trip" Of("trip");
    } },
    Kind { id: "note", name: "Note", item: true, shape: Shape::Visit, fields: fields! {
        "Note": private "name" "Title" Text, private "note" "Text" Long, private "arrives" "When" Moment, private "place" "Where" Of("place"), private "files" "Documents" Set("file"), private "trip" "Trip" Of("trip");
    } },
    Kind { id: "booking", name: "Booking", item: false, shape: Shape::None, fields: fields! {
        "Booking": private "code" "Confirmation" Code, private "reference" "Agency reference" Code, private "booked" "Booked on" Date, private "cancelled" "Cancelled" Yes, private "site" "Booked with" Of("company"), private "phone" "Phone" Phone;
        "Payment": private "price" "Price" Money, private "payment" "Paid with" Text;
        "More": private "policies" "Policies" Long, private "people" "Names on it" Set("person"), private "files" "Emails and documents" Set("file"), private "note" "Notes" Long;
    } },
    // Airlines, railways, rentals, sites that sell. An airline's id is its code, `company:XX`: the same on every device.
    Kind { id: "company", name: "Company", item: false, shape: Shape::None, fields: fields! {
        "Company": shared "name" "Name" Text, shared "code" "Code" Code, private "phone" "Phone" Phone, private "website" "Website" Link, private "logo" "Logo" Of("file"), private "note" "Notes" Long;
    } },
    Kind { id: "person", name: "Person", item: false, shape: Shape::None, fields: fields! {
        "Person": private "name" "Name" Text, private "first" "First name" Text, private "last" "Last name" Text, private "relation" "Relation" Text, private "picture" "Picture" Of("file"), private "colour" "Colour" Text, private "birthday" "Birthday" Date, private "follow" "Follow their trips" Yes;
        "Contact": private "phone" "Phone" Phone, private "email" "Email" Email;
        // One field per company: `loyalty/<company id>`.
        "Loyalty": private "loyalty" "Loyalty numbers" Text;
        "More": private "note" "Notes" Long, private "files" "Documents" Set("file"), private "home" "Home" Of("place");
    } },
    // An airport's id is its IATA code, `place:XXX`: the same on every device.
    Kind { id: "place", name: "Place", item: false, shape: Shape::None, fields: fields! {
        "Place": shared "name" "Name" Text, shared "type" "Type" Text, shared "code" "Code" Code, shared "city" "City" Text, shared "nearest_airport" "Nearest airport" Code, shared "country" "Country" Text, private "address" "Address" Long,
            shared "at" "On the map" Point, shared "zone" "Time zone" Text, private "phone" "Phone" Phone, private "website" "Website" Link, private "note" "Notes" Long;
    } },
    // The id is the hash of the contents, so the same file is kept and uploaded once.
    Kind { id: "file", name: "Document", item: false, shape: Shape::None, fields: fields! {
        "Document": private "name" "Name" Text, private "type" "Type" Text, private "sort" "Sort of document" Text, private "sort_other" "Description" Text, private "bytes" "Size" Number, private "from" "From" Text, private "received" "Received" Moment, private "subject" "Subject" Text, private "files" "Attachments" Set("file");
    } },
    // One per question put to an online service, so that no device asks it again. Its answer is one field, never half of one.
    Kind { id: "answer", name: "Saved answer", item: false, shape: Shape::None, fields: fields! { "Answer": private "answer" "Answer" Long, private "taken" "Being asked by" Text; } },
    // One per service and month. Each device counts its own calls in `calls/<device>`, so none is lost in a merge.
    // And one per service, without a month: what it said itself is left, in one field.
    Kind { id: "budget", name: "Calls made", item: false, shape: Shape::None, fields: fields! { "Calls": private "calls" "Calls" Number, private "limit" "Limit" Number, private "said" "Left, as the service says" Long; } },
    // What there was in a year that is over, in a few lines, for devices that do not hold it: `year:2024`. Any device that holds it whole works it out.
    Kind { id: "year", name: "Year", item: false, shape: Shape::None, fields: fields! { "Year": private "trips" "Trips" Long, private "routes" "Routes" Long, private "people" "People" Long, private "mine" "Statistics" Long; } },
    Kind { id: "setting", name: "Setting", item: false, shape: Shape::None, fields: fields! { "Setting": private "value" "Value" Text; } },
];

const GROUND: &[Field] = fields! {
    "Journey": shared "service" "Service" Text, shared "number" "Number" Code, shared "company" "Company" Of("company"), shared "status" "Status" Text, shared "cancelled" "Cancelled" Yes;
    "Departure": shared "from" "From" Of("place"), shared "from_platform" "Platform" Code, shared "departs" "Scheduled" Moment, shared "departs_expected" "Expected" Moment, shared "departed" "Actual" Moment;
    "Arrival": shared "to" "To" Of("place"), shared "to_platform" "Platform" Code, shared "arrives" "Scheduled" Moment, shared "arrives_expected" "Expected" Moment, shared "arrived" "Actual" Moment;
    "Travellers": private "people" "Travellers" Set("person"), private "coach" "Coach" Code;
    "Booking": private "booking" "Booking" Of("booking");
    "More": private "note" "Notes" Long, private "files" "Documents" Set("file"), shared "trip" "Trip" Of("trip");
};

/// The user, as a person like any other.
pub const ME: &str = "person:me";
/// Friends whose name the user has not given. Not one person: anyone.
pub const UNNAMED: &str = "person:unnamed";

pub fn kind(id: &str) -> Option<&'static Kind> { KINDS.iter().find(|k| k.id == id) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn the_descriptions_fit_together() {
        let ids: HashSet<_> = KINDS.iter().map(|k| k.id).collect();
        assert_eq!(ids.len(), KINDS.len());
        for k in KINDS {
            let keys: HashSet<_> = k.fields.iter().map(|f| f.key).collect();
            assert_eq!(keys.len(), k.fields.len(), "{} has a field twice", k.id);
            for f in k.fields { if let Of(to) | Set(to) = f.is { assert!(ids.contains(to), "{}.{} points to {to}", k.id, f.key) } }
            assert!(!keys.contains("deleted"));
            let needs: &[&str] = match k.shape { Shape::None => &[], Shape::Journey => &["from", "to", "departs", "arrives"], Shape::Stay => &["place", "arrives", "departs"], Shape::Visit => &["place", "arrives"] };
            assert!(needs.iter().all(|n| keys.contains(n)), "{} cannot be drawn", k.id);
            assert_eq!(k.item, keys.contains("trip"), "{}", k.id);
        }
    }
    #[test]
    fn times_sort_across_zones() {
        let at = |t: &str, z| crate::Moment::new(t.parse().unwrap(), z);
        assert!(at("2026-04-03T10:50", Some("Asia/Tokyo")).order() < at("2026-04-03T04:00", Some("Europe/Rome")).order());
        assert_eq!(at("2026-04-03T10:50", None).instant(), None);
        let m = at("2026-04-03T10:50", Some("Asia/Tokyo"));
        assert_eq!(serde_json::from_value::<crate::Moment>(serde_json::to_value(&m).unwrap()).unwrap(), m);
    }
}
