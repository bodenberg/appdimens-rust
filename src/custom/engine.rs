use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt::{self, Write};

use super::formula::{ln, Formula, Inputs};
use super::settings::{Axis, Curve, FontScale, Limits, Rule, Settings, Transform};
use super::{document, CustomError, Result};
use crate::strategy::{BASE_HEIGHT, BASE_WIDTH};
use crate::{Metrics, SENSITIVITY};

const REFERENCE_ASPECT_RATIO: f32 = 1.78;

/// A way to scale, with an id. It is checked when it is made, so using it never fails.
///
/// Cloning is cheap for the rules, which are shared.
#[derive(Clone)]
pub struct ScalingStrategy {
    id: String,
    settings: Settings,
    /// The rules of each ancestor and then its own.
    rules: Vec<Arc<[Rule]>>,
}

impl ScalingStrategy {
    /// A strategy from settings and rules.
    pub fn new(id: impl Into<String>, settings: Settings, rules: impl IntoIterator<Item = Rule>) -> Result<Self> {
        Self::build(id.into(), settings, Vec::new(), rules.into_iter().collect())
    }

    /// A strategy whose factor comes from a function of the window.
    pub fn from_factor(
        id: impl Into<String>,
        factor: impl Fn(&Metrics) -> f32 + Send + Sync + 'static,
    ) -> Result<Self> {
        Self::new(id, Settings::new().curve(Curve::code(move |_, metrics| factor(metrics))), [])
    }

    /// A strategy whose final value comes from a function of the value and the window.
    pub fn from_value(
        id: impl Into<String>,
        value: impl Fn(f32, &Metrics) -> f32 + Send + Sync + 'static,
    ) -> Result<Self> {
        Self::new(id, Settings::new().code(value), [])
    }

    /// A strategy from a text formula that gives the final value. The id is `formula:` and the text.
    pub fn formula(text: &str) -> Result<Self> {
        Self::new(format!("formula:{text}"), Settings::new().formula(Formula::parse(text)?), [])
    }

    /// A strategy that starts from this one. Its rules come after the ones it inherits.
    pub fn extend(
        &self,
        id: impl Into<String>,
        settings: Settings,
        rules: impl IntoIterator<Item = Rule>,
    ) -> Result<Self> {
        self.child(id.into(), settings, rules.into_iter().collect(), &self.settings)
    }

    /// Like [`extend`](Self::extend), from other settings of the parent.
    pub(super) fn child(&self, id: String, own: Settings, rules: Vec<Rule>, parent: &Settings) -> Result<Self> {
        Self::build(id, own.over(parent), self.rules.clone(), rules)
    }

    pub(super) fn build(
        id: String,
        mut settings: Settings,
        inherited: Vec<Arc<[Rule]>>,
        mut own: Vec<Rule>,
    ) -> Result<Self> {
        if id.trim().is_empty() {
            return Err(CustomError::new("a strategy needs an id that is not blank"));
        }
        settings.check().map_err(|e| e.at(&id))?;
        for (i, rule) in own.iter_mut().enumerate() {
            let place = |e: CustomError| e.at(&format!("{id}.rules[{i}]"));
            rule.when.check().map_err(place)?;
            rule.set.check().map_err(place)?;
        }
        let mut rules = inherited;
        if !own.is_empty() {
            rules.push(own.into());
        }
        for (i, rule) in rules.iter().flat_map(|part| part.iter()).enumerate() {
            rule.set.check_limits(&settings).map_err(|e| e.at(&format!("{id}, rule {i}")))?;
        }
        Ok(ScalingStrategy { id, settings, rules })
    }

