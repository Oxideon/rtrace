use std::{fs, path::Path};

use crate::{config::parser::parse_toml, utils::file_operations::create_file_with_content};

const BASE_PATH: &str = ".rtrace";
const BASE_CONFIG_FILE: &str = r#"schema_version = 1

[project]
project_name = "rtrace"

# Here `true` means that the feature is enabled and `false` means that the feature is disabled.
# By default all these engines are enabled. You can toggle is based on your requirements.
[engines]
secret_detection_engine = true
sensitive_infomation_detection_engine = true
git_history_engine = true
security_misconfiguration_engine = true
security_detection_engine = true

# Here `true` means that the feature is enabled and `false` means that the feature is disabled.
# By default all these engines are enabled. You can toggle is based on your requirements.
# The generated folder name is 'rtract_result'
[result]
generate_in_console = true
generate_folder = true

# Read the `README.md` file from `https://github.com/Oxideon/vajra` for the better understanding of the config.toml file
"#;

pub fn run_init() {
    if let Err(e) = fs::create_dir_all(BASE_PATH) {
        eprintln!("Failed to create the .rtrace folder in the root directory:\n{e}");
    }

    let config_file_path = Path::new(BASE_PATH).join("config.toml");
    if let Err(e) = create_file_with_content(config_file_path, BASE_CONFIG_FILE) {
        eprintln!("Failed to create the config file and write the content in it:\n{e}");
    }
}
