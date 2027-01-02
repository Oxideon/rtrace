use std::{fs, path::Path};

use crate::config::schema::Config;

pub fn parse_toml(file_name: impl AsRef<Path>) -> Result<Config, Box<dyn std::error::Error>> {
    let file_content = fs::read_to_string(file_name)?;
    let config: Config = toml::from_str(&file_content)?;

    Ok(config)
}
