//! Image processing and manipulation module
//!
//! Handles image loading, cropping, batch processing, and format conversion.

pub mod batch;
pub mod crop;
pub mod formats;

pub use batch::BatchProcessor;
pub use crop::{crop_image, CropError};
pub use formats::SupportedFormat;
