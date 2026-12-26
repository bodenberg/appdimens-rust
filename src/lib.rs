//! Responsive sizes for any Rust interface. Write `16` once and get the right size on phones, desktops, TVs, watches
//! and microcontrollers.
//!
//! ```
//! use appdimens::{Dimens, Metrics};
//!
//! let d = Dimens::new(Metrics::new(411.0, 914.0).with_density(2.625));
//! assert_eq!(d.sdp(16.0), 21.92);    // spacing that follows the smallest side
//! assert_eq!(d.sdp_px(16.0), 57.54); // the same in physical pixels
//! let title = d.ssp(20.0);           // text, follows the font scale of the user
//! let card = d.asdp(16.0);           // "auto": linear on phones, gentle on large screens
//! # let _ = (title, card);
//! ```
//!
//! Build one [`Dimens`] per window and replace it (or call [`Dimens::set_metrics`]) when the window changes. It is a
//! plain value of about 350 bytes, with no global state, locks or allocation. A size is one table read and one
//! multiplication.
//!
//! # Names
//!
//! `<strategy><axis><kind>`, the same in the whole [AppDimens family](https://github.com/bodenberg/appdimens):
//!
//! | Part | Values |
//! |---|---|
//! | strategy | none scaled, `a` auto, `p` percent, `pw` power, `f` fluid, `i` interpolated, `log` logarithmic, `dg` diagonal, `pr` perimeter, `ft` fit, `fl` fill, `d` density |
//! | axis | `s` smallest side, `h` height, `w` width |
//! | kind | `dp` layout, `sp` text that follows the font scale, `em` text that ignores it |
//!
//! These are methods of [`Dimens`], with `_px` for physical pixels. The names with flags (`a` aspect ratio, `i` ignore
//! multi-window) and inverters (`Ph` `Lh` `Pw` `Lw`) are written with [`token!`], checked by the compiler:
//!
//! ```
//! use appdimens::{token, Dimens, Metrics, Token};
//!
//! // Height in portrait, width in landscape, corrected by the aspect ratio.
//! const HERO: Token = token!(hdpaLw);
//!
//! let d = Dimens::new(Metrics::new(914.0, 411.0));
//! let height = d.resolve(200.0, HERO);
//! # assert!(height > 200.0);
//! ```
//!
//! # Features
//!
//! | Feature | Default | What it does |
//! |---|---|---|
//! | `std` | yes | math functions of the standard library |
//! | `custom` | yes | [custom strategies](custom): settings, text formulas and JSON. Needs an allocator |
//! | `libm` | no | math functions for `no_std` targets |
//!
//! On a microcontroller use `default-features = false, features = ["libm"]`.
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(not(any(feature = "std", feature = "libm")))]
compile_error!("appdimens needs the feature `std` or, without the standard library, the feature `libm`");

#[cfg(feature = "custom")]
extern crate alloc;

#[cfg(feature = "custom")]
pub mod custom;
mod dimens;
mod math;
mod metrics;
mod resize;
mod strategy;
mod token;
pub mod units;

pub use dimens::Dimens;
pub use metrics::{Device, Metrics};
pub use resize::ResizeRange;
pub use strategy::{Inverter, Qualifier, Strategy, SENSITIVITY};
pub use token::{Kind, Token, TokenError};

#[cfg(all(doctest, feature = "custom"))]
#[doc = include_str!("../README.md")]
struct Readme;
#[cfg(all(doctest, feature = "custom"))]
#[doc = include_str!("../docs/CUSTOM.md")]
struct CustomGuide;
#[cfg(doctest)]
#[doc = include_str!("../docs/INTEGRATIONS.md")]
struct IntegrationsGuide;
