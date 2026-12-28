//! Floating point state tests.

#![cfg(all(target_arch = "x86_64", target_feature = "sse"))]
#![allow(deprecated)]

use core::arch::x86_64::_mm_getcsr;
use core::sync::atomic::{AtomicU32, Ordering};
use fundsp::audiounit::*;
use fundsp::feedback::FeedbackUnit;
use fundsp::prelude64::*;

const FTZ_DAZ: u32 = 0x8040;

/// MXCSR without the exception status flags, which arithmetic sets as a side effect.
fn control() -> u32 {
    unsafe { _mm_getcsr() & !0x3f }
}

#[test]
fn test_feedback_restores_float_state() {
    static INSIDE: AtomicU32 = AtomicU32::new(0);
    let before = control();
    assert_eq!(before & FTZ_DAZ, 0);

    let mut node = feedback(map(|x: &Frame<f32, U1>| {
        INSIDE.store(unsafe { _mm_getcsr() }, Ordering::Relaxed);
        x[0] * 0.5
    }));
    node.set_sample_rate(44100.0);
    node.filter_mono(1.0);
    assert_eq!(INSIDE.load(Ordering::Relaxed) & FTZ_DAZ, FTZ_DAZ);
    assert_eq!(control(), before);

    INSIDE.store(0, Ordering::Relaxed);
    let input = BufferVec::new(1);
    let mut output = BufferVec::new(1);
    node.process(
        MAX_BUFFER_SIZE,
        &input.buffer_ref(),
        &mut output.buffer_mut(),
    );
    assert_eq!(INSIDE.load(Ordering::Relaxed) & FTZ_DAZ, FTZ_DAZ);
    assert_eq!(control(), before);

    let mut unit = FeedbackUnit::new(0.001, Box::new(pass() * 0.5));
    unit.set_sample_rate(44100.0);
    unit.filter_mono(1.0);
    unit.process(
        MAX_BUFFER_SIZE,
        &input.buffer_ref(),
        &mut output.buffer_mut(),
    );
    assert_eq!(control(), before);
}
