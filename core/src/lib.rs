//! TripView's data: trips and all that belongs to them, and how two devices agree. No interface, no network.
pub mod airports;
mod files;
pub mod kinds;
pub mod parcels;
mod record;
mod stamp;
mod store;
pub mod sync;
mod when;

pub use files::Files;
pub use record::{Fact, Record};
pub use stamp::Stamp;
pub use store::{Edit, Entry, Store, new_id};
pub use when::Moment;
