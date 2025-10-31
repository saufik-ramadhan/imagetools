//! Image operation definitions for batch processing

use crate::image::crop::Gravity;
use crate::models::crop_preset::AspectRatio;
use std::path::PathBuf;

/// Represents a single image operation to be performed
#[derive(Debug, Clone)]
pub struct ImageOperation {
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub operation_type: OperationType,
}

/// Types of image operations supported
#[derive(Debug, Clone)]
pub enum OperationType {
    Crop {
        aspect_ratio: AspectRatio,
        gravity: Gravity,
    },
    Resize {
        width: u32,
        height: u32,
    },
    Convert {
        format: crate::image::formats::SupportedFormat,
    },
}

impl ImageOperation {
    /// Create a new crop operation
    pub fn crop(
        input_path: impl Into<PathBuf>,
        output_path: impl Into<PathBuf>,
        aspect_ratio: AspectRatio,
        gravity: Gravity,
    ) -> Self {
        Self {
            input_path: input_path.into(),
            output_path: output_path.into(),
            operation_type: OperationType::Crop {
                aspect_ratio,
                gravity,
            },
        }
    }

    /// Create a new resize operation
    pub fn resize(
        input_path: impl Into<PathBuf>,
        output_path: impl Into<PathBuf>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            input_path: input_path.into(),
            output_path: output_path.into(),
            operation_type: OperationType::Resize { width, height },
        }
    }

    /// Get a human-readable description of the operation
    pub fn description(&self) -> String {
        match &self.operation_type {
            OperationType::Crop {
                aspect_ratio,
                gravity,
            } => {
                format!("Crop to {} ({:?})", aspect_ratio, gravity)
            }
            OperationType::Resize { width, height } => {
                format!("Resize to {}x{}", width, height)
            }
            OperationType::Convert { format } => {
                format!("Convert to {:?}", format)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_crop_operation() {
        let op = ImageOperation::crop(
            "input.jpg",
            "output.jpg",
            AspectRatio::Square,
            Gravity::Center,
        );

        assert_eq!(op.input_path.to_string_lossy(), "input.jpg");
        assert_eq!(op.output_path.to_string_lossy(), "output.jpg");
    }

    #[test]
    fn test_operation_description() {
        let op = ImageOperation::crop(
            "input.jpg",
            "output.jpg",
            AspectRatio::Square,
            Gravity::Center,
        );

        let desc = op.description();
        assert!(desc.contains("Crop"));
        assert!(desc.contains("Square"));
    }
}
