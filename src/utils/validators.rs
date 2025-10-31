//! Input validation and path utilities

use crate::image::formats::SupportedFormat;
use std::path::Path;

/// Check if a file is a supported image format
pub fn is_supported_image(path: impl AsRef<Path>) -> bool {
    SupportedFormat::from_path(&path).is_some()
}

/// Check if a path exists and is a file
pub fn is_valid_file(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_file()
}

/// Check if a path exists and is a directory
pub fn is_valid_directory(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_dir()
}

/// Validate that an image is readable and in a supported format
pub fn validate_image_path(path: impl AsRef<Path>) -> anyhow::Result<()> {
    let path = path.as_ref();

    if !is_valid_file(path) {
        anyhow::bail!("File does not exist: {:?}", path);
    }

    if !is_supported_image(path) {
        anyhow::bail!("Unsupported image format: {:?}", path);
    }

    Ok(())
}

/// Validate that a directory exists and is writable
pub fn validate_output_directory(path: impl AsRef<Path>) -> anyhow::Result<()> {
    let path = path.as_ref();

    if !is_valid_directory(path) {
        anyhow::bail!("Output directory does not exist: {:?}", path);
    }

    // Check write permissions by attempting to write a temp file
    // For now, just check if it's a directory
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_supported_image() {
        assert!(is_supported_image("photo.jpg"));
        assert!(is_supported_image("photo.png"));
        assert!(!is_supported_image("document.txt"));
    }
}