    /// The id.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub(super) fn settings(&self) -> &Settings {
        &self.settings
    }

    pub(super) fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.rules.iter().flat_map(|part| part.iter())
    }

    /// The same strategy driven by another measure of the window.
    pub fn with_axis(&self, axis: Axis) -> Self {
        let mut other = self.clone();
        other.settings.axis = Some(axis);
        other
    }

    /// Computes the strategy for one window. Do it once per window and keep the result while drawing.
    pub fn resolve(&self, metrics: &Metrics) -> Resolved<'_> {
        let mut now = Effective {
            reference: (BASE_WIDTH as f32, BASE_HEIGHT as f32),
            axis: Axis::SmallestWidth,
            curve: &Curve::Linear,
            multiplier: 1.0,
            clamp: Limits::default(),
            value_clamp: Limits::default(),
            aspect_ratio: false,
            sensitivity: SENSITIVITY,
            font_scale: FontScale::Follow,
            ignore_multi_window: false,
            transform: None,
        };
        now.apply(&self.settings);
        for rule in self.rules().filter(|rule| rule.when.matches(metrics)) {
            now.apply(&rule.set);
        }

        let mut resolved = Resolved {
            strategy: self,
            metrics: *metrics,
            axis: now.axis.read(metrics),
            reference_axis: now.axis.read(&Metrics::new(now.reference.0, now.reference.1)),
            curve_factor: 1.0,
            aspect_ratio_factor: 1.0,
            factor: 1.0,
            finite: true,
            font_scale: now.font_scale.effective(metrics.font_scale()),
            coefficient: None,
            effective: now,
        };
        if now.ignore_multi_window && metrics.is_multi_window() {
            resolved.effective.transform = None;
        } else {
            resolved.compute_factor();
        }
        resolved.coefficient = match resolved.effective.transform {
            None if resolved.effective.value_clamp == Limits::default() => Some(resolved.factor),
            Some(Transform::Text(formula)) if formula.is_proportional() => {
                Some(formula.evaluate(&resolved.inputs(1.0)))
            }
            _ => None,
        };
        resolved
    }

    /// The strategy as an object of the shared JSON. It fails when a part is a function.
    pub fn to_json(&self) -> Result<String> {
        let mut out = String::new();
        document::write_strategy(&mut out, self)?;
        Ok(out)
    }
}

impl fmt::Debug for ScalingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rules: Vec<&Rule> = self.rules().collect();
        f.debug_struct("ScalingStrategy")
            .field("id", &self.id)
            .field("settings", &self.settings)
            .field("rules", &rules)
            .finish()
    }
}

/// The settings that hold in one window, after the rules.
#[derive(Clone, Copy)]
struct Effective<'a> {
    reference: (f32, f32),
    axis: Axis,
    curve: &'a Curve,
    multiplier: f32,
    clamp: Limits,
    value_clamp: Limits,
    aspect_ratio: bool,
    sensitivity: f32,
    font_scale: FontScale,
    ignore_multi_window: bool,
    transform: Option<&'a Transform>,
}

impl<'a> Effective<'a> {
    fn apply(&mut self, set: &'a Settings) {
        fn put<T: Copy>(place: &mut T, value: Option<T>) {
            if let Some(value) = value {
                *place = value;
            }
        }
        put(&mut self.reference, set.reference);
        put(&mut self.axis, set.axis);
        put(&mut self.curve, set.curve.as_ref());
        put(&mut self.multiplier, set.multiplier);
        put(&mut self.aspect_ratio, set.aspect_ratio);
        put(&mut self.sensitivity, set.sensitivity);
        put(&mut self.font_scale, set.font_scale);
        put(&mut self.ignore_multi_window, set.ignore_multi_window);
        self.clamp = set.clamp.or(self.clamp);
        self.value_clamp = set.value_clamp.or(self.value_clamp);
        self.transform = set.transform.as_ref().or(self.transform);
    }
}

/// A strategy computed for one window.
#[derive(Clone)]
pub struct Resolved<'a> {
    strategy: &'a ScalingStrategy,
    metrics: Metrics,
    effective: Effective<'a>,
    axis: f32,
    reference_axis: f32,
    curve_factor: f32,
    aspect_ratio_factor: f32,
    factor: f32,
    finite: bool,
    font_scale: f32,
    /// What multiplies the value, when the strategy is that simple in this window.
    coefficient: Option<f32>,
}

