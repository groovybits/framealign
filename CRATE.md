# FrameAlign

Christi Kennedy · [Ensomnia Labs](https://ensomnia.net/lab/)

Preliminary Rust library and command-line tool for locating corresponding pictures across video edits. The matcher can withhold ambiguous pictures. A skipped picture alone cannot establish a deletion or a blend. Check coverage before comparing quality scores.

## Command line

Install FFmpeg and ffprobe on PATH for file decoding. The library operates on decoded data without an FFmpeg runtime dependency.

```sh
cargo install framealign --version '=0.3.0-alpha.9-bridge.10' --locked
framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays \
  --relock --texture --blend-guard --context --guard-replays --guard-chroma \
  reference.mkv candidate.mp4 -o matches.json
```

## Rust library

```toml
[dependencies]
framealign = "=0.3.0-alpha.9-bridge.10"
```

Call `framealign::align_frames` with each input’s packed thumbnails and presentation timestamps in microseconds. Each thumbnail contains 32 × 32 bytes of full-range gray followed by separate 32 × 32 Cb and Cr planes. Provide one timestamp per thumbnail. The limit is 2,048 pictures per side. This is a bounded batch API. The optional enhanced settings correspond to the command above.

[CLI and examples](https://github.com/groovybits/framealign/blob/b5b31b7db8786d3609ee67b77a1dd3e0415867d7/README.md#run-the-five-second-demo) · [FFmpeg integration](https://github.com/groovybits/ffmpeg-phalign/blob/677ea58acb6068491419aa83124c48af045d7cce/BRIDGE.md) · [Research limits](https://github.com/groovybits/ffmpeg-phalign/blob/677ea58acb6068491419aa83124c48af045d7cce/BLEND-METRICS.md)

Copyright (c) 2026 Christi Kennedy. LGPL-2.1-or-later.
