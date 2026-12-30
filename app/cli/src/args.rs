//! The words behind a command: values such as `--on <date>`, flags such as `--json`, and one name.

use crate::Fault;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Args {
    name: String,
    options: BTreeMap<String, String>,
}

impl Args {
    /// Sort the words. `takes` lists what this command knows: `--on=` has a value, `--json` has
    /// none, and `name` allows one word without dashes.
    pub fn read(words: &[String], takes: &[&str]) -> Result<Self, Fault> {
        let mut args = Self::default();
        let mut words = words.iter();
        while let Some(word) = words.next() {
            if takes.contains(&format!("{word}=").as_str()) {
                let value = words
                    .next()
                    .ok_or_else(|| Fault::usage(format!("{word} needs a value")))?;
                args.options.insert(word.clone(), value.clone());
            } else if word.starts_with("--") && takes.contains(&word.as_str()) {
                args.options.insert(word.clone(), String::new());
            } else if !word.starts_with("--") && takes.contains(&"name") && args.name.is_empty() {
                args.name.clone_from(word);
            } else {
                return Err(Fault::usage(format!("unknown argument: {word}")));
            }
        }
        Ok(args)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn has(&self, option: &str) -> bool {
        self.options.contains_key(option)
    }

    /// The value of an option; empty when it was not given.
    pub fn value(&self, option: &str) -> &str {
        self.options.get(option).map_or("", String::as_str)
    }
}
