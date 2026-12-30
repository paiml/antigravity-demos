//! The rules of a training log. Nothing here prints, opens a file or asks for today's date.

mod date;

pub use date::Date;
mod weight;
pub use weight::{Unit, Weight};
mod session;
pub use session::{Session, exercise, sets};
mod log;
pub use log::{Log, Week};
