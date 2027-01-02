# FrameAlign release history

[GitHub releases](https://github.com/groovybits/framealign/releases) · [All suite releases](https://github.com/groovybits/videobench/releases)

Each entry below points to an existing source tag. A suite release can reuse the same component. Older entries also cover source tags without standalone packages.

## suite-v1.2.0

**FrameAlign 1.2.0 · Score longer 1080p clips with VMAF**

Score up to 345 frames per clip with `framealign --vmaf` and [FFmpeg PHAlign 1.2.0](https://github.com/groovybits/ffmpeg-phalign/tree/suite-v1.2.0). That covers 11.5 seconds at 30 fps. FrameAlign checks the decoded inputs through the final picture and records the scoring route in JSON. It enables regional recovery only when both clips fit within 64 frames. The matching algorithm and 256 MiB file limit are unchanged.

[FrameAlign source](https://github.com/groovybits/framealign/tree/suite-v1.2.0) · [CLI guide](https://github.com/groovybits/framealign/blob/suite-v1.2.0/README.md#score-matched-pictures-with-vmaf)

## suite-v1.1.0

**Check distant partial replays before scoring**

With `--guard-replays`, FrameAlign checks whether part of a moving scene appears again across a long edit. It can withhold those uncertain pairs. Replays shorter than six pictures can still pass. The optional C library provides a versioned header, static and shared libraries, and pkg-config metadata.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v1.1.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v1.1.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v1.1.0)

## suite-v1.0.0

**Keep the order of quiet pictures at clip boundaries**

Completed-file recovery checks motion between adjacent pictures and across two picture intervals. A quiet sequence must agree in both directions beside an established match with steady timestamps. The matcher stops when motion or timing conflicts, leaving uncertain pictures unscored.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v1.0.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v1.0.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v1.0.0)

## suite-v0.9.0

**Check motion in compressed sequences**

Compare short runs of moving pictures at two scales on completed files. Recovery requires agreement in both directions beside verified matches. Ambiguous pictures remain separate from measured pairs.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.9.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.9.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.9.0)

## suite-v0.8.0

**Check motion and cadence across edits**

Use the optional file rate map to follow frame rate changes and review repeats. File recovery now checks whether matching color detail supports a change in brightness and whether motion agrees in both directions. Review unresolved frames separately from verified scores.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.8.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.8.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.8.0)

## suite-v0.7.0

Perception Studio 0.7.0 pairs FrameAlign 0.7.0 with VideoBench 0.7.0.

Use `--gap-spans` to review likely pairs between accepted matches without changing verified counts or scores. File recovery preserves accepted pairs. Use `--alignment off` only when the picture order is independently known. Native builds can optionally use OpenCV for perceptual hashes.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.7.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.7.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.7.0)

## suite-v0.6.0

Suite 0.6.0 used FrameAlign 0.6.0.

Regional recovery could check a short program behind independently moving lower graphics. Both halves of the picture had to identify the same unique partner in both directions. A competing repeat blocked that search.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.6.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.6.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.6.0)

## suite-v0.5.0

Suite 0.5.0 used the same FrameAlign 0.4.0 source as suite 0.4.0.

VideoBench kept the current gap in view when switching encodes and linked explanations to the underlying measurements.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.5.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.5.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.5.0)

## suite-v0.4.0

Suite 0.4.0 used FrameAlign 0.4.0.

Regional recovery used detail and neighboring motion to check compressed pictures, variable timestamps and frame-rate conversions. A timing pattern alone could not establish a match.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.4.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.4.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.4.0)

## suite-v0.3.0

Suite 0.3.0 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.3.

VideoBench could reopen a worker export and return to the saved pair or gap after checking the recording’s timing.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.3.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.3.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.3.0)

## suite-v0.2.3

Suite 0.2.3 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0.

VideoBench linked a recording to a UDP or RTP arrival report after checking its packet count and digest. Users could follow a flagged packet back to the picture and sound.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.3) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.3/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.3)

