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

pub struct Field { pub key: &'static str, pub name: &'static str, pub is: Type, pub section: &'static str }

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

const fn f(section: &'static str, key: &'static str, name: &'static str, is: Type) -> Field { Field { key, name, is, section } }

macro_rules! fields { ($($section:literal: $($key:literal $name:literal $is:expr),+;)+) => { &[$($(f($section, $key, $name, $is)),+),+] } }

/// Things said of one traveller on one item, under `people/<id>/…`.
pub const TRAVELLER: &[Field] = fields! { "Travellers":
    "seat" "Seat" Code, "seat_type" "Seat type" Text, "coach" "Coach" Code, "cabin" "Class" Text, "ticket" "Ticket" Code,
    "loyalty" "Loyalty number" Code, "boarding_pass" "Boarding pass" Of("file"), "group" "Boarding group" Code;
};

pub static KINDS: &[Kind] = &[
    Kind { id: "trip", name: "Trip", item: false, shape: Shape::None, fields: fields! {
        "Trip": "name" "Name" Text, "owner" "Whose trip" Of("person"), "start" "From" Date, "end" "To" Date, "destination" "Destination" Of("place"),
            "purpose" "Purpose" Text, "note" "Notes" Long, "cover" "Picture" Of("file");
        "Travellers": "people" "Travellers" Set("person");
        "Documents": "files" "Documents" Set("file");
    } },
    Kind { id: "flight", name: "Flight", item: true, shape: Shape::Journey, fields: fields! {
        "Flight": "number" "Flight" Code, "airline" "Airline" Of("company"), "operator" "Operated by" Of("company"),
            "codeshare" "Also sold as" Text, "status" "Status" Text, "cancelled" "Cancelled" Yes;
        "Departure": "from" "From" Of("place"), "from_terminal" "Terminal" Code, "from_gate" "Gate" Code, "check_in" "Check-in" Text, "boarding" "Boarding" Moment,
            "departs" "Scheduled" Moment, "departs_expected" "Expected" Moment, "departed" "Actual" Moment, "took_off" "Took off" Moment;
        "Arrival": "to" "To" Of("place"), "to_terminal" "Terminal" Code, "to_gate" "Gate" Code, "belt" "Baggage belt" Code,
            "arrives" "Scheduled" Moment, "arrives_expected" "Expected" Moment, "landed" "Landed" Moment, "arrived" "Actual" Moment;
        "Travellers": "people" "Travellers" Set("person"),
            // Only where it is not the purpose of the whole trip.
            "purpose" "Purpose" Text;
        "Aircraft": "aircraft" "Aircraft" Text, "registration" "Registration" Code, "picture" "Picture" Of("file");
        "Booking": "booking" "Booking" Of("booking");
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "trip" "Trip" Of("trip");
    } },
    Kind { id: "train", name: "Train", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "bus", name: "Bus", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "ferry", name: "Ferry", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "transfer", name: "Transfer", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "car", name: "Car", item: true, shape: Shape::Journey, fields: fields! {
        "Car": "company" "Company" Of("company"), "car_type" "Type" Text, "details" "Details" Long, "cancelled" "Cancelled" Yes;
        "Pick-up": "from" "Where" Of("place"), "departs" "When" Moment;
        "Return": "to" "Where" Of("place"), "arrives" "When" Moment;
        "Travellers": "people" "Drivers and passengers" Set("person");
        "Booking": "booking" "Booking" Of("booking");
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "trip" "Trip" Of("trip");
    } },
    Kind { id: "stay", name: "Stay", item: true, shape: Shape::Stay, fields: fields! {
        "Stay": "name" "Name" Text, "place" "Where" Of("place"), "arrives" "Check-in" Moment, "departs" "Check-out" Moment, "cancelled" "Cancelled" Yes;
        "Room": "room" "Room" Code, "room_type" "Room type" Text, "rooms" "Rooms" Number, "guests" "Guests" Number, "door" "Door code" Code, "wifi" "Wi-Fi" Text;
        "Hotel": "phone" "Phone" Phone, "website" "Website" Link, "summary" "Summary" Text, "about" "About" Long, "stars" "Stars" Number, "score" "Score" Number, "reviews" "Reviews" Number, "picture" "Picture" Of("file");
        "Travellers": "people" "Guests" Set("person");
        "Booking": "booking" "Booking" Of("booking");
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "trip" "Trip" Of("trip");
    } },
    Kind { id: "activity", name: "Activity", item: true, shape: Shape::Visit, fields: fields! {
        "Activity": "name" "Name" Text, "type" "Type" Text, "place" "Where" Of("place"), "arrives" "Starts" Moment, "departs" "Ends" Moment, "phone" "Phone" Phone, "website" "Website" Link, "cancelled" "Cancelled" Yes;
        "Travellers": "people" "Who" Set("person");
        "Booking": "booking" "Booking" Of("booking");
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "picture" "Picture" Of("file"), "trip" "Trip" Of("trip");
    } },
    Kind { id: "note", name: "Note", item: true, shape: Shape::Visit, fields: fields! {
        "Note": "name" "Title" Text, "note" "Text" Long, "arrives" "When" Moment, "place" "Where" Of("place"), "files" "Documents" Set("file"), "trip" "Trip" Of("trip");
    } },
    Kind { id: "booking", name: "Booking", item: false, shape: Shape::None, fields: fields! {
        "Booking": "code" "Confirmation" Code, "reference" "Agency reference" Code, "booked" "Booked on" Date, "cancelled" "Cancelled" Yes, "site" "Booked with" Of("company"), "phone" "Phone" Phone;
        "Payment": "price" "Price" Money, "payment" "Paid with" Text;
        "More": "policies" "Policies" Long, "people" "Names on it" Set("person"), "files" "Emails and documents" Set("file"), "note" "Notes" Long;
    } },
    // Airlines, railways, rentals, sites that sell. An airline's id is its code, `company:XX`: the same on every device.
    Kind { id: "company", name: "Company", item: false, shape: Shape::None, fields: fields! {
        "Company": "name" "Name" Text, "code" "Code" Code, "phone" "Phone" Phone, "website" "Website" Link, "logo" "Logo" Of("file"), "note" "Notes" Long;
    } },
    Kind { id: "person", name: "Person", item: false, shape: Shape::None, fields: fields! {
        "Person": "name" "Name" Text, "first" "First name" Text, "last" "Last name" Text, "relation" "Relation" Text, "picture" "Picture" Of("file"), "colour" "Colour" Text, "birthday" "Birthday" Date, "follow" "Follow their trips" Yes;
        "Contact": "phone" "Phone" Phone, "email" "Email" Email;
        // One field per company: `loyalty/<company id>`.
        "Loyalty": "loyalty" "Loyalty numbers" Text;
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "home" "Home" Of("place");
    } },
    // An airport's id is its IATA code, `place:XXX`: the same on every device.
    Kind { id: "place", name: "Place", item: false, shape: Shape::None, fields: fields! {
        "Place": "name" "Name" Text, "type" "Type" Text, "code" "Code" Code, "city" "City" Text, "nearest_airport" "Nearest airport" Code, "country" "Country" Text, "address" "Address" Long,
            "at" "On the map" Point, "zone" "Time zone" Text, "phone" "Phone" Phone, "website" "Website" Link, "note" "Notes" Long;
    } },
    // The id is the hash of the contents, so the same file is kept and uploaded once.
    Kind { id: "file", name: "Document", item: false, shape: Shape::None, fields: fields! {
        "Document": "name" "Name" Text, "type" "Type" Text, "sort" "Sort of document" Text, "bytes" "Size" Number, "from" "From" Text, "received" "Received" Moment, "subject" "Subject" Text, "files" "Attachments" Set("file");
    } },
    // One per question put to an online service, so that no device asks it again. Its answer is one field, never half of one.
    Kind { id: "answer", name: "Saved answer", item: false, shape: Shape::None, fields: fields! { "Answer": "answer" "Answer" Long, "taken" "Being asked by" Text; } },
    // One per service and month. Each device counts its own calls in `calls/<device>`, so none is lost in a merge.
    // And one per service, without a month: what it said itself is left, in one field.
    Kind { id: "budget", name: "Calls made", item: false, shape: Shape::None, fields: fields! { "Calls": "calls" "Calls" Number, "limit" "Limit" Number, "said" "Left, as the service says" Long; } },
    // What there was in a year that is over, in a few lines, for devices that do not hold it: `year:2024`. Any device that holds it whole works it out.
    Kind { id: "year", name: "Year", item: false, shape: Shape::None, fields: fields! { "Year": "trips" "Trips" Long, "routes" "Routes" Long, "people" "People" Long; } },
    Kind { id: "setting", name: "Setting", item: false, shape: Shape::None, fields: fields! { "Setting": "value" "Value" Text; } },
];

// `seats`: those of a ticket that does not say who sits where. Shown until each has their own, never typed.
const GROUND: &[Field] = fields! {
    "Journey": "service" "Service" Text, "number" "Number" Code, "company" "Company" Of("company"), "status" "Status" Text, "cancelled" "Cancelled" Yes;
    "Departure": "from" "From" Of("place"), "from_platform" "Platform" Code, "departs" "Scheduled" Moment, "departs_expected" "Expected" Moment, "departed" "Actual" Moment;
    "Arrival": "to" "To" Of("place"), "to_platform" "Platform" Code, "arrives" "Scheduled" Moment, "arrives_expected" "Expected" Moment, "arrived" "Actual" Moment;
    "Travellers": "people" "Travellers" Set("person"), "coach" "Coach" Code, "seats" "Seats" Text;
    "Booking": "booking" "Booking" Of("booking");
    "More": "note" "Notes" Long, "files" "Documents" Set("file"), "trip" "Trip" Of("trip");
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
