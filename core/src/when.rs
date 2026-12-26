use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use serde::{Deserialize, Serialize};

/// A time as a ticket prints it: the clock on the wall, and where that wall is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moment {
    pub local: DateTime,
    /// Such as `Europe/Lisbon`. Missing when the source did not say and it could not be worked out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

impl Moment {
    pub fn new(local: DateTime, zone: Option<&str>) -> Self { Self { local, zone: zone.map(Into::into) } }
    /// The same instant for everyone. Without a zone there is none.
    pub fn instant(&self) -> Option<Timestamp> {
        TimeZone::get(self.zone.as_deref()?).ok()?.to_timestamp(self.local).ok()
    }
    /// For sorting: a missing zone counts as UTC, at most some hours out.
    pub fn order(&self) -> Timestamp {
        self.instant().or_else(|| TimeZone::UTC.to_timestamp(self.local).ok()).unwrap_or(Timestamp::UNIX_EPOCH)
    }
}