## suite-v0.2.0

Suite 0.2.0 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-rc.1.

The first stable 0.2 suite retained the release candidate’s matching behavior. VideoBench paired gap and audio timing review with offline VMAF and saved experiments.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0)

## suite-v0.2.0-rc.1

Suite 0.2.0-rc.1 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.16.

The release candidate combined gap review, A/V drift inspection and offline VMAF on completed files. A missing match by itself could not establish that a frame was dropped.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-rc.1) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-rc.1/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-rc.1)

## suite-v0.2.0-beta.16

Suite 0.2.0-beta.16 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.15.

VideoBench improved cancellation of queued deletions in Saved results. Users could reopen stored comparisons and reports after a player upgrade.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.16) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.16/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.16)

## suite-v0.2.0-beta.15

Suite 0.2.0-beta.15 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.14.

VideoBench added short feed captures and arrival reports. Users could reopen a recording to inspect decoder output and run offline comparisons.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.15) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.15/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.15)

## suite-v0.2.0-beta.14

Suite 0.2.0-beta.14 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.13.

VideoBench introduced blind ratings at shared reference times. It kept personal votes and notes separate from objective measurements.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.14) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.14/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.14)

## suite-v0.2.0-beta.13

Suite 0.2.0-beta.13 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.12.

VideoBench could show available unpaired pictures around a gap while keeping them out of the score. The report also identified large differences among paired preview pictures.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.13) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.13/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.13)

## suite-v0.2.0-beta.12

Suite 0.2.0-beta.12 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.11.

VideoBench could fit a lower-resolution encode to its reference for offline VMAF. The timing view kept clock gaps separate from scoreable pairs.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.12) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.12/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.12)

## suite-v0.2.0-beta.11

Suite 0.2.0-beta.11 used the same FrameAlign 0.3.0-beta.10 source as suite 0.2.0-beta.10.

VideoBench linked matched pictures to MPEG-TS packets, program and PID changes, clock readings and continuity errors in imported reports.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.11) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.11/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.11)

## suite-v0.2.0-beta.10

Suite 0.2.0-beta.10 used FrameAlign 0.3.0-beta.10.

The library and CLI paired with FFmpeg PHAlign 0.2.0-beta.10. The matcher, defaults and native VMAF limits carried over from Beta 9. VideoBench let users compare up to six locally encoded variants per source.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.10) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.10/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.10)

## suite-v0.2.0-beta.9

Suite 0.2.0-beta.9 used FrameAlign 0.3.0-beta.9.

The CLI could run `--vmaf` on accepted pairs and write a report for VideoBench. Read coverage for both inputs alongside the score. The matching defaults stayed the same.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.9) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.9/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.9)

## suite-v0.2.0-beta.8.1

Suite 0.2.0-beta.8.1 used the same FrameAlign 0.3.0-beta.8 source as suite 0.2.0-beta.8.

VideoBench added local saves for preview pictures, measurements and personal ratings. Reopening a comparison required the same files and timing settings. CSV export provided a separate record.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.8.1) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.8.1/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.8.1)

## suite-v0.2.0-beta.8

Suite 0.2.0-beta.8 used FrameAlign 0.3.0-beta.8.

The CLI could report spans of unmatched pictures, quiet intervals, clock jumps, rate changes and field order. Output limits applied after matching, preserving the full search for pairs.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.8) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.8/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.8)

## suite-v0.2.0-beta.7

Suite 0.2.0-beta.7 used FrameAlign 0.3.0-beta.7.

The suite paired the FrameAlign library and CLI with FFmpeg PHAlign 0.2.0-beta.7. Matching behavior stayed the same. Relative timing measurements covered bounded clips, including recordings of a source switch.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.7) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.7/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.7)

## suite-v0.2.0-beta.6

