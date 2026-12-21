# Audio timing and repeat review in bridge.12

Christi Kennedy · [Ensomnia Labs](https://ensomnia.net/lab/)

This experiment checks whether the delay of a second copy is constant and measures how much its audio timing changed relative to its video. It cannot tell if the reference was already out of sync. The three modes below read local files using FFmpeg. Build the research branch with Cargo. The first published crate predates these modes.

```sh
cargo test --locked
cargo build --release --locked
target/release/framealign --audio-align ref.mkv copy.mkv
target/release/framealign --av-align ref.mkv copy.mkv
target/release/framealign --audio-fingerprints ref.mkv
target/release/framealign --audio-fingerprints ref.mkv copy.mkv
```

## Reading the clocks

[Audio alignment](audio.rs) takes 48 kHz mono floating point samples. It differences sums of 32 adjacent samples, searches for a distinct correlation peak within ±2 seconds and refines the lag on the PCM. Require at least half a second and half the shorter input in common. Absolute correlation must reach 0.85 with signed agreement of at least 0.80 in each quarter. Ambiguity, silence, edits and differing programs can prevent a measurement. An accepted estimate can still hide short local edits. The measurement includes signed correlation, relative RMS level in dB and RMS waveform error before level correction.

A positive lag means the corresponding sound occurs at a later sample index in the candidate. The audio delay includes the difference in stream start times on the FFmpeg input clocks. The A/V change subtracts the midpoint of the matched video delay range from that audio delay. For fewer than three matched pictures, unavailable clocks or a video delay range wider than 2 ms, the differential result is null. For example, moving picture content 100 ms earlier and sound 120 ms later produces a +220 ms change. The CLI selects the first audio stream, uses FFmpeg's normal input time origins, checks audio clock continuity within 2 ms and caps each decoded track at 12 seconds. Use the same timestamp handling in both paths. Mono analysis loses channel differences, including opposite-channel cancellation.

## Looking across edits

[Fingerprint extraction](fingerprints.rs) uses a 40 ms Hann window every 10 ms. A 64-bit code summarizes relative energy across 33 Goertzel frequencies and changes from the preceding 40 ms. One file returns rows of window start in microseconds and hexadecimal code. Two files return reciprocal timing anchors. Each code needs a best match within 14 bit differences, a four-bit lead over the runner-up and three other agreeing offsets within 150 ms. Repeats can tie, and the grid limits timing precision. A cluster after a cut helps locate the new search area. Neither a fingerprint nor audio correlation can certify picture identity. The CLI's full video profile runs independently.

[FFmpeg adapter and generated checks](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/AUDIO.md) cover PCM, AAC, changed level and polarity, and a variable delay. No live processing or automatic repair is implemented.

## Adaptive look-ahead

[The repeat diagnostic](adaptive.rs) examines an already proposed center using six previous and twelve future 32 × 32 Y, Cb and Cr pictures. At either adjacent step, stop when mean absolute motion differs between streams by more than four levels. For quieter holds, check whether one side moves less than a tenth as much and undoing a one-frame shift improves all three adjoining residuals by over 1/32 level. A later large motion disagreement shortens the proposed support for another reciprocal vote. An offset may survive by coincidence. Run `cargo test --lib adaptive` to exercise the synthetic shared cut, displaced hold, motion break and shortened horizon. The module stays outside the scored map and the existing gap trace pending independent tests.
