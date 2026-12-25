# FrameAlign

**[Perception Studio](https://github.com/groovybits/videobench/tree/main) · Light, sound, context.**

[Ensomnia Labs](https://ensomnia.net/lab/) · The lab that never sleeps.

FrameAlign is the Rust picture matcher in Perception Studio. Compare a broadcast master with a streaming encode to find corresponding pictures and gaps. A gap means the matcher left pictures unpaired. Check the surrounding frames before concluding that the encoder dropped one.

By Christi Kennedy · [Interactive frame map](https://ensomnia.net/lab/#framealign) · Research history and release guide

[Full changelog](CHANGELOG.md) · [Reproduce the tests](CHANGELOG.md#reproduce-the-results) · [All commits](https://github.com/groovybits/framealign/commits/main/)

**0.6.0 · Native frame matching** · With both tools on 0.6.0, use `framealign=cli_defaults=1` in FFmpeg for standalone tracking. Feed both paths the same 8-bit working pictures. For changing lower graphics try regional recovery separately. Leave ambiguous pictures unscored.

**0.4.0 · Previous native benchmark** · Across [386 fixed comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/1cf06802838c06a83dd5d06029620431906cd1d7/benchmark/experiments/studio04/RESULTS.md), the CLI and the Rust-backed FFmpeg filter recovered 22,840 of 33,719 eligible pairs (67.74%), up from 20,412 (60.54%). They kept every previously correct pair with no wrong or duplicate pairs observed in either input order. On the 210 evaluation cases alone, coverage rose from 58.16% to 63.77%. These results cover optional regional recovery on short files. Browser previews, live inputs and the C `phalign` filter have separate behavior.

**[Perception Studio releases](https://github.com/groovybits/videobench/releases)** · [Native build and commands](https://github.com/groovybits/videobench/blob/main/RELEASE.md#recover-pairs-in-completed-files) · [Reproduce the frame matching checks](https://github.com/groovybits/ffmpeg-phalign/tree/1cf06802838c06a83dd5d06029620431906cd1d7/benchmark/experiments/studio04)

[Earlier baseline](https://github.com/groovybits/ffmpeg-phalign/blob/19363470a2092dee390c783d71be6defa2ca12b8/benchmark/experiments/beta6/RESULTS.md) · [Broadcast format checks](https://github.com/groovybits/videobench/blob/main/tests/broadcast/BROADCAST.md) · [Audio on and off](https://github.com/groovybits/ffmpeg-phalign/blob/19363470a2092dee390c783d71be6defa2ca12b8/benchmark/experiments/audio-assist/RECOVERY.md) · [Release roadmap](https://ensomnia.net/lab/roadmap/)

Pair `framealign 0.6.0` with `ffmpeg-phalign 0.6.0` and build the filter against that same core. For another suite version, follow its [manifest](https://github.com/groovybits/videobench/blob/main/suite.json) to reproduce the exact native tools. The matching defaults are unchanged.

**Find shared footage locally.** Imagine two airings of the same show with different-length ad breaks. The AWS Media Blog demonstrates a cloud approach in [Automatically compare two videos to find common content](https://aws.amazon.com/blogs/media/automatically-compare-two-videos-to-find-common-content/). With FrameAlign, run `framealign program.mp4 airing.mp4 -o report.json` on your own computer with FFmpeg and FFprobe installed. The frame map shows which pictures matched across the break. [Try the two-second insert example](https://github.com/groovybits/videobench/blob/main/EXPERIMENTS.md#find-a-break-in-a-program).

For a visual check, open [VideoBench](https://ensomnia.net/lab/videobench/) and drop one recording on each deck. The browser compares local files on your device. If automatic analysis is off, select **Analyze**. Use **Next gap**, step through adjacent pairs and drag the wipe across the picture.

For a separate measurement on supported recordings, choose **VMAF → Run VMAF**. Check how many pictures contributed to the score, then select **Worst pair**. The browser preview and VMAF use different capture paths. Their pair counts can differ.

[Run an encoding experiment](https://github.com/groovybits/videobench/blob/main/EXPERIMENTS.md) on Mac or from the command line. Choose a clip or a full master, compare H.264 or HEVC settings and repeat a saved run. Each encode can have its own size, frame rate and AAC bitrate.

**Build from source** · Run `cargo build --release --locked`. The [decoder](decode.rs) scales signatures to 32×32. With `--sadd` the CLI can compare different sizes, ranges and 10-bit and 8-bit inputs. Regional recovery needs equal-size, limited-range 8-bit 4:2:0. Cadence reports describe field order. They leave deinterlacing and VMAF preparation to a separate step. [Working pictures and format tests](https://github.com/groovybits/videobench/blob/main/PICTURE-QUALITY.md).

[Pair reports](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/README.md#export-a-limited-set-of-pairs) cover output limits, unmatched spans, clocks and field changes. [FFmpeg output tests](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/verify_drain.py) show how to trim one output without truncating the other.

Use `--sadd --file-recovery --regional-recovery` with the released CLI for native picture matching. To enable audio support, replace `--regional-recovery` with `--regional-audio`. Leave file recovery off on live inputs. The regional path works in 8-bit 4:2:0. Keep original pictures for high-depth quality comparisons.

**Standalone tracking** · To compare the ordinary `framealign A B` results with the Rust-backed FFmpeg filter on the same decoded pictures, use [the standalone profile](https://github.com/groovybits/ffmpeg-phalign/blob/main/README.md#standalone-tracking-profile). Both source trees must include this option. The separate regional profile can check short recordings with independently moving graphics when the program above them remains identifiable.

**AudioAlign and AVAlign source** · [Rust audio matcher](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/audio.rs) · [Fingerprints](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/fingerprints.rs) · [CLI](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/audio_cli.rs) · [FFmpeg AudioAlign](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/af_audioalign.c) · [FFmpeg AVAlign](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/vf_framealign.c#L770-L781) · [Build and run](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/AUDIO.md) · [Tests](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/test_audioalign.py)

For the current source, use the [suite manifest](https://github.com/groovybits/videobench/blob/suite-v0.6.0/suite.json). [Development roadmap](https://github.com/groovybits/videobench/blob/main/ROADMAP.md)

FrameAlign matches corresponding pictures in two videos. FFmpeg decodes both inputs, then the Rust CLI writes a JSON report of frame pairs and gaps. It leaves the videos unchanged. The default command reports alignment. The released CLI also offers an optional quality report.

I check the pairs before comparing two encodes. In the demo, both videos have 120 frames. One dropped frame and a later black insert throw the middle of the sequence out of sync even though the counts agree.

[Research log](RESEARCH.md) · [Open experiments](https://github.com/groovybits/framealign/pulls)

[FrameAlign 0.6.0](https://github.com/groovybits/framealign/blob/main/CRATE.md) packages the CLI and bounded Rust library. [Check both packages against a known edit](https://github.com/groovybits/ffmpeg-phalign/tree/main/crate-test).

To build from source, use the [Rust sources](https://github.com/groovybits/framealign/tree/main) and [paired FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/BRIDGE.md). The [four-codec comparison](https://github.com/groovybits/ffmpeg-phalign/blob/a9029d655d65533cffab89d6cea2bc9bf91afb12/SEQUENCE.md) shows where the two programs recovered the same frames and what still went wrong. Both inputs must end before the experimental filter emits pairs.

[Color timing study and test commands](https://github.com/groovybits/ffmpeg-phalign/blob/88b55af576725161e899a1862fdd13e76a4a2f57/CHROMA-GUARD.md) · The optional guard withheld 831 wrong pairs while keeping all 3,707 correct pairs on 198 generated stress comparisons.

[Replay test and results](https://github.com/groovybits/ffmpeg-phalign/blob/73609130235376b47df770274174287d3da5871e/REPLAYS.md) · The optional replay check withholds ambiguous occurrences before quality scoring.

## Review close pictures without losing the gaps (in development)

Keep alignment on for normal comparisons. Run `framealign --gap-spans master.mov copy.mp4` to see the full gaps and, when both tracking clocks are usable, `likely_pairs_unscored`. Each row contains the zero-based A index, B index and Hamming distance. An empty array means no eligible suggestions. An absent field means this review was unavailable.

Look for a run between accepted pairs with the same offset. Each candidate must be an ambiguous picture on both sides, close in appearance and uniquely preferred in both local searches. An exact grid repeat, inconsistent timing or conflicting evidence blocks the run. You can ignore this list while keeping the underlying gap reasons, clocks and candidate IDs. Suggestions never change the confirmed map, scores or exit status.

## Compare synchronized inputs by position (in development)

Use this only when you know the two decodes start on the same picture and have the same cadence. For example, use a controlled re-encode with no inserts or drops.

```sh
framealign --alignment off --gap-spans master.mov copy.mp4
framealign --vmaf --alignment off -o positions.json master.mp4 copy.mp4
```

With alignment off, the first decoded picture pairs with the first, the second with the second, and so on. A dropped picture shifts every subsequent comparison. Even equal lengths can hide a deletion and an insertion. The default `--alignment on` searches by content.

Positional reports store zero-based `positions`, the full `position_count`, and the unused tails on each side. The CLI reports `matched_count: 0`, no recognized pairs and no Hamming distances. The output limit affects the number of positions shown. Neither the matched count nor the limit changes the input lengths. Exit status 0 means positions were produced. Matching options such as `--max-distance` are rejected in this mode.

VMAF still needs the supported short MP4 inputs below and a patched FFmpeg build with the `framealign=alignment=off` option. Its scores describe the assumed positions. Check `alignment.measured` and keep positional scores out of recognition accuracy totals.

## Matched quality in Perception Studio 0.6.0

For standalone `framealign --vmaf`, use two tagged, progressive 1080p BT.709 SDR MP4s with 1–64 frames each. Run `framealign --vmaf -o quality.json reference.mp4 encode.mp4`. This mode needs the paired FFmpeg build with libvmaf, the 3H model, Python 3 and FFprobe. Check the [input limits and model setup](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/README.md#score-matched-pictures-with-vmaf) before running it.

In [VideoBench](https://ensomnia.net/lab/videobench/), choose **VMAF → Open a saved report → Choose report…** and select `quality.json`. Check the matched counts and gaps before comparing scores. [Read the report](https://github.com/groovybits/videobench/blob/main/NATIVE-VMAF.md).

## Cargo and the VMAF demo

The [audio-enabled release](https://github.com/groovybits/ffmpeg-phalign/blob/0981b6b36eb3594bfc217462cfe1cc549d4d50e1/AUDIO.md) pairs the standalone CLI with the custom FFmpeg build. Picture alignment still works without audio. Use `framealign --audio-align` for sound, `--audio-fingerprints` for acoustic landmarks or `--av-align` to measure how the sync changed between two copies. Audio inputs are limited to 12 seconds per side. The [tests](https://github.com/groovybits/ffmpeg-phalign/blob/0981b6b36eb3594bfc217462cfe1cc549d4d50e1/test_audioalign.py) check both input orders and the aligned samples.

Install the standalone CLI from [framealign 0.6.0](https://crates.io/crates/framealign/0.6.0). File decoding requires FFmpeg and ffprobe on PATH. For a Rust project, add the dependencies below to Cargo.toml.

```sh
cargo install framealign --version '=0.6.0' --locked --root ./demo-tools
```

```toml
[dependencies]
framealign = "=0.6.0"
ffmpeg-phalign = "=0.6.0"
```

[ffmpeg-phalign 0.6.0](https://crates.io/crates/ffmpeg-phalign/0.6.0) builds graphs for a patched FFmpeg with libvmaf. Cargo leaves your system FFmpeg unchanged. [Watch the demo and download both videos](https://github.com/groovybits/ffmpeg-phalign/releases/tag/v0.1.0-alpha.3) or [run the comparison](https://github.com/groovybits/ffmpeg-phalign/blob/d27498a12d40538e8653872e1af95dcb637e0ba8/VMAF-DEMO.md). The same 136 surviving delivery frames scored 44.80 by timestamp and 98.12 after matching. Eight source pictures were still missing.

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

See [Ensomnia Labs](https://ensomnia.net/lab/) for the interactive examples. [PHAlign](https://github.com/groovybits/ffmpeg-phalign) applies a frame map to quality measurements. [TapeDeck](https://ensomnia.net/hls-video-gallery/) lets you inspect renditions and their quality reports.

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

In development, two consecutive strong observations at the same offset let tracking look ahead up to two frames before widening its search. If the timing holds, the uncertain pictures stay unpaired in this pass. If the prediction fails a third time or the input ends before confirmation, recovery starts at the first miss. Exact challengers, possible short edits and distant sequence hints still receive the usual checks.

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

The CLI retains up to 100,000 pictures per side as signatures. The global and temporal searches each enforce a 100-million-comparison budget. Interpolation, heavy reframing, native HDR and field-level matching remain unvalidated. This CLI does not automatically deinterlace or change frame rates. Thumbnail scaling and range handling happen during matching. See the [picture preparation guide](https://github.com/groovybits/videobench/blob/suite-v0.3.0/PICTURE-QUALITY.md) for quality scoring.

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

## Optional OpenCV pHash experiment

Install system OpenCV 4 with the contrib `img_hash` module, a C++17 compiler and `pkg-config`. Check that `pkg-config --modversion opencv4` succeeds.

```sh
cargo build --release --locked --features opencv-phash --bin framealign
target/release/framealign --opencv-phash --phash mean64 reference.mov candidate.mp4
```

For a control, repeat the command without `--opencv-phash`. Both passes use the same 32×32 luma tiles. The selected Rust threshold method still determines low-contrast eligibility. OpenCV supplies the 64-bit fingerprints for tracking, texture recovery, scene checks and reported distances. In JSON, `phash` records `opencv64` and `phash_gate` records the Rust method. Search bounds and distance thresholds stay unchanged.

To isolate the resize step, replace `--opencv-phash` with `--opencv-native-luma`. OpenCV then resizes the source-sized 8-bit Y plane. Each decoder still supplies the ordinary tiles for eligibility, image checks and any reconstructed common-aperture pass. The report labels this mode `opencv64-native-luma`. It assumes limited range (16–235) on each side. Declare full range with `--left-range full` or `--right-range full` as needed. Use fixed-size YUV, width 32–8192 pixels, height up to 8192 and at most 35,389,440 pixels per picture. Regional modes retain their existing limited-range YUV420p requirement.

Both options are off by default. Standard builds and WebAssembly require no OpenCV. The switch affects the native CLI only.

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

Copyright (c) 2026 Christi Kennedy. The Rust library and CLI in this package use [LGPL-2.1-or-later](LICENSE).
