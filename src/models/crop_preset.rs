//! Predefined aspect ratio presets for cropping

use std::fmt;

/// Predefined aspect ratios for common use cases
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AspectRatio {
    /// 1:1 square format
    Square,
    /// 3:4 portrait format (common for prints)
    ThreeToFour,
    /// 4:3 landscape format (classic)
    FourToThree,
    /// 16:9 widescreen format
    SixteenToNine,
    /// 9:16 vertical widescreen
    NineToSixteen,
    /// 4:5 portrait (Instagram)
    FourToFive,
    /// 5:4 landscape
    FiveToFour,
    /// 2:3 35mm film format
    TwoToThree,
    /// 3:2 landscape film format
    ThreeToTwo,
    /// Golden ratio (1.618:1)
    GoldenRatio,
}

impl AspectRatio {
    /// Get all available aspect ratio presets
    pub fn all() -> &'static [AspectRatio] {
        &[
            Self::Square,
            Self::ThreeToFour,
            Self::FourToThree,
            Self::SixteenToNine,
            Self::NineToSixteen,
            Self::FourToFive,
            Self::FiveToFour,
            Self::TwoToThree,
            Self::ThreeToTwo,
            Self::GoldenRatio,
        ]
    }

    /// Get the aspect ratio as a fraction (numerator, denominator)
    ///
    /// The ratio is represented as (width_ratio, height_ratio)
    pub fn ratio(&self) -> (u32, u32) {
        match self {
            Self::Square => (1, 1),
            Self::ThreeToFour => (3, 4),
            Self::FourToThree => (4, 3),
            Self::SixteenToNine => (16, 9),
            Self::NineToSixteen => (9, 16),
            Self::FourToFive => (4, 5),
            Self::FiveToFour => (5, 4),
            Self::TwoToThree => (2, 3),
            Self::ThreeToTwo => (3, 2),
            Self::GoldenRatio => (1618, 1000), // Approximation
        }
    }

    /// Get the aspect ratio as a decimal value
    pub fn decimal_value(&self) -> f64 {
        let (num, den) = self.ratio();
        num as f64 / den as f64
    }

    /// Create an AspectRatio from a string representation
    ///
    /// # Examples
    /// ```ignore
    /// assert_eq!(AspectRatio::from_string("1:1"), Some(AspectRatio::Square));
    /// assert_eq!(AspectRatio::from_string("3:4"), Some(AspectRatio::ThreeToFour));
    /// ```
    pub fn from_string(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "1:1" | "square" => Some(Self::Square),
            "3:4" | "portrait" => Some(Self::ThreeToFour),
            "4:3" | "landscape" => Some(Self::FourToThree),
            "16:9" | "widescreen" => Some(Self::SixteenToNine),
            "9:16" | "vertical" => Some(Self::NineToSixteen),
            "4:5" | "instagram" => Some(Self::FourToFive),
            "5:4" => Some(Self::FiveToFour),
            "2:3" | "35mm" => Some(Self::TwoToThree),
            "3:2" => Some(Self::ThreeToTwo),
            "golden" | "golden ratio" => Some(Self::GoldenRatio),
            _ => None,
        }
    }
}

impl fmt::Display for AspectRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (num, den) = self.ratio();
        write!(f, "{}:{}", num, den)?;

        let description = match self {
            Self::Square => " (Square)",
            Self::ThreeToFour => " (Portrait)",
            Self::FourToThree => " (Landscape)",
            Self::SixteenToNine => " (Widescreen)",
            Self::NineToSixteen => " (Vertical)",
            Self::FourToFive => " (Instagram)",
            Self::FiveToFour => "",
            Self::TwoToThree => " (35mm)",
            Self::ThreeToTwo => "",
            Self::GoldenRatio => " (Golden Ratio)",
        };

        write!(f, "{}", description)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aspect_ratio_square() {
        assert_eq!(AspectRatio::Square.ratio(), (1, 1));
        assert_eq!(AspectRatio::Square.decimal_value(), 1.0);
    }

    #[test]
    fn test_aspect_ratio_portrait() {
        assert_eq!(AspectRatio::ThreeToFour.ratio(), (3, 4));
        assert!((AspectRatio::ThreeToFour.decimal_value() - 0.75).abs() < 0.001);
    }

    #[test]
    fn test_aspect_ratio_from_string() {
        assert_eq!(AspectRatio::from_string("1:1"), Some(AspectRatio::Square));
        assert_eq!(
            AspectRatio::from_string("3:4"),
            Some(AspectRatio::ThreeToFour)
        );
        assert_eq!(
            AspectRatio::from_string("square"),
            Some(AspectRatio::Square)
        );
        assert_eq!(AspectRatio::from_string("invalid"), None);
    }

    #[test]
    fn test_aspect_ratio_display() {
        assert_eq!(AspectRatio::Square.to_string(), "1:1 (Square)");
        assert_eq!(AspectRatio::ThreeToFour.to_string(), "3:4 (Portrait)");
    }

    #[test]
    fn test_all_presets_available() {
        assert!(AspectRatio::all().len() > 5);
    }
}
