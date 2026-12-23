# FrameAlign

By Christi Kennedy · [Interactive frame map](https://ensomnia.net/lab/#framealign) · Beta 10 [0.3.0-beta.10](CRATE.md#beta-10) · [Changelog](https://github.com/groovybits/framealign/blob/main/CHANGELOG.md)

Use [GroovyVideoBench experiments](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.10/EXPERIMENTS.md) on Mac or from the command line to repeat a saved run, compare an excerpt and choose H.264 or HEVC at a constant quality setting or target bitrate. The runner calls FrameAlign for the picture map. Matching and scoring behavior are unchanged from Beta 9.

[Conditional recovery for completed files](CRATE.md#conditional-file-recovery)

FrameAlign matches corresponding pictures in two videos. FFmpeg decodes both inputs, then the Rust CLI writes a JSON report of frame pairs and gaps. It leaves the videos unchanged. For an aligned quality report in one command, see the [VMAF mode](#score-matched-pictures-with-vmaf).

I check the pairs before comparing two encodes. In the demo, both videos have 120 frames. One dropped frame and a later black insert throw the middle of the sequence out of sync even though the counts agree.

[Research log](RESEARCH.md) · [Open experiments](https://github.com/groovybits/framealign/pulls)

The main branch is the current research baseline. Check the results and known failure cases before using a map for quality scoring.

## Score matched pictures with VMAF

Pair this CLI with the Beta 10 [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/suite-v0.2.0-beta.10) built with libvmaf. Check the [native VMAF profile](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.10/NATIVE-VMAF.md) before choosing source files. An encoder can produce formats outside the scoring profile.

```sh
cargo build --release --locked --offline
target/release/framealign --vmaf -o quality.json reference.mp4 encode.mp4
```

Use the master first. The CLI invokes the paired `ffmpeg-phalign` executable, which runs the Rust-backed `framealign` filter and sends candidate then reference pictures into `libvmaf`. The ordinary CLI matcher is unchanged. This mode uses the fixed regional profile from GroovyVideoBench. It accepts only its own options. Use `framealign --vmaf --help` for the short form.

* Supply two trusted, self-contained local MP4 files with 1–64 frames each. The first video on each side must be progressive 1920×1080, limited-range 8-bit YUV420P tagged BT.709 for matrix, transfer and primaries, with an average frame rate greater than zero and at most 30 fps. The maximum file size per input is 256 MiB. URLs, symlinks, pipes and automatic conversion are disabled. Prepare a separate viewing copy first if needed. The scores describe only the submitted copies.
* Use Python 3, FFprobe and a matched `ffmpeg-phalign` with libvmaf and its NEG and legacy models. Set `FRAMEALIGN_PATCHED` or `FRAMEALIGN_FFPROBE` to override executable paths. The 3H model is checked by SHA-256. Standard Homebrew libvmaf paths are searched. Elsewhere set `FRAMEALIGN_VMAF_MODEL` to the file `vmaf_v1.0.16_3d0h.json` from the [Netflix model directory](https://github.com/Netflix/vmaf/tree/v3.2.1/model/vmaf_v1.0.16). Nothing is downloaded. The Python helper is embedded in the binary.
* Provide a new output path on a filesystem supporting hard links, or omit `-o` to write JSON to stdout. Input copies and logs remain local. Allow temporary space for both samples and memory for decoded frames. Each probe has 30 seconds and scoring has 180 seconds. The CLI publishes a new file only after all checks pass. Use `-o` for saved reports. A shell redirect can leave partial bytes if interrupted. For pipelines, check the exit status and parse the complete JSON before using it.

Read `alignment.reference_count`, `alignment.candidate_count` and `alignment.pairs` together. Each zero-based triple gives the reference index, candidate index and Hamming distance. Row `frames[i]` scores pair `i`. Unmatched pictures are excluded. A high mean cannot tell you how many pictures were lost. Inspect coverage and the pair map as well. `source_sha256` contains file fingerprints in input order. Those can identify the files to someone who has a copy.

The report keeps libvmaf frame and pooled metrics. `v1` is 1.0.16 3H, `neg` is 0.6.1 NEG and `legacy` is 0.6.1. The `vmaf` alias points to `neg`. Also inspect `psnr_y`, `psnr_cb`, `psnr_cr`, `float_ssim`, `cambi`, `cambi_source` and `cambi_full_reference`.

Run `python3 -IB verify_vmaf.py target/release/framealign` to generate a short example with one known deletion and test report validation and output protection. The test also needs FFmpeg with libx264.

## Export a limited set of pairs

Beta 8 adds two optional report controls to the Beta 7 source.
For example, use the full two-file analysis to export up to 37 pairs.

```sh
framealign --gap-spans --max-pairs 37 reference.mp4 encode.mp4 -o result.json
```

Use `--frames` to limit input pictures per side. Use `--max-pairs` to limit
output **after** analysis. The latter takes 0 through 100,000, with 0 or an
omitted option returning all accepted pairs. Input size and memory limits still apply.
For a positive limit, `pair_output` reports the limit, available, emitted and
omitted counts. With 60 accepted pairs and a limit of 37, the report contains
37 pairs and records 23 omitted. The `matched_count`, `pairs`, `sadd.pairs`
and `matched_steps` entries cover the export. Status, timing, A/V diagnostics
and gaps refer to the whole analyzed interval.

The optional `gap_spans` array summarizes unmatched sections as zero-based
half-open ranges. For example, `{"position":"interior","left":[21,26],"right":[21,21]}`
means left pictures 21 through 25 have no paired pictures at that point on
the right. The position can be `lead`, `interior`, `tail` or `unresolved` if
nothing matched. A span alone cannot tell you why a picture was unmatched.
A gap after the last exported pair remains visible.

Run `cargo test --bin framealign report::tests` and the
[paired FFmpeg check](https://github.com/groovybits/ffmpeg-phalign/blob/research/beta8-output/verify_pair_output.py).

## Read the clocks and field order

Use `framealign --cadence-report A.mp4 B.mp4` for a JSON array called `cadence_report`.
The report reads the full map even when you limit the output. Picture indices
start at zero. A field-order range [a,b) covers pictures a through b−1 and
describes decoder flags. An interval range [a,b) spans b−a steps from the
timestamp at a to the timestamp at b. A compatible rate needs at least three
positive steps and a unique fit among eight common rates. A null rate leaves
the interpretation open. Missing timing stays unknown.

A `pair_step` lists the two accepted endpoints on each side when at least one
deck advances by more than one picture. This alone cannot tell you whether
the encoder inserted a picture or the matcher skipped one. See the timeline
for separate evidence of repeated previews.

## Read the timeline

Add `--timeline-events` to a two-input
`--sadd` run for the optional `timeline_events` array. Both switches are
explicit because enabling color comparison can affect the matcher.
Compare against a run with the same settings and just the report switched off.

```sh
framealign --phash mean64 --sadd --relock --timeline-events --gap-spans --max-pairs 7 reference.mp4 encode.mp4
cargo test --locked --bin framealign timeline::tests
cargo test --locked --lib event_tests::
```

The report covers the entire analyzed input before limiting the export.
It uses zero-based picture indices and half-open ranges. Observations can
overlap. They never add or remove pairs.

* `same_thumbnail` means identical consecutive 8×8 samples on all three planes.
  Fine detail can differ. `quiet_run` uses the existing low-change detector
  over at least six pictures. Neither observation proves a frozen feed.
* `both_unmatched` means both sides lack partners between two accepted
  anchors. A substitution is possible. The report leaves the cause open.
* `same_pts` and `backward_pts` identify repeated or decreasing presentation
  times. `long_step` spans more than twice the upper median of at least three
  positive intervals. A variable frame rate can produce this signal.
  `at` indexes the second picture. The two observed times are in microseconds.
  An incomplete time series produces `clock_unavailable` for the affected side.

In a generated test, pictures 22 through 29 were replaced with a flat patch.
Both input orders reported the interval `[22,30)` on both sides and a quiet
run on the altered side, even when only seven pairs were exported. A separate
timestamp change at picture 20 was still visible with the same limit. These
checks cover report behavior on short inputs. They do not measure accuracy.

## Shared matcher experiment

[Trace uncertain gaps](FFMPEG.md#tracing-uncertain-gaps) · Review time offsets and sampling phases separately from the accepted map. Build this research branch to try it. The published [bridge.10 package](https://crates.io/crates/framealign/0.3.0-alpha.9-bridge.10) retains the previous interface.

[Check the timing of colored graphics](FFMPEG.md#checking-the-timing-of-colored-graphics) · [Screen replays before scoring](FFMPEG.md#screening-replays-before-scoring) · [Mark cuts and recurring shots](SCENES.md) · [Offline scene viewer](SceneOverview.html)

[Build and test the FFmpeg bridge](FFMPEG.md). This branch adds optional distant recovery and cadence evidence to the standalone matcher and the two-output FFmpeg filter.

[Sequence recovery](FFMPEG.md#sequence-recovery) · [Short holds and skips](FFMPEG.md#short-holds-and-skips) · [Small moving regions](FFMPEG.md#small-moving-regions) · [Weak blend check](FFMPEG.md#screening-the-last-accepted-pairs) · [Accuracy experiment](FFMPEG.md#fine-detail-and-mixed-pictures) · [Per-case comparison](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/ACCURACY.md)

## Run the five-second demo

The build needs Rust 1.75 or newer and no external crates. I tested with Rust 1.100.1 and FFmpeg 9.0.1 on Apple silicon. The demo needs Python 3.10+ and FFmpeg on `PATH` with FFV1, libx264 and the `testsrc2` source. Run the commands from the repository root. `motion.py` creates a new `demo` directory with both videos and two JSON reports. It requires no existing media.

```sh
cargo build --locked --offline --release
python3 motion.py target/release/framealign --generate demo
```

Open [FrameAlign.html](FrameAlign.html) locally and choose **Open JSON**. Load `demo/edits.json` to see all 119 matches, or `demo/hash-only.json` for the hash-only result.

In the recorded run I got 119 correct pairs. Reference 28 paired with candidate 27. After the black insert, reference 78 paired with candidate 78 again. The two gaps were reference 27 and candidate 77. The edit list identifies the dropped frame and black insert. A gap alone cannot establish the cause.

For a different pair of files, replace the input names below. The output path must be new. Omitting `-o` sends JSON to standard output.

```sh
target/release/framealign reference.mov candidate.mp4 -o report.json
```

## Review blends and fixed overlays

A blended frame can match the expected time and still contain part of a different picture. These checks are optional. Run them on the demo above or substitute two local files.

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays demo/reference.mkv demo/edited.mp4 -o review.json
python3 review.py target/release/framealign
```

- `--check-mixes` tests how closely the difference between pictures follows nearby movement. It also checks midpoints and alternating cadence. Suspected blends appear in `possible_mixtures` as [left, right, distance, reason]. Both inputs record a `possible_mix` gap. These pictures stay out of the pair list and per-pair color measurements.
- `--recover-overlays` looks for a fixed region of change. It requires a unique match on the rest of the 16 by 16 grid and supporting movement in adjacent pictures. The report lists `overlay.recovered_left`. A change hidden behind a logo can escape detection. Score the full original pictures.
- On raw inputs with known sample range, use `--left-range full` or `--right-range limited` as appropriate. Either flag accepts `full` or `limited`. The input files remain unchanged. Verify the range handling with `python3 levels.py target/release/framealign`.

The review script uses NumPy, FFV1 and libx264. On 24 generated comparisons, the two experimental checks together left 1,419 of 1,575 eligible pairs matched. False accepts fell from 120 on alpha.7 to 48 on alpha.8. All 48 were blends. The corner badge accounted for 153 of 156 misses. Both input orders agreed even when wrong. The tests reuse one scene family across treatments and compression levels. Inspect suspect sections before grading a video.

See [Ensomnia Labs](https://ensomnia.net/lab/) for the interactive examples. [PHAlign](https://github.com/groovybits/ffmpeg-phalign) applies a frame map to quality measurements. [RogueDetect](https://github.com/groovybits/ffmpeg-roguedetect) flags brief interruptions. The [HLS Video Gallery](https://github.com/groovybits/hls-video-gallery) lets you inspect renditions and their quality reports.

## Match slow motion across resolutions

In a slow pan, neighboring frames sometimes look more alike than two encodes of the same picture. I use `--temporal` to examine the motion over 13 pictures when the default tracker leaves an ambiguous gap. It checks the proposed offset in both directions and rejects conflicting evidence, repeated grids and apparent fractional-frame shifts. It can reject an isolated inexact match without sufficient support. This pass is experimental and off by default.

The alpha.4 test used three eight-second scenes at 24 fps. For each scene, six trials compare a 360p MP4 against a 180p rendition. They cover the original sequence, two trims, shifted starts, a drop with an insert and a drop with a freeze. A source picture counts only when it appears once on each side. The test checks both directions and counts the forward result once.

| Scene | Eligible pairs | Default correct | With `--temporal` | Still missed |
| --- | ---: | ---: | ---: | ---: |
| Alpine | 1,090 | 0 | 735 | 355 |
| Current | 1,090 | 1,090 | 1,090 | 0 |
| Orbit | 1,090 | 10 | 1,074 | 16 |
| **Total** | **3,270** | **1,100** | **2,899** | **371** |

In these 18 trials, neither mode accepted a wrong or ambiguous pair. Both modes matched all 576 pairs in three same-size controls and accepted zero pairs in six negative controls. The negatives compared even frames against odd frames and one scene against another.

Alpine accounts for 355 of the 371 misses. The trials reuse the same pictures across edits. The stricter temporal checks lost 14 Alpine matches compared with the previous run.

## Recreate the motion tests

`render.py` uses NumPy and FFmpeg with libx264 to generate the three scenes locally. Give it a new directory. `slow_motion.py` accepts that directory through `--media`. Each scene needs its `fallback.mp4`, `180p.m3u8` and `360p.m3u8` with their local transport-stream segments.

```sh
python3 render.py media
python3 slow_motion.py target/release/framealign --media media
python3 slow_motion.py target/release/framealign --media media --temporal
target/release/framealign --temporal media/alpine/fallback.mp4 media/alpine/180p.m3u8 -o alpine.json
```

Each sweep prints JSON Lines. Check `correct`, `wrong`, `ambiguous` and `missed` in the final summary. An exit of zero from the sweep means the fixtures, reports and direction checks passed. The scores can still include errors or misses.

Fresh encodes can change the result. In one repeat, the final 360p segment of Alpine differed. With `--temporal`, that run matched 2,923 of 3,270 eligible pairs and accepted zero wrong or ambiguous pairs.

## Read a report

The default tracker compares a 63-bit DCT fingerprint and a 16 by 16 luma grid from each 32 by 32 grayscale thumbnail. It requires agreement in both directions and rejects crossings. Tracking searches four frames on either side of its prediction and widens the search to 96 on startup or recovery. `--window` and `--search` set those radii. `--global` and `--hash-only` are separate all-pairs modes. Both exclude `--temporal`.

| Field | Meaning |
| --- | --- |
| `pairs` | Zero-based triples of reference index, candidate index and differing fingerprint bits. |
| `left_gaps` and `right_gaps` | Unmatched indices with a reason of `flat`, `distant`, `ambiguous` or `conflict`. |
| `resolved_left` | Reference indices accepted with evidence beyond a clear reciprocal hash match. |
| `temporal_left` | Subset recovered by the optional temporal pass. Present only with `--temporal`. |
| `left_timing` and `right_timing` | Dimensions, bit depth, field counts, cadence and presentation timestamps in microseconds when available. FFmpeg can rebase timestamps. |

The CLI exits with 0 for at least one pair, 2 for none and 1 on error. Even a complete map describes coverage only. I check the pair offsets and the gaps before using a map for quality measurements.

## Inputs and limits

FFmpeg runs as a separate process. The CLI uses the `scale`, `settb`, `showinfo` and `trim` filters. Set `FRAMEALIGN_FFMPEG` to select a decoder. Use `--help` for raw layouts, video ordinals and transport-stream program selection.

Both captures start concurrently. Alignment begins after capture finishes. A trusted URL or a single `-` for standard input defaults to a ten-second sample unless `--duration` or `--frames` is supplied. `--timeout` sets a wall-clock deadline per decoder. Avoid credentials in command arguments. I tested local playlists, pipes and simulated decoder behavior. Remote transport, continuous monitoring and clock synchronization remain outside these results.

The CLI retains up to 100,000 pictures per side as signatures. The global and temporal searches each enforce a 100-million-comparison budget. Interpolation, heavy reframing, native HDR and field-level matching remain unvalidated. The program performs no automatic deinterlacing or rate conversion.

## Offline checks

Alpha.8 passed 74 Rust tests, 12 edit cases, 22 error cases and 17 stream checks including four over loopback HTTP. The earlier alpha.4 tests also included 20 checks with a simulated decoder. The 25 ordinary format trials recovered all 1,705 eligible pairs. A 101-frame leader exceeded the default search radius and left 80 pairs unresolved. Increasing `--search` to 101 recovered all 80.

The format tests need FFprobe. The stream checks need AAC. The stress sweep includes libx265 when available. On ten H.264 and HEVC trials, both modes matched 1,579 of 1,580 eligible pairs with no wrong or ambiguous accepts.

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
python3 edits.py target/release/framealign
python3 errors.py target/release/framealign
python3 formats.py target/release/framealign
python3 streams.py target/release/framealign
python3 deadline.py target/release/framealign
python3 stress.py target/release/framealign
python3 stress.py target/release/framealign --temporal
```

## Luma and chroma changes

```sh
python3 color.py target/release/framealign
target/release/framealign --temporal --sadd reference.mov candidate.mp4 -o color.json
```

The experimental `--sadd` option keeps the grayscale hash path and adds an 8 by 8 thumbnail per Y, Cb and Cr plane. FFmpeg needs split, extractplanes and vstack. A color tie can be resolved when both searches agree over three consecutive pictures, luma stays close and the hash cutoff passes. Repeated colors cannot establish an exact frame identity by themselves. The test recovers 23 of 23 pairs when only chroma moves and rejects a static hold with a known Y/Cb/Cr shift of +6, +8 and -4.

The viewer shows mean absolute changes and signed shifts. In the JSON, `sadd_left` identifies the new matches. `sadd.pairs` follows pair order. Each row contains three sums of absolute differences, then three signed sums (candidate minus reference). Both groups use Y, Cb, Cr order. Divide by 64 for mean sample change. `left_steps` and `right_steps` compare each frame to the next on its own timeline. Interval means include unmatched pictures and can reflect edits. Range conversion, pixel format and chroma subsampling affect the measurements. These are thumbnail diagnostics.

## Compare pHash methods and quiet intervals

```sh
target/release/framealign --phash mean64 --temporal --sadd reference.mov candidate.mp4 -o review.json
```

The default is `--phash median63`. Both methods use a DCT. With `mean64`, identical 32 by 32 gray samples produce the same fingerprint as the [FFmpeg phash filter](https://github.com/groovybits/ffmpeg-phalign). The two sampling paths can differ on the original video. I observed 10,786 matching fingerprints on identical thumbnails and 218 of 240 on the demo before standardizing the thumbnails. See [the hash checks](HASH-AUDIT.md).

With `--sadd`, `static_chunks` groups six or more low-change frames. The mean absolute difference on each 8 by 8 channel must stay within one code value of both the first and the preceding frame. Frame ranges exclude the end. Time ranges give the first and last observed timestamps in microseconds. The comparison needs monotonic timestamps, a clear visual choice in both directions and consistency with surrounding frame pairs. The search uses the configured frame radius. A low cost indicates similar thumbnails after compensating for a limited channel shift. A repeated slate can still be ambiguous. A chunk comparison never adds exact pairs or quality scores. A 20-frame hold and a 12-frame hold compared as one interval on each side, with zero exact pairs.

For local .m3u8 and .m3u inputs, missing files, explicit gaps and discontinuities now stop a direct comparison. The preflight covers the media playlists in a simple variant master. It checks all listed variants, including unselected ones. It cannot validate network delivery or the contents of each segment. A local open playlist needs a timeout. See [streaming tests and the offline period helper](STREAMS.md).

## Local footage

Nine eight-second excerpts at 24 fps were tested in both directions. The sweep covers 16 edited downscales per clip across H.264, HEVC, VP9 and AV1, a trim, a freeze and disjoint even and odd frames. The counts below use the forward pass with `--temporal --sadd`. A unique source picture in both inputs counts once per trial. Repeated encodes share source frames.

| Build and threshold | Correct | Unresolved eligible pairs | Wrong pairs |
| --- | ---: | ---: | ---: |
| alpha.3 median63 | 10,718 | 18,586 | 5 |
| alpha.4 median63 | 11,259 | 18,045 | 0 |
| alpha.4 mean64 | 11,260 | 18,044 | 0 |

The nine excerpts guided development. On two new excerpts tested after tuning, mean64 recovered 4,372 of 6,512 eligible pairs and accepted no wrong pairs. These results depend on motion, compression and edits. They do not predict other material. Reversing inputs gave the same pair sets. See [the measurements](footage-results.json).

The tracker checks for a persistent fractional offset when the best thumbnail has a weak lead. Sequence recovery also requires movement across the window. This can reject genuine matches in holds. The full sweep counts repeated source frames across trials and excludes repeated identities within a trial. The source videos stay local.

Run with a local file at least eight seconds long. The sweep requires Python 3.10+, FFmpeg with libx264, libx265, libvpx-vp9, libsvtav1 and FFV1. The packaging test expects a short H.264 file with multiple keyframes.

```sh
python3 footage.py target/release/framealign input.mov --temporal --sadd --phash mean64
python3 packaged.py target/release/framealign clip.mp4
```

The packaging checks compare frame maps before and after remuxing as TS HLS, fragmented MP4 HLS, both variants of a master playlist, and piped TS and fMP4. Three real clips retained identical maps. To test local HTTP playlists, paired URLs and a stalled request, run `python3 streams.py target/release/framealign --http`. The server listens only on the loopback interface.

## Development

I used AI to write and test the Rust matcher, the report viewer and the sample comparisons.

## License

Copyright (c) 2026 Christi Kennedy. The FrameAlign Rust library and CLI are available under [LGPL-2.1-or-later](LICENSE).
