//! The behavior that the shared conformance kit does not cover.

use appdimens::units::{self, Unit};
use appdimens::{token, Device, Dimens, Inverter, Kind, Metrics, Qualifier, ResizeRange, Strategy, Token};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-5 * b.abs().max(1.0)
}

#[test]
fn the_reference_window_changes_nothing() {
    let d = Dimens::default();
    for value in [d.sdp(16.0), d.asdp(16.0), d.psdp(16.0), d.pwsdp(16.0), d.isdp(16.0), d.logsdp(16.0), d.ftsdp(16.0)] {
        assert!(close(value, 16.0), "{value}");
    }
    assert!(close(d.fsdp(10.0), 8.0), "fluid is 0.8 there");
}

/// Every method against the token with the same name, so that none of the 216 is wired to another strategy.
macro_rules! check_methods {
    ($d:ident: $($method:ident $token:ident;)*) => {$(
        assert_eq!($d.$method(16.0), $d.resolve(16.0, token!($token)), stringify!($method));
    )*};
}

#[test]
fn methods_match_their_tokens() {
    // Every axis, the font scale and the density differ here.
    let d = Dimens::new(Metrics::new(700.0, 1200.0).with_smallest_width(800.0).with_density(2.5).with_font_scale(1.3));
    check_methods! { d:
        sdp sdp; sdp_px sdpPx;
        ssp ssp; ssp_px sspPx;
        sem sem; sem_px semPx;
        hdp hdp; hdp_px hdpPx;
        hsp hsp; hsp_px hspPx;
        hem hem; hem_px hemPx;
        wdp wdp; wdp_px wdpPx;
        wsp wsp; wsp_px wspPx;
        wem wem; wem_px wemPx;
        asdp asdp; asdp_px asdpPx;
        assp assp; assp_px asspPx;
        asem asem; asem_px asemPx;
        ahdp ahdp; ahdp_px ahdpPx;
        ahsp ahsp; ahsp_px ahspPx;
        ahem ahem; ahem_px ahemPx;
        awdp awdp; awdp_px awdpPx;
        awsp awsp; awsp_px awspPx;
        awem awem; awem_px awemPx;
        psdp psdp; psdp_px psdpPx;
        pssp pssp; pssp_px psspPx;
        psem psem; psem_px psemPx;
        phdp phdp; phdp_px phdpPx;
        phsp phsp; phsp_px phspPx;
        phem phem; phem_px phemPx;
        pwdp pwdp; pwdp_px pwdpPx;
        pwsp pwsp; pwsp_px pwspPx;
        pwem pwem; pwem_px pwemPx;
        pwsdp pwsdp; pwsdp_px pwsdpPx;
        pwssp pwssp; pwssp_px pwsspPx;
        pwsem pwsem; pwsem_px pwsemPx;
        pwhdp pwhdp; pwhdp_px pwhdpPx;
        pwhsp pwhsp; pwhsp_px pwhspPx;
        pwhem pwhem; pwhem_px pwhemPx;
        pwwdp pwwdp; pwwdp_px pwwdpPx;
        pwwsp pwwsp; pwwsp_px pwwspPx;
        pwwem pwwem; pwwem_px pwwemPx;
        fsdp fsdp; fsdp_px fsdpPx;
        fssp fssp; fssp_px fsspPx;
        fsem fsem; fsem_px fsemPx;
        fhdp fhdp; fhdp_px fhdpPx;
        fhsp fhsp; fhsp_px fhspPx;
        fhem fhem; fhem_px fhemPx;
        fwdp fwdp; fwdp_px fwdpPx;
        fwsp fwsp; fwsp_px fwspPx;
        fwem fwem; fwem_px fwemPx;
        isdp isdp; isdp_px isdpPx;
        issp issp; issp_px isspPx;
        isem isem; isem_px isemPx;
        ihdp ihdp; ihdp_px ihdpPx;
        ihsp ihsp; ihsp_px ihspPx;
        ihem ihem; ihem_px ihemPx;
        iwdp iwdp; iwdp_px iwdpPx;
        iwsp iwsp; iwsp_px iwspPx;
        iwem iwem; iwem_px iwemPx;
        logsdp logsdp; logsdp_px logsdpPx;
        logssp logssp; logssp_px logsspPx;
        logsem logsem; logsem_px logsemPx;
        loghdp loghdp; loghdp_px loghdpPx;
        loghsp loghsp; loghsp_px loghspPx;
        loghem loghem; loghem_px loghemPx;
        logwdp logwdp; logwdp_px logwdpPx;
        logwsp logwsp; logwsp_px logwspPx;
        logwem logwem; logwem_px logwemPx;
        dgsdp dgsdp; dgsdp_px dgsdpPx;
        dgssp dgssp; dgssp_px dgsspPx;
        dgsem dgsem; dgsem_px dgsemPx;
        dghdp dghdp; dghdp_px dghdpPx;
        dghsp dghsp; dghsp_px dghspPx;
        dghem dghem; dghem_px dghemPx;
        dgwdp dgwdp; dgwdp_px dgwdpPx;
        dgwsp dgwsp; dgwsp_px dgwspPx;
        dgwem dgwem; dgwem_px dgwemPx;
        prsdp prsdp; prsdp_px prsdpPx;
        prssp prssp; prssp_px prsspPx;
        prsem prsem; prsem_px prsemPx;
        prhdp prhdp; prhdp_px prhdpPx;
        prhsp prhsp; prhsp_px prhspPx;
        prhem prhem; prhem_px prhemPx;
        prwdp prwdp; prwdp_px prwdpPx;
        prwsp prwsp; prwsp_px prwspPx;
        prwem prwem; prwem_px prwemPx;
        ftsdp ftsdp; ftsdp_px ftsdpPx;
        ftssp ftssp; ftssp_px ftsspPx;
        ftsem ftsem; ftsem_px ftsemPx;
        fthdp fthdp; fthdp_px fthdpPx;
        fthsp fthsp; fthsp_px fthspPx;
        fthem fthem; fthem_px fthemPx;
        ftwdp ftwdp; ftwdp_px ftwdpPx;
        ftwsp ftwsp; ftwsp_px ftwspPx;
        ftwem ftwem; ftwem_px ftwemPx;
        flsdp flsdp; flsdp_px flsdpPx;
        flssp flssp; flssp_px flsspPx;
        flsem flsem; flsem_px flsemPx;
        flhdp flhdp; flhdp_px flhdpPx;
        flhsp flhsp; flhsp_px flhspPx;
        flhem flhem; flhem_px flhemPx;
        flwdp flwdp; flwdp_px flwdpPx;
        flwsp flwsp; flwsp_px flwspPx;
        flwem flwem; flwem_px flwemPx;
        dsdp dsdp; dsdp_px dsdpPx;
        dssp dssp; dssp_px dsspPx;
        dsem dsem; dsem_px dsemPx;
        dhdp dhdp; dhdp_px dhdpPx;
        dhsp dhsp; dhsp_px dhspPx;
        dhem dhem; dhem_px dhemPx;
        dwdp dwdp; dwdp_px dwdpPx;
        dwsp dwsp; dwsp_px dwspPx;
        dwem dwem; dwem_px dwemPx;
    }
}

