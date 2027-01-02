use crate::config::schema::{Config, ConfigValidationError};

const SUPPORTED_SCHEMA_VERSION: u32 = 1;

pub fn validate_config(config: &Config) -> Result<(), ConfigValidationError> {
    if config.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(ConfigValidationError::UnsupportedSchemaVersion(
            config.schema_version,
        ));
    }

    if config.project.project_name.trim().is_empty() {
        return Err(ConfigValidationError::EmptyProjectName);
    }

    Ok(())
}
