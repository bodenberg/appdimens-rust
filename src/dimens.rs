use crate::strategy::{factors, log_aspect_ratio, SENSITIVITY_64};
use crate::{units, Device, Kind, Metrics, Qualifier, Strategy, Token, TokenError};

/// The sizes of one window: a [`Metrics`] with every factor already computed.
///
/// It is a plain value. Keep one per window, build another when the window changes, and copy or share it freely
/// between threads.
///
/// ```
/// use appdimens::{Dimens, Metrics};
///
/// let mut d = Dimens::new(Metrics::new(360.0, 800.0));
/// assert_eq!(d.sdp(10.0), 12.0);
///
/// // On a resize or rotation. `true` means that something changed and the layout must run again.
/// assert!(d.set_metrics(d.metrics().with_size(800.0, 360.0)));
/// assert_eq!(d.sdp(10.0), 12.0); // the smallest side is the same
/// assert_eq!(d.wdp(9.0), 24.0);  // the width is not
/// ```
///
/// Results are logical pixels and are not rounded. The methods ending in `_px` give physical pixels. Round only when
/// drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Dimens {
    /// `[strategy][qualifier][with aspect ratio]`
    table: [[[f32; 2]; 3]; 12],
    metrics: Metrics,
}

macro_rules! names {
    ($($strategy:ident, $qualifier:ident: $dp:ident $dp_px:ident $sp:ident $sp_px:ident $em:ident $em_px:ident;)*) => {
        /// The short names. See the [crate documentation](crate#names) for how they are built.
        impl Dimens {$(
            #[doc = concat!("Layout, [`", stringify!($strategy), "`](Strategy::", stringify!($strategy), ") by [`", stringify!($qualifier), "`](Qualifier::", stringify!($qualifier), ").")]
            #[inline]
            pub fn $dp(&self, value: f32) -> f32 {
                value * self.table[Strategy::$strategy as usize][Qualifier::$qualifier as usize][0]
            }

            #[doc = concat!("[`", stringify!($dp), "`](Self::", stringify!($dp), ") in physical pixels.")]
            #[inline]
            pub fn $dp_px(&self, value: f32) -> f32 {
                self.$dp(value) * self.metrics.density()
            }

            #[doc = concat!("Text that follows the font scale, [`", stringify!($strategy), "`](Strategy::", stringify!($strategy), ") by [`", stringify!($qualifier), "`](Qualifier::", stringify!($qualifier), ").")]
            #[inline]
            pub fn $sp(&self, value: f32) -> f32 {
                self.$dp(value) * self.metrics.font_scale()
            }

            #[doc = concat!("[`", stringify!($sp), "`](Self::", stringify!($sp), ") in physical pixels.")]
            #[inline]
            pub fn $sp_px(&self, value: f32) -> f32 {
                self.$sp(value) * self.metrics.density()
            }

            #[doc = concat!("Text that ignores the font scale, [`", stringify!($strategy), "`](Strategy::", stringify!($strategy), ") by [`", stringify!($qualifier), "`](Qualifier::", stringify!($qualifier), ").")]
            #[inline]
            pub fn $em(&self, value: f32) -> f32 {
                self.$dp(value)
            }

            #[doc = concat!("[`", stringify!($em), "`](Self::", stringify!($em), ") in physical pixels.")]
            #[inline]
            pub fn $em_px(&self, value: f32) -> f32 {
                self.$dp(value) * self.metrics.density()
            }
        )*}
    };
}

