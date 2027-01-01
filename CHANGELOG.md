# Changelog

## 0.2.0

- `GlitchLattice` plays the requested pitch (its stretch was 1.3).
- A note shorter than its attack releases from the level reached instead of rising.
- Filters with impossible settings output silence (`BiquadFilter::is_valid`); NaN or over-long durations return no samples.
- README shows the API that exists. Licence is MIT.