Suite 0.2.0-beta.6 used FrameAlign 0.3.0-alpha.9-bridge.17.

For pictures with matching clocks, the regional pass checked changes across consecutive pictures. Timing alone could not establish a pair. Large crops and borders could still prevent a match.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.6) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.6/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.6)

## suite-v0.2.0-beta.5

Suite 0.2.0-beta.5 used FrameAlign 0.3.0-alpha.9-bridge.16.

Three accepted pairs could establish timing for a half-rate or double-rate sequence. The CLI checked nine regions in neighboring pictures, along with whole-frame and color checks. This pass covered completed files of up to 256 pictures per side.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.5) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.5/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.5)

## suite-v0.2.0-beta.4

Suite 0.2.0-beta.4 used FrameAlign 0.3.0-alpha.9-bridge.15.

The CLI checked changes on both sides of a quiet picture to find a first match. After a cut that halved or doubled the frame rate, sound could suggest timing, with confirmation from the pictures.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.4) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.4/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.4)

## suite-v0.2.0-beta.3

Suite 0.2.0-beta.3 used FrameAlign 0.3.0-alpha.9-bridge.14.

The shared Rust matcher withheld isolated pairs when alternating motion suggested reversed field timing. VideoBench also used this source for thumbnail recovery, with separate capture limits.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.3) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.3/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.3)

## suite-v0.2.0-beta.2

Suite 0.2.0-beta.2 used the same FrameAlign 0.3.0-alpha.9-bridge.13 source as suite 0.2.0-beta.1.

VideoBench added per-deck traces for whole-picture and regional motion. The traces retained each source clock and stayed outside scoring.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.2) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.2/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.2)

## suite-v0.2.0-beta.1

Suite 0.2.0-beta.1 used FrameAlign 0.3.0-alpha.9-bridge.13.

For completed files with a long lead-in or insertion, `--sadd --file-recovery` could retry gaps with a wider search. The retry had to preserve previously accepted pairs. Leave `--global` and `--relock` off for this mode.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.1) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.1/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.1)

## suite-v0.2.0-alpha.2

Suite 0.2.0-alpha.2 used the same FrameAlign 0.3.0-alpha.9-bridge.12 source as suite 0.2.0-alpha.1.

VideoBench let users set a start time for each file and inspect the decks independently. The player withheld comparison scores when it could not verify overlap.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-alpha.2) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-alpha.2/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-alpha.2)

## suite-v0.2.0-alpha.1

Suite 0.2.0-alpha.1 used FrameAlign 0.3.0-alpha.9-bridge.12.

The first suite alpha paired the Rust CLI and library with the FFmpeg filters. The CLI could match pictures, trace gaps and measure relative audio and video timing. The browser reported missed captures separately for each deck.

[Suite release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-alpha.1) · [Source versions](https://github.com/groovybits/videobench/blob/suite-v0.2.0-alpha.1/suite.json) · [Tagged source](https://github.com/groovybits/framealign/tree/suite-v0.2.0-alpha.1)

## v0.3.0-alpha.9-bridge.12

This research prerelease paired the Rust CLI and library with FFmpeg PHAlign 0.1.0-alpha.5. It supported picture matching, gap tracing, audio fingerprint comparison and relative A/V timing. The same source was used in the first two suite alphas.

[Suite Alpha 1](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-alpha.1) · [Tagged source](https://github.com/groovybits/framealign/tree/v0.3.0-alpha.9-bridge.12)

## v0.3.0-alpha.9-bridge.8

This research prerelease introduced `--scenes` to mark hard cuts and recurring shots. The optional overview left the frame map unchanged. Repeated imagery could represent a bumper, a replay or a reused graphic.

[Scene guide](https://github.com/groovybits/framealign/blob/v0.3.0-alpha.9-bridge.8/SCENES.md) · [Tagged source](https://github.com/groovybits/framealign/tree/v0.3.0-alpha.9-bridge.8)
