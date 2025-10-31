//! Supported image formats and format utilities

use std::path::Path;

/// Supported image formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportedFormat {
    Jpeg,
    Png,
    WebP,
    Gif,
    Bmp,
    Tiff,
}

impl SupportedFormat {
    /// Get the file extension for this format
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::WebP => "webp",
            Self::Gif => "gif",
            Self::Bmp => "bmp",
            Self::Tiff => "tiff",
        }
    }

    /// Check if a file path has this format's extension
    pub fn matches_path(&self, path: impl AsRef<Path>) -> bool {
        let path = Path::new(path.as_ref());
        let ext = match path.extension() {
            Some(ext) => match ext.to_str() {
                Some(s) => s.to_lowercase(),
                None => return false,
            },
            None => return false,
        };

        // Check if extension matches this format
        // (handles alternative extensions like jpg/jpeg)
        match self {
            Self::Jpeg => ext == "jpg" || ext == "jpeg",
            Self::Png => ext == "png",
            Self::WebP => ext == "webp",
            Self::Gif => ext == "gif",
            Self::Bmp => ext == "bmp",
            Self::Tiff => ext == "tiff" || ext == "tif",
        }
    }

    /// Detect format from file path extension
    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        let path = path.as_ref();
        let extension = path.extension()?.to_str()?.to_lowercase();

        match extension.as_str() {
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            "webp" => Some(Self::WebP),
            "gif" => Some(Self::Gif),
            "bmp" => Some(Self::Bmp),
            "tiff" | "tif" => Some(Self::Tiff),
            _ => None,
        }
    }

    /// Get all supported formats
    pub fn all() -> &'static [SupportedFormat] {
        &[
            Self::Jpeg,
            Self::Png,
            Self::WebP,
            Self::Gif,
            Self::Bmp,
            Self::Tiff,
        ]
    }

    /// Check if a format is supported for input
    pub fn is_input_supported(format: Self) -> bool {
        matches!(
            format,
            Self::Jpeg | Self::Png | Self::WebP | Self::Gif | Self::Bmp | Self::Tiff
        )
    }

    /// Check if a format is supported for output
    pub fn is_output_supported(format: Self) -> bool {
        matches!(format, Self::Jpeg | Self::Png | Self::WebP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_from_path() {
        assert_eq!(
            SupportedFormat::from_path("photo.jpg"),
            Some(SupportedFormat::Jpeg)
        );
        assert_eq!(
            SupportedFormat::from_path("photo.png"),
            Some(SupportedFormat::Png)
        );
        assert_eq!(SupportedFormat::from_path("photo.unknown"), None);
    }

    #[test]
    fn test_format_matches_path() {
        assert!(SupportedFormat::Jpeg.matches_path("photo.jpg"));
        assert!(SupportedFormat::Jpeg.matches_path("photo.JPEG"));
        assert!(!SupportedFormat::Jpeg.matches_path("photo.png"));
    }

    #[test]
    fn test_output_supported() {
        assert!(SupportedFormat::is_output_supported(SupportedFormat::Jpeg));
        assert!(SupportedFormat::is_output_supported(SupportedFormat::Png));
        assert!(SupportedFormat::is_output_supported(SupportedFormat::WebP));
        assert!(!SupportedFormat::is_output_supported(SupportedFormat::Gif));
    }
}
