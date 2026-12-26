//! Millimeters, centimeters and inches.
//!
//! A physical size is only true when [`Metrics::with_ppi`](crate::Metrics::with_ppi) got the real pixels per inch of
//! the panel. For one monitor: its width in pixels divided by its width in inches.
//!
//! ```
//! use appdimens::units::{self, Unit};
//! use appdimens::{Dimens, Metrics};
//!
//! let d = Dimens::new(Metrics::new(411.0, 914.0).with_density(2.75).with_ppi(440.0));
//! assert_eq!(d.inch(1.0), 160.0);
//! assert_eq!(units::to_px(1.0, Unit::Inch, d.metrics()), 440.0);
//! assert_eq!(units::radius(100.0, Unit::Dp, d.metrics()), 50.0);
//! ```

use crate::Metrics;

/// A unit of length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    /// Millimeter.
    Mm,
    /// Centimeter.
    Cm,
    /// Inch.
    Inch,
    /// Logical pixel.
    Dp,
    /// Physical pixel.
    Px,
}

fn dp(value: f32, unit: Unit, m: &Metrics) -> f64 {
    let value = value as f64;
    let inches = match unit {
        Unit::Mm => value / 25.4,
        Unit::Cm => value / 2.54,
        Unit::Inch => value,
        Unit::Dp => return value,
        Unit::Px => return value / m.density() as f64,
    };
    inches * m.ppi() as f64 / m.density() as f64
}

/// A length in logical pixels.
pub fn to_dp(value: f32, unit: Unit, metrics: &Metrics) -> f32 {
    dp(value, unit, metrics) as f32
}

/// A length in physical pixels.
pub fn to_px(value: f32, unit: Unit, metrics: &Metrics) -> f32 {
    (dp(value, unit, metrics) * metrics.density() as f64) as f32
}

/// A length for a toolkit that multiplies text by the font scale itself: divided by it here, so that the text keeps
/// its physical size.
pub fn to_sp(value: f32, unit: Unit, metrics: &Metrics) -> f32 {
    (dp(value, unit, metrics) / metrics.font_scale() as f64) as f32
}

/// The radius, in logical pixels, of a circle with this diameter.
pub fn radius(diameter: f32, unit: Unit, metrics: &Metrics) -> f32 {
    (dp(diameter, unit, metrics) / 2.0) as f32
}

/// The radius, in logical pixels, of a circle with this circumference.
pub fn radius_from_circumference(circumference: f32, unit: Unit, metrics: &Metrics) -> f32 {
    (dp(circumference, unit, metrics) / core::f64::consts::TAU) as f32
}

/// Millimeters to inches.
pub fn mm_to_inch(mm: f32) -> f32 {
    mm / 25.4
}

/// Inches to millimeters.
pub fn inch_to_mm(inch: f32) -> f32 {
    inch * 25.4
}

/// Centimeters to inches.
pub fn cm_to_inch(cm: f32) -> f32 {
    cm / 2.54
}

/// Inches to centimeters.
pub fn inch_to_cm(inch: f32) -> f32 {
    inch * 2.54
}

/// Millimeters to centimeters.
pub fn mm_to_cm(mm: f32) -> f32 {
    mm / 10.0
}

/// Centimeters to millimeters.
pub fn cm_to_mm(cm: f32) -> f32 {
    cm * 10.0
}
