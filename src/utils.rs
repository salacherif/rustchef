use anyhow::{anyhow, Result};
use std::fs;

pub fn read_input(input: Option<String>, file: Option<String>) -> Result<String> {
    match (input, file) {
        (Some(text), None) => Ok(text),

        (None, Some(path)) => Ok(fs::read_to_string(path)?),

        (Some(_), Some(_)) => Err(anyhow!("Use either input text or --file, not both.")),

        (None, None) => Err(anyhow!("Please provide input text or --file.")),
    }
}