names! {
    Scaled, SmallWidth: sdp sdp_px ssp ssp_px sem sem_px;
    Scaled, Height: hdp hdp_px hsp hsp_px hem hem_px;
    Scaled, Width: wdp wdp_px wsp wsp_px wem wem_px;
    Auto, SmallWidth: asdp asdp_px assp assp_px asem asem_px;
    Auto, Height: ahdp ahdp_px ahsp ahsp_px ahem ahem_px;
    Auto, Width: awdp awdp_px awsp awsp_px awem awem_px;
    Percent, SmallWidth: psdp psdp_px pssp pssp_px psem psem_px;
    Percent, Height: phdp phdp_px phsp phsp_px phem phem_px;
    Percent, Width: pwdp pwdp_px pwsp pwsp_px pwem pwem_px;
    Power, SmallWidth: pwsdp pwsdp_px pwssp pwssp_px pwsem pwsem_px;
    Power, Height: pwhdp pwhdp_px pwhsp pwhsp_px pwhem pwhem_px;
    Power, Width: pwwdp pwwdp_px pwwsp pwwsp_px pwwem pwwem_px;
    Fluid, SmallWidth: fsdp fsdp_px fssp fssp_px fsem fsem_px;
    Fluid, Height: fhdp fhdp_px fhsp fhsp_px fhem fhem_px;
    Fluid, Width: fwdp fwdp_px fwsp fwsp_px fwem fwem_px;
    Interpolated, SmallWidth: isdp isdp_px issp issp_px isem isem_px;
    Interpolated, Height: ihdp ihdp_px ihsp ihsp_px ihem ihem_px;
    Interpolated, Width: iwdp iwdp_px iwsp iwsp_px iwem iwem_px;
    Logarithmic, SmallWidth: logsdp logsdp_px logssp logssp_px logsem logsem_px;
    Logarithmic, Height: loghdp loghdp_px loghsp loghsp_px loghem loghem_px;
    Logarithmic, Width: logwdp logwdp_px logwsp logwsp_px logwem logwem_px;
    Diagonal, SmallWidth: dgsdp dgsdp_px dgssp dgssp_px dgsem dgsem_px;
    Diagonal, Height: dghdp dghdp_px dghsp dghsp_px dghem dghem_px;
    Diagonal, Width: dgwdp dgwdp_px dgwsp dgwsp_px dgwem dgwem_px;
    Perimeter, SmallWidth: prsdp prsdp_px prssp prssp_px prsem prsem_px;
    Perimeter, Height: prhdp prhdp_px prhsp prhsp_px prhem prhem_px;
    Perimeter, Width: prwdp prwdp_px prwsp prwsp_px prwem prwem_px;
    Fit, SmallWidth: ftsdp ftsdp_px ftssp ftssp_px ftsem ftsem_px;
    Fit, Height: fthdp fthdp_px fthsp fthsp_px fthem fthem_px;
    Fit, Width: ftwdp ftwdp_px ftwsp ftwsp_px ftwem ftwem_px;
    Fill, SmallWidth: flsdp flsdp_px flssp flssp_px flsem flsem_px;
    Fill, Height: flhdp flhdp_px flhsp flhsp_px flhem flhem_px;
    Fill, Width: flwdp flwdp_px flwsp flwsp_px flwem flwem_px;
    Density, SmallWidth: dsdp dsdp_px dssp dssp_px dsem dsem_px;
    Density, Height: dhdp dhdp_px dhsp dhsp_px dhem dhem_px;
    Density, Width: dwdp dwdp_px dwsp dwsp_px dwem dwem_px;
}

impl Dimens {
    /// Computes the factors of a window. It costs well under a microsecond on a desktop.
    pub fn new(metrics: Metrics) -> Self {
        let k_log = SENSITIVITY_64 * log_aspect_ratio(&metrics);
        let mut table = [[[0.0; 2]; 3]; 12];
        for strategy in Strategy::ALL {
            for qualifier in [Qualifier::SmallWidth, Qualifier::Height, Qualifier::Width] {
                table[strategy as usize][qualifier as usize] =
                    factors(strategy, qualifier.read(&metrics) as f64, &metrics, k_log);
            }
        }
        Dimens { table, metrics }
    }

    /// The window these sizes are for.
    pub const fn metrics(&self) -> &Metrics {
        &self.metrics
    }

    /// Changes the window. Returns whether it was different, that is, whether the layout must run again.
    pub fn set_metrics(&mut self, metrics: Metrics) -> bool {
        let changed = self.metrics != metrics;
        if changed {
            *self = Dimens::new(metrics);
        }
        changed
    }

    /// The factor of a token, without the font scale and the density.
    #[inline]
    pub fn factor(&self, token: Token) -> f32 {
        if token.ignore_multi_window && self.metrics.is_multi_window() {
            return 1.0;
        }
        let qualifier = token.inverter.apply(token.qualifier, self.metrics.is_landscape());
        self.table[token.strategy as usize][qualifier as usize][token.aspect_ratio as usize]
    }

    /// The factor of a token with the aspect ratio and a sensitivity of your own, instead of
    /// [`SENSITIVITY`](crate::SENSITIVITY). It is computed on each call.
    pub fn factor_with_sensitivity(&self, token: Token, sensitivity: f32) -> f32 {
        if token.ignore_multi_window && self.metrics.is_multi_window() {
            return 1.0;
        }
        let qualifier = token.inverter.apply(token.qualifier, self.metrics.is_landscape());
        let k_log = sensitivity as f64 * log_aspect_ratio(&self.metrics);
        factors(token.strategy, qualifier.read(&self.metrics) as f64, &self.metrics, k_log)[1]
    }

    /// The size of a value for any token of the family. See [`token!`](crate::token).
    #[inline]
    pub fn resolve(&self, value: f32, token: Token) -> f32 {
        let mut out = value * self.factor(token);
        if token.kind == Kind::Sp {
            out *= self.metrics.font_scale();
        }
        if token.px {
            out *= self.metrics.density();
        }
        out
    }

