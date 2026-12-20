# Mark cuts and recurring shots

Bridge.8 adds an optional scene overview. Each shot spans the pictures between two detected hard cuts. The algorithm reports visual similarity and leaves the exact frame map unchanged. A bumper, a replay, a reused graphic and a commercial can all recur.

## Run

Build the research branch with Cargo. Put FFmpeg on the command path.

```sh
cargo test --offline --locked
cargo build --release --offline --locked
target/release/framealign --scenes --phash mean64 -o single.json input.mp4
target/release/framealign --scenes --phash mean64 --temporal --sadd --check-mixes \
    --recover-overlays --relock --texture --blend-guard --context \
    -o pair.json reference.mp4 candidate.mp4
```

Open the local [SceneOverview.html](SceneOverview.html) in a browser. Three generated examples are built in. Choose a report to view your own shots locally. The viewer makes no network requests. Keep reports private when source fingerprints are sensitive.

A single input opens one decoder. Its report contains the left lane and timing, and exits successfully even for one uninterrupted shot. Two inputs retain the normal matcher exit codes, including 2 for an empty map. The shot report is still useful then. Use new output paths for each command. Scene analysis reads color thumbnails even without the separate `--sadd` matching option. Select `--phash mean64` for comparison with the Rust-backed FFmpeg filter.

## Read the report

- `scenes.left.shots` and `scenes.right.shots` partition each decoded input in order. Shot IDs are zero-based array indices. Each `start` is included and each `end` is excluded. Use the original frame indices when extracting segments. `start_us` requires a complete strictly increasing clock. Otherwise it is null.
- Each shot after the first begins at a candidate cut. `cut_bits` counts changed perceptual hash bits across that boundary and may be null for flat pictures. `cut_sadd` lists sums of absolute differences on 64 cells per Y, Cb and Cr channel. The first shot has no preceding cut.
- `phash` lists five ordered samples near 10%, 30%, 50%, 70% and 90% of the shot. Each is a hexadecimal string or null. Compare fingerprints from the same hash method. The detector also checks color layout from its internal thumbnails.
- `repeat_of` gives the most recent similar shot within 64 preceding shots. `recurring` marks both occurrences. `repeated_blocks` contains triples of earlier shot ID, later shot ID and number of consecutive recurring shots. It reports runs of at least two non-overlapping shots.
- `peer` gives a shot index in the other input only when both have a single compatible choice. If comparing all shots would exceed one million combinations, cross-input linking is skipped entirely. `compared` is false then and for single-input reports.
- `extra_ranges` lists half-open frame intervals between unique links to consecutive shots in the other input. Unmatched leads and tails remain visible in the shot list. A bracketed range alone cannot distinguish an insertion from a deletion, a missed transition or a content substitution.

## Evidence and limits

The [Rust implementation](scenes.rs) compares adjacent pHash and absolute sample changes. It requires a local spike and checks the surrounding pictures for persistence. Large chroma changes and transitions to flat pictures have dedicated checks. The cut rule uses up to one following picture. Gradual fades, dark changes, flashes at an edge, very short shots and similar compositions can defeat it.

To link two shots, require at least eight pictures in each and lengths within 10% of the shorter. At least four of the five samples must differ by at most ten hash bits and an average of six codes per channel. Different sampling rates or shifted boundaries can hide a repeat. Similar static graphics can create false candidates. The hash sequence supports coarse search only.

The [generated comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/SCENES.md) include an alternating-frame control. The two inputs show the same scene and share no source pictures. Copying a shot offset onto every frame would give an incorrect result. The exact matcher runs independently.

The [bridge](bridge.rs) retains the v1 entry point. Version 2 optionally fills both arrays of per-picture annotations. The filter remains a bounded batch experiment. Normalized samples require a closed shot, the first occurrence can acquire a repeat flag later, and a cross-input link can lose uniqueness. A live implementation would have to mark provisional decisions and expire history.
