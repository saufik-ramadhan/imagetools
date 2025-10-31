//! Data models for the application
//!
//! Defines core data structures for images, operations, and crop presets.

pub mod crop_preset;
pub mod image;
pub mod operation;

pub use crop_preset::AspectRatio;
pub use image::ImageMetadata;
pub use operation::ImageOperation;
