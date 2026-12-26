//! TripView's data: what is known, who said it, and how two devices agree. No interface, no network.
pub mod airports;
mod files;
pub mod kinds;
mod record;
mod stamp;
mod store;
mod when;

pub use files::Files;
pub use record::{Record, Said, Source};
pub use stamp::Stamp;
pub use store::{Edit, Entry, Store, new_id};
pub use when::Moment;
