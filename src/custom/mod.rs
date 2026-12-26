//! Your own way to scale, from code, from a text formula, or from the JSON document that every AppDimens library reads.
//!
//! ```
//! use appdimens::custom::{Condition, Curve, Rule, ScalingStrategy, Settings};
//! use appdimens::{Device, Dimens, Metrics};
//!
//! let d = Dimens::new(Metrics::new(1280.0, 800.0).with_device(Device::Desktop));
//!
//! // A factor from code.
//! let product = ScalingStrategy::from_factor("product", |m| (m.width() / 360.0).clamp(0.85, 1.8))?;
//! assert_eq!(d.cdp(10.0, &product), 18.0);
//!
//! // A text formula. `base` is the value you pass.
//! let hud = ScalingStrategy::formula("base * pow(sw / 360, 0.8)")?;
//!
//! // Settings, with rules for some windows.
//! let brand = ScalingStrategy::new(
//!     "brand",
//!     Settings::new().reference(360.0, 640.0).curve(Curve::Power(0.8)).clamp(0.85, 1.6),
//!     [Rule::new(Condition::new().device(Device::Desktop), Settings::new().curve(Curve::Logarithmic(0.4)))],
//! )?;
//!
//! // Once per window, then one multiplication per value.
//! let brand = brand.resolve(d.metrics());
//! let (padding, title) = (brand.dp(16.0), brand.sp(24.0));
//! # let _ = (padding, title, d.cdp(1.0, &hud));
//! # Ok::<(), appdimens::custom::CustomError>(())
//! ```
//!
//! [`Strategies`] keeps strategies by id and loads the JSON.
//!
//! # How it computes
//!
//! ```text
//! ratio  = axis(window) / axis(reference)
//! factor = clamp(curve(ratio) × multiplier × aspect ratio)
//! scaled = value clamp(base × factor)
//! result = formula(base, scaled, factor, window), or scaled without a formula
//! text   = result × font scale, limited or ignored as the strategy says
//! ```
//!
//! The arithmetic is in 32 bits, as in the reference of the family, so that a comparison at the edge of a rule or
//! inside a formula takes the same side on every platform.

mod document;
mod engine;
mod formula;
mod json;
mod settings;

use alloc::string::String;
use core::fmt;

pub use document::Strategies;
pub use engine::{Resolved, ScalingStrategy};
pub use formula::Formula;
pub use settings::{Axis, Condition, Curve, FontScale, Range, Rule, Settings};

/// Why a strategy, a formula or a document was refused. The text says where the problem is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomError(String);

impl CustomError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        CustomError(message.into())
    }

    /// Adds where it happened, such as `brand.curve`.
    pub(crate) fn at(self, path: &str) -> Self {
        CustomError(alloc::format!("{path}: {}", self.0))
    }
}

impl fmt::Display for CustomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for CustomError {}

pub(crate) type Result<T> = core::result::Result<T, CustomError>;
