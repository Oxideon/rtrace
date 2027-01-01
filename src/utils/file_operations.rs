use std::{
    fs::{self},
    io::Error,
    path::Path,
};

/// Creates a file with the with the content provided as the parameter
pub fn create_file_with_content(
    file_name: impl AsRef<Path>,
    file_content: &str,
) -> Result<(), Error> {
    fs::write(file_name, file_content)
}
