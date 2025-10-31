//! Image metadata and information structures

use crate::image::formats::SupportedFormat;
use crate::models::crop_preset::AspectRatio;
use std::path::PathBuf;

/// Metadata about an image file
#[derive(Debug, Clone)]
pub struct ImageMetadata {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub format: SupportedFormat,
    pub file_size: u64,
}

impl ImageMetadata {
    /// Create new image metadata
    pub fn new(
        path: PathBuf,
        width: u32,
        height: u32,
        format: SupportedFormat,
        file_size: u64,
    ) -> Self {
        Self {
            path,
            width,
            height,
            format,
            file_size,
        }
    }

    /// Get the aspect ratio of the image
    pub fn aspect_ratio(&self) -> f64 {
        if self.height == 0 {
            return 1.0;
        }
        self.width as f64 / self.height as f64
    }

    /// Check if image matches the specified aspect ratio
    pub fn matches_aspect_ratio(&self, aspect_ratio: AspectRatio, tolerance: f64) -> bool {
        let (ar_width, ar_height) = aspect_ratio.ratio();
        let target_ratio = ar_width as f64 / ar_height as f64;
        let current_ratio = self.aspect_ratio();

        (current_ratio - target_ratio).abs() <= tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_metadata_creation() {
        let meta = ImageMetadata::new(
            PathBuf::from("test.jpg"),
            1000,
            1000,
            SupportedFormat::Jpeg,
            50000,
        );

        assert_eq!(meta.width, 1000);
        assert_eq!(meta.height, 1000);
        assert_eq!(meta.aspect_ratio(), 1.0);
    }

    #[test]
    fn test_aspect_ratio_calculation() {
        let meta = ImageMetadata::new(
            PathBuf::from("test.jpg"),
            1000,
            500,
            SupportedFormat::Jpeg,
            50000,
        );

        assert!((meta.aspect_ratio() - 2.0).abs() < 0.001);
    }
}
