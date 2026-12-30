//! The rules of a training log. Nothing here prints, opens a file or asks for today's date.

mod date;
mod log;
mod session;
mod weight;

pub use date::Date;
pub use log::{Import, Log, Week};
pub use session::{Session, exercise, sets};
pub use weight::{Unit, Weight};
