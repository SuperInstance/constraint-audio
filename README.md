# constraint-audio

Rust audio DSP for the constraint-theory ecosystem: oscillators, biquad and consonance filters, and ADSR synthesis, with optional Python bindings.

## What This Gives You

- **Oscillators** — sine, band-limited square and saw, triangle, and an "Eisenstein" shape that mixes the phase with points on a triangular lattice. The first four are ordinary waveforms.
- **Consonance filter** — boosts band-pass bands at consonant intervals above a root and blends them with the dry signal
- **ADSR synthesis** — attack, decay, sustain, release
- **Presets** — five named sounds, played by MIDI note number
- **Python bindings** — the `python` feature (PyO3)

## Quick Start

```rust
use constraint_audio::{builtin_presets, ConsonanceFilter, ConstraintSynth};

let mut synth = ConstraintSynth::with_preset(44_100.0, builtin_presets()[1].clone());
let mut samples = synth.play_note(57, 100, 1.0); // A3 for one second, plus release

let mut filter = ConsonanceFilter::new(220.0, 44_100.0, 0.5, 0.5);
filter.process_buffer(&mut samples);
assert!(!samples.is_empty());
```

Impossible settings give nothing rather than noise: a filter with `q <= 0` or a cutoff at or above half the sample rate outputs silence (`is_valid` tells you), and a NaN, negative or over-long duration returns no samples.

## API Reference

| Type | Description |
|---|---|
| `LatticeOscillator` | One waveform at a frequency; `stretch` multiplies that frequency |
| `BiquadFilter` | Low-pass, high-pass or band-pass |
| `ConsonanceFilter` | Bank of band-passes at consonant intervals |
| `AdsrEnvelope` | ADSR envelope generator |
| `ConstraintSynth` | Plays a preset by MIDI note |

## How It Fits

The **audio DSP layer** of the constraint theory ecosystem:

- [constraint-theory-core](https://github.com/SuperInstance/constraint-theory-core) — lattice theory behind the oscillators
- [constraint-synth](https://github.com/SuperInstance/constraint-synth) — full synthesizer built on this library
- [constraint-mux](https://github.com/SuperInstance/constraint-mux) — serial multiplexer with real-time consonance analysis
- [constraint-instrument](https://github.com/SuperInstance/constraint-instrument) — musician-facing instrument API

## Testing

```bash
cargo test
```

## Installation

```bash
# Rust
cargo add constraint-audio
```

## License

MIT

## Documentation

📚 [OpenConstruct Docs](https://github.com/SuperInstance/openconstruct-docs)
