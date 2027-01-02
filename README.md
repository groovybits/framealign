# FrameAlign

[Perception Studio](https://ensomnia.net/lab/) · [Downloads](https://ensomnia.net/lab/downloads/) · [Devices](https://ensomnia.net/lab/support/#devices) · [Use cases](https://ensomnia.net/lab/features/#use-cases) · [Historical 1.1.0 manuals](https://ensomnia.net/lab/manuals/) · [Support](https://ensomnia.net/lab/support/)

FrameAlign finds the same pictures in two videos even when an edit shifts their timestamps. Use the Rust library in your own software, or run the command-line tool to write a JSON map of matching frames and gaps. Both recordings stay unchanged.

**FrameAlign 1.2.0** pairs with [FFmpeg PHAlign 1.2.0](https://github.com/groovybits/ffmpeg-phalign/tree/suite-v1.2.0) for [standalone VMAF scoring](#score-matched-pictures-with-vmaf) up to 345 frames per input.

**See where a picture goes missing.** [Open VideoBench](https://ensomnia.net/lab/videobench/) and choose **Test Tapes → Quick test card → Run reel**. You’ll see 23 matched pairs and one gap. On pair 10, **Scopes** shows A at 1.250 seconds and B at 1.125. Turn on **Gaps** and step back once to see the picture missing from B. The preview samples pictures. The CLI checks decoded frames.

[Install the CLI](#install-the-cli) · [Build the C library](c-api/README.md) · [Run the five-second demo](#run-the-five-second-demo) · [Read a report](#read-a-report) · [Credits & contributions](https://ensomnia.net/lab/credits/)

![VideoBench shows the test card split between the reference and copy. On pair 10, A reads 1.250 seconds and B reads 1.125 seconds.](docs/videobench-quick-card.png)

*VideoBench 1.8.3 shows the reference on the left and the copy on the right. The copy reaches this picture 125 ms earlier.*

<details>
<summary>Run VideoBench on Windows, Android, Mac, iPhone or iPad</summary>

- **Windows** · Open the [web player](https://ensomnia.net/lab/videobench/) in Chrome or Edge. Install it from the browser menu if offered, or bookmark it.
- **Android** · Open the [web player](https://ensomnia.net/lab/videobench/) in Chrome. Choose **Add to Home screen** from the menu if available, or bookmark the page.
- **Mac** · For the full Mac app on Intel or Apple silicon with macOS 14 or later, open the [signed and notarized VideoBench 2.1.0 disk image](https://ensomnia.net/lab/downloads/#mac-download) and drag **VideoBench** to **Applications**.
- **iPhone and iPad** · Use the [web player](https://ensomnia.net/lab/videobench/). The native app requires iOS or iPadOS 18 or later.

[TestFlight 2.1.0 (74)](https://ensomnia.net/lab/downloads/#apple-store) is available to internal testers on iPhone, iPad and Mac Catalyst.

</details>

```sh
framealign --gap-spans --cadence-report program.mp4 airing.mp4 -o report.json
```

**Where does the show resume after a break?** In this 24 fps example, the picture at 4 seconds in the program returns at 6 seconds in the airing.

![Program frames 0–95 match the same frames in the airing. After a 48-frame insert, program frames 96–239 match airing frames 144–287.](frame-map.svg)

[Generate the two recordings](https://github.com/groovybits/videobench/blob/suite-v2.1.0/EXPERIMENTS.md#find-a-break-in-a-program) or substitute your own files. In this run, FrameAlign found all **240 program frames** and left **48 airing frames** unpaired. The first two columns of `pairs` jump from `[95, 95]` to `[96, 144]`. A gap alone cannot tell you whether a picture was dropped.

Keep content matching on to [review uncertain pictures](#review-close-pictures-without-losing-the-gaps) without scoring them. Use [comparison by position](#compare-synchronized-inputs-by-position) only after independently verifying the frame order.

For completed recordings, add `--file-recovery --guard-replays` to screen for repeated passages after long edits. Runs shorter than six pictures can still pass. Review gaps and original positions before scoring.

## Install the CLI

On macOS, the [Ensomnia Homebrew tap](https://github.com/groovybits/homebrew-ensomnia) builds the CLI and installs its FFmpeg dependency.

```sh
brew tap groovybits/ensomnia
brew install groovybits/ensomnia/framealign
```

Alternatively, use Rust 1.75 or newer with Cargo to install [FrameAlign 1.2.0](https://github.com/groovybits/framealign/tree/suite-v1.2.0). Install FFmpeg and FFprobe separately and put both on `PATH`.

```sh
cargo install --git https://github.com/groovybits/framealign.git --tag suite-v1.2.0 --locked framealign
```

Check `framealign --version`, `ffmpeg -version` and `ffprobe -version` in the same terminal. The CLI uses ordinary FFmpeg for matching. Add the [paired FFmpeg build](https://github.com/groovybits/ffmpeg-phalign#build) for native VMAF scoring.

Put the reference first and the copy second. Choose a new filename for `-o` or omit it to print JSON. Download [FrameAlign.html](FrameAlign.html), open it locally and choose **Open JSON** to inspect the map. For a visual comparison in [VideoBench](https://ensomnia.net/lab/videobench/), load the same files into **A** and **B** in that order.

## Run the five-second demo

From the repository root, run [motion.py](motion.py) with Python 3.10+ and FFmpeg with FFV1, libx264 and `testsrc2`. The script creates two videos and two reports in a new `demo` directory. If the CLI is already installed, run `python3 motion.py "$(command -v framealign)" --generate demo`. To test a source build instead, run

```sh
cargo build --locked --offline --release
python3 motion.py target/release/framealign --generate demo
```

Look for `PASS` and 119 shared pictures. Load `demo/edits.json` in the viewer. Reference 28 pairs with candidate 27. After the black insert, reference 78 pairs with candidate 78 again. The two gaps are reference 27 and candidate 77. Compare `demo/hash-only.json` to see what thumbnail matching added.

To use this build with your own videos, substitute your file names.

```sh
target/release/framealign reference.mov candidate.mp4 -o report.json
```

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

Use `--gap-spans` to group unmatched pictures and `--cadence-report` to see field order and timing changes. `--max-pairs N` limits the exported pairs after matching. See the [pair report examples](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/README.md#export-a-limited-set-of-pairs).

### Read matched pictures in bounded memory

`matched_pairs.py` is an experimental Python reader for a `framealign/1` file-matcher JSON report. It stores the map and observed timestamps in a temporary SQLite database and decodes each input sequentially with FFmpeg. The caller supplies the output dimensions; pictures are returned as scaled RGB24 bytes. Keep the reader open while consuming the iterator:

```python
from matched_pairs import MatchedPairs, decoded_pairs

with MatchedPairs("report.json") as mapping:
    for (left, right, distance, left_us, right_us), reference, candidate in decoded_pairs(
        mapping, "reference.mkv", "candidate.mkv", 320, 180
    ):
        pass  # Process this matched pair before advancing.
```

`mapping.gaps("left")` and `mapping.gaps("right")` yield reported indices and reasons. `mapping.meta` includes status and `available`, `emitted`, and `omitted` pair counts. An output-limited report only decodes its emitted matches; it does not fill in omitted pairs. Timestamps are `None` when unavailable. Supply the same inputs and video streams used to produce the map; the reader cannot verify their identity. This reader does not compute a quality score.

### Experimental second-pass scoring

`python3 bound_map.py report.json reference.mkv candidate.mkv --framealign target/debug/framealign` creates a map and its `report.json.identity.json` binding. `python3 full_length_vmaf.py report.json reference.mkv candidate.mkv scores.json` verifies the binding and decodes the mapped streams sequentially, stages emitted pairs as RGB on temporary disk, and scores them in one libvmaf session using the existing VMAF models and features. The JSON frame order follows the report’s pair order; `frameNum` is the score sequence index, not either source frame index. Keep the report to associate scores with source indices. An output-limited map produces only its emitted scores. The binding hashes the report and both local files in bounded memory before and after mapping and decoding. Keep files stable throughout both operations; this detects ordinary changes, not concurrent adversarial modifications. Old unbound reports cannot be scored.

This prototype scales to 1920×1080 and converts RGB to YUV420P, so its results are not directly comparable to the existing native-format scoring route. Temporary disk use is about 12.4 MB per pair, plus the VMAF log; the final JSON is loaded into memory. It requires FFmpeg with libvmaf and the same model setup as `--vmaf`.

The score report's `coverage` records the input frame counts, distinct scored frames on each side, unscored frames, matcher status, and the final emitted pair's zero-based indices. Unscored includes omitted pairs in an output-limited map; it does not assert that every unscored frame is an unmatched gap.

Run `FRAMEALIGN_LONG_TEST=1 python3 -B -m unittest -v test_full_length_integration` for the generated 352-frame 1080p30 drop test. It requires a source-built FrameAlign CLI (`cargo build --locked --offline`, or set `FRAMEALIGN_BIN`), FFmpeg with FFV1 and libvmaf, the VMAF model, and several gigabytes of temporary disk space.

## Choose a comparison

| Goal | What to run |
| --- | --- |
| Compare a master and an encode | Start with `framealign master.mov copy.mp4`. Try `--sadd` to inspect color changes across sizes, ranges or bit depths. |
| Check a program under changing graphics | Try `--sadd --file-recovery --regional-recovery` on two short, completed files of equal dimensions in limited-range 8-bit 4:2:0. For sound support, replace `--regional-recovery` with `--regional-audio`. |
| Track the same pictures in FFmpeg | Build both 1.2.0 tools together and use [`framealign=cli_defaults=1`](https://github.com/groovybits/ffmpeg-phalign/blob/suite-v1.2.0/README.md#standalone-tracking-profile) with identical decoded working pictures. |
| Measure audio or A/V timing | Use `--audio-align` for sound, `--audio-fingerprints` for acoustic landmarks or `--av-align` to check how sync changed. Use clips of up to 12 seconds per side. |

Leave file recovery off for live inputs. The [decoder](decode.rs) builds 32×32 thumbnails. Prepare deinterlacing separately and keep full-depth originals for quality comparisons. See [working pictures and format checks](https://github.com/groovybits/videobench/blob/suite-v2.1.0/PICTURE-QUALITY.md).

## Score matched pictures with VMAF

Run `framealign --vmaf -o quality.json reference.mp4 encode.mp4` on two trusted local MP4 files. Each must contain 1–345 progressive 1920×1080 frames at up to 30 fps, with limited-range 8-bit 4:2:0 and BT.709 SDR tags. Each file can be up to 256 MiB. The paired FFmpeg filter reserves a combined budget of 2048 MiB for packed pictures. Allow additional memory for decoding, matching and scoring.

Use Python 3, FFprobe and the paired FFmpeg build with libvmaf. Set `FRAMEALIGN_PATCHED` to the patched executable if it is outside your PATH. Set `FRAMEALIGN_VMAF_MODEL` to the 3H model file `vmaf_v1.0.16_3d0h.json` if needed.

Check `scoring_route` in the report. With matching on, `full-frame+regional` enables regional recovery when both inputs have 64 frames or fewer. If either is longer, `full-frame` uses whole-picture matching without regional recovery. Both routes score only verified pairs. The [positional option](#compare-synchronized-inputs-by-position) reports `index` and assumes correspondence.

In VideoBench, choose **VMAF → Open a saved report → Choose report…** and select `quality.json`. Check the matched counts and gaps before comparing scores. [Read the report](https://github.com/groovybits/videobench/blob/suite-v2.1.0/NATIVE-VMAF.md).

<details>
<summary>Compare the recordings visually in VideoBench</summary>

For a visual check, open VideoBench and drop one recording on each deck. The browser compares local files on your device. If automatic analysis is off, select **Analyze**. Use **Next gap**, step through adjacent pairs and drag the wipe across the picture.

For a separate measurement on supported recordings, choose **VMAF → Run VMAF**. Check how many pictures contributed to the score, then select **Worst pair**. The browser preview and VMAF use different capture paths. Their pair counts can differ.

[Run an encoding experiment](https://github.com/groovybits/videobench/blob/suite-v2.1.0/EXPERIMENTS.md) on Mac or from the command line. Choose a clip or a full master, compare H.264 or HEVC settings and repeat a saved run. Each encode can have its own size, frame rate and AAC bitrate.

The AWS Media Blog describes a cloud approach in [Automatically compare two videos to find common content](https://aws.amazon.com/blogs/media/automatically-compare-two-videos-to-find-common-content/).

</details>

## Inputs and limits

FFmpeg runs as a separate process. The CLI uses the `scale`, `settb`, `showinfo` and `trim` filters. Set `FRAMEALIGN_FFMPEG` to select a decoder. Use `--help` for raw layouts, video ordinals and transport-stream program selection.

Both captures start concurrently. Alignment begins after capture finishes. A trusted URL or a single `-` for standard input defaults to a ten-second sample unless `--duration` or `--frames` is supplied. `--timeout` sets a wall-clock deadline per decoder. Avoid credentials in command arguments. I tested local playlists, pipes and simulated decoder behavior. Remote transport, continuous monitoring and clock synchronization remain outside these results.

The CLI retains up to 100,000 pictures per side as signatures. The global and temporal searches each enforce a 100-million-comparison budget. Interpolation, heavy reframing, native HDR and field-level matching remain unvalidated. This CLI does not automatically deinterlace or change frame rates. Thumbnail scaling and range handling happen during matching. See the [picture preparation guide](https://github.com/groovybits/videobench/blob/suite-v2.1.0/PICTURE-QUALITY.md) for quality scoring.

## Development

[FrameAlign package and API](CRATE.md) · [Check both packages against a known edit](https://github.com/groovybits/ffmpeg-phalign/tree/suite-v1.2.0/crate-test)

I used AI to write and test the Rust matcher, the report viewer and the sample comparisons.

[Changelog](CHANGELOG.md) · [Reproduce the tests](CHANGELOG.md#reproduce-the-results) · [All commits](https://github.com/groovybits/framealign/commits/main/) · [Development roadmap](https://github.com/groovybits/videobench/blob/main/ROADMAP.md)

Two consecutive strong observations at the same offset let tracking look ahead up to two frames before widening its search. If the timing holds, the uncertain pictures stay unpaired in this pass. If the prediction fails a third time or the input ends before confirmation, recovery starts at the first miss. Exact challengers, possible short edits and distant sequence hints still receive the usual checks.

<details>
<summary>Review uncertain matches or compare by position</summary>

## Review close pictures without losing the gaps

Keep alignment on for normal comparisons. Run `framealign --gap-spans master.mov copy.mp4` to see the full gaps and, when both tracking clocks are usable, `likely_pairs_unscored`. Each row contains the zero-based A index, B index and Hamming distance. An empty array means no eligible suggestions. An absent field means this review was unavailable.

Look for a run between accepted pairs with the same offset. Each candidate must be an ambiguous picture on both sides, close in appearance and uniquely preferred in both local searches. An exact grid repeat, inconsistent timing or conflicting evidence blocks the run. You can ignore this list while keeping the underlying gap reasons, clocks and candidate IDs. Suggestions never change the confirmed map, scores or exit status.

## Compare synchronized inputs by position

Use this only after independently verifying that every picture in the comparison has the same position in both decodes. A controlled re-encode with no inserts or drops is one example. Equal counts or matching timestamps alone cannot establish correspondence.

```sh
framealign --alignment off --gap-spans master.mov copy.mp4
framealign --vmaf --alignment off -o positions.json master.mp4 copy.mp4
```

With alignment off, the first decoded picture pairs with the first, the second with the second, and so on. A dropped picture shifts every subsequent comparison. Even equal lengths can hide a deletion and an insertion. The default `--alignment on` searches by content.

Positional reports store zero-based `positions`, the full `position_count`, and the unused tails on each side. The CLI reports `matched_count: 0`, no recognized pairs and no Hamming distances. The output limit affects the number of positions shown. Neither the matched count nor the limit changes the input lengths. Exit status 0 means positions were produced. Matching options such as `--max-distance` are rejected in this mode.

VMAF still needs the supported short MP4 inputs described above and a patched FFmpeg build with the `framealign=alignment=off` option. Its scores describe the assumed positions. Check `alignment.measured` and keep positional scores out of recognition accuracy totals.

</details>

<details>
<summary>Optional native build with OpenCV</summary>

## Optional OpenCV pHash experiment

Install system OpenCV 4 with the contrib `img_hash` module, a C++17 compiler and `pkg-config`. Check that `pkg-config --modversion opencv4` succeeds.

```sh
cargo build --release --locked --features opencv-phash --bin framealign
target/release/framealign --opencv-phash --phash mean64 reference.mov candidate.mp4
```

For a control, repeat the command without `--opencv-phash`. Both passes use the same 32×32 luma tiles. The selected Rust threshold method still determines low-contrast eligibility. OpenCV supplies the 64-bit fingerprints for tracking, texture recovery, scene checks and reported distances. In JSON, `phash` records `opencv64` and `phash_gate` records the Rust method. Search bounds and distance thresholds stay unchanged.

To isolate the resize step, replace `--opencv-phash` with `--opencv-native-luma`. OpenCV then resizes the source-sized 8-bit Y plane. Each decoder still supplies the ordinary tiles for eligibility, image checks and any reconstructed common-aperture pass. The report labels this mode `opencv64-native-luma`. It assumes limited range (16–235) on each side. Declare full range with `--left-range full` or `--right-range full` as needed. Use fixed-size YUV, width 32–8192 pixels, height up to 8192 and at most 35,389,440 pixels per picture. Regional modes retain their existing limited-range YUV420p requirement.

Both options are off by default. Standard builds and WebAssembly require no OpenCV. The switch affects the native CLI only.

</details>

<details>
<summary>Cargo dependencies, audio integration and quality scoring</summary>

## Cargo and the VMAF demo

The [audio-enabled release](https://github.com/groovybits/ffmpeg-phalign/blob/0981b6b36eb3594bfc217462cfe1cc549d4d50e1/AUDIO.md) pairs the standalone CLI with the custom FFmpeg build. Picture alignment still works without audio. Use `framealign --audio-align` for sound, `--audio-fingerprints` for acoustic landmarks or `--av-align` to measure how the sync changed between two copies. Audio inputs are limited to 12 seconds per side. The [tests](https://github.com/groovybits/ffmpeg-phalign/blob/0981b6b36eb3594bfc217462cfe1cc549d4d50e1/test_audioalign.py) check both input orders and the aligned samples.

For an isolated installation, use [framealign 1.2.0](https://github.com/groovybits/framealign/tree/suite-v1.2.0). File decoding requires FFmpeg and ffprobe on PATH. For a Rust project, add the dependencies below to Cargo.toml.

```sh
cargo install --git https://github.com/groovybits/framealign.git --tag suite-v1.2.0 --locked --root ./demo-tools framealign
```

```toml
[dependencies]
framealign = { git = "https://github.com/groovybits/framealign.git", tag = "suite-v1.2.0" }
ffmpeg-phalign = { git = "https://github.com/groovybits/ffmpeg-phalign.git", tag = "suite-v1.2.0" }
```

[ffmpeg-phalign 1.2.0](https://github.com/groovybits/ffmpeg-phalign/tree/suite-v1.2.0) builds graphs for a patched FFmpeg with libvmaf. Cargo leaves your system FFmpeg unchanged. [Watch the demo and download both videos](https://github.com/groovybits/ffmpeg-phalign/releases/tag/v0.1.0-alpha.3) or [run the comparison](https://github.com/groovybits/ffmpeg-phalign/blob/d27498a12d40538e8653872e1af95dcb637e0ba8/VMAF-DEMO.md). The same 136 surviving delivery frames scored 44.80 by timestamp and 98.12 after matching. Eight source pictures were still missing.

**AudioAlign and AVAlign source**

- Rust · [Rust audio matcher](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/audio.rs) · [Fingerprints](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/fingerprints.rs) · [CLI](https://github.com/groovybits/framealign/blob/dafd1d954afe02e0ea36bc1f96efbc04d309e056/audio_cli.rs)
- Filters · [FFmpeg AudioAlign](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/af_audioalign.c) · [FFmpeg AVAlign](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/vf_framealign.c#L770-L781)
- Verification · [Build and run](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/AUDIO.md) · [Tests](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/test_audioalign.py)

[FFmpeg output tests](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/verify_drain.py) show how to trim one output without truncating the other.

</details>

<details>
<summary>Diagnostic options and historical test results</summary>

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

See [Ensomnia Labs](https://ensomnia.net/lab/) for the interactive examples. [PHAlign](https://github.com/groovybits/ffmpeg-phalign) applies a frame map to quality measurements. [TapeDeck](https://github.com/groovybits/tapedeck) lets you inspect renditions and their quality reports.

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

</details>

<details>
<summary>Offline verification commands</summary>

## Offline checks

Check tracking, file recovery, position reports and VMAF log validation from this checkout with Cargo and Python 3.10+. These focused checks use generated inputs and require no media downloads.

```sh
cargo test --locked --offline --lib -- window::tests:: engine::file_tests::
cargo test --locked --offline --bin framealign -- position::tests:: output_limit_preserves_input_gaps_and_status
python3 -B -m unittest test_vmaf_cli
```

For the wider checks below, build the [release binary](#run-the-five-second-demo) first.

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

</details>

<details>
<summary>Earlier comparisons and reproducible checks</summary>

**0.4.0 · Previous native benchmark** · Across [386 fixed comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/1cf06802838c06a83dd5d06029620431906cd1d7/benchmark/experiments/studio04/RESULTS.md), the CLI and the Rust-backed FFmpeg filter recovered 22,840 of 33,719 eligible pairs (67.74%), up from 20,412 (60.54%). They kept every previously correct pair with no wrong or duplicate pairs observed in either input order. On the 210 evaluation cases alone, coverage rose from 58.16% to 63.77%. These results cover optional regional recovery on short files. Browser previews, live inputs and the C `phalign` filter have separate behavior.

[Reproduce the frame matching checks](https://github.com/groovybits/ffmpeg-phalign/tree/1cf06802838c06a83dd5d06029620431906cd1d7/benchmark/experiments/studio04)

[Earlier baseline](https://github.com/groovybits/ffmpeg-phalign/blob/19363470a2092dee390c783d71be6defa2ca12b8/benchmark/experiments/beta6/RESULTS.md) · [Broadcast format checks](https://github.com/groovybits/videobench/blob/main/tests/broadcast/BROADCAST.md) · [Audio on and off](https://github.com/groovybits/ffmpeg-phalign/blob/19363470a2092dee390c783d71be6defa2ca12b8/benchmark/experiments/audio-assist/RECOVERY.md)

The [four-codec comparison](https://github.com/groovybits/ffmpeg-phalign/blob/a9029d655d65533cffab89d6cea2bc9bf91afb12/SEQUENCE.md) shows where the two programs recovered the same frames and what still went wrong. Both inputs must end before the experimental filter emits pairs.

[Color timing study and test commands](https://github.com/groovybits/ffmpeg-phalign/blob/88b55af576725161e899a1862fdd13e76a4a2f57/CHROMA-GUARD.md) · The optional guard withheld 831 wrong pairs while keeping all 3,707 correct pairs on 198 generated stress comparisons.

[Replay test and results](https://github.com/groovybits/ffmpeg-phalign/blob/73609130235376b47df770274174287d3da5871e/REPLAYS.md) · The optional replay check withholds ambiguous occurrences before quality scoring.

</details>

[Research log](RESEARCH.md) · [Open experiments](https://github.com/groovybits/framealign/pulls)

By Christi Kennedy · [Perception Studio](https://github.com/groovybits/videobench) · [Ensomnia Labs](https://ensomnia.net/lab/) · [Interactive frame map](https://ensomnia.net/lab/#framealign)

## Get involved

[Ask a setup question](https://github.com/groovybits/videobench/discussions/categories/q-a) or [report a FrameAlign bug](https://github.com/groovybits/framealign/issues/new/choose). Include your OS, tool versions, the command with sample filenames and the first unexpected zero-based pair or gap. Explain how you checked the expected match.

Reports are public. Use [generated pictures](CONTRIBUTING.md) and remove personal paths, stream URLs and credentials. For a browser-only problem, use [VideoBench support](https://ensomnia.net/lab/support/).

[Architecture and runbooks](https://github.com/groovybits/videobench/tree/main/docs/studio) · [Contributor guide](CONTRIBUTING.md) · [Release guide](RELEASING.md) · [Project wiki](https://github.com/groovybits/framealign/wiki)

## License

Copyright (c) 2026 Christi Kennedy. The Rust library and CLI in this package use [LGPL-2.1-or-later](LICENSE).
