//! Soundness regression tests ensuring safe float-to-index conversions
//! for negative, NaN, and infinite phases / delays / sample rates.

use std::sync::Arc;

use fundsp::audionode::AudioNode;
use fundsp::delay::{Tap, TapLinear};
use fundsp::shared::{AtomicSynth, AtomicTable, Interpolation};
use fundsp::typenum::U1;
use fundsp::wavetable::Wavetable;

const EDGE_PHASES: &[f32] = &[
    -1.0e30,
    -1.5,
    -1.0,
    -0.25,
    -1.0e-9,
    -0.0,
    0.0,
    0.25,
    0.5,
    0.999,
    1.0,
    1.0e30,
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
];

#[test]
fn atomic_table_edge_phases_are_sound() {
    let data: Vec<f32> = (0..1024).map(|i| i as f32).collect();
    let table = AtomicTable::new(&data);

    // Exact valid inputs preserve previous behavior.
    assert_eq!(table.read_nearest(0.0), 0.0);
    assert_eq!(table.read_nearest(0.25), 256.0);
    assert_eq!(table.read_nearest(0.5), 512.0);
    assert_eq!(table.read_nearest(1.0), 0.0);
    assert_eq!(table.read_linear(0.25), 256.0);
    assert_eq!(table.read_linear(0.25 + 0.5 / 1024.0), 256.5);
    assert_eq!(table.read_cubic(0.25), 256.0);

    // Negative phase wraps cleanly into [0, 1).
    assert_eq!(table.read_nearest(-0.25), 768.0);
    assert_eq!(table.read_linear(-0.25), 768.0);
    assert_eq!(table.read_nearest(-1.0e-9), 0.0);

    for &phase in EDGE_PHASES {
        assert!(table.read_nearest(phase).is_finite());
        assert!(table.read_linear(phase).is_finite());
        assert!(table.read_cubic(phase).is_finite());
    }

    // Regression test for length-1 table (issue #100).
    let unit = AtomicTable::new(&[0.0_f32]);
    for &phase in EDGE_PHASES {
        assert_eq!(unit.read_nearest(phase), 0.0);
        assert_eq!(unit.read_linear(phase), 0.0);
        assert_eq!(unit.read_cubic(phase), 0.0);
    }
}

#[test]
fn atomic_synth_non_finite_frequency_is_sound() {
    let data: Vec<f32> = (0..64).map(|i| i as f32 / 64.0).collect();
    let table = Arc::new(AtomicTable::new(&data));
    for interp in [
        Interpolation::Nearest,
        Interpolation::Linear,
        Interpolation::Cubic,
    ] {
        let mut synth = AtomicSynth::<f32>::new(table.clone());
        synth.set_interpolation(interp);
        for freq in [
            440.0,
            -440.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            1.0e30,
        ] {
            let out = synth.tick(&[freq].into());
            assert!(out[0].is_finite());
        }
    }
}

#[test]
fn wavetable_at_edge_phases_is_sound() {
    let wt = Wavetable::new(
        20.0,
        20000.0,
        1.0,
        &|_harmonic| 0.0,
        &|_pitch, harmonic| if harmonic == 1 { 1.0 } else { 0.0 },
    );
    for &phase in EDGE_PHASES {
        let y = wt.at(0, phase);
        assert!(y.is_finite(), "non-finite output for phase {phase}: {y}");
    }
}

#[test]
fn tap_and_tap_linear_zero_sample_rate_and_edge_delays_are_sound() {
    let mut tap = Tap::<U1>::new(0.0, 1.0);
    tap.set_sample_rate(0.0);
    for delay in [0.01, -1.0, 0.0, 100.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let out = tap.tick(&[1.0, delay].into());
        assert!(out[0].is_finite(), "Tap non-finite output for delay {delay}: {}", out[0]);
    }

    let mut tap_lin = TapLinear::<U1>::new(0.0, 1.0);
    tap_lin.set_sample_rate(0.0);
    for delay in [0.01, -1.0, 0.0, 100.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let out = tap_lin.tick(&[1.0, delay].into());
        assert!(
            out[0].is_finite(),
            "TapLinear non-finite output for delay {delay}: {}",
            out[0]
        );
    }

    // Normal sample rate with edge delay inputs.
    tap.set_sample_rate(44_100.0);
    tap_lin.set_sample_rate(44_100.0);
    for delay in [0.01, -1.0, 0.0, 100.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(tap.tick(&[0.5, delay].into())[0].is_finite());
        assert!(tap_lin.tick(&[0.5, delay].into())[0].is_finite());
    }
}
