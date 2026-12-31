//! A small ready server: one tool, that turns pounds into kilograms. It reads and writes no file.

use crate::{Server, Tool, one};
use serde_json::{Value, json};
use workout_core::{Unit, Weight};

fn to_kilos(sent: &Value) -> Result<String, String> {
    let pounds = one(sent, "pounds", "225")?;
    let weight = Weight::new(pounds, Unit::Lb);
    let weight = weight.map_err(|e| format!("{e}: send a number above 0 and below 1000"))?;
    Ok(format!("{weight} are {:.2} kg", weight.in_kg()))
}

#[must_use]
pub fn server() -> Server {
    let tool = Tool {
        name: "to_kilos",
        description: "Turn a weight in pounds into kilograms. For one weight; it saves nothing.",
        input: (
            "pounds",
            json!({"type": "string", "description": "The number alone, such as 225 or 175.5"}),
        ),
        deletes: false,
        call: Box::new(to_kilos),
    };
    Server::new("units", env!("CARGO_PKG_VERSION"), vec![tool])
}
