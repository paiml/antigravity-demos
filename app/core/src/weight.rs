//! A weight keeps the unit it was logged in. Weights are added and compared in kilograms only.

use std::fmt;
use std::str::FromStr;

const KG_PER_LB: f64 = 0.453_592_37;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Kg,
    Lb,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    value: f64,
    unit: Unit,
}

impl Weight {
    /// Read a number that stands in `unit`.
    ///
    /// # Errors
    /// Not a number above 0 and below 1000.
    pub fn new(text: &str, unit: Unit) -> Result<Self, String> {
        match text.parse() {
            Ok(value) if value > 0.0 && value < 1000.0 => Ok(Self { value, unit }),
            _ => Err(format!("bad weight: {text}")),
        }
    }

    #[must_use]
    pub fn value(self) -> f64 {
        self.value
    }

    #[must_use]
    pub fn unit(self) -> Unit {
        self.unit
    }

    #[must_use]
    pub fn in_kg(self) -> f64 {
        match self.unit {
            Unit::Kg => self.value,
            Unit::Lb => self.value * KG_PER_LB,
        }
    }
}

/// `80kg`, `175lb`, or `80`, which is in kilograms.
impl FromStr for Weight {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let (number, unit) = match text.strip_suffix("lb") {
            Some(number) => (number, Unit::Lb),
            None => (text.strip_suffix("kg").unwrap_or(text), Unit::Kg),
        };
        Self::new(number, unit).map_err(|_| format!("bad weight: {text}"))
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Kg => "kg",
            Self::Lb => "lb",
        })
    }
}

impl fmt::Display for Weight {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.value, self.unit)
    }
}
