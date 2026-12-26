use crate::{math, Metrics};

/// A built-in way to scale. The factor that multiplies the value, for an axis of `d` logical pixels:
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strategy {
    /// `d / 300`. The default. Names without a prefix, such as `sdp`.
    Scaled,
    /// `d / 300` up to 480, then a slow logarithmic growth. Prefix `a`. Good for apps that run on phones and desktops.
    Auto,
    /// `d / 300`, the same law as [`Scaled`](Strategy::Scaled). Prefix `p`.
    Percent,
    /// `(d / 300)^0.75`. Prefix `pw`.
    Power,
    /// 0.8 up to 320, 1.2 from 768, a straight line between. Prefix `f`.
    Fluid,
    /// Half of the growth of [`Scaled`](Strategy::Scaled). Prefix `i`.
    Interpolated,
    /// `1 + 0.4 × ln(d / 300)`. Prefix `log`. Negative below about 24.6.
    Logarithmic,
    /// Diagonal of the window / 611.6305. Prefix `dg`. Ignores the axis.
    Diagonal,
    /// Width plus height / 833. Prefix `pr`. Ignores the axis.
    Perimeter,
    /// The smaller of the ratios of the two sides to 300 × 533. Prefix `ft`. Ignores the axis. Good for games.
    Fit,
    /// The larger of those two ratios. Prefix `fl`. Ignores the axis.
    Fill,
    /// The density of the screen. Prefix `d`. Ignores the axis.
    Density,
}

impl Strategy {
    /// Every strategy, in the order of the family.
    pub const ALL: [Strategy; 12] = [
        Strategy::Scaled,
        Strategy::Auto,
        Strategy::Percent,
        Strategy::Power,
        Strategy::Fluid,
        Strategy::Interpolated,
        Strategy::Logarithmic,
        Strategy::Diagonal,
        Strategy::Perimeter,
        Strategy::Fit,
        Strategy::Fill,
        Strategy::Density,
    ];

    /// The name of the strategy, such as `scaled`.
    pub const fn name(self) -> &'static str {
        match self {
            Strategy::Scaled => "scaled",
            Strategy::Auto => "auto",
            Strategy::Percent => "percent",
            Strategy::Power => "power",
            Strategy::Fluid => "fluid",
            Strategy::Interpolated => "interpolated",
            Strategy::Logarithmic => "logarithmic",
            Strategy::Diagonal => "diagonal",
            Strategy::Perimeter => "perimeter",
            Strategy::Fit => "fit",
            Strategy::Fill => "fill",
            Strategy::Density => "density",
        }
    }

    /// The letters before the axis in the short names, such as `a` in `asdp`.
    pub const fn prefix(self) -> &'static str {
        match self {
            Strategy::Scaled => "",
            Strategy::Auto => "a",
            Strategy::Percent => "p",
            Strategy::Power => "pw",
            Strategy::Fluid => "f",
            Strategy::Interpolated => "i",
            Strategy::Logarithmic => "log",
            Strategy::Diagonal => "dg",
            Strategy::Perimeter => "pr",
            Strategy::Fit => "ft",
            Strategy::Fill => "fl",
            Strategy::Density => "d",
        }
    }
}

/// The side of the window that drives the size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Qualifier {
    /// The shorter side of the device: `sdp`.
    SmallWidth,
    /// The height of the window: `hdp`.
    Height,
    /// The width of the window: `wdp`.
    Width,
}

impl Qualifier {
    /// This side of the window, in logical pixels.
    pub const fn read(self, metrics: &Metrics) -> f32 {
        match self {
            Qualifier::SmallWidth => metrics.smallest_width(),
            Qualifier::Height => metrics.height(),
            Qualifier::Width => metrics.width(),
        }
    }
}

