use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

use super::formula::{ln, pow, Formula, Inputs};
use super::{CustomError, Result};
use crate::{Device, Metrics};

/// The measure of the window that drives a custom strategy. The same measure of the reference divides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Axis {
    /// The shorter side of the device.
    #[default]
    SmallestWidth,
    /// Width of the window.
    Width,
    /// Height of the window.
    Height,
    /// Shorter side of the window.
    Min,
    /// Longer side of the window.
    Max,
    /// Diagonal of the window.
    Diagonal,
    /// Width plus height.
    Perimeter,
}

impl Axis {
    pub(crate) const ALL: [Axis; 7] =
        [Axis::SmallestWidth, Axis::Width, Axis::Height, Axis::Min, Axis::Max, Axis::Diagonal, Axis::Perimeter];

    /// The name used in JSON documents.
    pub const fn name(self) -> &'static str {
        match self {
            Axis::SmallestWidth => "smallestWidth",
            Axis::Width => "width",
            Axis::Height => "height",
            Axis::Min => "min",
            Axis::Max => "max",
            Axis::Diagonal => "diagonal",
            Axis::Perimeter => "perimeter",
        }
    }

    pub(crate) fn read(self, m: &Metrics) -> f32 {
        match self {
            Axis::SmallestWidth => m.smallest_width(),
            Axis::Width => m.width(),
            Axis::Height => m.height(),
            Axis::Min => m.short_side(),
            Axis::Max => m.long_side(),
            Axis::Diagonal => m.diagonal(),
            Axis::Perimeter => m.perimeter(),
        }
    }
}

/// How the factor grows with the ratio between the window and the reference.
#[derive(Clone)]
#[non_exhaustive]
pub enum Curve {
    /// `ratio`
    Linear,
    /// `ratio ^ exponent`. The family uses 0.75.
    Power(f32),
    /// `1 + k × ln(ratio)`. The family uses 0.4.
    Logarithmic(f32),
    /// `1 + (ratio − 1) × t`. The family uses 0.5.
    Interpolated(f32),
    /// Always this factor.
    Constant(f32),
    /// Straight lines between points `(size of the axis, factor)`, flat outside them. Any order.
    Breakpoints(Vec<(f32, f32)>),
    /// A text formula that gives the factor. It cannot read `base`, `scaled` or `factor`.
    Expression(Formula),
    /// A function that gives the factor from the ratio and the window. It cannot be written to JSON.
    Code(CurveCode),
}

type CurveCode = Arc<dyn Fn(f32, &Metrics) -> f32 + Send + Sync>;
type ValueCode = Arc<dyn Fn(f32, &Metrics) -> f32 + Send + Sync>;

impl Curve {
    /// A curve from a function of the ratio and the window.
    pub fn code(factor: impl Fn(f32, &Metrics) -> f32 + Send + Sync + 'static) -> Curve {
        Curve::Code(Arc::new(factor))
    }

    pub(crate) fn factor(&self, inputs: &Inputs<'_>) -> f32 {
        let ratio = inputs.ratio();
        match self {
            Curve::Linear => ratio,
            Curve::Power(exponent) => pow(ratio, *exponent),
            Curve::Logarithmic(k) if ratio > 0.0 => 1.0 + k * ln(ratio),
            Curve::Logarithmic(_) => 1.0,
            Curve::Interpolated(t) => 1.0 + (ratio - 1.0) * t,
            Curve::Constant(factor) => *factor,
            Curve::Breakpoints(points) => interpolate(points, inputs.axis),
            Curve::Expression(formula) => formula.evaluate(inputs),
            Curve::Code(code) => code(ratio, inputs.metrics),
        }
    }

    /// Checks the numbers and sorts the points.
    fn check(&mut self) -> Result<()> {
        match self {
            Curve::Linear | Curve::Code(_) => Ok(()),
            Curve::Power(v) | Curve::Logarithmic(v) | Curve::Interpolated(v) | Curve::Constant(v) => {
                finite(Some(*v), "the number of the curve")
            }
            Curve::Breakpoints(points) => {
                if points.is_empty() {
                    return Err(CustomError::new("breakpoints need at least one point"));
                }
                for (at, factor) in points.iter() {
                    finite(Some(*at), "at")?;
                    finite(Some(*factor), "factor")?;
                    if *at < 0.0 {
                        return Err(CustomError::new("a breakpoint cannot be negative"));
                    }
                }
                points.sort_by(|a, b| a.0.total_cmp(&b.0));
                Ok(())
            }
            Curve::Expression(formula) if formula.reads_value() => {
                Err(CustomError::new("the formula of a curve cannot read base, scaled or factor"))
            }
            Curve::Expression(_) => Ok(()),
        }
    }
}

