# FrameAlign

Christi Kennedy · [Ensomnia Labs](https://ensomnia.net/lab/)

Preliminary Rust library and command-line tool for locating corresponding pictures across video edits. The matcher can withhold ambiguous pictures. A skipped picture alone cannot establish a deletion or a blend. Check coverage before comparing quality scores.

## Conditional file recovery

Build this checkout with `cargo build --release --locked`. The registry command below installs the earlier bridge.12 profile. For two completed local files run

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays \
  --texture --blend-guard --context --guard-replays --guard-chroma \
  --file-recovery reference.mkv candidate.mp4
```

This opt-in mode requires `--sadd` and excludes `--relock`, `--global`, stdin, URLs and common playlist extensions. Omit both recovery options to keep ordinary tracking. Use only on completed regular files. The CLI cannot detect an ongoing write. The Rust entry point `align_file_frames` takes decoded file samples and `Options { relock: false, ..Options::enhanced() }`. Calling it declares both files complete. Existing `align_frames` options are unchanged.

Tracking runs first. A gap needs four unmatched pictures on each side, or a shorter shared interval with one side extending beyond the search radius. The optional second pass builds the reciprocal sequence index once on existing descriptors. It does not reopen the media. The JSON field `file_recovery` reports `local` for no retry, `unchanged` for an identical map, `withheld` for a rejected retry and `recovered` for accepted additions.

* A short sequence can recenter a search with a reciprocal identical pooled grid. Added pairs must also agree on the 8 × 8 colors and a compact signature of the 32 × 32 gray, Cb and Cr planes. Agreement on thumbnails cannot prove pixel identity.
* A previously locked run of eight pairs with differences across all quadrants of all three planes permits the existing four-picture sequence search. A new nonidentical run needs eight consecutive pairs with distributed differences. The guard withholds new pairs whose largest luma discrepancy exceeds twice the median peak on their contiguous run. It leaves existing pairs alone. These tests can miss edits or withhold good pictures.
* The extra thumbnail buffer is capped at 4,096 pictures per input (12 MiB each). Larger comparisons only use the stricter descriptor check. File retries must preserve each previous match and distance. There is no exhaustive all-pairs search. An incorrect continuous track can leave no trigger. Unrelated content can trigger a fruitless retry.

## Command line

Install FFmpeg and ffprobe on PATH for file decoding. The library operates on decoded data without an FFmpeg runtime dependency.

```sh
cargo install framealign --version '=0.3.0-alpha.9-bridge.12' --locked
framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays \
  --relock --texture --blend-guard --context --guard-replays --guard-chroma \
  reference.mkv candidate.mp4 -o matches.json
```

## Optional audio and A/V timing

```sh
framealign --audio-align reference.mkv candidate.mp4
framealign --av-align reference.mkv candidate.mp4
framealign --audio-fingerprints reference.mkv
framealign --audio-fingerprints reference.mkv candidate.mp4
```

Audio is optional. These commands use the first audio stream in local files and analyze up to 12 seconds per input as 48 kHz mono. A positive lag means later sound in the candidate. A/V timing measures a change relative to a reference. A changing video delay can leave this value unknown. Acoustic anchors are timing proposals only. The CLI reports alignment and diagnostics. Use the [matched FFmpeg filters](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/AUDIO.md) for downstream picture quality scores.

## Rust library

```toml
[dependencies]
framealign = "=0.3.0-alpha.9-bridge.12"
```

Call `framealign::align_frames` with each input’s packed thumbnails and presentation timestamps in microseconds. Each thumbnail contains 32 × 32 bytes of full-range gray followed by separate 32 × 32 Cb and Cr planes. Provide one timestamp per thumbnail. The limit is 2,048 pictures per side. This is a bounded batch API. The optional enhanced settings correspond to the command above.

[Audio API and limits](https://github.com/groovybits/framealign/blob/43bd22f5d0003c923c0f7919eaceef6b473cfd98/AUDIO.md) · [CLI and examples](https://github.com/groovybits/framealign/blob/43bd22f5d0003c923c0f7919eaceef6b473cfd98/README.md#run-the-five-second-demo) · [FFmpeg integration](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/BRIDGE.md) · [Research limits](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/BLEND-METRICS.md)

Copyright (c) 2026 Christi Kennedy. LGPL-2.1-or-later.
