//! # constraint-audio
//!
//! Audio DSP backend for the constraint-theory ecosystem.
//!
//! Provides lattice-based oscillators, constraint-theory filters, and a
//! synthesizer for offline audio buffer rendering.

pub mod constraint_filter;
pub mod lattice_oscillator;
pub mod synth;

#[cfg(feature = "python")]
pub mod python;

// Re-export main types for convenience
pub use constraint_filter::{BiquadFilter, ConsonanceFilter, FilterType};
pub use lattice_oscillator::{LatticeOscillator, LatticeShape};
pub use synth::{builtin_presets, AdsrEnvelope, ConstraintSynth, SynthPreset};

/// Most samples one call will allocate (about 19 minutes at 44.1 kHz).
pub const MAX_SAMPLES: usize = 50_000_000;

fn sample_count(seconds: f64, sample_rate: f64) -> Option<usize> {
    let n = (seconds * sample_rate).round();
    (seconds >= 0.0 && sample_rate > 0.0 && n <= MAX_SAMPLES as f64).then_some(n as usize)
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