fn interpolate(points: &[(f32, f32)], x: f32) -> f32 {
    let next = points.iter().position(|(at, _)| x <= *at);
    match next {
        Some(0) => points[0].1,
        Some(i) => {
            let ((x0, y0), (x1, y1)) = (points[i - 1], points[i]);
            y0 + (y1 - y0) * ((x - x0) / (x1 - x0)) // x0 < x <= x1, so this never divides by zero
        }
        None => points.last().map_or(1.0, |p| p.1),
    }
}

impl fmt::Debug for Curve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Curve::Linear => f.write_str("Linear"),
            Curve::Power(v) => write!(f, "Power({v})"),
            Curve::Logarithmic(v) => write!(f, "Logarithmic({v})"),
            Curve::Interpolated(v) => write!(f, "Interpolated({v})"),
            Curve::Constant(v) => write!(f, "Constant({v})"),
            Curve::Breakpoints(points) => write!(f, "Breakpoints({points:?})"),
            Curve::Expression(formula) => write!(f, "Expression({:?})", formula.source()),
            Curve::Code(_) => f.write_str("Code"),
        }
    }
}

/// How a text follows the font scale that the user chose.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum FontScale {
    /// Entirely.
    #[default]
    Follow,
    /// Not at all. Avoid it for text that people read.
    Ignore,
    /// Up to this scale.
    Max(f32),
}

impl FontScale {
    pub(crate) fn effective(self, system: f32) -> f32 {
        match self {
            FontScale::Follow => system,
            FontScale::Ignore => 1.0,
            FontScale::Max(max) if system > max => max,
            FontScale::Max(_) => system,
        }
    }
}

/// What computes the final value.
#[derive(Clone)]
pub(crate) enum Transform {
    Text(Formula),
    Code(ValueCode),
}

/// Limits of one number, both optional.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Limits {
    pub min: Option<f32>,
    pub max: Option<f32>,
}

impl Limits {
    pub fn or(self, before: Limits) -> Limits {
        Limits { min: self.min.or(before.min), max: self.max.or(before.max) }
    }

    pub fn apply(self, value: f32) -> f32 {
        let value = self.min.filter(|min| value < *min).unwrap_or(value);
        self.max.filter(|max| value > *max).unwrap_or(value)
    }

    fn check(self, name: &str) -> Result<()> {
        finite(self.min, name)?;
        finite(self.max, name)?;
        match (self.min, self.max) {
            (Some(min), Some(max)) if min > max => {
                Err(CustomError::new(format!("{name}: the minimum {min} is above the maximum {max}")))
            }
            _ => Ok(()),
        }
    }
}

fn finite(value: Option<f32>, name: &str) -> Result<()> {
    match value {
        Some(v) if !v.is_finite() => Err(CustomError::new(format!("{name} must be a finite number"))),
        _ => Ok(()),
    }
}

/// What a strategy, or a rule of it, changes. What is not set keeps the value of the parent, or the default.
#[derive(Clone, Default)]
#[must_use]
pub struct Settings {
    pub(crate) reference: Option<(f32, f32)>,
    pub(crate) axis: Option<Axis>,
    pub(crate) curve: Option<Curve>,
    pub(crate) multiplier: Option<f32>,
    pub(crate) clamp: Limits,
    pub(crate) value_clamp: Limits,
    pub(crate) aspect_ratio: Option<bool>,
    pub(crate) sensitivity: Option<f32>,
    pub(crate) font_scale: Option<FontScale>,
    pub(crate) ignore_multi_window: Option<bool>,
    pub(crate) transform: Option<Transform>,
}

impl Settings {
    /// Nothing changed.
    pub fn new() -> Self {
        Settings::default()
    }

    /// The window of the design. The default is 300 × 533.
    pub fn reference(mut self, width: f32, height: f32) -> Self {
        self.reference = Some((width, height));
        self
    }

