//! The few math functions the crate needs, from `std` or from `libm`.
//!
//! They work in 64 bits and the callers round once to 32, so small differences between the math libraries of two
//! platforms disappear in the result.

#[cfg(feature = "std")]
mod imp {
    pub fn ln(x: f64) -> f64 {
        x.ln()
    }
    pub fn pow(x: f64, y: f64) -> f64 {
        x.powf(y)
    }
    pub fn sqrt(x: f64) -> f64 {
        x.sqrt()
    }
    pub fn floor(x: f64) -> f64 {
        x.floor()
    }
}

#[cfg(all(feature = "std", feature = "custom"))]
mod extra {
    pub fn log10(x: f64) -> f64 {
        x.log10()
    }
    pub fn log2(x: f64) -> f64 {
        x.log2()
    }
    pub fn exp(x: f64) -> f64 {
        x.exp()
    }
    pub fn ceil(x: f64) -> f64 {
        x.ceil()
    }
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
mod imp {
    pub use libm::{floor, log as ln, pow, sqrt};
}

#[cfg(all(not(feature = "std"), feature = "libm", feature = "custom"))]
mod extra {
    pub use libm::{ceil, exp, log10, log2};
}

#[cfg(any(feature = "std", feature = "libm"))]
pub(crate) use imp::*;

#[cfg(all(any(feature = "std", feature = "libm"), feature = "custom"))]
pub(crate) use extra::*;
