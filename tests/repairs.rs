use constraint_audio::*;

const SR: f64 = 44100.0;

/// Frequency from upward zero crossings of a clean signal.
fn frequency(x: &[f64]) -> f64 {
    let ups = x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
    ups as f64 / (x.len() as f64 / SR)
}

#[test]
fn every_preset_plays_the_note_asked_for() {
    for p in builtin_presets() {
        let mut osc = LatticeOscillator::new(440.0, SR, LatticeShape::Sine);
        osc.stretch = p.stretch;
        let f = frequency(&osc.generate(1.0));
        assert!((f - 440.0).abs() < 2.0, "{}: {f}", p.name);
    }
}

#[test]
fn a_release_never_rises() {
    let env = AdsrEnvelope {
        attack: 1.0,
        decay: 0.1,
        sustain: 0.7,
        release: 0.2,
    }
    .generate(0.1, 1000.0);
    assert_eq!(env.len(), 300);
    assert!(env[100..].windows(2).all(|w| w[1] <= w[0]));
    assert!(env[100] <= 0.101);
}

#[test]
fn impossible_settings_give_silence_not_noise() {
    for (cutoff, q) in [(1000.0, 0.0), (30000.0, 1.0), (f64::NAN, 1.0)] {
        let mut f = BiquadFilter::new(FilterType::Lowpass, cutoff, q, SR);
        let mut x = vec![1.0; 64];
        f.process_buffer(&mut x);
        assert!(x.iter().all(|&s| s == 0.0), "{cutoff} {q}");
    }
    let mut osc = LatticeOscillator::new(440.0, SR, LatticeShape::Sine);
    assert!(osc.generate(1e18).is_empty());
    assert!(AdsrEnvelope::default()
        .generate(f64::INFINITY, SR)
        .is_empty());
}