    /// The measure that drives the factor.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = Some(axis);
        self
    }

    /// How the factor grows.
    pub fn curve(mut self, curve: Curve) -> Self {
        self.curve = Some(curve);
        self
    }

    /// Multiplies the factor.
    pub fn multiplier(mut self, multiplier: f32) -> Self {
        self.multiplier = Some(multiplier);
        self
    }

    /// Limits of the factor.
    pub fn clamp(self, min: f32, max: f32) -> Self {
        self.min_factor(min).max_factor(max)
    }

    /// Lower limit of the factor.
    pub fn min_factor(mut self, min: f32) -> Self {
        self.clamp.min = Some(min);
        self
    }

    /// Upper limit of the factor.
    pub fn max_factor(mut self, max: f32) -> Self {
        self.clamp.max = Some(max);
        self
    }

    /// Limits of the result, without its sign. Useful for touch targets. A formula is not limited.
    pub fn value_clamp(self, min: f32, max: f32) -> Self {
        self.min_value(min).max_value(max)
    }

    /// Lower limit of the result.
    pub fn min_value(mut self, min: f32) -> Self {
        self.value_clamp.min = Some(min);
        self
    }

    /// Upper limit of the result.
    pub fn max_value(mut self, max: f32) -> Self {
        self.value_clamp.max = Some(max);
        self
    }

    /// Whether the factor also follows the aspect ratio.
    pub fn aspect_ratio(mut self, on: bool) -> Self {
        self.aspect_ratio = Some(on);
        self
    }

    /// How much it follows. The default is [`SENSITIVITY`](crate::SENSITIVITY).
    pub fn sensitivity(mut self, sensitivity: f32) -> Self {
        self.sensitivity = Some(sensitivity);
        self
    }

    /// How a text follows the font scale.
    pub fn font_scale(mut self, font_scale: FontScale) -> Self {
        self.font_scale = Some(font_scale);
        self
    }

    /// Whether the factor is 1 while the app shares the screen.
    pub fn ignore_multi_window(mut self, on: bool) -> Self {
        self.ignore_multi_window = Some(on);
        self
    }

    /// A text formula that gives the final value and replaces the computed one.
    pub fn formula(mut self, formula: Formula) -> Self {
        self.transform = Some(Transform::Text(formula));
        self
    }

    /// A function of the value and the window that gives the final value. It cannot be written to JSON.
    pub fn code(mut self, value: impl Fn(f32, &Metrics) -> f32 + Send + Sync + 'static) -> Self {
        self.transform = Some(Transform::Code(Arc::new(value)));
        self
    }

    /// These settings, with what they do not set taken from `parent`.
    pub(crate) fn over(self, parent: &Settings) -> Settings {
        Settings {
            reference: self.reference.or(parent.reference),
            axis: self.axis.or(parent.axis),
            curve: self.curve.or_else(|| parent.curve.clone()),
            multiplier: self.multiplier.or(parent.multiplier),
            clamp: self.clamp.or(parent.clamp),
            value_clamp: self.value_clamp.or(parent.value_clamp),
            aspect_ratio: self.aspect_ratio.or(parent.aspect_ratio),
            sensitivity: self.sensitivity.or(parent.sensitivity),
            font_scale: self.font_scale.or(parent.font_scale),
            ignore_multi_window: self.ignore_multi_window.or(parent.ignore_multi_window),
            transform: self.transform.or_else(|| parent.transform.clone()),
        }
    }

    pub(crate) fn check(&mut self) -> Result<()> {
        if let Some((width, height)) = self.reference {
            if !(width > 0.0 && height > 0.0 && width.is_finite() && height.is_finite()) {
                return Err(CustomError::new("reference: both sides must be above 0"));
            }
        }
        if let Some(curve) = &mut self.curve {
            curve.check().map_err(|e| e.at("curve"))?;
        }
        finite(self.multiplier, "multiplier")?;
        finite(self.sensitivity, "sensitivity")?;
        if let Some(FontScale::Max(max)) = self.font_scale {
            if !(max > 0.0 && max.is_finite()) {
                return Err(CustomError::new("fontScale: the maximum must be above 0"));
            }
        }
        self.check_limits(&Settings::default())
    }

    /// Checks the limits as they are when these settings come over `base`.
    pub(crate) fn check_limits(&self, base: &Settings) -> Result<()> {
        self.clamp.or(base.clamp).check("clamp")?;
        let value = self.value_clamp.or(base.value_clamp);
        value.check("valueClamp")?;
        if value.min.is_some_and(|v| v < 0.0) || value.max.is_some_and(|v| v < 0.0) {
            return Err(CustomError::new("valueClamp: the limits cannot be negative"));
        }
        Ok(())
    }
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let transform = self.transform.as_ref().map(|t| match t {
            Transform::Text(formula) => formula.source(),
            Transform::Code(_) => "<code>",
        });
        f.debug_struct("Settings")
            .field("reference", &self.reference)
            .field("axis", &self.axis)
            .field("curve", &self.curve)
            .field("multiplier", &self.multiplier)
            .field("clamp", &self.clamp)
            .field("value_clamp", &self.value_clamp)
            .field("aspect_ratio", &self.aspect_ratio)
            .field("sensitivity", &self.sensitivity)
            .field("font_scale", &self.font_scale)
            .field("ignore_multi_window", &self.ignore_multi_window)
            .field("formula", &transform)
            .finish()
    }
}

