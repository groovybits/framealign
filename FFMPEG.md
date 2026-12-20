# One Rust matcher for the CLI and FFmpeg

This research branch extracts feature preparation and matching from the alpha.8 CLI. [The FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/research/rust-bridge) prepares the same small planes, calls Rust in process and passes original matched frames to the rest of the graph. The older native PHAlign filter remains available separately.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
python3 motion.py target/release/framealign --generate demo
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays --relock demo/reference.mkv demo/edited.mp4 -o shared-map.json
```

## Fine detail and mixed pictures

The second bridge experiment adds two independent, opt-in checks. Start from the demo above, then compare the maps with both checks enabled.

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays --relock --texture --blend-guard demo/reference.mkv demo/edited.mp4 -o detail-map.json
```

- [Texture recovery](texture.rs) compares 16 × 16 luma grids when a fine pattern produces a weak low-frequency hash. It requires high contrast, a clear lead in both directions, a four-picture run and no exact duplicate grid anywhere in either input. It preserves the established order. With overlay recovery on, it can mask a small stationary patch on one side during this check. The original frames still go into the quality filters.
- **Distance exception.** The texture option requires tracking, mean64 and mixture review. It can recover pairs beyond the usual hash cutoff. Each recovered pair carries its actual unmasked hash distance. Check `texture_recovered_left` for the surviving reference indices. Omit `--texture` to retain the regular hash limit.
- The [blend guard](consensus.rs) checks whether picture differences follow motion in several regions and nearby frames. It discounts mean brightness, contrast and spatial translation. It ignores conflicting offsets at known edits. Suspected pictures get a `motion_consensus` entry in `possible_mixtures`. The guard requires `--check-mixes`.
- The matching filter options are `framealign=relock=1:texture=1:blend_guard=1`. See the [current measurements and limitations](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/ACCURACY.md). Weak mixtures can pass under compression. On some clips these checks also reject genuine pairs.

## What is shared

- [features.rs](features.rs) reads 32 by 32 gray, Cb and Cr planes. The CLI gets them from its FFmpeg decode pass. The adapter uses libswscale on decoded video.
- [engine.rs](engine.rs) runs tracking, temporal checks, color tie breaking, overlay recovery and mixture review. Only accepted pairs enter the map.
- [bridge.rs](bridge.rs) exposes a bounded C interface. All slices are borrowed for one call. Rust returns indices, hash distances and timing evidence. FFmpeg retains frame ownership. No CLI subprocess runs inside the filter.
- [recovery.rs](recovery.rs) handles long gaps. [cadence.rs](cadence.rs) measures the steps taken between accepted pairs on the original clocks.

## Distant recovery

Use `--relock` in the CLI or `framealign=relock=1` in the filter. The tracker keeps its short local window and ordinary recovery radius. A second index looks across the available input using four bands from a 64-bit visual hash. It ignores heavily populated buckets. A candidate must be close in both hash and thumbnail and must be unique among the inspected candidates. Four consecutive pictures have to support one offset before it can move a distant search center. Both scans must still agree. No missing frames are filled and no matches are created just to maintain a cadence.

The index can fail on long holds, repeated graphics, strong compression, slow changes, or when the next four frames have different sampling. It examines the available batch. An unbounded stream requires a different buffering strategy.

## Reading timing evidence

With `--relock`, the JSON `matched_steps` array follows the accepted pairs in order. Each entry is `[reference span, candidate span, run length]`. Positive spans give the observed index changes across the shortest supported cycle. Run length counts consecutive observations with the same spans. Zeros mark missing evidence or a discontinuity. The first observation is always zero. Both clocks must be monotonic. A cycle can contain up to six transitions and must agree in elapsed time within two milliseconds. A multi-step cycle needs three complete repetitions.

An observed 5 to 2 pattern can occur when 60 fps is sampled at 24 fps. Gaps, repeated exposures and blended frames still require separate review. The record does not infer which conversion a device used. In particular, relabeling a 60 fps clip as 24 fps without changing its pictures is different from sampling it at 24 fps.

## What was verified

On 11 generated cases, recovery increased eligible pairs found from 510 to 870 of 870. No false pair, ambiguous repeat or direction disagreement was observed in these cases. A 1,200-picture insertion was tested both losslessly and with H.264 compression. The original alpha.8 mixture limitations remain on broader trials. See [tests, measurements and constraints](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/BRIDGE.md). The separate motion phase experiment has not been merged into this branch.

Next work should avoid retaining full decoded pictures across long breaks, carry compact signatures and timestamps through discontinuities, and measure when a bounded live filter must give up on an unmatched tail.
