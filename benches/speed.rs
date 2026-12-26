//! `cargo bench`: how long the usual calls take, with nothing but the standard library.
#![allow(missing_docs)]

use std::hint::black_box;
use std::time::Instant;

use appdimens::{token, Dimens, Metrics, Token};

/// The best of several rounds, which is the one least disturbed by the rest of the machine.
fn measure(name: &str, mut call: impl FnMut(usize)) {
    const ROUNDS: usize = 20;
    let mut calls = 1_000;
    // As many calls as fill about 5 milliseconds.
    loop {
        let start = Instant::now();
        (0..calls).for_each(&mut call);
        if start.elapsed().as_millis() >= 5 {
            break;
        }
        calls *= 2;
    }
    let round = || {
        let start = Instant::now();
        (0..calls).for_each(&mut call);
        start.elapsed().as_nanos() as f64 / calls as f64
    };
    let best = std::iter::repeat_with(round).take(ROUNDS).fold(f64::INFINITY, f64::min);
    println!("{name:<44} {best:>9.2} ns");
}

fn main() {
    let windows: Vec<Metrics> = (0..64).map(|i| Metrics::new(320.0 + i as f32 * 20.0, 900.0)).collect();
    let d = Dimens::new(black_box(windows[5]));
    let values: Vec<f32> = (0..64).map(|i| i as f32).collect();

    measure("sdp(v)", |i| {
        black_box(black_box(&d).sdp(values[i % 64]));
    });
    measure("ssp_px(v)", |i| {
        black_box(black_box(&d).ssp_px(values[i % 64]));
    });
    const HERO: Token = token!(hdpiaLw);
    measure("resolve(v, token!(hdpiaLw))", |i| {
        black_box(black_box(&d).resolve(values[i % 64], HERO));
    });
    measure("dimen(\"16asdpPhia\"), from text", |_| {
        black_box(d.dimen(black_box("16asdpPhia"))).ok();
    });
    measure("Dimens::new, when the window changes", |i| {
        black_box(Dimens::new(windows[i % 64]));
    });
    #[cfg(feature = "custom")]
    custom(&windows, &values);
}

#[cfg(feature = "custom")]
fn custom(windows: &[Metrics], values: &[f32]) {
    use appdimens::custom::{ScalingStrategy, Strategies};

    let strategies = Strategies::new();
    let preset = strategies.get("tabletFriendly").expect("a preset");
    let resolved = preset.resolve(&windows[5]);
    measure("custom: dp(v), already resolved", |i| {
        black_box(black_box(&resolved).dp(values[i % 64]));
    });
    let formula = ScalingStrategy::formula("max(base * pow(sw / 360, 0.8), 12)").expect("a formula");
    let resolved = formula.resolve(&windows[5]);
    measure("custom: dp(v), formula run for each value", |i| {
        black_box(black_box(&resolved).dp(values[i % 64]));
    });
    measure("custom: resolve a preset for a window", |i| {
        black_box(preset.resolve(&windows[i % 64]));
    });
}
