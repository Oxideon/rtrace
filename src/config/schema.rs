use serde::Deserialize;
use thiserror::Error;

#[derive(Deserialize)]
pub struct Config {
    pub schema_version: u32,
    pub project: ProjectConfig,
    pub engines: EngineConfig,
    pub result: ResultConfig,
}

#[derive(Deserialize)]
pub struct ProjectConfig {
    pub project_name: String,
}

#[derive(Deserialize)]
pub struct EngineConfig {
    pub secret_detection_engine: bool,
    pub sensitive_infomation_detection_engine: bool,
    pub git_history_engine: bool,
    pub security_misconfiguration_engine: bool,
    pub security_detection_engine: bool,
}

#[derive(Deserialize)]
pub struct ResultConfig {
    pub generate_in_console: bool,
    pub generate_folder: bool,
}

#[derive(Debug, Error)]
pub enum ConfigValidationError {
    #[error("Unsupported schema version: {0}")]
    UnsupportedSchemaVersion(u32),

    #[error("Project name cannot be empty")]
    EmptyProjectName,
}
