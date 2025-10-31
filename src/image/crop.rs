//! Image cropping functionality with aspect ratio support

use image::{DynamicImage, GenericImageView};
use std::path::Path;
use thiserror::Error;

use crate::models::crop_preset::AspectRatio;

/// Errors that can occur during cropping operations
#[derive(Error, Debug)]
pub enum CropError {
    #[error("Failed to load image: {0}")]
    LoadError(#[from] image::ImageError),

    #[error("Invalid aspect ratio: {0}")]
    InvalidAspectRatio(String),

    #[error("Invalid dimensions: width={0}, height={1}")]
    InvalidDimensions(u32, u32),

    #[error("Crop area is larger than image")]
    CropAreaTooLarge,
}

/// Result type for crop operations
pub type CropResult<T> = Result<T, CropError>;

/// Crop gravity determines where the crop is applied
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gravity {
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Crops an image to a specified aspect ratio
///
/// # Arguments
/// * `path` - Path to the source image file
/// * `aspect_ratio` - Target aspect ratio
/// * `gravity` - Where to position the crop
///
/// # Returns
/// A `DynamicImage` with the cropped dimensions
///
/// # Errors
/// Returns `CropError` if the image cannot be loaded or dimensions are invalid
pub fn crop_image(
    path: impl AsRef<Path>,
    aspect_ratio: AspectRatio,
    gravity: Gravity,
) -> CropResult<DynamicImage> {
    let path = path.as_ref();
    tracing::debug!("Cropping image: {:?} to {:?}", path, aspect_ratio);

    // Load the image
    let img = image::open(path)?;
    let (width, height) = img.dimensions();

    tracing::debug!("Original dimensions: {}x{}", width, height);

    // Calculate crop dimensions based on aspect ratio
    let (crop_width, crop_height) = calculate_crop_dimensions(width, height, aspect_ratio)?;

    tracing::debug!("Crop dimensions: {}x{}", crop_width, crop_height);

    // Calculate crop position based on gravity
    let (x, y) = calculate_crop_position(width, height, crop_width, crop_height, gravity);

    // Perform the crop
    let cropped = img.crop_imm(x, y, crop_width, crop_height);

    tracing::info!(
        "Successfully cropped image to {}x{}",
        crop_width,
        crop_height
    );

    Ok(cropped)
}

/// Calculate the crop dimensions that fit the aspect ratio
fn calculate_crop_dimensions(
    width: u32,
    height: u32,
    aspect_ratio: AspectRatio,
) -> CropResult<(u32, u32)> {
    let (ratio_num, ratio_den) = aspect_ratio.ratio();

    // Calculate dimensions that fit within the image
    let crop_width_by_height = (height * ratio_num) / ratio_den;
    let crop_height_by_width = (width * ratio_den) / ratio_num;

    let (crop_width, crop_height) = if crop_width_by_height <= width {
        (crop_width_by_height, height)
    } else if crop_height_by_width <= height {
        (width, crop_height_by_width)
    } else {
        return Err(CropError::CropAreaTooLarge);
    };

    if crop_width == 0 || crop_height == 0 {
        return Err(CropError::InvalidDimensions(crop_width, crop_height));
    }

    Ok((crop_width, crop_height))
}

/// Calculate the crop position based on gravity
fn calculate_crop_position(
    image_width: u32,
    image_height: u32,
    crop_width: u32,
    crop_height: u32,
    gravity: Gravity,
) -> (u32, u32) {
    match gravity {
        Gravity::Center => {
            let x = (image_width.saturating_sub(crop_width)) / 2;
            let y = (image_height.saturating_sub(crop_height)) / 2;
            (x, y)
        }
        Gravity::TopLeft => (0, 0),
        Gravity::TopRight => (image_width.saturating_sub(crop_width), 0),
        Gravity::BottomLeft => (0, image_height.saturating_sub(crop_height)),
        Gravity::BottomRight => (
            image_width.saturating_sub(crop_width),
            image_height.saturating_sub(crop_height),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_crop_dimensions_square() {
        // 1000x1000 image cropped to 1:1 should be 1000x1000
        let (w, h) = calculate_crop_dimensions(1000, 1000, AspectRatio::Square).unwrap();
        assert_eq!(w, 1000);
        assert_eq!(h, 1000);
    }

    #[test]
    fn test_calculate_crop_dimensions_landscape_to_portrait() {
        // 1000x600 image cropped to 3:4 should be 450x600
        let (w, h) = calculate_crop_dimensions(1000, 600, AspectRatio::ThreeToFour).unwrap();
        assert_eq!(w, 450);
        assert_eq!(h, 600);
    }

    #[test]
    fn test_crop_position_center() {
        let (x, y) = calculate_crop_position(1000, 1000, 500, 500, Gravity::Center);
        assert_eq!(x, 250);
        assert_eq!(y, 250);
    }

    #[test]
    fn test_crop_position_top_left() {
        let (x, y) = calculate_crop_position(1000, 1000, 500, 500, Gravity::TopLeft);
        assert_eq!(x, 0);
        assert_eq!(y, 0);
    }
}
