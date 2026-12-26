//! Everything the crate does, printed in the terminal:
//!
//! ```text
//! cargo run --example tour
//! ```
//!
//! For the same with a window, see `examples/gallery`.

use std::error::Error;

use appdimens::custom::{ScalingStrategy, Strategies};
use appdimens::{Device, Dimens, Metrics, Qualifier, ResizeRange, Strategy, Token};

fn main() -> Result<(), Box<dyn Error>> {
    let screens = [
        ("phone", Metrics::new(411.0, 914.0).with_density(2.625).with_ppi(420.0)),
        ("rotated", Metrics::new(914.0, 411.0).with_density(2.625).with_ppi(420.0)),
        ("tablet", Metrics::new(800.0, 1280.0).with_density(2.0).with_ppi(320.0)),
        ("desktop", Metrics::new(1920.0, 1080.0).with_ppi(92.0).with_device(Device::Desktop)),
        ("tv", Metrics::new(960.0, 540.0).with_density(4.0).with_ppi(80.0).with_device(Device::Tv)),
        ("watch", Metrics::new(192.0, 192.0).with_density(2.0).with_ppi(320.0).with_device(Device::Watch)),
    ]
    .map(|(name, metrics)| (name, Dimens::new(metrics)));
    let row = |title: &str, value: &dyn Fn(&Dimens) -> f32| {
        print!("{title:<26}");
        screens.iter().for_each(|(_, d)| print!("{:>9.2}", value(d)));
        println!();
    };

    print!("{:<26}", "16 becomes");
    screens.iter().for_each(|(name, _)| print!("{name:>9}"));
    println!("\n\nStrategies");
    for strategy in Strategy::ALL {
        let token = Token { strategy, ..Token::SDP };
        row(&format!("  {token} ({})", strategy.name()), &|d| d.resolve(16.0, token));
    }

    println!("\nAxis, inverters and flags");
    for name in ["hdp", "wdp", "hdpLw", "sdpPh", "sdpa", "asdpPhia"] {
        let token: Token = name.parse()?;
        row(&format!("  {name}"), &|d| d.resolve(16.0, token));
    }

    println!("\nText with the font scale at 1.3");
    let large_text = |d: &Dimens| Dimens::new(d.metrics().with_font_scale(1.3));
    row("  ssp (follows it)", &|d| large_text(d).ssp(16.0));
    row("  sem (ignores it)", &|d| large_text(d).sem(16.0));

    println!("\nPixels, percentages and physical units");
    row("  sdp_px", &|d| d.sdp_px(16.0));
    row("  50% of the width", &|d| d.space_w(50.0));
    row("  10 mm", &|d| d.mm(10.0));

    println!("\nSharing the screen (flag i keeps 16)");
    let split = |d: &Dimens| Dimens::new(d.metrics().with_multi_window(true));
    row("  sdp", &|d| split(d).sdp(16.0));
    row("  sdpi", &|d| split(d).resolve(16.0, appdimens::token!(sdpi)));

    println!("\nChoosing a value");
    row("  rotate(16, 8)", &|d| d.rotate(16.0, 8.0));
    row("  mode(16, tv, 24)", &|d| d.mode(16.0, Device::Tv, 24.0));
    row("  columns by width", &|d| d.qualifier(1.0, Qualifier::Width, &[(600.0, 2.0), (1200.0, 4.0)]));

    println!("\nResize: the largest text that fits in 60% of the width");
    row("  12 to 48, step 0.5", &|d| {
        let measure = |size: f32| (size * 0.55 * "AppDimens for Rust".len() as f32, size * 1.2);
        ResizeRange::new(12.0, 48.0, 0.5).fit_box(d.space_w(60.0), d.sdp(64.0), measure)
    });

    println!("\nCustom strategies, from code");
    let factor = ScalingStrategy::from_factor("product", |m| (m.width() / 360.0).clamp(0.85, 1.8))?;
    let value = ScalingStrategy::from_value("whole", |base, m| (base * m.smallest_width() / 360.0).round())?;
    let text = ScalingStrategy::formula("base * pow(sw / 360, 0.8)")?;
    for strategy in [&factor, &value, &text] {
        row(&format!("  {:.24}", strategy.id()), &|d| d.cdp(16.0, strategy));
    }

    println!("\nCustom strategies, from JSON (examples/strategies.json) and presets");
    let mut strategies = Strategies::new();
    strategies.load_json(include_str!("strategies.json"))?;
    for strategy in strategies.iter().chain(strategies.built_in()) {
        row(&format!("  {}", strategy.id()), &|d| d.cdp(16.0, strategy));
    }

    println!("\nWhy \"{}\" gives that", strategies.default_strategy().id());
    for (_, d) in &screens {
        println!("  {}", strategies.default_strategy().resolve(d.metrics()).explain());
    }
    Ok(())
}
