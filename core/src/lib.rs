//! TripView's data: what is known, who said it, and how two devices agree. No interface, no network.
pub mod kinds;
mod record;
mod stamp;
mod store;
mod when;

pub use record::{Record, Said, Source};
pub use stamp::Stamp;
pub use store::{Edit, Entry, Store};
pub use when::Moment;
