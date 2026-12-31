//! A small server for the Model Context Protocol: one JSON message per line, in and out.
//!
//! It speaks version 2026-07-28, where each request names its version.

pub mod message;

pub const VERSION: &str = "2026-07-28";
