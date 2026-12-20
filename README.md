# FrameAlign

Created by **Christi Kennedy** · [Try the interactive frame map](https://ensomnia.net/lab/#framealign)

A Rust command-line experiment for finding corresponding pictures across two encodes. A dropped frame and a later insert can leave two files with identical frame counts. Comparing those files by frame number would put every comparison between the edits out of sync.

**Preview 0.1.0** measures correspondence and leaves uncertain pictures unpaired. It does not grade quality, change either file, or control an encoder.

## Run

Use Rust 1.75 or newer and FFmpeg with the scale, settb and showinfo filters. The Rust build has no external crates. Tests used Rust 1.100.1 and FFmpeg 9.0.1 on Apple silicon. Set `FRAMEALIGN_FFMPEG` to an executable path to override the decoder.

```sh
cargo build --locked --offline --release
target/release/framealign reference.mov candidate.mp4 -o report.json
```

Open the downloaded `FrameAlign.html` locally. The built-in demo has previews. Use **Open JSON** for a local report. Imported reports contain frame indices and timing only, with no embedded media or paths. The viewer also shows the distance and reason for each decision. It works offline.

### Five-second demo

Python 3.10+ and FFmpeg with FFV1 and libx264 are needed to generate the fixtures. Choose a fresh directory name if `demo` already exists.

```sh
python3 motion.py target/release/framealign --generate demo
target/release/framealign demo/reference.mkv demo/edited.mp4 --window 4 --search 96
target/release/framealign demo/reference.mkv demo/edited.mp4 --hash-only
```

Both clips contain 120 pictures. Reference index 27 is absent from the edited clip. An inserted black frame occupies candidate index 77. On the recorded run, 119 shared pictures matched and no wrong pair was accepted. The stricter hash-only mode found 59 shared pictures. The gap reason describes the evidence. The edit list supplies the ground truth.

### Raw input

Specify layout and rate independently for either headerless input. Input must be tightly packed with an integer number of frames. Width and height are in pixels.

```sh
target/release/framealign --left-raw 1920x1080:yuv420p10le:30000/1001 input.yuv delivery.mp4
```

Supported explicit layouts are gray, gray10le, nv12 and planar yuv420p, yuv422p, yuv444p with their 10le variants. The tool cannot infer a missing range, scan order or timeline from raw bytes. Use independently verified format declarations. The complete media files remain at the original bit depth. Matching uses an 8-bit grayscale reduction.

## How it works

1. Decode the first non-cover-art video stream in display order, retaining one grayscale thumbnail per picture. Capture presentation timestamps in microseconds and report dimensions, bit depth, field counts and observed cadence where available. Timestamps follow FFmpeg's input timeline and can be rebased. This format has no absolute transport clock.
2. Compute a 63-bit fingerprint from low-frequency DCT coefficients excluding DC, with a contrast floor. Keep a 16 by 16 grid of pooled luma samples for evidence about similar hashes.
3. Track a moving center in each direction. Search four positions either side of the prediction. On startup, weak evidence or a changed offset, search up to 96 positions either side. Require two consistent observations before moving the predicted offset. The first proposal can still be checked in reverse.
4. Require a unique thumbnail winner, a bounded hash distance, a sufficient lead over alternatives and independent reverse agreement. Noisy or close decisions need support on the same diagonal within six frames. Reject crossings. Repeated grids and nearly identical consecutive images can leave holes by design.

### Controls and output

| Option | Effect |
| --- | --- |
| `--window 4` | Local radius in frames. Larger radii compare more possible neighbors. |
| `--search 96` | Startup and recovery radius. Must cover the local radius. A large edit can exceed it. |
| `--max-distance 8` | Hard limit on differing fingerprint bits. Raising it increases exposure to unrelated frames. |
| `--margin 4` | Lead needed for distinct hash evidence. Tracking also checks image agreement. |
| `--global` | Compare every frame against the other sequence, with conservative thumbnail refinement. |
| `--hash-only` | Compare every fingerprint without thumbnail refinement. |
| `--output PATH` | Create a new report exclusively. Without it, write JSON to standard output. |

Use one matching mode per run. With the default tracker, `resolved_left` identifies accepted reference indices that lacked a clear reciprocal hash winner in the search windows. Every tracked match uses image checks. `pairs` holds zero-based triples of reference index, candidate index and differing bits. `left_gaps` and `right_gaps` hold index and reason. Reasons are `flat`, `distant`, `ambiguous` and `conflict`. A missing match does not establish a deletion. `left_timing` and `right_timing` include per-frame `pts_us`, or null if unavailable.

Exit 0 signals at least one match, including partial maps. Exit 2 means no accepted pair. Exit 1 signals an error. Never gate delivery or bitrate on exit code alone.

## Evidence and limits

The test generator inserts a leader, a single drop, a 22-frame deletion, a 12-frame insertion, a repeated freeze, unequal black runs and changed tails. It uses identities assigned before encoding. Only 158 pictures have a unique counterpart. The following counts pool ten trials of this one synthetic pattern across H.264 and HEVC, each at CRF 12, 23, 34, 43 and 48.

| Test | Correct / possible | Wrong | Ambiguous accepted |
| --- | ---: | ---: | ---: |
| Tracking, reference CRF 12 | 1,579 / 1,580 | 0 | 0 |
| Tracking, equal CRFs on both sides | 1,574 / 1,580 | 0 | 0 |
| Narrow recovery, window 2 and search 6 | 1,050 / 1,580 | 0 | 0 |
| Global with thumbnail refinement | 1,021 / 1,580 | 0 | 0 |

A broader window cannot solve lost detail. The single miss in the first row was H.264 at CRF 43. These figures measure development fixtures. They do not estimate performance on independent productions. Encoder builds can change the numbers.

```sh
cargo test --locked --offline
python3 edits.py target/release/framealign
python3 errors.py target/release/framealign
python3 stress.py target/release/framealign
python3 stress.py --matched target/release/framealign
python3 stress.py target/release/framealign --window 2 --search 6
python3 stress.py target/release/framealign --global
```

The sweep uses FFmpeg with libx264 and includes libx265 when present. A cached run reuses the same generated media for alternate settings. Use `--cache PATH` before the binary to set the cache directory.

The tracker keeps signatures in memory up to 100,000 pictures per side. Global modes cap the product of counts at 100 million. This is a local file prototype for trusted inputs. Mixed-rate conversion, field-level matching, true streaming, HDR handling, substantial reframing and long repeated sequences remain unvalidated. Cadence and field reporting are diagnostic. There is no automatic deinterlacing, frame-rate conversion or quality scoring.

## Project status

This preview was built from synthetic edits and separately authored experiments. The independent matching modules were developed with AI assistance. No prior application schema or private media is required. FFmpeg is a separate executable. Public research context includes [the 2019 FFmpeg PHQM discussion](https://ffmpeg.org/pipermail/ffmpeg-devel/2019-October/252151.html) and [perceptual matching across sources](https://aws.amazon.com/blogs/media/automatically-compare-two-videos-to-find-common-content/). No project license has been selected for this preview.
