//! When something was written, in an order every device agrees on, even with a wrong clock:
//! a hybrid logical clock. It is compared as text, so the database can order it too.
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Stamp(String);

impl Stamp {
    fn new(ms: u64, count: u32, device: &str) -> Self { Self(format!("{ms:012x}-{count:06x}-{device}")) }
    pub(crate) fn from_text(text: String) -> Self { Self(text) }
    pub fn as_str(&self) -> &str { &self.0 }
    fn parts(&self) -> Option<(u64, u32)> {
        let mut p = self.0.splitn(3, '-');
        Some((u64::from_str_radix(p.next()?, 16).ok()?, u32::from_str_radix(p.next()?, 16).ok()?))
    }
    /// Milliseconds since 1970, by the clock of the device that wrote it.
    pub fn millis(&self) -> Option<u64> { self.parts().map(|p| p.0) }
}

pub(crate) struct Clock { device: String, last: (u64, u32), now: Box<dyn Fn() -> u64 + Send> }

impl Clock {
    pub fn new(device: String) -> Self {
        Self { device, last: (0, 0), now: Box::new(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)) }
    }
    #[cfg(test)]
    pub fn set_now(&mut self, now: impl Fn() -> u64 + Send + 'static) { self.now = Box::new(now) }
    /// Later than everything written or seen here so far.
    pub fn tick(&mut self) -> Stamp {
        let now = (self.now)();
        self.last = if now > self.last.0 { (now, 0) } else { (self.last.0, self.last.1 + 1) };
        Stamp::new(self.last.0, self.last.1, &self.device)
    }
    /// Another device's stamp: what is written here next must come after it.
    pub fn see(&mut self, stamp: &Stamp) { if let Some(p) = stamp.parts() { self.last = self.last.max(p) } }
}
