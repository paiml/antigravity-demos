//! The answer of the Interactions API as Rust types.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Answer {
    pub id: String,
}
