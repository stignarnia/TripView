//! What each kind of record is made of. The database does not read this: it is for the interface and
//! the import. A field that is not here still works, and is shown under "Other".

/// How a field is written, shown and edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Text, Long, Code, Number, Yes, Money, Link, Phone, Email, Minutes, Date,
    /// [`crate::Moment`]
    Moment,
    /// What the source sent, untouched: JSON.
    Raw,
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
    "loyalty" "Loyalty number" Code, "title" "Title on the ticket" Text, "boarding_pass" "Boarding pass" Of("file"), "group" "Boarding group" Code;
};

pub static KINDS: &[Kind] = &[
    Kind { id: "trip", name: "Trip", item: false, shape: Shape::None, fields: fields! {
        "Trip": "name" "Name" Text, "owner" "Whose trip" Of("person"), "start" "From" Date, "end" "To" Date, "destination" "Destination" Of("place"),
            "purpose" "Purpose" Text, "business" "Business" Yes, "note" "Notes" Long, "cover" "Picture" Of("file"), "link" "Online" Link, "guessed" "Put together by the import" Yes, "raw" "Original" Raw;
        "Travellers": "people" "Travellers" Set("person");
        "Documents": "files" "Documents" Set("file");
    } },
    Kind { id: "flight", name: "Flight", item: true, shape: Shape::Journey, fields: fields! {
        "Flight": "number" "Flight" Code, "airline" "Airline" Text, "airline_code" "Airline code" Code, "operator" "Operated by" Text, "operator_code" "Operator code" Code,
            "codeshare" "Also sold as" Text, "status" "Status" Text, "cancelled" "Cancelled" Yes, "minutes" "Duration" Minutes, "distance" "Distance, km" Number;
        "Departure": "from" "From" Of("place"), "from_terminal" "Terminal" Code, "from_gate" "Gate" Code, "check_in" "Check-in" Text, "boarding" "Boarding" Moment,
            "departs" "Scheduled" Moment, "departs_expected" "Expected" Moment, "departed" "Actual" Moment, "took_off" "Took off" Moment;
        "Arrival": "to" "To" Of("place"), "to_terminal" "Terminal" Code, "to_gate" "Gate" Code, "belt" "Baggage belt" Code,
            "arrives" "Scheduled" Moment, "arrives_expected" "Expected" Moment, "landed" "Landed" Moment, "arrived" "Actual" Moment;
        "Travellers": "people" "Travellers" Set("person"), "seats" "Seats" Text, "cabin" "Class" Text, "purpose" "Purpose" Text;
        "Aircraft": "aircraft" "Aircraft" Text, "registration" "Registration" Code, "picture" "Picture" Of("file");
        "Booking": "booking" "Booking" Of("booking"), "phone" "Airline phone" Phone;
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "logo" "Logo" Of("file"), "operator_logo" "Operator's logo" Of("file"), "trip" "Trip" Of("trip"), "byair_codeshare" "byAir codeshare number" Code, "raw" "Original" Raw;
    } },
    Kind { id: "train", name: "Train", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "bus", name: "Bus", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "ferry", name: "Ferry", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "transfer", name: "Transfer", item: true, shape: Shape::Journey, fields: GROUND },
    Kind { id: "car", name: "Car", item: true, shape: Shape::Journey, fields: fields! {
        "Car": "name" "Company" Text, "car_type" "Type" Text, "details" "Details" Long, "phone" "Phone" Phone, "company_code" "Company code" Code, "town" "Town" Text, "town_name" "Town in full" Text, "nearest_airport" "Nearest airport" Code, "cancelled" "Cancelled" Yes;
        "Pick-up": "from" "Where" Of("place"), "departs" "When" Moment, "departs_guessed" "Time is a guess" Yes;
        "Return": "to" "Where" Of("place"), "arrives" "When" Moment, "arrives_guessed" "Time is a guess" Yes;
        "Travellers": "people" "Drivers and passengers" Set("person");
        "Booking": "booking" "Booking" Of("booking");
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "logo" "Logo" Of("file"), "trip" "Trip" Of("trip");
    } },
    Kind { id: "stay", name: "Stay", item: true, shape: Shape::Stay, fields: fields! {
        "Stay": "name" "Name" Text, "place" "Where" Of("place"), "arrives" "Check-in" Moment, "departs" "Check-out" Moment, "arrives_guessed" "Check-in is a guess" Yes,
            "departs_guessed" "Check-out is a guess" Yes, "nights" "Nights" Number, "cancelled" "Cancelled" Yes;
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
        "Booking": "code" "Confirmation" Code, "reference" "Agency reference" Code, "booked" "Booked on" Date, "cancelled" "Cancelled" Yes, "ways" "Ways" Text, "business" "Business" Yes, "split" "Split booking" Yes, "added" "Added on" Date, "added_by" "Added by" Text, "changed" "Changed on" Date, "changed_by" "Changed by" Text;
        "Booked with": "site" "Site" Text, "site_code" "Site code" Code, "website" "Website" Link, "phone" "Phone" Phone, "logo" "Logo" Of("file");
        "Payment": "price" "Price" Money, "payment" "Paid with" Text;
        "More": "policies" "Policies" Long, "people" "Names on it" Set("person"), "files" "Emails and documents" Set("file"), "note" "Notes" Long, "raw" "Original" Raw;
    } },
    Kind { id: "person", name: "Person", item: false, shape: Shape::None, fields: fields! {
        "Person": "name" "Name" Text, "first" "First name" Text, "last" "Last name" Text, "relation" "Relation" Text, "picture" "Picture" Of("file"), "colour" "Colour" Text, "birthday" "Birthday" Date, "follow" "Follow their trips" Yes;
        "Contact": "phone" "Phone" Phone, "email" "Email" Email;
        // One field per company: `loyalty/<airline code>`.
        "Loyalty": "loyalty" "Loyalty numbers" Text;
        "More": "note" "Notes" Long, "files" "Documents" Set("file"), "home" "Home" Of("place");
    } },
    Kind { id: "place", name: "Place", item: false, shape: Shape::None, fields: fields! {
        "Place": "name" "Name" Text, "full_name" "Full name" Text, "type" "Type" Text, "code" "Code" Code, "city" "City" Text, "city_name" "City in full" Text, "nearest_airport" "Nearest airport" Code, "nearest_airport_name" "Nearest airport's name" Text, "city_code" "City code" Code, "country" "Country" Text, "address" "Address" Long, "short_address" "Short address" Text,
            "at" "On the map" Point, "zone" "Time zone" Text, "phone" "Phone" Phone, "website" "Website" Link, "note" "Notes" Long;
    } },
    // The id is the hash of the contents, so the same file is kept and uploaded once.
    Kind { id: "file", name: "Document", item: false, shape: Shape::None, fields: fields! {
        "Document": "name" "Name" Text, "type" "Type" Text, "bytes" "Size" Number, "from" "From" Text, "received" "Received" Moment, "subject" "Subject" Text, "source" "Came from" Link, "files" "Attachments" Set("file");
    } },
    // One per question put to an online service, so that no device asks it again. Its answer is one field, never half of one.
    Kind { id: "answer", name: "Saved answer", item: false, shape: Shape::None, fields: fields! { "Answer": "answer" "Answer" Long, "taken" "Being asked by" Text; } },
    // One per service and month. Each device counts its own calls in `calls/<device>`, so none is lost in a merge.
    Kind { id: "budget", name: "Calls made", item: false, shape: Shape::None, fields: fields! { "Calls": "calls" "Calls" Number, "limit" "Limit" Number; } },
    Kind { id: "setting", name: "Setting", item: false, shape: Shape::None, fields: fields! { "Setting": "value" "Value" Text; } },
];

const GROUND: &[Field] = fields! {
    "Journey": "number" "Number" Code, "company" "Company" Text, "company_code" "Company code" Code, "status" "Status" Text, "cancelled" "Cancelled" Yes, "minutes" "Duration" Minutes;
    "Departure": "from" "From" Of("place"), "from_platform" "Platform" Code, "departs" "Scheduled" Moment, "departs_expected" "Expected" Moment, "departed" "Actual" Moment;
    "Arrival": "to" "To" Of("place"), "to_platform" "Platform" Code, "arrives" "Scheduled" Moment, "arrives_expected" "Expected" Moment, "arrived" "Actual" Moment;
    "Travellers": "people" "Travellers" Set("person"), "seats" "Seats" Text, "cabin" "Class" Text;
    "Booking": "booking" "Booking" Of("booking"), "phone" "Phone" Phone;
    "More": "note" "Notes" Long, "files" "Documents" Set("file"), "logo" "Logo" Of("file"), "trip" "Trip" Of("trip");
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
