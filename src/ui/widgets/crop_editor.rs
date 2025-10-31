//! Interactive crop editor widget

use crate::image::crop::Gravity;
use crate::models::crop_preset::AspectRatio;

/// Interactive crop editor for selecting and adjusting crop areas
#[derive(Debug, Clone)]
pub struct CropEditor {
    aspect_ratio: AspectRatio,
    gravity: Gravity,
    aspect_ratio_index: usize,
    gravity_index: usize,
}

impl CropEditor {
    /// Create a new crop editor
    pub fn new(aspect_ratio: AspectRatio, gravity: Gravity) -> Self {
        Self {
            aspect_ratio,
            gravity,
            aspect_ratio_index: 0,
            gravity_index: 0,
        }
    }

    /// Get the current aspect ratio
    pub fn aspect_ratio(&self) -> AspectRatio {
        self.aspect_ratio
    }

    /// Get the current gravity
    pub fn gravity(&self) -> Gravity {
        self.gravity
    }

    /// Select next aspect ratio
    pub fn next_aspect_ratio(&mut self) {
        let all = AspectRatio::all();
        self.aspect_ratio_index = (self.aspect_ratio_index + 1) % all.len();
        self.aspect_ratio = all[self.aspect_ratio_index];
        tracing::debug!("Selected aspect ratio: {}", self.aspect_ratio);
    }

    /// Select previous aspect ratio
    pub fn previous_aspect_ratio(&mut self) {
        let all = AspectRatio::all();
        self.aspect_ratio_index = if self.aspect_ratio_index == 0 {
            all.len() - 1
        } else {
            self.aspect_ratio_index - 1
        };
        self.aspect_ratio = all[self.aspect_ratio_index];
        tracing::debug!("Selected aspect ratio: {}", self.aspect_ratio);
    }

    /// Select next gravity
    pub fn next_gravity(&mut self) {
        let gravities = [
            Gravity::Center,
            Gravity::TopLeft,
            Gravity::TopRight,
            Gravity::BottomLeft,
            Gravity::BottomRight,
        ];

        self.gravity_index = (self.gravity_index + 1) % gravities.len();
        self.gravity = gravities[self.gravity_index];
        tracing::debug!("Selected gravity: {:?}", self.gravity);
    }
}
