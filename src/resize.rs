use crate::math;

/// A range of sizes from which to pick the largest that fits, such as the font size of a title inside its box.
///
/// The candidates are `min, min + step, min + 2 × step, …` and always `max`, up to 4096 of them. Nothing is allocated,
/// and a search measures at most 13 times.
///
/// ```
/// use appdimens::{Dimens, Metrics, ResizeRange};
///
/// let d = Dimens::new(Metrics::new(411.0, 914.0));
/// let range = ResizeRange::new(d.ssp(12.0), d.ssp(40.0), 0.5);
///
/// // Any function that measures the text does. This one is a stand-in for the one of your toolkit.
/// let measure = |size: f32| (size * 0.55 * "Hello, world".len() as f32, size * 1.2);
/// let size = range.fit_box(200.0, 60.0, measure);
/// assert!(measure(size).0 <= 200.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeRange {
    min: f32,
    max: f32,
    step: f32,
    len: usize,
}

impl ResizeRange {
    /// The most candidates a range can have. What lies beyond them, `max` included, is dropped.
    pub const MAX_STEPS: usize = 4096;

    /// The limits may come in any order. A step that is not positive leaves only the smaller one.
    pub fn new(min: f32, max: f32, step: f32) -> Self {
        let (min, max) = if max < min { (max, min) } else { (min, max) };
        let mut range = ResizeRange { min, max, step, len: 1 };
        if step > 0.0 && max > min {
            let (lo, hi, step) = (min as f64, max as f64, step as f64);
            // A last step this close to `max` counts as `max`.
            let near = step * 1e-4;
            let whole = math::floor((hi - lo) / step + 1e-4);
            let missing_max = lo + whole * step < hi - near;
            // The cast saturates, so a huge range is only cut below.
            range.len = (whole as usize).saturating_add(1 + missing_max as usize).min(Self::MAX_STEPS);
        }
        range
    }

    /// How many candidates there are. Never 0.
    #[allow(clippy::len_without_is_empty)]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// The candidate at this position, in growing order. Past the end it is the last one.
    pub fn get(&self, index: usize) -> f32 {
        let index = index.min(self.len - 1);
        if index == 0 {
            return self.min;
        }
        // From the start each time, because adding the step again and again drifts.
        let (max, step) = (self.max as f64, self.step as f64);
        let value = self.min as f64 + index as f64 * step;
        if value >= max - step * 1e-4 {
            self.max
        } else {
            value as f32
        }
    }

    /// The largest candidate for which `fits` is true, or `None` when there is none.
    ///
    /// `fits` must go from true to false only once as the size grows.
    pub fn largest(&self, mut fits: impl FnMut(f32) -> bool) -> Option<f32> {
        let (mut low, mut high) = (0, self.len);
        while low < high {
            let middle = (low + high) / 2;
            if fits(self.get(middle)) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low.checked_sub(1).map(|index| self.get(index))
    }

    /// The largest candidate whose `measure` (width, height) fits in the box, or the smallest one when none does.
    pub fn fit_box(&self, width: f32, height: f32, mut measure: impl FnMut(f32) -> (f32, f32)) -> f32 {
        self.largest(|size| {
            let (w, h) = measure(size);
            w <= width && h <= height
        })
        .unwrap_or(self.min)
    }
}
