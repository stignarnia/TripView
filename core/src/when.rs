use jiff::{Timestamp, civil::{Date, DateTime}, tz::TimeZone};
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};

/// A time as a ticket prints it: the clock on the wall, and where that wall is.
/// Where only the day is known, `local` is written as a day alone (`2030-03-01`), never as midnight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// Midnight where only the day is known: ask `day_only` before showing or counting the hour.
    pub local: DateTime,
    pub day_only: bool,
    /// Such as `Europe/Lisbon`. Missing when the source did not say and it could not be worked out.
    pub zone: Option<String>,
}

impl Moment {
    pub fn new(local: DateTime, zone: Option<&str>) -> Self { Self { local, day_only: false, zone: zone.map(Into::into) } }
    /// The same instant for everyone. Without a zone or an hour there is none.
    pub fn instant(&self) -> Option<Timestamp> {
        if self.day_only { return None }
        TimeZone::get(self.zone.as_deref()?).ok()?.to_timestamp(self.local).ok()
    }
    /// For sorting: a missing zone counts as UTC, at most some hours out.
    pub fn order(&self) -> Timestamp {
        self.instant().or_else(|| TimeZone::UTC.to_timestamp(self.local).ok()).unwrap_or(Timestamp::UNIX_EPOCH)
    }
}

#[derive(Deserialize)]
struct Written { local: String, #[serde(default)] zone: Option<String> }

impl<'de> Deserialize<'de> for Moment {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let w = Written::deserialize(d)?;
        let day = Some(&w.local).filter(|l| l.len() == 10).and_then(|l| l.parse::<Date>().ok());
        let local = match day { Some(day) => day.at(0, 0, 0, 0), None => w.local.parse().map_err(serde::de::Error::custom)? };
        Ok(Self { local, day_only: day.is_some(), zone: w.zone })
    }
}

impl Serialize for Moment {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut out = s.serialize_struct("Moment", 1 + self.zone.is_some() as usize)?;
        if self.day_only { out.serialize_field("local", &self.local.date())? } else { out.serialize_field("local", &self.local)? }
        if let Some(z) = &self.zone { out.serialize_field("zone", z)? }
        out.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_day_without_its_hour_is_not_midnight() {
        let read = |t: &str| serde_json::from_str::<Moment>(t).unwrap();
        let (day, night) = (r#"{"local":"2030-03-01","zone":"Europe/Lisbon"}"#, r#"{"local":"2030-03-01T00:00:00","zone":"Europe/Lisbon"}"#);
        assert!(read(day).day_only && read(day).instant().is_none() && read(day).local == read(night).local);
        assert!(!read(night).day_only && read(night).instant().is_some());
        for t in [day, night, r#"{"local":"2030-03-01"}"#] { assert_eq!(serde_json::to_string(&read(t)).unwrap(), t) }
        assert!(serde_json::from_str::<Moment>(r#"{"local":"soon"}"#).is_err());
    }
}