    /// The size of a text such as `16asdp`, for themes and configuration files.
    ///
    /// Besides the short names it knows `dp`, `px`, `mm`, `cm`, `inch`, `in`, and the percentages `spaceSw`, `spaceW`,
    /// `spaceH`, `vw` and `vh`.
    ///
    /// ```
    /// use appdimens::{Dimens, Metrics};
    ///
    /// let d = Dimens::new(Metrics::new(600.0, 1024.0));
    /// assert_eq!(d.dimen("16sdp"), Ok(32.0));
    /// assert_eq!(d.dimen("50 vw"), Ok(300.0));
    /// assert!(d.dimen("16 bananas").is_err());
    /// ```
    pub fn dimen(&self, text: &str) -> Result<f32, TokenError> {
        let text = text.trim();
        // A name never has a digit, so the number ends at the last digit or point.
        let end = text.rfind(|c: char| c.is_ascii_digit() || c == '.').ok_or(TokenError)? + 1;
        let (number, name) = text.split_at(end);
        let value: f32 = number.parse().map_err(|_| TokenError)?;
        if !value.is_finite() {
            return Err(TokenError);
        }
        Ok(match name.trim_start() {
            "dp" => value,
            "px" => self.to_dp(value),
            "mm" => self.mm(value),
            "cm" => self.cm(value),
            "in" | "inch" => self.inch(value),
            "vw" | "spaceW" => self.space_w(value),
            "vh" | "spaceH" => self.space_h(value),
            "spaceSw" => self.space_sw(value),
            name => self.resolve(value, Token::parse(name)?),
        })
    }

    /// A percentage of the width of the window.
    pub fn space_w(&self, percent: f32) -> f32 {
        percent / 100.0 * self.metrics.width()
    }

    /// A percentage of the height of the window.
    pub fn space_h(&self, percent: f32) -> f32 {
        percent / 100.0 * self.metrics.height()
    }

    /// A percentage of the smallest side.
    pub fn space_sw(&self, percent: f32) -> f32 {
        percent / 100.0 * self.metrics.smallest_width()
    }

    /// Logical to physical pixels.
    pub fn to_px(&self, dp: f32) -> f32 {
        dp * self.metrics.density()
    }

    /// Physical to logical pixels.
    pub fn to_dp(&self, px: f32) -> f32 {
        px / self.metrics.density()
    }

    /// Millimeters on the panel, in logical pixels. Set [`Metrics::with_ppi`] for a true physical size.
    pub fn mm(&self, value: f32) -> f32 {
        units::to_dp(value, units::Unit::Mm, &self.metrics)
    }

    /// Centimeters on the panel, in logical pixels.
    pub fn cm(&self, value: f32) -> f32 {
        units::to_dp(value, units::Unit::Cm, &self.metrics)
    }

    /// Inches on the panel, in logical pixels.
    pub fn inch(&self, value: f32) -> f32 {
        units::to_dp(value, units::Unit::Inch, &self.metrics)
    }

    /// The first value in portrait, the second in landscape.
    ///
    /// ```
    /// # let d = appdimens::Dimens::new(appdimens::Metrics::new(800.0, 360.0));
    /// let padding = d.sdp(d.rotate(16.0, 8.0));
    /// # assert_eq!(padding, d.sdp(8.0));
    /// ```
    pub fn rotate<T>(&self, portrait: T, landscape: T) -> T {
        if self.metrics.is_landscape() {
            landscape
        } else {
            portrait
        }
    }

    /// `special` on this device, `value` on the others.
    pub fn mode<T>(&self, value: T, device: Device, special: T) -> T {
        if self.metrics.device() == device {
            special
        } else {
            value
        }
    }

    /// The value of the largest minimum that the axis reaches, or `value` when it reaches none.
    ///
    /// ```
    /// use appdimens::{Dimens, Metrics, Qualifier};
    ///
    /// let d = Dimens::new(Metrics::new(1280.0, 800.0));
    /// let columns = d.qualifier(1, Qualifier::Width, &[(600.0, 2), (1200.0, 4)]);
    /// assert_eq!(columns, 4);
    /// ```
    pub fn qualifier<T: Copy>(&self, value: T, axis: Qualifier, rules: &[(f32, T)]) -> T {
        let size = axis.read(&self.metrics);
        let mut best = (f32::NEG_INFINITY, value);
        for &(min, special) in rules {
            if size >= min && min > best.0 {
                best = (min, special);
            }
        }
        best.1
    }
}

#[cfg(feature = "custom")]
impl Dimens {
    /// Layout with a [custom strategy](crate::custom).
    ///
    /// It resolves the strategy on each call. In a loop, resolve it once with
    /// [`ScalingStrategy::resolve`](crate::custom::ScalingStrategy::resolve).
    pub fn cdp(&self, value: f32, strategy: &crate::custom::ScalingStrategy) -> f32 {
        strategy.resolve(&self.metrics).dp(value)
    }

    /// [`cdp`](Self::cdp) in physical pixels.
    pub fn cdp_px(&self, value: f32, strategy: &crate::custom::ScalingStrategy) -> f32 {
        self.to_px(self.cdp(value, strategy))
    }

    /// Text with a custom strategy, which decides how far to follow the font scale.
    pub fn csp(&self, value: f32, strategy: &crate::custom::ScalingStrategy) -> f32 {
        strategy.resolve(&self.metrics).sp(value)
    }

    /// [`csp`](Self::csp) in physical pixels.
    pub fn csp_px(&self, value: f32, strategy: &crate::custom::ScalingStrategy) -> f32 {
        self.to_px(self.csp(value, strategy))
    }
}

impl From<Metrics> for Dimens {
    fn from(metrics: Metrics) -> Self {
        Dimens::new(metrics)
    }
}

impl Default for Dimens {
    /// The sizes of the reference window, where 16 is 16.
    fn default() -> Self {
        Dimens::new(Metrics::default())
    }
}