impl Resolved<'_> {
    fn inputs(&self, base: f32) -> Inputs<'_> {
        Inputs {
            metrics: &self.metrics,
            axis: self.axis,
            reference_axis: self.reference_axis,
            reference: self.effective.reference,
            base,
            scaled: 0.0,
            factor: self.factor,
        }
    }

    fn compute_factor(&mut self) {
        let now = self.effective;
        self.curve_factor = now.curve.factor(&self.inputs(0.0));
        if now.aspect_ratio {
            let log = ln(self.metrics.aspect_ratio() / REFERENCE_ASPECT_RATIO);
            self.aspect_ratio_factor = 1.0 + now.sensitivity * log;
        }
        let factor = now.clamp.apply(self.curve_factor * now.multiplier * self.aspect_ratio_factor);
        self.finite = factor.is_finite();
        self.factor = if self.finite { factor } else { 1.0 };
    }

    /// Layout size in logical pixels.
    #[inline]
    pub fn dp(&self, base: f32) -> f32 {
        match self.coefficient {
            Some(coefficient) => base * coefficient,
            None => self.general(base),
        }
    }

    fn general(&self, base: f32) -> f32 {
        let mut scaled = base * self.factor;
        let limits = self.effective.value_clamp;
        if limits != Limits::default() && scaled != 0.0 {
            // The limits act on the size and keep the sign, so a negative margin stays negative.
            scaled = if scaled < 0.0 { -limits.apply(-scaled) } else { limits.apply(scaled) };
        }
        match self.effective.transform {
            None => scaled,
            Some(Transform::Text(formula)) => formula.evaluate(&Inputs { scaled, ..self.inputs(base) }),
            Some(Transform::Code(code)) => code(base, &self.metrics),
        }
    }

    /// Text size in logical pixels, with the font scale that the strategy allows.
    #[inline]
    pub fn sp(&self, base: f32) -> f32 {
        self.dp(base) * self.font_scale
    }

    /// [`dp`](Self::dp) in physical pixels.
    pub fn px(&self, base: f32) -> f32 {
        self.dp(base) * self.metrics.density()
    }

    /// [`sp`](Self::sp) in physical pixels.
    pub fn sp_px(&self, base: f32) -> f32 {
        self.sp(base) * self.metrics.density()
    }

    /// Text size for a toolkit that multiplies by the font scale of the system itself.
    pub fn sp_unscaled(&self, base: f32) -> f32 {
        self.sp(base) / self.metrics.font_scale()
    }

    /// The factor, before the limits of the value and the formula.
    pub fn factor(&self) -> f32 {
        self.factor
    }

    /// False when the strategy gave a factor that is not a finite number, such as a division by zero. The factor is
    /// then 1, so that the interface can still be drawn.
    ///
    /// It says nothing about a formula of the final value, whose result is given as it is.
    pub fn is_finite(&self) -> bool {
        self.finite
    }

    /// The rules that matched, by name or, without one, by position (`#0`).
    pub fn applied_rules(&self) -> impl Iterator<Item = String> + '_ {
        let rules = self.strategy.rules().enumerate();
        rules.filter(|(_, rule)| rule.when.matches(&self.metrics)).map(|(i, rule)| match &rule.name {
            Some(name) => name.clone(),
            None => format!("#{i}"),
        })
    }

    /// One line that says how the factor came out, for debugging.
    pub fn explain(&self) -> String {
        let now = &self.effective;
        let mut out = format!(
            "[{}] {} {}={} / {} -> {:?} = {}",
            self.strategy.id,
            self.metrics.device().name(),
            now.axis.name(),
            self.axis,
            self.reference_axis,
            now.curve,
            self.curve_factor
        );
        // Writing to a String cannot fail.
        if now.multiplier != 1.0 {
            let _ = write!(out, " x {}", now.multiplier);
        }
        if now.aspect_ratio {
            let _ = write!(out, " x aspect ratio {}", self.aspect_ratio_factor);
        }
        if let Some(min) = now.clamp.min {
            let _ = write!(out, ", at least {min}");
        }
        if let Some(max) = now.clamp.max {
            let _ = write!(out, ", at most {max}");
        }
        let _ = write!(out, " => factor {}", self.factor);
        if !self.finite {
            out.push_str(" (it was not finite)");
        }
        match now.transform {
            Some(Transform::Text(formula)) => {
                let _ = write!(out, ", then {:?}", formula.source());
            }
            Some(Transform::Code(_)) => out.push_str(", then code"),
            None => {}
        }
        for (i, rule) in self.applied_rules().enumerate() {
            let _ = write!(out, "{}{rule}", if i == 0 { ", rules: " } else { ", " });
        }
        out
    }
}

impl fmt::Debug for Resolved<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Resolved({})", self.explain())
    }
}