#[test]
fn every_name_reads_back() {
    let inverters: [(Qualifier, &[Inverter]); 3] = [
        (Qualifier::SmallWidth, &[Inverter::SwToLh, Inverter::SwToLw, Inverter::SwToPh, Inverter::SwToPw]),
        (Qualifier::Height, &[Inverter::PhToLw, Inverter::LhToPw]),
        (Qualifier::Width, &[Inverter::PwToLh, Inverter::LwToPh]),
    ];
    let mut names = std::collections::HashSet::new();
    for strategy in Strategy::ALL {
        for (qualifier, own) in inverters {
            for &inverter in own.iter().chain(&[Inverter::Default]) {
                for kind in [Kind::Dp, Kind::Sp, Kind::Em] {
                    for bits in 0..8 {
                        let (px, aspect_ratio, ignore_multi_window) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
                        let token =
                            Token { strategy, qualifier, inverter, kind, px, aspect_ratio, ignore_multi_window };
                        let name = token.to_string();
                        assert_eq!(name.parse(), Ok(token), "{name}");
                        assert!(names.insert(name));
                    }
                }
            }
        }
    }
    assert_eq!(names.len(), 12 * 11 * 3 * 8);
}

#[test]
fn names_accept_the_orders_of_the_family_and_nothing_else() {
    assert_eq!(Token::parse("sdpPxiaPh"), Token::parse("sdpPhiaPx"));
    assert_eq!(Token::parse("sdpiaPh"), Token::parse("sdpPhia"));
    for wrong in [
        "",
        "s",
        "dp",
        "sd",
        "Sdp",
        "sdpp",
        "sdpai",
        "sdpaPha",
        "sdpPxPx",
        "hdpPh",
        "wdpLw",
        "xsdp",
        "sdp ",
        "sdpP",
        "sdpPhLh",
        "ção",
        "sdpé",
        "asdpPxaPx",
        "loggsdp",
    ] {
        assert!(Token::parse(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn text_sizes() {
    let d = Dimens::new(Metrics::new(600.0, 1024.0).with_density(2.0).with_ppi(320.0));
    for (text, expected) in [
        ("16sdp", 32.0),
        (" 16 sdp ", 32.0),
        ("-8sdp", -16.0),
        ("1.6e1sdp", 32.0),
        ("16dp", 16.0),
        ("16px", 8.0),
        ("50spaceSw", 300.0),
        ("10vh", 102.4),
        ("1in", 160.0),
        ("2.54cm", 160.0),
        ("25.4mm", 160.0),
    ] {
        let got = d.dimen(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!(close(got, expected), "{text}: {got}");
    }
    for wrong in ["", "sdp", "16", "16 bananas", "1.2.3sdp", "1e99sdp", "NaNsdp", "infsdp", "16sdp4", "é"] {
        assert!(d.dimen(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn strange_windows_give_no_nan() {
    let odd = [0.0, -5.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MIN_POSITIVE, 1e-30, 1.0, 411.0, f32::MAX];
    for w in odd {
        for h in odd {
            for other in odd {
                let m = Metrics::new(w, h)
                    .with_density(other)
                    .with_font_scale(other)
                    .with_smallest_width(other)
                    .with_ppi(other);
                assert_eq!(m, m, "a snapshot must equal itself, or the layout would run forever");
                let d = Dimens::new(m);
                for strategy in Strategy::ALL {
                    for aspect_ratio in [false, true] {
                        let v = d.resolve(16.0, Token { strategy, aspect_ratio, ..Token::SDP });
                        assert!(!v.is_nan(), "{strategy:?} {aspect_ratio} in {m:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn metrics_guess_what_is_missing() {
    let phone = Metrics::new(411.0, 914.0);
    assert_eq!((phone.device(), phone.is_landscape(), phone.smallest_width()), (Device::Phone, false, 411.0));
    let turned = phone.with_size(914.0, 411.0);
    assert!(turned.is_landscape());
    assert_eq!(turned.smallest_width(), 411.0);
    assert_eq!(Metrics::new(600.0, 960.0).device(), Device::Tablet);
    assert!(!Metrics::new(500.0, 500.0).is_landscape(), "a square is portrait");
    assert_eq!(Metrics::new(1.0, 1.0).with_density(2.0).ppi(), 320.0);
    assert_eq!(Metrics::from_pixels(1080, 1920, 3.0), Metrics::new(360.0, 640.0).with_density(3.0));
    assert_eq!(Metrics::from_pixels(1080, 1920, 0.0).density(), 1.0);
}

#[test]
fn a_change_is_reported_once() {
    let mut d = Dimens::new(Metrics::new(411.0, 914.0));
    assert!(!d.set_metrics(Metrics::new(411.0, 914.0)));
    assert!(d.set_metrics(Metrics::new(411.0, 914.0).with_font_scale(1.3)));
    assert!(close(d.ssp(10.0), 13.7 * 1.3));
    assert_eq!(d.sem(10.0), 13.7);
    assert_eq!(d, Dimens::new(*d.metrics()));
}

#[test]
fn choices() {
    let d = Dimens::new(Metrics::new(1280.0, 800.0).with_device(Device::Tv));
    assert_eq!(d.rotate("tall", "wide"), "wide");
    assert_eq!((d.mode(1, Device::Tv, 2), d.mode(1, Device::Car, 2)), (2, 1));
    let rules = [(1200.0, 'c'), (600.0, 'b'), (2000.0, 'd')];
    assert_eq!(d.qualifier('a', Qualifier::Width, &rules), 'c', "the order does not matter");
    assert_eq!(d.qualifier('a', Qualifier::Height, &rules), 'b');
    assert_eq!(d.qualifier('a', Qualifier::Height, &[(801.0, 'b')]), 'a');
}

#[test]
fn a_physical_size_does_not_depend_on_the_window() {
    let m = Metrics::new(411.0, 914.0).with_density(2.625).with_ppi(420.0).with_font_scale(1.5);
    for window in [m, m.with_size(1280.0, 800.0)] {
        assert!(close(units::to_px(25.4, Unit::Mm, &window), 420.0));
    }
    assert!(close(units::to_sp(1.0, Unit::Inch, &m) * 1.5, units::to_dp(1.0, Unit::Inch, &m)));
    assert_eq!(units::to_dp(21.0, Unit::Px, &m), 8.0);
}

#[test]
fn resize_search_equals_trying_every_size() {
    for (min, max, step) in [
        (12.0, 40.0, 0.5),
        (40.0, 12.0, 0.5),
        (10.0, 11.0, 0.3),
        (0.1, 0.9, 0.1),
        (5.0, 5.0, 1.0),
        (5.0, 9.0, 0.0),
        (5.0, 9.0, -1.0),
        (5.0, 9.0, f32::NAN),
        (0.0, 1e9, 1.0),
        (8.0, 9.0, 1e-9),
        (0.0, 1.0, 5.0),
    ] {
        let range = ResizeRange::new(min, max, step);
        let sizes: Vec<f32> = (0..range.len()).map(|i| range.get(i)).collect();
        assert!(sizes.windows(2).all(|w| w[0] <= w[1]), "{range:?}");
        assert!(range.len() <= ResizeRange::MAX_STEPS);
        if step > 0.0 && range.len() < ResizeRange::MAX_STEPS {
            assert_eq!(*sizes.last().unwrap(), min.max(max), "the maximum is always there: {range:?}");
        }
        for limit in [-1.0, 0.5, 5.0, 10.6, 25.3, 1e9] {
            let slow = sizes.iter().copied().rfind(|&s| s <= limit);
            assert_eq!(range.largest(|s| s <= limit), slow, "{range:?} {limit}");
        }
    }
    let mut calls = 0;
    ResizeRange::new(0.0, 1e9, 1.0).largest(|_| {
        calls += 1;
        true
    });
    assert!(calls <= 13, "{calls} measures");
    assert_eq!(ResizeRange::new(9.0, 20.0, 1.0).fit_box(1.0, 1.0, |s| (s, s)), 9.0, "the smallest when none fits");
}

#[test]
fn small_and_shareable() {
    fn shareable<T: Send + Sync + Clone + 'static>() {}
    shareable::<Dimens>();
    assert!(std::mem::size_of::<Dimens>() <= 360, "{}", std::mem::size_of::<Dimens>());
}