/// Sizes from a minimum, included, to a maximum, **not** included. Both are optional.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Range {
    /// The smallest size that matches.
    pub min: Option<f32>,
    /// The first size that no longer matches.
    pub max: Option<f32>,
}

impl Range {
    fn contains(self, value: f32) -> bool {
        self.min.is_none_or(|min| value >= min) && self.max.is_none_or(|max| value < max)
    }
}

macro_rules! range_from {
    ($($range:ty: |$r:ident| $min:expr, $max:expr;)*) => {$(
        impl From<$range> for Range {
            fn from($r: $range) -> Range {
                Range { min: $min, max: $max }
            }
        }
    )*};
}

range_from! {
    core::ops::Range<f32>: |r| Some(r.start), Some(r.end);
    core::ops::RangeFrom<f32>: |r| Some(r.start), None;
    core::ops::RangeTo<f32>: |r| None, Some(r.end);
}

/// When a rule applies. Everything set must hold; an empty condition always does.
///
/// ```
/// use appdimens::custom::Condition;
/// use appdimens::{Device, Metrics};
///
/// let large = Condition::new().smallest_width(600.0..).device(Device::Tablet).device(Device::Desktop);
/// assert!(large.matches(&Metrics::new(800.0, 1280.0)));
/// assert!(!large.matches(&Metrics::new(411.0, 914.0)));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use]
pub struct Condition {
    pub(crate) smallest_width: Range,
    pub(crate) width: Range,
    pub(crate) height: Range,
    pub(crate) aspect_ratio: Range,
    /// One bit per device, or `None` for any.
    pub(crate) devices: Option<u8>,
    pub(crate) landscape: Option<bool>,
    pub(crate) multi_window: Option<bool>,
}

impl Condition {
    /// Always holds.
    pub fn new() -> Self {
        Condition::default()
    }

    /// The smallest width is in this range, such as `600.0..`.
    pub fn smallest_width(mut self, range: impl Into<Range>) -> Self {
        self.smallest_width = range.into();
        self
    }

    /// The width is in this range.
    pub fn width(mut self, range: impl Into<Range>) -> Self {
        self.width = range.into();
        self
    }

    /// The height is in this range.
    pub fn height(mut self, range: impl Into<Range>) -> Self {
        self.height = range.into();
        self
    }

    /// The longer side divided by the shorter one is in this range.
    pub fn aspect_ratio(mut self, range: impl Into<Range>) -> Self {
        self.aspect_ratio = range.into();
        self
    }

    /// It runs on this device. Call it again to accept more devices.
    pub fn device(mut self, device: Device) -> Self {
        *self.devices.get_or_insert(0) |= 1 << device as u8;
        self
    }

    /// The window is in landscape, or in portrait with `false`.
    pub fn landscape(mut self, landscape: bool) -> Self {
        self.landscape = Some(landscape);
        self
    }

    /// The app shares the screen, or does not with `false`.
    pub fn multi_window(mut self, multi_window: bool) -> Self {
        self.multi_window = Some(multi_window);
        self
    }

    /// Whether it holds for a window.
    pub fn matches(&self, m: &Metrics) -> bool {
        self.smallest_width.contains(m.smallest_width())
            && self.width.contains(m.width())
            && self.height.contains(m.height())
            && self.aspect_ratio.contains(m.aspect_ratio())
            && self.devices.is_none_or(|devices| devices & (1 << m.device() as u8) != 0)
            && self.landscape.is_none_or(|landscape| landscape == m.is_landscape())
            && self.multi_window.is_none_or(|multi| multi == m.is_multi_window())
    }

    pub(crate) fn check(&self) -> Result<()> {
        for (name, range) in [
            ("smallestWidth", self.smallest_width),
            ("width", self.width),
            ("height", self.height),
            ("aspectRatio", self.aspect_ratio),
        ] {
            finite(range.min, name)?;
            finite(range.max, name)?;
        }
        Ok(())
    }
}

/// Settings that apply only in some windows. When several rules match, all apply in order and the last one wins, field
/// by field.
#[derive(Clone, Debug)]
#[must_use]
pub struct Rule {
    pub(crate) name: Option<String>,
    pub(crate) when: Condition,
    pub(crate) set: Settings,
}

impl Rule {
    /// `set` applies when `when` holds.
    pub fn new(when: Condition, set: Settings) -> Self {
        Rule { name: None, when, set }
    }

    /// A name to recognize it in [`Resolved::applied_rules`](super::Resolved::applied_rules).
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}