/// Reads another side in one orientation only. It does nothing on another side or in the other orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inverter {
    /// No change.
    Default,
    /// Height, but width in landscape: `hdpLw`.
    PhToLw,
    /// Width, but height in landscape: `wdpLh`.
    PwToLh,
    /// Height, but width in portrait: `hdpPw`.
    LhToPw,
    /// Width, but height in portrait: `wdpPh`.
    LwToPh,
    /// Smallest side, but height in landscape: `sdpLh`.
    SwToLh,
    /// Smallest side, but width in landscape: `sdpLw`.
    SwToLw,
    /// Smallest side, but height in portrait: `sdpPh`.
    SwToPh,
    /// Smallest side, but width in portrait: `sdpPw`.
    SwToPw,
}

impl Inverter {
    /// The side that is read after the change.
    pub const fn apply(self, qualifier: Qualifier, landscape: bool) -> Qualifier {
        use Qualifier::{Height, SmallWidth, Width};
        match (self, qualifier, landscape) {
            (Inverter::PhToLw, Height, true)
            | (Inverter::LhToPw, Height, false)
            | (Inverter::SwToLw, SmallWidth, true)
            | (Inverter::SwToPw, SmallWidth, false) => Width,
            (Inverter::PwToLh, Width, true)
            | (Inverter::LwToPh, Width, false)
            | (Inverter::SwToLh, SmallWidth, true)
            | (Inverter::SwToPh, SmallWidth, false) => Height,
            _ => qualifier,
        }
    }
}

pub(crate) const BASE_WIDTH: f64 = 300.0;
pub(crate) const BASE_HEIGHT: f64 = 533.0;
const BASE_DIAGONAL: f64 = 611.6305;
const BASE_PERIMETER: f64 = 833.0;
const REFERENCE_ASPECT_RATIO: f64 = 1.78;
const ADJUSTMENT: f64 = 0.1 / 30.0;

/// The default sensitivity to the aspect ratio, 0.08 / 30.
pub const SENSITIVITY: f32 = (0.08 / 30.0) as f32;
pub(crate) const SENSITIVITY_64: f64 = 0.08 / 30.0;

/// `ln(long / short / 1.78)`, or 0 for a window without area.
pub(crate) fn log_aspect_ratio(m: &Metrics) -> f64 {
    if m.short_side() > 0.0 {
        math::ln(m.long_side() as f64 / m.short_side() as f64 / REFERENCE_ASPECT_RATIO)
    } else {
        0.0
    }
}

/// The factor for an axis of `d`: plain, and with the aspect ratio. `k_log` is the sensitivity times
/// [`log_aspect_ratio`].
pub(crate) fn factors(strategy: Strategy, d: f64, m: &Metrics, k_log: f64) -> [f32; 2] {
    let ratio = d / BASE_WIDTH;
    let (short, long) = (m.short_side() as f64, m.long_side() as f64);
    let plain = match strategy {
        // Here the aspect ratio is added to the slope. In the others it multiplies the factor.
        Strategy::Scaled | Strategy::Percent => {
            return [ratio as f32, (1.0 + (d - BASE_WIDTH) * (ADJUSTMENT + k_log)) as f32];
        }
        Strategy::Auto if d <= 480.0 => ratio,
        Strategy::Auto => 1.6 + 0.4 * math::ln(1.0 + (d - 480.0) / BASE_WIDTH),
        Strategy::Power => math::pow(ratio, 0.75),
        Strategy::Fluid => 0.8 + 0.4 * ((d - 320.0) / (768.0 - 320.0)).clamp(0.0, 1.0),
        Strategy::Interpolated => 1.0 + (ratio - 1.0) * 0.5,
        Strategy::Logarithmic if d > 0.0 => 1.0 + 0.4 * math::ln(ratio),
        Strategy::Logarithmic => 1.0, // before the first layout; minus infinity would break one
        Strategy::Diagonal => math::sqrt(short * short + long * long) / BASE_DIAGONAL,
        Strategy::Perimeter => (short + long) / BASE_PERIMETER,
        Strategy::Fit => (short / BASE_WIDTH).min(long / BASE_HEIGHT),
        Strategy::Fill => (short / BASE_WIDTH).max(long / BASE_HEIGHT),
        Strategy::Density => m.density() as f64,
    };
    [plain as f32, (plain * (1.0 + k_log)) as f32]
}
