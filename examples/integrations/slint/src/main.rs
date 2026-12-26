//! appdimens with Slint: Rust gives the factors to a global, and the `.slint` code multiplies.

use appdimens::{token, Dimens, Metrics};

slint::slint! {
    #[edition = "1.19"]

    export global Factor {
        in property <float> asdp: 1; // layout
        in property <float> assp: 1; // text
    }

    export component Main inherits Window {
        callback resized();
        title: "AppDimens with Slint";
        preferred-width: 411px;
        preferred-height: 700px;
        changed width => { root.resized(); }
        changed height => { root.resized(); }

        out property <length> gap: 16px * Factor.asdp;

        VerticalLayout {
            padding: 24px * Factor.asdp;
            spacing: root.gap;
            Text { text: "AppDimens with Slint"; font-size: 24px * Factor.assp; }
            Text { text: "16 is " + round(root.gap / 1px * 100) / 100 + " in this window"; font-size: 16px * Factor.assp; }
            Rectangle {
                height: 48px * Factor.asdp;
                border-radius: 12px * Factor.asdp;
                background: #1d4ed8;
                Text { text: "Continue"; color: white; font-size: 16px * Factor.assp; }
            }
            Rectangle { }
        }
    }
}

fn update(main: &Main) {
    use slint::ComponentHandle;
    let (size, density) = (main.window().size(), main.window().scale_factor());
    let d = Dimens::new(Metrics::from_pixels(size.width, size.height, density));
    let factor = main.global::<Factor>();
    factor.set_asdp(d.factor(token!(asdp)));
    factor.set_assp(d.factor(token!(assp)) * d.metrics().font_scale());
}

fn main() -> Result<(), slint::PlatformError> {
    let main = Main::new()?;
    let weak = main.as_weak();
    main.on_resized(move || weak.upgrade().iter().for_each(update));
    update(&main);
    main.run()
}
