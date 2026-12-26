use crate::math;

/// Where the interface runs. Rules of custom strategies and [`Dimens::mode`](crate::Dimens::mode) use it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Device {
    /// Phone, or anything small without a better name.
    Phone,
    /// Tablet or an open foldable.
    Tablet,
    /// Desktop or laptop.
    Desktop,
    /// Television.
    Tv,
    /// Watch.
    Watch,
    /// Car screen.
    Car,
    /// Virtual reality headset.
    Vr,
}

impl Device {
    /// Every device, in the order of the family.
    pub const ALL: [Device; 7] =
        [Device::Phone, Device::Tablet, Device::Desktop, Device::Tv, Device::Watch, Device::Car, Device::Vr];

    /// The name used in JSON documents.
    pub const fn name(self) -> &'static str {
        match self {
            Device::Phone => "phone",
            Device::Tablet => "tablet",
            Device::Desktop => "desktop",
            Device::Tv => "tv",
            Device::Watch => "watch",
            Device::Car => "car",
            Device::Vr => "vr",
        }
    }

    /// The device with this name, ignoring case.
    pub fn from_name(name: &str) -> Option<Device> {
        Device::ALL.into_iter().find(|d| d.name().eq_ignore_ascii_case(name))
    }
}

/// A snapshot of one window. Every size depends only on this and on the value.
///
/// Sizes are in logical pixels (dp), the unit that egui calls points and winit calls logical size.
///
/// ```
/// use appdimens::{Device, Metrics};
///
/// let m = Metrics::from_pixels(3840, 2160, 2.0).with_font_scale(1.2).with_device(Device::Desktop);
/// assert_eq!((m.width(), m.height()), (1920.0, 1080.0));
/// assert!(m.is_landscape());
/// ```
///
/// A size that is negative or not finite counts as 0. A density, font scale or ppi that is not a positive number is
/// replaced by its default. Do not compute sizes before the window has its first layout: with a side of 0 most results
/// are 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    width: f32,
    height: f32,
    density: f32,
    font_scale: f32,
    smallest_width: Option<f32>,
    ppi: Option<f32>,
    landscape: Option<bool>,
    device: Option<Device>,
    multi_window: bool,
}

const fn positive(v: f32) -> Option<f32> {
    if v > 0.0 && v <= f32::MAX {
        Some(v)
    } else {
        None
    }
}

const fn or(v: Option<f32>, default: f32) -> f32 {
    match v {
        Some(v) => v,
        None => default,
    }
}

impl Metrics {
    /// A window of `width` × `height` logical pixels, with density 1 and font scale 1.
    pub const fn new(width: f32, height: f32) -> Self {
        Metrics {
            width: or(positive(width), 0.0),
            height: or(positive(height), 0.0),
            density: 1.0,
            font_scale: 1.0,
            smallest_width: None,
            ppi: None,
            landscape: None,
            device: None,
            multi_window: false,
        }
    }

    /// A window of `width` × `height` physical pixels, with `density` physical pixels per logical one.
    pub const fn from_pixels(width: u32, height: u32, density: f32) -> Self {
        let density = or(positive(density), 1.0);
        Metrics::new(width as f32 / density, height as f32 / density).with_density(density)
    }

    /// Changes the size in logical pixels and keeps the rest.
    pub const fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = or(positive(width), 0.0);
        self.height = or(positive(height), 0.0);
        self
    }

    /// Physical pixels per logical pixel: the scale factor of the window.
    pub const fn with_density(mut self, density: f32) -> Self {
        self.density = or(positive(density), 1.0);
        self
    }

    /// The text size that the user chose in the system. 1 is normal.
    pub const fn with_font_scale(mut self, font_scale: f32) -> Self {
        self.font_scale = or(positive(font_scale), 1.0);
        self
    }

    /// The shorter side of the device, when it is not the shorter side of the window (split screen).
    pub const fn with_smallest_width(mut self, smallest_width: f32) -> Self {
        self.smallest_width = positive(smallest_width);
        self
    }

    /// Physical pixels per inch of the panel, for millimeters, centimeters and inches. Without it the crate uses
    /// 160 × density, which is only an estimate.
    pub const fn with_ppi(mut self, ppi: f32) -> Self {
        self.ppi = positive(ppi);
        self
    }

    /// The orientation told by the system. Without it, a window is landscape when it is wider than tall.
    pub const fn with_landscape(mut self, landscape: bool) -> Self {
        self.landscape = Some(landscape);
        self
    }

    /// The device. Without it: a tablet from a smallest width of 600, otherwise a phone.
    pub const fn with_device(mut self, device: Device) -> Self {
        self.device = Some(device);
        self
    }

    /// Whether the app shares the screen with another one.
    pub const fn with_multi_window(mut self, multi_window: bool) -> Self {
        self.multi_window = multi_window;
        self
    }

    /// Width in logical pixels.
    pub const fn width(&self) -> f32 {
        self.width
    }

    /// Height in logical pixels.
    pub const fn height(&self) -> f32 {
        self.height
    }

    /// The shorter side of the window.
    pub const fn short_side(&self) -> f32 {
        if self.width < self.height {
            self.width
        } else {
            self.height
        }
    }

    /// The longer side of the window.
    pub const fn long_side(&self) -> f32 {
        if self.width < self.height {
            self.height
        } else {
            self.width
        }
    }

    /// The shorter side of the device: the value given, or [`short_side`](Self::short_side).
    pub const fn smallest_width(&self) -> f32 {
        or(self.smallest_width, self.short_side())
    }

    /// Diagonal of the window in logical pixels.
    pub fn diagonal(&self) -> f32 {
        let (w, h) = (self.width as f64, self.height as f64);
        math::sqrt(w * w + h * h) as f32
    }

    /// Width plus height.
    pub fn perimeter(&self) -> f32 {
        self.width + self.height
    }

    /// Longer side divided by the shorter one; 1 when a side is 0.
    pub fn aspect_ratio(&self) -> f32 {
        if self.short_side() > 0.0 {
            self.long_side() / self.short_side()
        } else {
            1.0
        }
    }

    /// Physical pixels per logical pixel.
    pub const fn density(&self) -> f32 {
        self.density
    }

    /// Text size chosen by the user.
    pub const fn font_scale(&self) -> f32 {
        self.font_scale
    }

    /// Physical pixels per inch.
    pub const fn ppi(&self) -> f32 {
        or(self.ppi, 160.0 * self.density)
    }

    /// Whether the window is in landscape.
    pub const fn is_landscape(&self) -> bool {
        match self.landscape {
            Some(v) => v,
            None => self.width > self.height,
        }
    }

    /// Whether the app shares the screen.
    pub const fn is_multi_window(&self) -> bool {
        self.multi_window
    }

    /// The device, given or guessed.
    pub const fn device(&self) -> Device {
        match self.device {
            Some(d) => d,
            None if self.smallest_width() >= 600.0 => Device::Tablet,
            None => Device::Phone,
        }
    }
}

impl Default for Metrics {
    /// The reference window, 300 × 533, where 16 is 16.
    fn default() -> Self {
        Metrics::new(300.0, 533.0)
    }
}
