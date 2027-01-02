# FrameAlign changelog

By [Christi Kennedy](https://github.com/groovybits)

[Run the tests](#reproduce-the-results) · [Latest commits](https://github.com/groovybits/framealign/commits/main/) · [Releases](https://github.com/groovybits/framealign/releases) · [Latest research commits](https://github.com/groovybits/framealign/commits/research/ffmpeg-bridge) · [Phase experiment](https://github.com/groovybits/framealign/commits/research/phase-check)

[Research log](https://github.com/groovybits/framealign/blob/81a3f732f99a17faf115a33eaed98af72646006e/RESEARCH.md) · [Interactive frame map](https://ensomnia.net/lab/#framealign)

## 1.2.0 · Score longer 1080p clips with VMAF

Score up to 345 frames per clip with `framealign --vmaf` and [FFmpeg PHAlign 1.2.0](https://github.com/groovybits/ffmpeg-phalign/tree/suite-v1.2.0). That covers 11.5 seconds at 30 fps. FrameAlign checks the decoded inputs through the final picture and records the scoring route in JSON. It enables regional recovery only when both clips fit within 64 frames. The matching algorithm and 256 MiB file limit are unchanged.

## 1.1.0 · Check distant partial replays before scoring

With `--guard-replays`, FrameAlign checks whether part of a moving scene appears again across a long edit. It can withhold those uncertain pairs. Replays shorter than six pictures can still pass. The optional C library provides a versioned header, static and shared libraries, and pkg-config metadata.

## 1.0.0 · Keep the order of quiet pictures at clip boundaries

Completed-file recovery checks motion between adjacent pictures and across two picture intervals. A quiet sequence must agree in both directions beside an established match with steady timestamps. The matcher stops when motion or timing conflicts, leaving uncertain pictures unscored.

## 0.9.0 · Check motion in compressed sequences

Compare short runs of moving pictures at two scales on completed files. Recovery requires agreement in both directions beside verified matches. Ambiguous pictures remain separate from measured pairs.

## 0.8.0 · Check motion and cadence across edits

Use the optional file rate map to follow frame rate changes and review repeats. File recovery now checks whether matching color detail supports a change in brightness and whether motion agrees in both directions. Review unresolved frames separately from verified scores.

## 0.7.0 · Gap review, file recovery and optional OpenCV

* Review likely pairs between matching anchors with `--gap-spans`. Each suggestion keeps the two frame numbers and hash distance. The original gaps, verified scores and pair counts stay intact.
* A stable frame offset lets the tracker wait up to two pictures for confirmation before widening the search. The wait alone never establishes a match.
* With optional file recovery, the matcher checks picture detail and timing near accepted pairs. An isolated uncertain picture no longer discards a separate supported sequence. Every retry must preserve existing pairs.
* Use `--alignment off` only after independently verifying the same picture order in both inputs. Reports keep assumed positions separate from verified matches. The corresponding VMAF option requires a patched FFmpeg that supports positional comparison.
* Native CLI builds with the optional `opencv-phash` feature can use OpenCV on existing tiles or source-sized 8-bit luma. Default builds and WebAssembly require no OpenCV.

## 0.6.0 · Checking the picture behind moving graphics

* When the other regional searches return no pairs, short recordings of equal length can now be compared behind independently moving lower strips. Both halves of the program must each identify the same unique partner for every picture in both directions. A competing repeat on either side blocks this search. Motion, color and replay checks may still withhold individual pairs.
* The Rust adapter can request the standalone CLI’s default median63 tracking profile. The matching FFmpeg source exposes it as `framealign=cli_defaults=1`. Existing profiles keep their settings.

## 0.4.0 · Frame matching in completed files

* Five [variable timestamp cases](https://github.com/groovybits/ffmpeg-phalign/tree/main/benchmark/experiments/studio04#variable-timestamps) rose from 220/450 to 424/450 correct pairs. The shorter recording can skip clock ticks. Each new match still requires a unique reciprocal picture match and movement in at least two regions. The FFmpeg Rust bridge now applies interior matches before checking timing, in the same order as the CLI.

* Five separate [30 to 25 fps development cases](https://github.com/groovybits/ffmpeg-phalign/tree/main/benchmark/experiments/studio04#frame-rate-conversion) rose from 232 to 452 correct pairs out of 500. The timing pattern must agree with mutual picture matches and neighboring motion. Both input orders retained all 232 pairs with no wrong additions.

* For compressed pictures with matching clocks, compare changes in multiple regions four or eight pictures before and after a candidate. A tied or better distant copy blocks this new recovery path.
* When the initial map and same-index search are empty, check for reversed field timing. Both sides of each exchange must be identifiable. Emit at most one pair per exchange to keep the result in time order.
* Across [386 fixed comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/1cf06802838c06a83dd5d06029620431906cd1d7/benchmark/experiments/studio04/RESULTS.md), the CLI and the Rust-backed FFmpeg filter recovered 22,840 of 33,719 eligible pairs (67.74%), up from 20,412 (60.54%). They kept every previously correct pair with no wrong or duplicate pairs observed in either input order. On the 210 evaluation cases alone, coverage rose from 58.16% to 63.77%. These results cover optional regional recovery on short files. Browser previews, live inputs and the C `phalign` filter have separate behavior.

## [Perception Studio 0.3.0](https://github.com/groovybits/videobench/releases/tag/suite-v0.3.0)

* The [suite manifest](https://github.com/groovybits/videobench/blob/suite-v0.3.0/suite.json) pins `framealign 0.3.0-beta.10` and `ffmpeg-phalign 0.2.0-beta.10`. Native matching behavior stayed the same. [Released matching checks](https://github.com/groovybits/videobench/blob/suite-v0.3.0/tests/suite/RC1.md).

## [Perception Studio 0.2.0](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0)

* The guide shows how to inspect gaps and compare visible detail with scores for matched pictures in VideoBench. [Reproduce the native frame matching checks](https://github.com/groovybits/videobench/blob/suite-v0.2.0/tests/suite/RC1.md). Package versions and matching behavior are unchanged.

## [Suite Beta 12](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.12)

* The [Beta 12 manifest](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.12/suite.json) keeps the native packages at [framealign 0.3.0-beta.10](https://github.com/groovybits/framealign/tree/bfa78219eb820e68fef1f4b5ddecbab8479fb59f) and [ffmpeg-phalign 0.2.0-beta.10](https://github.com/groovybits/ffmpeg-phalign/tree/719721a35173b426fb98b5aae87970b044f40fe0). The matching defaults are unchanged.
* Open [Alpine Light in TapeDeck](https://ensomnia.net/hls-video-gallery/bench.html#tape-alpine) and choose **Load both → VMAF → Run VMAF**. GroovyVideoBench fits the 180p encode to the 360p reference for offline scoring. Check how many pairs matched before interpreting the score.

## [Suite Beta 10](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.10)

* Keep the original size and clock or choose [scaling, frame rate and optional AAC](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.10/EXPERIMENTS.md#scale-change-frame-rate-and-add-audio) per output in GroovyVideoBench.
* [framealign 0.3.0-beta.10](https://crates.io/crates/framealign/0.3.0-beta.10) pairs with [ffmpeg-phalign 0.2.0-beta.10](https://crates.io/crates/ffmpeg-phalign/0.2.0-beta.10). The CLI and Rust library keep the Beta 9 matcher, defaults and native VMAF limits. [Check the input profile](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.10/NATIVE-VMAF.md) before scoring.
* [Run an encoding experiment](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.10/EXPERIMENTS.md) with the separate GroovyVideoBench runner. Choose a clip or a whole master, compare H.264 or HEVC at a target bitrate or constant quality, and repeat saved runs on Mac or from the command line.

## December 23, 2026 · [Suite Beta 9](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.9)

* [framealign 0.3.0-beta.9](https://crates.io/crates/framealign/0.3.0-beta.9) adds [matched VMAF scoring](https://github.com/groovybits/framealign/blob/4e2121c8ce5e71eccfbe36e872fe5d29d77b09d6/README.md#score-matched-pictures-with-vmaf) for short progressive SDR MP4s. Pair it with the [Beta 9 FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/blob/b3ebbab47f0c412bb9d933e02752f2322a950082/BRIDGE.md) and [ffmpeg-phalign 0.2.0-beta.9](https://crates.io/crates/ffmpeg-phalign/0.2.0-beta.9). The matching defaults are unchanged.
* [Open the report in GroovyVideoBench](https://github.com/groovybits/videobench/blob/cfe8d4ce105ffa1635be0b8058c218bf35873baa/NATIVE-VMAF.md) and inspect the matched pictures and gaps alongside the scores. [Reproduce the generated example](https://github.com/groovybits/videobench/blob/cfe8d4ce105ffa1635be0b8058c218bf35873baa/tests/quality/cli-vmaf.py).

## Development · Matched VMAF

* The [development CLI](https://github.com/groovybits/framealign/blob/21b269d7de37e4efb87c7f5215e46090d5437055/README.md) adds `--vmaf` for short progressive SDR MP4s. It verifies file hashes and the completed output before publishing a new JSON file. [Generate a pair with a known gap](https://github.com/groovybits/framealign/blob/21b269d7de37e4efb87c7f5215e46090d5437055/verify_vmaf.py) or [inspect a report in the development player](https://github.com/groovybits/videobench/blob/4d0d73497e52db23be827860796645d027e8c8f4/NATIVE-VMAF.md). The released Beta 8 crate is unchanged.

## December 23, 2026 · [Suite 8.1](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.8.1)

* The player update keeps the Beta 8 native pair. Clarified the [working formats and checks](https://github.com/groovybits/videobench/blob/main/PICTURE-QUALITY.md) for scaling, field handling, range and depth. No change to matching or released packages.

## December 23, 2026 · [Beta 8](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.8)

* [FrameAlign 0.3.0-beta.8](https://github.com/groovybits/framealign/tree/1102fe8d54f566ca561d9726872af10450d6786f) adds optional pair limits, timeline events, gap spans and [clock reports](https://github.com/groovybits/ffmpeg-phalign/blob/5207c1717d9a778e74d006c3a26dbacbbceddac9/verify_clock_runs.py). The generated checks cover 583 timestamps on 11 sources.
* [FFmpeg PHAlign 0.2.0-beta.8](https://github.com/groovybits/ffmpeg-phalign/tree/5207c1717d9a778e74d006c3a26dbacbbceddac9) keeps the second consumer running after a one-sided trim. [Reproduce 74 checks](https://github.com/groovybits/ffmpeg-phalign/blob/5207c1717d9a778e74d006c3a26dbacbbceddac9/verify_drain.py). The test harness now derives both archive names from Cargo manifests.

## December 23, 2026 · Beta 8 development · Read the clocks

* The [CLI](https://github.com/groovybits/framealign/blob/5816f2bd74d3eddcce1a1fab304abea67dfb65cb/README.md#read-the-clocks-and-field-order) and both Rust-backed filters can report observed cadence, field order and non-unit steps through the full map. A compatible rate alone cannot prove a conversion.
* [Reproduce the controls](https://github.com/groovybits/ffmpeg-phalign/blob/15a605d6211cfb3ac33101966c69b736b1a0634f/verify_clock_runs.py) with `python3 verify_clock_runs.py build/check` in the paired FFmpeg checkout. The 11 synthetic inputs covered 583 decoded timestamps. Both output hashes and timestamps stayed unchanged with reporting enabled.

## December 23, 2026 · Beta 8 development · Timeline observations

* The [CLI](https://github.com/groovybits/framealign/blob/438325e3879635ddb51c8fd87959b46bc339173d/README.md#read-the-timeline) and [Rust-backed filters](https://github.com/groovybits/ffmpeg-phalign/blob/98c30c93313a3710777e675a153ecb08040bf8e7/README.md#read-the-timeline) can report quiet intervals, equal thumbnails, clock changes and gaps on both sides. A gap can have multiple causes. No observation changes the pair map.
* [Generated checks](https://github.com/groovybits/ffmpeg-phalign/blob/98c30c93313a3710777e675a153ecb08040bf8e7/verify_timeline.py) passed 16 CLI cases, 20 filter cases and a delayed clock. With seven pairs exported, both orders still reported the eight changed pictures at indices 22 through 29. Turning the report on preserved the original rows, timestamps and output hashes. The released Beta 7 tools are unchanged.

## December 22, 2026 · Beta 7 packages

* [FrameAlign 0.3.0-beta.7](https://crates.io/crates/framealign/0.3.0-beta.7) and [FFmpeg PHAlign 0.2.0-beta.7](https://crates.io/crates/ffmpeg-phalign/0.2.0-beta.7) are on crates.io. Both downloaded archives match the reviewed packages. FrameAlign provides the library and CLI. The FFmpeg filters require a paired FFmpeg build. See the [five-project manifest](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.7/suite.json).

## December 22, 2026 · Beta 8 development · Output controls

* The [development CLI](https://github.com/groovybits/framealign/blob/b1406f5bd4be87f9b1a8d243a0355def526c5099/README.md#export-a-limited-set-of-pairs) can export the first N pairs and report unmatched intervals across the full input. With 60 pairs available, requesting 37 exports 37 and reports 23 omitted. The [FFmpeg filters](https://github.com/groovybits/ffmpeg-phalign/blob/ad2510ca2a1d598869d9d87a70bd66dcb297f51c/README.md#video-pair-output-controls) use the same convention.
* The [generated check](https://github.com/groovybits/ffmpeg-phalign/blob/ad2510ca2a1d598869d9d87a70bd66dcb297f51c/verify_pair_output.py) passed 18 video cases and two A/V cases. Eight default comparisons matched the [Beta 7 release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.7). These options are on the development branches only.

## December 22, 2026 · Beta 6 and same-clock recovery

* [Five-project release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.6) with [FrameAlign](https://github.com/groovybits/framealign/tree/26c4d359c6f228cec0539eafc472d73630e3e8db) and [its FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/2442306b5dff2970d1e633453662194e479d0568). The regional pass checks consecutive picture changes and rejects weak timing evidence.
* The [native replay](https://github.com/groovybits/ffmpeg-phalign/blob/19363470a2092dee390c783d71be6defa2ca12b8/benchmark/experiments/beta6/RESULTS.md) kept 8,884 verified pairs and added 1,791 on the fixed evaluation set. Coverage reached 10,675/18,354 (58.16%). There were no incorrect, extra or lost pairs. [Separate tests](https://github.com/groovybits/ffmpeg-phalign/blob/19363470a2092dee390c783d71be6defa2ca12b8/benchmark/experiments/beta6/README.md) resolved four ticker boundary errors and retain two internal errors. Unknown crops and mattes remain open.
* [VideoBench](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.6/RELEASE.md#what-to-try-in-the-player) now opens on Report, follows elapsed timestamps on slow refreshes and keeps offline commands on the [tools page](https://ensomnia.net/lab/videobench/tools.html).

## December 22, 2026 · Beta 5 and frame-rate changes

* [Five-project release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.5) with [FrameAlign](https://github.com/groovybits/framealign/tree/b261b170b2db47cb1d34d7b62c27ce4df12a5386) and its [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/c01ac501faa3f85bde788491c482490a512263cd). The regional pass uses three timing anchors and a 3×3 grid on the neighboring pictures. It can exclude consistent dark side margins from the grid while keeping whole-picture and color checks.
* [Native replay](https://github.com/groovybits/ffmpeg-phalign/blob/28118a8fb3584fe6400ef49eebe9a4f78ae50709/benchmark/experiments/beta5/RESULTS.md) returned the same pairs in both directions with no wrong or lost pairs. Coverage rose from 8,304 to 8,884 of 18,354 on 210 evaluation cases. The gain includes 398 rate and 182 field pairs. The number of empty cases stayed at 39.
* [Transport checks](https://github.com/groovybits/ffmpeg-phalign/blob/28118a8fb3584fe6400ef49eebe9a4f78ae50709/benchmark/experiments/beta5/TRANSPORT.md), [edited VMAF inputs](https://github.com/groovybits/ffmpeg-phalign/blob/28118a8fb3584fe6400ef49eebe9a4f78ae50709/benchmark/experiments/beta5/EDITED_QUALITY.md) and [broadcast compatibility](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.5/tests/broadcast/BROADCAST.md) are separate controls. [VideoBench](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.5/RELEASE.md#what-to-try-in-the-player) plays and analyzes full local clips by default and supports a shorter interval from each start.

## December 22, 2026 · Beta 4 and the first matches in quiet clips

* [Five-project release](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.4) with [FrameAlign](https://github.com/groovybits/framealign/tree/e87955ed70d0819f07a535cfd66a8c4d354370ef) and its [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/620dba1e631a4a4fcead2bc9ae59ed32ce0c5963). Short, regularly timed clips can use the changes before and after a picture to find a first match. A double-rate comparison also checks both neighboring pictures.
* [Fixed replay and exact maps](https://github.com/groovybits/ffmpeg-phalign/blob/d316034349b1aa662f8d1d824a7a7e11cf614cb9/benchmark/experiments/beta4/RESULTS.md). The Rust CLI and FFmpeg agreed in both directions. They kept all 7,934 correct evaluation pairs and added 370, including 281 on the two quiet sources. No wrong pairs were accepted on this set. Empty cases dropped from 54 to 39. The [separate controls and known ticker limit](https://github.com/groovybits/ffmpeg-phalign/blob/d316034349b1aa662f8d1d824a7a7e11cf614cb9/benchmark/experiments/beta4/README.md) stay outside this score.
* [Audio timing and control cases](https://github.com/groovybits/ffmpeg-phalign/blob/d316034349b1aa662f8d1d824a7a7e11cf614cb9/benchmark/experiments/audio-assist/RECOVERY.md). On a generated 400 ms cut from 30 to 15 fps, comparing motion over equal time intervals with matching sound recovered 24 of 39 pairs, up from three. Silence, replacement sound and one-frame timing errors left the original three unchanged.

## December 22, 2026 · Beta 3 released together, Beta 4 audio check

* [Beta 3](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.3) pins all five projects. The [release checks](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.3/RELEASE.md#verification-scope) distinguish the native benchmark from the browser preview. The 386 comparisons stay fixed.
* In a [separate reproducible experiment](https://github.com/groovybits/ffmpeg-phalign/blob/5adf6f39e53c8add5d981f86f48299aef5ec1b7f/benchmark/experiments/audio-assist/README.md), the native Rust CLI and FFmpeg agreed in both orders. With 200 ms missing from a generated 30 to 15 fps clip, matching sound recovered 27 of 42 pairs, up from six. PCM and AAC added the same 21 correct pairs with no losses or wrong matches. Silence or shifted sound left the six unchanged. At 400 ms the result held at three of 39 in both modes. These controls use synthetic sound.

## December 22, 2026 · Beta 3 field timing and a fixed release benchmark

* The [research core](https://github.com/groovybits/framealign/tree/0b1519f9fc97eedb14cd4bac8c81d3243d07b4e0) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/fcd59b7d6599cf40d7d6af10ae3c49403ee8106f) now withhold isolated matches when alternating motion indicates reversed field timing. The [fixed 386 comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/4efca74b711cc45130741242e21c7509095ba0a7/benchmark/experiments/beta3/FIELDS.md#fixed-benchmark) kept all 16,099 correct v50 pairs and removed all 18 wrong development timestamps. Coverage stayed flat this round.
* Against Beta 2 on the same evaluation frames, coverage rose from 41.17% to 43.23% with 378 more correct pairs and none lost. [Separate controls](https://github.com/groovybits/ffmpeg-phalign/blob/4efca74b711cc45130741242e21c7509095ba0a7/benchmark/experiments/beta3/FIELDS.md#additional-controls) caught six further timing errors. Four earlier ticker errors remain outside the fixed set. [Reproduce the measurements](https://github.com/groovybits/ffmpeg-phalign/blob/4efca74b711cc45130741242e21c7509095ba0a7/benchmark/experiments/beta3/FIELDS.md#reproduction). Beta 2 remains the published suite.

## December 22, 2026 · Beta 3 checking each neighbor separately

* The [v50 research CLI](https://github.com/groovybits/framealign/tree/7b6207230ad2f6dbba203319c4c1b9da3780db54) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/913502fd7bfbdaa9c6b26c3ce926b6ca149d1ac2) test whether a suspected blend still shows up when each neighbor’s contribution is removed separately. The released suite remains Beta 2.
* The [397-case replay](https://github.com/groovybits/ffmpeg-phalign/blob/90c3a7335a5c314655c08e73ec6e6d8185861632/benchmark/experiments/beta3/SIDES.md#fixed-benchmark) kept all 16,882 correct pairs and excluded two additional blends, News 63 and Crew 88. Of the original 83 evaluation blends, 54 are withheld and 29 remain. Precision reached 99.65% at 43.88% coverage.
* [Changing the preceding edit](https://github.com/groovybits/ffmpeg-phalign/blob/90c3a7335a5c314655c08e73ec6e6d8185861632/benchmark/experiments/beta3/SIDES.md#changing-the-previous-frame) exposed a misleading signal at the next clean frame. [Swapping the preceding picture](https://github.com/groovybits/ffmpeg-phalign/blob/90c3a7335a5c314655c08e73ec6e6d8185861632/benchmark/experiments/beta3/SIDES.md#swapping-one-picture) let 41 of 44 missed targets through, but 21 of those trials also admitted other blends. No recovery was enabled. The [32 Crew trials](https://github.com/groovybits/ffmpeg-phalign/blob/90c3a7335a5c314655c08e73ec6e6d8185861632/benchmark/experiments/beta3/SIDES.md#separating-prediction-from-the-edit) found errors even with all-intra encoding at a fixed quantizer.

## December 22, 2026 · Beta 3 small areas of motion and distant decisions

* The [v49 research CLI](https://github.com/groovybits/framealign/tree/9d56113c364a1c575b76cca98df92100c98666da) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/1f0607d084d40e1ef8a4e540ddf0f5fc8c01e367) check for agreement across at least three moving tiles within a confirmed blend sequence. The published suite remains Beta 2.
* The [397-case replay](https://github.com/groovybits/ffmpeg-phalign/blob/76c55a6b81d88c19e5a903810bd6508fa4f96cfe/benchmark/experiments/beta3/DISTRIBUTED.md#fixed-benchmark) kept all 16,882 correct pairs and excluded two more News blends. Evaluation precision rose to 99.63% at 43.88% coverage. Of the original 83 blends, 52 are excluded and 31 remain. The News demo sends 96 pairs per order to VMAF, including 11 remaining blends.
* [Both builds](https://github.com/groovybits/ffmpeg-phalign/blob/76c55a6b81d88c19e5a903810bd6508fa4f96cfe/benchmark/experiments/beta3/DISTRIBUTED.md#one-percent-edits) excluded 167 of 176 one-percent edits and still missed the 44 clean controls. Across [26 controlled comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/76c55a6b81d88c19e5a903810bd6508fa4f96cfe/benchmark/experiments/beta3/DISTRIBUTED.md#how-far-a-decision-can-move), changing one decoded picture in a sequence admitted 12 clean pairs and one blend. No recovery rule was enabled.

## December 22, 2026 · Beta 3 motion changes and clean neighbors

* The [v48 research CLI](https://github.com/groovybits/framealign/tree/86b720d8fa7951bf92822a0c3466ec6a7ad77565) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/fd151e5296cbf305dd9c88089c7914b246f6c232) use quiet pictures to help locate a recurring blend when movement starts. Every exclusion still needs strong evidence at its own center. Beta 2 remains the published suite.
* The [397-case replay](https://github.com/groovybits/ffmpeg-phalign/blob/265a7bece749295f401cbcc851669cca4579b5dc/benchmark/experiments/beta3/RISING.md#fixed-benchmark) kept all 16,882 correct matches and excluded three more News blends, bringing the total to 50 of 83. Evaluation precision reached 99.60% at 43.88% coverage. The News demo sent 98 pairs to VMAF in either order, including 13 residual blends.
* [Clean neighbors](https://github.com/groovybits/ffmpeg-phalign/blob/265a7bece749295f401cbcc851669cca4579b5dc/benchmark/experiments/beta3/RISING.md#clean-neighbors) remain open. We rejected an override that would have admitted 21 of 50 edited targets. In a [separate encoder test](https://github.com/groovybits/ffmpeg-phalign/blob/265a7bece749295f401cbcc851669cca4579b5dc/benchmark/experiments/beta3/RISING.md#indistinguishable-deliveries), 24 of 44 clean positions had at least one modified alternative with identical H.264 video and presentation times. All 44 still count as misses.

## December 22, 2026 · Beta 3 blend screening at two scales

* The [research CLI](https://github.com/groovybits/framealign/tree/5ece1ac4f97e4f9c6c1a5eaf8075c0f040c4e980) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/2447aed4c76a8f05c8dd993494ca50a412ea6fd2) use a shared 4×4 luma check alongside the original 2×2 observations. Each scale must establish its own recurring pattern. Beta 2 remains the published suite.
* [All 397 comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/aa7b177896a542e5391c573e79666d6b9d907da3/benchmark/experiments/beta3/POOLING.md#fixed-benchmark) retained the same 16,882 correct pairs. Eight more Crew blends stayed out of quality scoring, bringing the total to 47 of 83. Evaluation precision reached 99.57% at 43.88% coverage. The new demo counted 110 VMAF samples in each order, including 14 residual blends.
* [178 additional controls](https://github.com/groovybits/ffmpeg-phalign/blob/aa7b177896a542e5391c573e79666d6b9d907da3/benchmark/experiments/beta3/POOLING.md#additional-controls) showed 75 more correct exclusions without a newly lost match. The [clean neighbor check](https://github.com/groovybits/ffmpeg-phalign/blob/aa7b177896a542e5391c573e79666d6b9d907da3/benchmark/experiments/beta3/POOLING.md#clean-followers) still misses valid frames. Chroma and rounding alone did not reliably distinguish them from 1% blends. The separate Crew deletion test still has two false accepts and two misses.

## December 22, 2026 · Beta 3 moving regions and encoder prediction

* The [research CLI](https://github.com/groovybits/framealign/tree/8c1d0d9d139ffd75bd8d48ee2f9e8c681d6cbf37) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/8974424e8b4e53ef5d4ece0bf34249e2715a6a88) check recurring differences in moving regions and compare temporal smoothing to fine detail. Regional recovery remains opt-in. Beta 2 remains the published suite.
* [Two full 397-case replays](https://github.com/groovybits/ffmpeg-phalign/blob/34898a9965a878dee8a6db72da53b9bfbc4761d9/benchmark/experiments/beta3/TILES.md) kept all 16,882 previously correct pairs. Five additional exclusions on Portrait Active brought the total to 39 of 83 evaluation blends. Precision reached 99.47% at 43.88% coverage. There are 44 accepted evaluation blends left.
* [36 additional AVC comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/34898a9965a878dee8a6db72da53b9bfbc4761d9/benchmark/experiments/beta3/CURVATURE.md) exposed 96 clean matches lost to blend screening. The v46 correction restored 78 without admitting a new blend or losing a v45 match. Eighteen clean pairs remain withheld on a later Mobile encode. The separate 1% Crew test also remains open.
* [Sixteen two-way blend controls](https://github.com/groovybits/ffmpeg-phalign/blob/7afec7fac22776bf0db0c2261bc7451f2f81fab5/benchmark/experiments/beta3/ADJACENT.md) ruled out a proposed shortcut. Restoring the 18 clean neighbors that way would admit 37 blends on the new controls. The matcher keeps its v46 behavior.

## December 22, 2026 · Beta 3 recurring blends

* The [research CLI](https://github.com/groovybits/framealign/tree/7d2dcd727c0362237d8109ee637dafb741f7d10f) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/8abd4867129d5eb4dd49035faff7b292bb5a01d5) now require evidence from the center itself as well as both neighboring frames. A recurring pattern can skip a clean picture without excluding it. Regional recovery remains opt-in.
* [397 comparisons, extra controls and reproduction commands](https://github.com/groovybits/ffmpeg-phalign/blob/732604b6e92579dc9a476f76a5a069853c65aa92/benchmark/experiments/beta3/BLENDS.md) show 34 of 83 evaluation blends and 18 of 97 development blends withheld. All 16,882 previously correct pairs survived. Evaluation precision reached 99.41% at unchanged 43.88% coverage. Irregular edits and the 1% Crew control remain open. Beta 2 remains the published suite.

## December 21, 2026 · Beta 3 gap replay screening

* Both the [research CLI](https://github.com/groovybits/framealign/tree/1b9ac694ad6f02ef1201c748ac8cc676d6d65c30) and [rebuilt FFmpeg filter](https://github.com/groovybits/ffmpeg-phalign/tree/66d6b3ec41240292c7f7e47c0fb8de95077dc088) now exclude an accepted pair when the same movement appears again in an unmatched interval. Across 397 comparisons in both directions, the change removed 50 evaluation repeats and 42 development repeats without losing a good pair or adding any match.
* The [v43 evidence and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/blob/f1fd299a6c3c7ca0e783e7d8ebc3e8d6d0990225/benchmark/experiments/beta3/REPEATS.md) include 24 new edits. The check excluded 104 of 128 repeated matches. All 1,900 correct positions survived. The fixed evaluation retained 8,310 of 18,936 unique positions, with 83 blends still accepted. The [28 additional controls](https://github.com/groovybits/ffmpeg-phalign/blob/df76a0221aedab654fd11ccb3dad77d23f1e9f75/benchmark/experiments/beta3/REPEATS.md#a-new-test-rejects-the-six-vote-rule) showed the proposed blend check would lose 22 good pairs. It remains disabled. Beta 2 stays the published suite.

## December 21, 2026 · Beta 3 replay and timing checks

* The opt-in [Rust timing review](https://github.com/groovybits/framealign/tree/7ee52f6727594f80b23a12f251096c3f4763325b) and [matching FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/tree/ff53a51b8cef78feb4423ba26c4f9b0363eef6be) withheld three one-frame slips in Container AVC. The comparison now yields no pairs. Across all 397 comparisons in both orders, the other coordinates were unchanged from v41.
* The [full replay, measurements and scripts](https://github.com/groovybits/ffmpeg-phalign/blob/a34a9709419b9553ac8041f46b46e9ba9496a240/benchmark/experiments/beta3/README.md) show 8,310 of 18,936 evaluation pairs found, with 83 blends and 50 nonunique repeats still accepted. The 378-pair gain over Beta 2 was already present at v28. Exchanging one decoded picture on Crew narrowed the cause of a separate blend failure. Beta 2 remains the released suite.

## December 21, 2026 · Beta 3 planning and paired controls

* [Six milestones before RC1](https://github.com/groovybits/videobench/blob/main/RELEASE.md#beta-3-to-stable) put scoring safety first. [Beta 2](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.2) remains the current release.
* [Forty-five comparisons on the v41 research pair](https://github.com/groovybits/ffmpeg-phalign/blob/8ee6ca9b1613026c7396b07eb51a5248fbf693cb/benchmark/experiments/brackets/paired/README.md) include eight versions of one Crew window. Changing three earlier pictures switched acceptance of frame 33, whether it was clean or blended. A proposed diagnostic would lose two good pairs on Mobile. The matcher is unchanged.

## December 21, 2026 · Motion compensation above tickers

* The opt-in [Rust matcher](https://github.com/groovybits/framealign/tree/b2a2136c838bfcadbda6071c263409b31dfb4699) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/33834de16a455d82a127c59ea723f2081c3dac7c) follow 16×16 regions to check weak blends. On GOP 10 and 20 deliveries this rejected 9 of 37 errors, preserving all 420 correct pairs. The two persistent Crew blends were rejected under four and one of nine encoder settings respectively. Both still pass on the original GOP 15.
* [Paired evidence, limitations and replay](https://github.com/groovybits/ffmpeg-phalign/blob/515863d7ad1f4e82036d56e591de1840e62ff514/benchmark/experiments/brackets/tracking/README.md) show 78 → 57 incorrect acceptances over 90 encodes with all 2,413 correct coordinates preserved. The original edited challenge still has 12 errors. A separate Foreman test kept 191 correct pairs and all 10 existing errors. The check uses the existing neighbors and costs additional CPU. Beta 2 remains the default.

## December 21, 2026 · Prediction and GOP boundaries above moving tickers

* The opt-in [Rust matcher](https://github.com/groovybits/framealign/tree/5dbcb70493ac5246220dc831799f144e89120154) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/89e104d7274f39ce4cc29f86a0fa8eb935f45a1a) rejected two of eight remaining extra blends. The 36 edited cases kept all 682 correct pairs and 752 misses. Wrong acceptances fell from 14 to 12 including six inherited errors. Beta 2 stays the default.
* [Nine encoding settings and decoded picture exchanges](https://github.com/groovybits/ffmpeg-phalign/blob/a47eee51fa0f4a661578272ef30a8a2ddcdc9aae/benchmark/experiments/brackets/prediction/README.md) separate changes in the suspect picture from changes in its neighbors. The 90 comparisons retained all 2,413 correct observations as wrong acceptances fell from 83 to 78. Two target errors survived all nine settings. Separate GOP 10 and 20 tests still accepted 37 of 48 mixed pictures. All 136 earlier controls and 199 quality comparisons reproduced.

## December 21, 2026 · Rounding and stronger compression

* [Rust](https://github.com/groovybits/framealign/tree/460c6b44b0d239fbbeaebc4dfe7bb8fef883d60f) and the [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/4af50a2dc5f501e4888b2d4e63cd171c89bd9469) retain all 682 correct pairs in 36 ticker stress cases. A rounding check rejects one of nine extra blend errors. Eight remain alongside six inherited errors. Both versions still accepted eight of 16 altered centers in an additional test.
* [Paired replay and limits](https://github.com/groovybits/ffmpeg-phalign/blob/051dcdb7712127b92d5fba98739049f54174aaf0/benchmark/experiments/brackets/guard/README.md) cover 136 earlier ticker controls, 175 cadence comparisons and a compression sweep. Across 32 clean encodes the result rose from 558 to 560 of 1,536 originals. Both gains are the same Akiyo picture at CRF 20 and 23. All 24 direct alterations of that picture were withheld in the CRF 23 test. These checks remain opt-in research. Beta 2 stays the default.

## December 21, 2026 · Recovering the first match on quiet footage

* [Rust](https://github.com/groovybits/framealign/tree/7fe17d9f5de4d72533848f32f4689a4e88ca43dd) and the [paired FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/tree/444380f58b6f3d586db64df99a2ac0832a12fb3b) now check low-motion 4:5 sequences when both experimental passes are enabled. Nine clean encodes of two public titles improved from 109 to 118 of 432 originals. The [175-case comparison](https://github.com/groovybits/ffmpeg-phalign/tree/d1f365aaf7e091af54a4986892485a4f1b1667ee/benchmark/experiments/cadence-repeat/seeds/) found no incorrect or lost pairs. Suggestions remain unscored. Stronger compression still left the opening Akiyo CRF 23 clip without a scored match. Beta 2 defaults stay unchanged.

## December 21, 2026 · One source picture, two deliveries

* [Rust](https://github.com/groovybits/framealign/tree/56032d0f55d0a1dcc35945d7aad9c1332ad9b05a) and the [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/1df1aca82ea2b79b64243b72ae66907bdc01d99e) gained opt-in 4:5 repeat recovery on their research branches. The [two-second target](https://github.com/groovybits/ffmpeg-phalign/tree/77243b61e4371fe8062936e3b3c2295ce765cfe7/benchmark/experiments/cadence-repeat/) improved from 36 to 48 of 48 originals. The 21 generated cases improved from 663 to 730 of 825. Four clean Crew and Akiyo encodes improved from 63 to 64 of 192. No incorrect or lost pairs on these checks. Earlier ticker errors remain open. Defaults and release tags are unchanged.

## December 21, 2026 · Matching the program above different tickers

* The [shared Rust matcher](https://github.com/groovybits/framealign/tree/22b1b516103a872769d83b7c5095f06e668775e7) and [FFmpeg integration](https://github.com/groovybits/ffmpeg-phalign/tree/7d1df0898d85b2de97f2e106eacaa2ef9e0f5f8a) recovered 96 of 241 missing program times when the text differed and 27 more when the ticker clock shifted. All 1,112 previous correct times survived. Both input orders agreed with zero wrong matches in [136 ticker comparisons](https://github.com/groovybits/ffmpeg-phalign/tree/31d2458939078f5ac1cce34b8705a0de318274ce/benchmark/experiments/program/). Quality filters still see the graphics. The [earlier record](https://github.com/groovybits/framealign/blob/20dd59c16a188b3457a8e34b9f54bd449a9b8a28/CHANGELOG.md) remains available. This is opt-in file research ahead of RC1. Beta 2 is unchanged.

## December 21, 2026 · When a ticker keeps scrolling

* The [Rust matcher](https://github.com/groovybits/framealign/tree/c7681b27d58f5b841b46bc97d592c9e5202987de) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/04effcd94cf01e1faeea01a8b1c116f6bbaf7e97) now use program motion above a moving strip to check existing matches. On two titles, the opt-in research build withheld 111 wrong pairs while retaining all 1,112 correct program times. Only 103 of 344 positions matched when text, color, speed and direction differed. [Both input orders, controls and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/tree/abc9766e43d2e2bf9e7846bc3c95518a543ae264/benchmark/experiments/ticker/) separate timing from full-picture fidelity. Beta 2 remains unchanged.

## December 21, 2026 · Checking accepted frames at a deletion

* The [Rust research branch](https://github.com/groovybits/framealign/tree/7aed69bedfb1dadb0d930bfd1f3624b8c7aa4966) now checks original matches beside a single deletion after merging regional additions. The whole picture, detailed pixels and opposite quadrants must agree on the contributing neighbor. [Paired results and tests](https://github.com/groovybits/ffmpeg-phalign/tree/b45126ead8b724d55dc955d89d841cf19bf1cda9/benchmark/experiments/locked/) show 17 of 20 earlier errors withheld and 3 of 6 in new comparisons, with all correct positions retained. Beta 2 is unchanged.

## December 21, 2026 · Edge softness and deletion boundaries

* [Study and runnable checks](https://github.com/groovybits/ffmpeg-phalign/tree/main/benchmark/experiments/edges/) for the [Rust matcher](https://github.com/groovybits/framealign/tree/1129b93bf69688ea970d2f8f394c049558c925e1) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/3eeac912ebaf5682336e397498dbd1b99cf75cf1). Checking a wider area around edges and separating the three neighbors at a splice recovered five more pairs on NTSC Bus and three on the PAL variant. Both endpoints of the deletion returned. The 36 cut tests retained three pre-existing false matches. These targeted results apply to opt-in research builds. Beta 2 is unchanged.

## December 21, 2026 · Broadcast crop and edge sharpness

* [Results and reproduction](https://github.com/groovybits/ffmpeg-phalign/tree/main/benchmark/experiments/geometry/) for the [shared Rust matcher](https://github.com/groovybits/framealign/tree/724e9519f3a96e37a05c1d349cdfed4f2aeda8bc) and [FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/9ce8aa657994e4164c7433cf1e83c36db0ba7105). A common-picture check restored 17 of 30 blocked pairs on Bus at 704×480 and 22 on the 704×576 variant. The 17 targeted comparisons lost no pairs and added no incorrect ones. All 397 benchmark maps stayed unchanged. Opt-in research only. Beta 2 is unchanged.

## December 21, 2026 · Picture normalization and motion review

* [Research results and reproduction](https://github.com/groovybits/ffmpeg-phalign/tree/main/benchmark/experiments/normalize) for the [shared matcher](https://github.com/groovybits/framealign/tree/844be3054c88c192d7593930e04b31f2d048f723) and [FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/tree/c043a76e26b304135cf944eb980d7fbb48a1428f). On 216 picture-only evaluation comparisons, unique recovery rose from 8,028 to 8,310 of 18,936. Every prior pair remained and all 282 additions were correct. The separate motion regression restored seven clean pictures and kept two mixtures out. Opt-in research only. Beta 2 is unchanged.

## December 21, 2026 · Conditional recovery and sound evaluation

**[Ensomnia Labs Beta 1](https://github.com/groovybits/videobench/releases/tag/suite-v0.2.0-beta.1)** · [Native build and commands](https://github.com/groovybits/videobench/blob/suite-v0.2.0-beta.1/RELEASE.md#recover-pairs-in-completed-files) · [Frozen A/V research](https://github.com/groovybits/ffmpeg-phalign/blob/ff44b10ac50e455a1063efc868adc112aa92d015/crate-test/BETA-AV.md)

Use `--sadd --file-recovery` with the bridge.13 CLI on two completed local files. [This project’s release sources](https://github.com/groovybits/framealign/tree/suite-v0.2.0-beta.1) are pinned separately from the main baseline and the published crates. Leave file recovery off on live inputs.

The new option starts locally, retries eligible gaps on the prepared descriptors and preserves every existing pair and distance. On 30 targeted comparisons it recovered all 3,204 eligible pairs with no extra pairs. The earlier unconditional sequence search found 3,192 and returned 83 extras. On the separate 24-case compressed evaluation, both recovered 1,527 of 1,888 eligible pairs and both still accepted 17 altered and 12 ambiguous frames. Sound recovered 21 additional proposals over the picture-only experiment. Those research proposals stay outside the quality metrics.

## December 21, 2026

### Both audio-enabled crates are available

[FrameAlign 0.3.0-alpha.9-bridge.12](https://crates.io/crates/framealign/0.3.0-alpha.9-bridge.12) · [FFmpeg PHAlign 0.1.0-alpha.5](https://crates.io/crates/ffmpeg-phalign/0.1.0-alpha.5) · [CLI sources](https://github.com/groovybits/framealign/blob/7d5d48b832463943b547c349255408aec2ddcd09/CRATE.md) · [Filter sources](https://github.com/groovybits/ffmpeg-phalign/blob/0981b6b36eb3594bfc217462cfe1cc549d4d50e1/CRATE.md) · [Previous changelog](https://github.com/groovybits/framealign/commit/62405b229a916382bb806ee3d1582edbc6457669)

Both registry checksums matched the verified packages. A fresh Cargo install and a separate Rust consumer recovered all 119 pairs of the generated edit in both orders. Native PHAlign and the Rust adapter passed all 12 combinations of filter, metric and direction. [Audio checks](https://github.com/groovybits/ffmpeg-phalign/blob/0981b6b36eb3594bfc217462cfe1cc549d4d50e1/test_audioalign.py) also passed with the registry CLI. Cargo leaves FFmpeg unchanged. Build the patched executable separately for the filters.

## December 20, 2026

### Bridge.12 adds optional audio alignment and relative A/V timing

[CLI and repeat research](https://github.com/groovybits/framealign/blob/43bd22f5d0003c923c0f7919eaceef6b473cfd98/AUDIO.md) · [FFmpeg graphs](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/AUDIO.md) · [Fingerprint matching](https://github.com/groovybits/framealign/blob/43bd22f5d0003c923c0f7919eaceef6b473cfd98/fingerprints.rs) · [Generated audio tests](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/test_audioalign.py) · [Fresh blend controls](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/test_phase_motion.py) · [Previous changelog](https://github.com/groovybits/framealign/commit/f695a69fe6722b02a7357de3b03ed16a73d64b32)

The research builds add `audioalign` and `avalign`. Timing uses at most 12 seconds of mono audio. Six AAC delays and 32 PCM delays were recovered in both directions. After a 200 ms deletion, acoustic anchors located the two offsets and the constant-delay check withheld its result. Picture scoring remains independent. [Additional motion tests](https://github.com/groovybits/ffmpeg-phalign/blob/0c3cae55c67f82d3e70e29184126ca17e893f970/NEIGHBOR-PHASE.md#follow-up-on-other-motion) exposed a limitation of the offline blend warning. It missed all 59 modified pictures admitted on those fixtures. The initial crates.io releases are unchanged.

### Checking where a half-rate blend ends

[Study and instructions](https://github.com/groovybits/ffmpeg-phalign/blob/4ba7b14c503e8a83dd1d5c4ebdbdb2be5018da22/NEIGHBOR-PHASE.md) · [Rust probe](https://github.com/groovybits/framealign/blob/3aa4dcce401bdff5cda999c20793aca1d8ae1190/neighbor_phase.rs) · [Generated comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/4ba7b14c503e8a83dd1d5c4ebdbdb2be5018da22/test_neighbor_phase.py) · [Measurements](https://github.com/groovybits/ffmpeg-phalign/blob/4ba7b14c503e8a83dd1d5c4ebdbdb2be5018da22/neighbor-phase.json) · [Independent recount](https://github.com/groovybits/ffmpeg-phalign/blob/4ba7b14c503e8a83dd1d5c4ebdbdb2be5018da22/verify_neighbor_phase.py) · [Previous changelog](https://github.com/groovybits/framealign/commit/57f08f8c2a9736bfba9c4ec043451cedc03e0519)

In two H.264 examples, warnings persisted for two pictures after an edit ended. Requiring five consecutive scored positions to agree flagged 27 of 62 modified pictures and zero correct ones across 60 generated comparisons. Related panning patterns account for 26 of those 27 findings. The check stays offline. The CLI, FFmpeg filters and quality maps are unchanged.

### Bridge.11 traces uncertain offsets and half-rate sampling

[Methods and limits](https://github.com/groovybits/ffmpeg-phalign/blob/61420b888de96949eed6630612c0d2abe6bf672c/GAP-TRACE.md) · [Rust search](https://github.com/groovybits/framealign/blob/bd35e5d2eec6192c0db0a70baea6222651fa839d/trace.rs) · [Build the pair](https://github.com/groovybits/ffmpeg-phalign/blob/61420b888de96949eed6630612c0d2abe6bf672c/BRIDGE.md#reproduce-the-build) · [Video checks](https://github.com/groovybits/ffmpeg-phalign/blob/61420b888de96949eed6630612c0d2abe6bf672c/test_gap_trace.py) · [Maps](https://github.com/groovybits/ffmpeg-phalign/blob/61420b888de96949eed6630612c0d2abe6bf672c/gap-trace.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/61420b888de96949eed6630612c0d2abe6bf672c/verify_gap_trace.py) · [VMAF isolation test](https://github.com/groovybits/ffmpeg-phalign/blob/61420b888de96949eed6630612c0d2abe6bf672c/test_trace_vmaf.py) · [Previous changelog](https://github.com/groovybits/framealign/commit/ce1548ffb277a73d8a4780e08d1bf5cd9cf5feb4)

The research CLI adds `--trace-gaps` and the Rust-backed filter adds `trace_gaps=1`. Both leave the scored map unchanged. Twelve clean half-rate conversions produced 216 additional correct timing suggestions. Eight conversions with weak blends produced 34 suggestions on altered pictures. The 86 generated tests include both input orders, scene changes, holds and replays. In a separate check after a 112-frame insertion, all 42 hints stayed outside the seven scored pairs and every VMAF sample stayed identical. Native PHAlign and the published Cargo packages are unchanged.

### Finding weak edits outside the strongest motion tile

[Study and instructions](https://github.com/groovybits/ffmpeg-phalign/blob/81a3c716a89dfc7656cfa6d34cfca7096b96b1e9/PATCH-MOTION.md) · [Rust probe](https://github.com/groovybits/framealign/blob/f2910342c93cb26876c1af2abe65c03f09bee9c4/patch_motion.rs) · [Video test](https://github.com/groovybits/ffmpeg-phalign/blob/81a3c716a89dfc7656cfa6d34cfca7096b96b1e9/test_patch_motion.py) · [Generated results](https://github.com/groovybits/ffmpeg-phalign/blob/81a3c716a89dfc7656cfa6d34cfca7096b96b1e9/patch-motion.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/81a3c716a89dfc7656cfa6d34cfca7096b96b1e9/verify_patch_motion.py) · [Sample locations](https://github.com/groovybits/ffmpeg-phalign/blob/81a3c716a89dfc7656cfa6d34cfca7096b96b1e9/patch_coverage.py) · [Previous release notes](https://github.com/groovybits/framealign/commit/189fd7dc9373d9ce22b8b48a994b78e6b3c980d7)

In one compressed pointer test the 32 × 32 grid hid all 32 changed samples. At a different quality the 128 × 72 grid retained 34 changed samples, all outside the strongest tile. Seven correct gap proposals across 30 comparisons came from a single repeated shuttle position. The same rule passed ten wrong comparisons in a separate slow-motion test. This offline experiment leaves the CLI, both FFmpeg filters and released packages unchanged.

### Aligning video before VMAF

[Release with video and inputs](https://github.com/groovybits/ffmpeg-phalign/releases/tag/v0.1.0-alpha.3) · [FFmpeg commands](https://github.com/groovybits/ffmpeg-phalign/blob/d27498a12d40538e8653872e1af95dcb637e0ba8/VMAF-DEMO.md) · [Run the test](https://github.com/groovybits/ffmpeg-phalign/blob/d27498a12d40538e8653872e1af95dcb637e0ba8/vmaf_demo.py) · [Frame map](https://github.com/groovybits/ffmpeg-phalign/blob/d27498a12d40538e8653872e1af95dcb637e0ba8/vmaf-frames.csv) · [Scores](https://github.com/groovybits/ffmpeg-phalign/blob/d27498a12d40538e8653872e1af95dcb637e0ba8/vmaf-summary.json)

Christi Kennedy at Ensomnia Labs published [framealign 0.3.0-alpha.9-bridge.10](https://crates.io/crates/framealign/0.3.0-alpha.9-bridge.10) and [ffmpeg-phalign 0.1.0-alpha.2](https://crates.io/crates/ffmpeg-phalign/0.1.0-alpha.2). A fresh registry consumer matched the standalone CLI and the Rust filter on the 119-pair test. All 12 graph runs passed, including native PHAlign and both input orders.

The PHAlign 0.1.0-alpha.3 source preview adds a second, six-second test with a cut, eight missing pictures and two black inserts of four pictures each. Both filters found 136/136 shared pictures, with zero wrong pairs in both orders. Mean VMAF was 42.33 on all 144 timestamp pairs, 44.80 on the 136 surviving delivery frames by timestamp and 98.12 on those same pictures after alignment. Every aligned score agreed with the independent edit list. This release changes the demonstration and verification, leaving the matching rules unchanged.

### Preliminary Rust packages

[FrameAlign 0.3.0-alpha.9-bridge.10](https://github.com/groovybits/framealign/blob/f10a966443c61954730ba9eaac0fd1299277be08/CRATE.md) packages the standalone CLI and a Rust library under LGPL-2.1-or-later. The library accepts decoded thumbnails and timestamps for up to 2,048 pictures per input. [ffmpeg-phalign 0.1.0-alpha.2](https://github.com/groovybits/ffmpeg-phalign/blob/ef7ade0374f5eaa40db005c3d20a4abaebd1a085/CRATE.md) builds filter graphs and reads the resulting pairs.

[Run the package comparison](https://github.com/groovybits/ffmpeg-phalign/tree/main/crate-test). On one generated edit the CLI, Rust library and both filters recovered all 119 shared pictures in either input order. Both filters preserved the original timestamps in their pair logs across all 12 SSIM, PSNR and VMAF runs. The matching rules are unchanged.

### Measuring blended frames and repeated brightness

[Generated comparisons and commands](https://github.com/groovybits/ffmpeg-phalign/blob/677ea58acb6068491419aa83124c48af045d7cce/BLEND-METRICS.md) · [Rust diagnostic](https://github.com/groovybits/framealign/blob/b5b31b7db8786d3609ee67b77a1dd3e0415867d7/repeated_detail.rs)

FrameAlign and its FFmpeg filter matched all 48 original positions and skipped 48 inserted blends in a 24 to 48 fps test. The same inserted pictures scored 37.40 dB PSNR against the intended blend and 16.63 dB against withheld motion. In 54 separate color tests, the final experimental screen kept 518 correct pairs and 12 blends, all on lossless inputs. No proposals entered the matcher or quality scores.

### Testing recovery between two matched frames

[Results and commands](https://github.com/groovybits/ffmpeg-phalign/blob/72b659f197a0a3472308fe9db7de09b4e0251625/GAP-ORDERS.md) · [Gap test](https://github.com/groovybits/ffmpeg-phalign/blob/72b659f197a0a3472308fe9db7de09b4e0251625/test_gap_orders.py) · [Video comparison](https://github.com/groovybits/ffmpeg-phalign/blob/72b659f197a0a3472308fe9db7de09b4e0251625/test_gap_visibility.py) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/72b659f197a0a3472308fe9db7de09b4e0251625/verify_gap_orders.py)

Across 226 generated comparisons, requiring a complete run to pass the timing, color and motion checks left one correct and one wrong proposal. A separate one-frame 5% blend and its clean control produced identical H.264 video at CRF 28 in one case. The lossless encode preserved the change. All proposals remain outside scoring. Bridge.10 is unchanged.

### Screening color timing conflicts in bridge.10

[Source tag](https://github.com/groovybits/framealign/tree/v0.3.0-alpha.9-bridge.10) · [Rust check](https://github.com/groovybits/framealign/blob/b69a9d5f463921c512003643d6dd0f3ef166b40c/chroma.rs) · [Paired FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/blob/88b55af576725161e899a1862fdd13e76a4a2f57/BRIDGE.md) · [Study and test commands](https://github.com/groovybits/ffmpeg-phalign/blob/88b55af576725161e899a1862fdd13e76a4a2f57/CHROMA-GUARD.md) · [Generated maps](https://github.com/groovybits/ffmpeg-phalign/blob/88b55af576725161e899a1862fdd13e76a4a2f57/chroma-guard.json) · [Independent recount](https://github.com/groovybits/ffmpeg-phalign/blob/88b55af576725161e899a1862fdd13e76a4a2f57/verify_chroma_guard.py)

Enable `--guard-chroma` or `guard_chroma=1` to withhold persistent color timing conflicts before scoring. Across the previous 168 comparisons the check removed 471 of 3,024 wrong pairs, including 231 of 253 when a single color plane moved. Another 30 compressed comparisons covered moving graphics and spatial offsets. Across all 198, wrong pairs fell from 3,408 to 2,577, retaining all 3,707 correct pairs and 78 ambiguous copies. Both settings missed 3,137 of 6,844 eligible pairs. All changes came from 14 opposite-tick cases. Both input orders and both Rust paths agreed. Native PHAlign and the default settings are unchanged.

### Checking color motion independently of brightness

[Study and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/blob/e0005e706e9bdb49bdd5c361481d5164d4a293be/CHROMA-MOTION.md) · [Rust diagnostic](https://github.com/groovybits/framealign/blob/52783355dc7aedee23a2734f37d8cbb44c342a91/chroma_probe.rs) · [Generator](https://github.com/groovybits/ffmpeg-phalign/blob/e0005e706e9bdb49bdd5c361481d5164d4a293be/test_chroma_motion.py) · [Votes and maps](https://github.com/groovybits/ffmpeg-phalign/blob/e0005e706e9bdb49bdd5c361481d5164d4a293be/chroma-motion.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/e0005e706e9bdb49bdd5c361481d5164d4a293be/verify_chroma_motion.py)

The diagnostic flagged 248 of 256 wrong opposite-tick pairs when both chroma planes moved under steady luma. It flagged none of 253 when only one plane moved. A separate recovery test proposed 302 wrong pairs on 5% mixtures. No scoring changes.

### Combining whole frames, regions and YUV differences

[Study and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/blob/0b504e6e889093eed9f0797b8b59fafce6bc93af/REGION-FUSION.md) · [Rust diagnostic](https://github.com/groovybits/framealign/blob/4d8515864ef739c074c7f9066bf50973ac3336e2/region_probe.rs) · [Generator](https://github.com/groovybits/ffmpeg-phalign/blob/0b504e6e889093eed9f0797b8b59fafce6bc93af/test_region_fusion.py) · [Votes and maps](https://github.com/groovybits/ffmpeg-phalign/blob/0b504e6e889093eed9f0797b8b59fafce6bc93af/region-fusion.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/0b504e6e889093eed9f0797b8b59fafce6bc93af/verify_region_fusion.py)

Adding whole-frame and motion-selected distances proposed 326 correct, 585 wrong and two repeated pairs across 102 comparisons. A separate color test found 202 correct and nine wrong proposals using whole-picture YUV differences where Y alone found no correct pairs. The probe makes no changes to scoring.

### Testing regional fingerprints on ambiguous frames

[Study and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/blob/bd441a6b7c2097da49b62cae27e4f8afe9b2ea43/REGIONS.md) · [Rust diagnostic](https://github.com/groovybits/framealign/blob/6e242b4b6c9d9c277009b563738a4117262a961d/region_probe.rs) · [Generator](https://github.com/groovybits/ffmpeg-phalign/blob/bd441a6b7c2097da49b62cae27e4f8afe9b2ea43/test_regions.py) · [Votes and maps](https://github.com/groovybits/ffmpeg-phalign/blob/bd441a6b7c2097da49b62cae27e4f8afe9b2ea43/regions.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/bd441a6b7c2097da49b62cae27e4f8afe9b2ea43/verify_regions.py)

On 102 generated comparisons, choosing small regions by motion proposed 274 correct pairs the matcher had left unresolved. A wider whole-frame fingerprint found 193. After checking nearby motion and a matching offset, 51 correct and 36 wrong proposals remained. All 36 errors involved blends. The experiment stays outside scoring.

### Testing recovery at the end of a clip

[Experiment and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/blob/40134d477c20a09a864c03676de7d8aac42e10c2/TAIL-PROBE.md) · [Rust diagnostic](https://github.com/groovybits/framealign/blob/7cc1d8e0787a41df809ddee0bb23630a57433065/tail_probe.rs) · [Generator](https://github.com/groovybits/ffmpeg-phalign/blob/40134d477c20a09a864c03676de7d8aac42e10c2/test_tail_probe.py) · [Frame maps](https://github.com/groovybits/ffmpeg-phalign/blob/40134d477c20a09a864c03676de7d8aac42e10c2/tail-probe.json) · [Decoded evidence](https://github.com/groovybits/ffmpeg-phalign/blob/40134d477c20a09a864c03676de7d8aac42e10c2/tail-visibility.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/40134d477c20a09a864c03676de7d8aac42e10c2/verify_tail_probe.py)

A bounded motion check proposed two correct pairs and no errors in the first 68 generated comparisons. A targeted test then exposed 14 false proposals, six on clips that decoded identically to a clean transcode. The probe stays separate from the shared frame map. No scoring or default changes.

### Predicting local shifts from neighboring frames

[Experiment and reproduction steps](https://github.com/groovybits/ffmpeg-phalign/blob/017585e2346387c7a0eb0691ea671c30fceae502/LOCAL-DELAY.md) · [Rust probe](https://github.com/groovybits/ffmpeg-phalign/blob/017585e2346387c7a0eb0691ea671c30fceae502/local_delay.rs) · [Generator](https://github.com/groovybits/ffmpeg-phalign/blob/017585e2346387c7a0eb0691ea671c30fceae502/test_local_delay.py) · [Frame maps](https://github.com/groovybits/ffmpeg-phalign/blob/017585e2346387c7a0eb0691ea671c30fceae502/local-delay.json) · [Recount](https://github.com/groovybits/ffmpeg-phalign/blob/017585e2346387c7a0eb0691ea671c30fceae502/verify_local_delay.py)

The new Rust diagnostic estimates a local shift from two groups of neighboring frames and tests it on three separate groups. Requiring three consecutive warnings caught 34 of 1,194 incorrect full-length blend matches in 70 generated comparisons, including 16 on a new scene. It missed every 5% blend under that rule. No change to accepted pairs or defaults.

### Testing a graphic that moves faster than the background

[Study and test commands](https://github.com/groovybits/ffmpeg-phalign/blob/7c600142f78513a4097762068b7a434737da92bf/TWO-CLOCKS.md) · [Generator](https://github.com/groovybits/ffmpeg-phalign/blob/7c600142f78513a4097762068b7a434737da92bf/test_two_clocks.py) · [Source IDs and decisions](https://github.com/groovybits/ffmpeg-phalign/blob/7c600142f78513a4097762068b7a434737da92bf/two-clocks.json) · [Independent recount](https://github.com/groovybits/ffmpeg-phalign/blob/7c600142f78513a4097762068b7a434737da92bf/verify_two_clocks.py)

In 56 generated comparisons, the standalone and FFmpeg paths agreed on 945 of 1,264 eligible pairs. They also accepted 1,055 wrong and 27 ambiguous pairs, mostly errors on blends. Native PHAlign found 882 eligible pairs with 1,391 wrong and 11 ambiguous. Checking a small moving region caught 38 of 93 wrong pairs on alternating ticks but missed all the blends. The experiment stays outside the matcher. These stress tests use a different set of clips from the replay study.

### Withholding competing replays in bridge.9

[Source prerelease](https://github.com/groovybits/framealign/releases/tag/v0.3.0-alpha.9-bridge.9) · [Rust code](https://github.com/groovybits/framealign/blob/ecd5b6006549ad84918df5dfd92e2050d0aef7ec/replay.rs) · [Paired FFmpeg build](https://github.com/groovybits/ffmpeg-phalign/blob/73609130235376b47df770274174287d3da5871e/BRIDGE.md) · [Study and test commands](https://github.com/groovybits/ffmpeg-phalign/blob/73609130235376b47df770274174287d3da5871e/REPLAYS.md) · [Edit maps](https://github.com/groovybits/ffmpeg-phalign/blob/73609130235376b47df770274174287d3da5871e/replay-results.json)

Use `--guard-replays` or `guard_replays=1` to withhold a pair when either input contains a competing run. On 58 generated comparisons, the share of accepted pairs with a unique correct source rose from 93.88% to 99.17%. The check withheld 238 of 273 ambiguous pairs and kept all 4,187 correct ones. Both settings missed 81 of 4,268 unique pairs. Both input orders agreed on positions, distances, timestamps and cadence. The test also compared the decoded YUV bytes. Defaults and native PHAlign are unchanged.

### Recovering a deletion and a hold together

[Timing experiment and rerun commands](https://github.com/groovybits/ffmpeg-phalign/blob/60fef29e008c274faa1ac2c10d29ec8ba1cdfd3c/COMPOUND.md) · [Counts](https://github.com/groovybits/ffmpeg-phalign/blob/60fef29e008c274faa1ac2c10d29ec8ba1cdfd3c/compound-totals.json) · [Verifier](https://github.com/groovybits/ffmpeg-phalign/blob/60fef29e008c274faa1ac2c10d29ec8ba1cdfd3c/verify_compound.py)

In 260 generated comparisons, a bounded Rust diagnostic found 22 additional deletion events and resolved or withheld four wrong timing estimates. It located 159 of 1,046 events with zero observed wrong calls and no previously correct timing lost. The final 20 comparisons use one held-out scene. Exact picture matches and both filters are unchanged.

### Hard cuts and repeated shots

[Scene report and offline viewer](https://github.com/groovybits/framealign/blob/2babddc4444146a2c67f782b36a7a01033057fb1/SCENES.md) · [FFmpeg build and tests](https://github.com/groovybits/ffmpeg-phalign/blob/0f49e0b8e15001bdb869f0a24a6d7e1099afdd89/SCENES.md) · [Recorded counts](https://github.com/groovybits/ffmpeg-phalign/blob/0f49e0b8e15001bdb869f0a24a6d7e1099afdd89/scene-results.json) · [Generated edit lists](https://github.com/groovybits/ffmpeg-phalign/blob/0f49e0b8e15001bdb869f0a24a6d7e1099afdd89/scene_inputs.py)

FrameAlign [bridge.8](https://github.com/groovybits/framealign/tree/v0.3.0-alpha.9-bridge.8) adds optional hard cuts, recurring shots and possible extra intervals. Use `--scenes` on one or two inputs, or `scenes=1` with the paired Rust-backed FFmpeg filter. The native filter and the default pair decisions are unchanged.

Across 16 generated comparisons the detector located 60 of 60 authored cuts with no extra cuts. Recurrence flagged all 80 ambiguous copy pairs and no uniquely correct pair. The alternating-frame control linked the same scene even though the inputs shared no frames. Filling equal-length scenes at a fixed offset would have added two correct positions and 36 incorrect ones. The matcher keeps this evidence separate. The study is small and uses repeated scene families.

Reproduce with [the pinned Rust build](https://github.com/groovybits/ffmpeg-phalign/blob/0f49e0b8e15001bdb869f0a24a6d7e1099afdd89/BRIDGE.md#reproduce-the-build) and [the test command](https://github.com/groovybits/ffmpeg-phalign/blob/0f49e0b8e15001bdb869f0a24a6d7e1099afdd89/SCENES.md#reproduce).

### Checking the location and length of a missing run

[Did one frame disappear?](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/CUT-BOUNDARY.md) · [Rust probe](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/cut_boundary.rs) · [Generate tests](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/test_cut_boundary.py) · [200 result maps](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/cut-boundary.jsonl) · [Totals](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/cut-totals.json)

Three deleted pictures and two repeats can look like one deletion. On 992 generated events, adjacent matches located 108. Checking nearby alternatives kept 14 additional correct locations and rejected 32 wrong proposals at a cost of one correct location. In total 122 events were located, none misplaced and 870 left open. The Rust CLI and FFmpeg filter agreed in both orders, missing 6,681/14,312 eligible pairs and accepting 80 wrong among 7,711. The diagnostic changed no exact pairs and lost none. Keep it separate from quality scoring.

[Research commit](https://github.com/groovybits/ffmpeg-phalign/commit/42a6242e8ce08740cbab4c308ef83b34a915227e) · [Previous entry](https://github.com/groovybits/framealign/commit/e735f62455a986d39b64bd9f47869da96eac8d08)

Check the recorded results with Git and Python 3.10 or newer. The study includes full rerun commands and prerequisites for Rust, NumPy, FFmpeg, libx264 and ffprobe.

```sh
git clone https://github.com/groovybits/ffmpeg-phalign.git cut-boundary-tests
git -C cut-boundary-tests switch --detach 42a6242e8ce08740cbab4c308ef83b34a915227e
cd cut-boundary-tests
python3 -B verify_cut_boundary.py cut-boundary.jsonl
```

### Tracing frame rate and bit depth through FFmpeg

[Which pictures survived?](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/SAMPLE-RELATIONS.md) · [Rust comparator](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/sample_relation.rs) · [16 generated tests](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/test_sample_relation.py) · [Per-frame results](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/sample-relations.json) · [OpenCV check](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/test_opencv_hash.py)

On a 10-bit to 8-bit FFmpeg conversion, truncation and rounding explained 0/60 pictures. A repeating 2 × 2 quantization pattern explained all the samples. Three independent rate-only decodes confirmed all 180 proposed source positions. The millisecond clock kept source frames 0, 2, 5, 6, 8, 11 and so on. An exact 1/60 clock kept all evens. After three separate single-bit edits, the cadence predicted the three missing times while sample comparison withheld all three links.

Five other rate tests located all 188 interior skips and 72 repeats. The H.264 control had no sample links. On identical thumbnails, all 4,608 generated Rust Mean64 and OpenCV PHash fingerprints agreed. Changing the resizing method changed 113/128 gradient hashes. OpenCV remains an optional test dependency. This short-clip diagnostic leaves both front ends, quality scores and defaults unchanged.

[Research commit](https://github.com/groovybits/ffmpeg-phalign/commit/2433a5d9196ecb3c1570cfa18d9c67aea194ab38) · [Previous entry](https://github.com/groovybits/framealign/commit/ac41b1d7fbc151d711bb52d2ed39f05b28310ac6)

Check the recorded results with Git and Python 3.10 or newer. The study includes the full commands to recreate the media, inspect your own clips and repeat the optional OpenCV comparison.

```sh
git clone https://github.com/groovybits/ffmpeg-phalign.git sample-relation-tests
git -C sample-relation-tests switch --detach 2433a5d9196ecb3c1570cfa18d9c67aea194ab38
cd sample-relation-tests
python3 -B verify_sample_relation.py sample-relations.json opencv-oracle.json
```

### Timing a half-rate stream with a short window

[Timing with nine groups](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/PHASE-WINDOW.md) · [Rust code](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/phase_window.rs) · [140 generated comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/test_phase_window.py) · [Recorded results](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/phase-window.json)

Which half of a 60 fps stream survived conversion to 30 fps? We ran both phases through the shared Rust matcher with four future groups. Comparing both center pictures removed three wrong timings at a cost of eight correct timings. The probe located 2,269/4,000 time positions, missed 1,731 and made zero timing errors among those proposals. It abstained on all 40 unrelated or incompatible-clock comparisons. Of the proposed times, 474 landed on blends.

Both front ends agreed on their original frame maps. Across the 100 compatible comparisons the original matcher missed 2,823/3,180 eligible pairs and accepted 77 wrong out of 434. The timing diagnostic added and removed zero exact pairs. It remains outside the quality measurement path. The released filter still buffers both inputs.

[Research commit](https://github.com/groovybits/ffmpeg-phalign/commit/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287) · [Previous entry](https://github.com/groovybits/framealign/commit/d6c49f08a5c8afcec0025ffc33428be8eb710de9)

Check the stored counts with Git and Python 3.10 or newer. The linked study includes the full build and rerun with Rust, NumPy, FFmpeg, ffprobe and libx264.

```sh
git clone https://github.com/groovybits/ffmpeg-phalign.git phase-window-tests
git -C phase-window-tests switch --detach f715e0875b7e16a528dbce3fc1d8b7ede6cd7287
cd phase-window-tests
python3 -B verify_phase_window.py phase-window.json
```

### Searching both sampling phases

[Two-to-one sampling](https://github.com/groovybits/ffmpeg-phalign/blob/c2f810a3024c70ba6ce21eda32f84e2c22c9a104/STRIDE.md) · [Motion across regions](https://github.com/groovybits/ffmpeg-phalign/blob/c2f810a3024c70ba6ce21eda32f84e2c22c9a104/TILE-MOTION.md) · [Compression and picture identity](https://github.com/groovybits/ffmpeg-phalign/blob/c2f810a3024c70ba6ce21eda32f84e2c22c9a104/RESIDUAL.md)

We tried both sampling phases on 40 clean generated comparisons. The baseline found 257/1,600 pairs. The two extra searches proposed another 1,150 correct pairs and zero wrong ones. Adding a single 5% blend per clip exposed 29 additional wrong matches. Use the proposals to study timing. Keep them out of fidelity measurements.

A separate five-position motion warning flagged 44 of 1,319 wrong pairs and zero of 4,501 correct pairs across 120 comparisons, all 44 in two scene families. In a small-edit test, nine of 108 distinct changed inputs decoded identically to their controls over all 80 pictures. The studies overlap. Neither the numbers nor the encoder settings represent an overall accuracy rate.

The standalone CLI and the Rust-backed FFmpeg filter agreed in both orders. The experimental rules run offline in Python. Bridge.7 and its defaults are unchanged.

[Motion and equality tests](https://github.com/groovybits/ffmpeg-phalign/commit/b1319b30efbdf49bb16abf0cdde00d8437b28815) · [Regional warnings and cadence](https://github.com/groovybits/ffmpeg-phalign/commit/ee5c10376ef9e3e099d1005fde192b3fcfb744bb) · [Phase search](https://github.com/groovybits/ffmpeg-phalign/commit/c2f810a3024c70ba6ce21eda32f84e2c22c9a104) · [Previous research entry](https://github.com/groovybits/framealign/commit/cac594ed3b6e69d13e2019e0ebbd85685d690d68)

Start in an empty directory. Follow the build instructions in each study. The last command below checks the recorded pairs without compiling the matcher.

```sh
git clone https://github.com/groovybits/ffmpeg-phalign.git phase-tests
git -C phase-tests switch --detach c2f810a3024c70ba6ce21eda32f84e2c22c9a104
cd phase-tests
python3 -B verify_stride.py residual-results/stride.json residual-results/tile-cadence.json
```

### When blending starts again

[Blend and compression study](https://github.com/groovybits/ffmpeg-phalign/blob/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e/BLEND-GRID.md) · [Restart and alternating-frame tests](https://github.com/groovybits/ffmpeg-phalign/blob/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e/RESTART.md) · [Per-pair evidence](https://github.com/groovybits/ffmpeg-phalign/blob/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e/blend-restart.json)

The Rust CLI and FFmpeg adapter agreed in both orders. The 48-encode H.264 comparison varied blend strength independently from compression. With no blending, the matcher recovered 556/640 pictures at CRF 31 and 236/640 at CRF 39, with zero wrong pairs in both groups. The set includes 32 encodes from the earlier study.

We traced three lost matches to motion votes from earlier blended pictures. Discounting those votes recovered the three pairs. When blending restarted after a pause, the experiment increased wrong acceptances from 22 to 33 of 60 restart positions. We rejected the change. In separate timing controls, bridge.7 accepted zero pairs in 30 opposite-phase comparisons and recovered 400/400 on ten positive controls. These are generated examples. No matcher or default changed.

[48-encode comparison](https://github.com/groovybits/ffmpeg-phalign/commit/c4e5651867771b9bea4b216c09f1419588d92cdb) · [Restart controls](https://github.com/groovybits/ffmpeg-phalign/commit/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e) · [Previous research entry](https://github.com/groovybits/framealign/commit/6b691781845ee629d58818763e8a2ef62b1c776a)

To reproduce, start with a clean directory and follow the build instructions in the two linked studies at the revision below.

```sh
git clone https://github.com/groovybits/ffmpeg-phalign.git pause-tests
git -C pause-tests switch --detach 3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e
cd pause-tests
```

### Matches after a blend

[441fe65](https://github.com/groovybits/ffmpeg-phalign/commit/441fe65f98d59943f50099389142d168e8704bca) added the [generated scenes](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/tail_scenes.py), [decoded-frame controls](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/test_tail_context.py) and [downstream quality checks](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/test_tail_metrics.py). [387f5e9](https://github.com/groovybits/framealign/commit/387f5e9a051833990ae0b736c4feb0f924dae8d6) linked the earlier source prerelease to its paired build.

[Study and commands](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/TAIL-CONTEXT.md) · [Per-frame evidence](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/tail-context.json) · [Metric checks](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/paired-tail-metrics.json) · [Engineering note](https://ensomnia.net/lab/news/after-the-blend/)

We crossed the decoded beginnings and endings of generated clips. On 11 comparisons, ordinary H.264 compression changed all 121 frames after the last blend. Forcing a keyframe at position 69 made all 121 frames byte-identical between the clean and edited copies. The earlier pictures still changed three match decisions. On the eight new edited comparisons the forced keyframe gained seven valid ending pairs and lost four.

The shared Rust CLI and FFmpeg filter agreed in both directions. Across 12 fixed encodes Rust missed 8/732 eligible pairs and accepted 86 wrong out of 810. Across 32 new encodes it missed 767/1,952 and accepted 136 wrong out of 1,321. All wrong matches involved blends. The scenes are synthetic and related. Keep bridge.7 unchanged and isolate which decisions depend on motion before the edit.

Native PHAlign missed 4/732 and accepted 212 wrong out of 940 on the fixed group. On the new group it missed 1,454/1,952 and accepted 60 wrong out of 558. Against native PHAlign, Rust gained two correct pairs and lost six on the fixed scenes. It gained 777 and lost 90 on the new scenes.

Use Python 3.10+, NumPy, FFmpeg with libx264 and FFV1, ffprobe, Rust, Make, a C compiler, curl, patch, tar and xz. From a clean directory, run the following with a regular FFmpeg on PATH.

```sh
set -e
git clone --branch v0.3.0-alpha.9-bridge.7 https://github.com/groovybits/framealign.git tail-core
git clone https://github.com/groovybits/ffmpeg-phalign.git tail-tests
git -C tail-tests switch --detach 441fe65f98d59943f50099389142d168e8704bca
cargo build --manifest-path tail-core/Cargo.toml --release --offline --locked
cd tail-tests
sh build-bridge.sh ../tail-core > build-tail.log
FF=$(sed -n 's/^Research executable: //p' build-tail.log)
test -x "$FF"
python3 -B test_tail_context.py ../tail-core/target/release/framealign "$FF" run-context.json
python3 -B test_tail_metrics.py "$FF" run-context.json run-metrics.json
```

### Which version to use

- **Standalone baseline** — [v0.3.0-alpha.8](https://github.com/groovybits/framealign/releases/tag/v0.3.0-alpha.8) at [f6822e2](https://github.com/groovybits/framealign/commit/f6822e2a07919aba4c91e1c2e9a83f7c19294de3). Through [81a3f73](https://github.com/groovybits/framealign/commit/81a3f732f99a17faf115a33eaed98af72646006e), `main` has the same matcher. The [intervening changes](https://github.com/groovybits/framealign/compare/f6822e2a07919aba4c91e1c2e9a83f7c19294de3...81a3f732f99a17faf115a33eaed98af72646006e) update the research log.
- **Shared Rust experiment** — [v0.3.0-alpha.9-bridge.7](https://github.com/groovybits/framealign/releases/tag/v0.3.0-alpha.9-bridge.7) at [4d86476](https://github.com/groovybits/framealign/commit/4d86476f08d5eec51bcb75e60a303fe0d1d35a11) on [research/ffmpeg-bridge](https://github.com/groovybits/framealign/tree/research/ffmpeg-bridge). The CLI and FFmpeg’s experimental `framealign` filter call one matcher. Build both from the paired revisions below. This source prerelease keeps the research matcher separate from the standalone baseline.
- **Native FFmpeg baseline** — [PHAlign v0.1.0-alpha.2](https://github.com/groovybits/ffmpeg-phalign/releases/tag/v0.1.0-alpha.2) at [6fd4051](https://github.com/groovybits/ffmpeg-phalign/commit/6fd40518c0208403f50d04fd8a8efe4ce74f7ff0) provides the separate `phalign` filter. It has its own matching logic and bounded look-ahead.

### Bridge.7 recovers more pictures after interruptions

Four consecutive frames that choose each other in both searches can move the search window after a gap. With two confirmed matches nearby, the matcher can also extend a run by at least two adjacent frames. Each proposed pair must pass checks for motion, competing copies and blends. The first version mistook two replayed pictures for unique matches after HEVC and VP9 compression. A check for a second plausible occurrence now withholds both proposals in those tests.

[Matcher design](https://github.com/groovybits/framealign/blob/4d86476f08d5eec51bcb75e60a303fe0d1d35a11/FFMPEG.md#sequence-recovery) · [Four-codec study](https://github.com/groovybits/ffmpeg-phalign/blob/816c98ebd8bbcfaa03e2701b96024f6291187b3c/SEQUENCE.md) · [Recorded counts and build hashes](https://github.com/groovybits/ffmpeg-phalign/blob/816c98ebd8bbcfaa03e2701b96024f6291187b3c/sequence-summary.json) · [Late replay test](https://github.com/groovybits/ffmpeg-phalign/blob/a9029d655d65533cffab89d6cea2bc9bf91afb12/test_late_replay.py)

| Candidate codec | Eligible | Bridge.6 correct | Bridge.7 correct | Gained | Missed | Wrong | Ambiguous copies |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| H.264 | 3,068 | 1,712 | 1,759 | 47 | 1,309 | 122 | 36 |
| HEVC | 3,068 | 2,043 | 2,067 | 24 | 1,001 | 128 | 42 |
| VP9 | 3,068 | 2,428 | 2,549 | 121 | 519 | 127 | 48 |
| AV1 | 3,068 | 2,461 | 2,530 | 69 | 538 | 126 | 48 |
| **Total** | **12,272** | **8,644** | **8,905** | **261** | **3,367** | **503** | **174** |

The 192 comparisons cover two generated scenes, 12 arrangements, two compression settings and four codecs. Source labels are assigned before encoding. An eligible picture occurs exactly once on each side. The test runs both input orders and counts the forward map once. The last three columns describe bridge.7.

- The 600-frame lead followed by a 30-frame interruption accounted for **119 of the 261 gains**. No previously correct pair was lost.
- Both versions accepted the same 503 wrong pairs and 174 ambiguous copies. Blends accounted for **499 of the 503 errors**. The 9,582 accepted pairs in bridge.7 include all three categories. Misses use the 12,272 eligible pairs as their denominator.
- These patterns helped refine the replay check. They cannot predict accuracy on unrelated footage. Equal CRF settings across codecs do not imply equal quality.
- In the separate [late replay experiment](https://github.com/groovybits/ffmpeg-phalign/blob/a9029d655d65533cffab89d6cea2bc9bf91afb12/SEQUENCE.md#a-late-replay-changes-all-80-earlier-decisions), the first 80 pictures matched with either 80 or 144 pictures available per input. Once all 240 were available, a replay made all 80 matches ambiguous. Both programs returned zero pairs. Even 64 frames of look-ahead could not establish uniqueness across this file.

### Earlier shared matcher changes

Each row pairs the Rust code with the FFmpeg study that used it. The studies include commands and recorded results. The suites differ, so compare versions within a row. All bridge versions here share the prefix `0.3.0-alpha.9-`.

| Version and Rust revision | FFmpeg revision and test | Change and observed tradeoff |
| --- | --- | --- |
| Bridge.6 · [ad7ccc6](https://github.com/groovybits/framealign/commit/ad7ccc64f85477c69cb983ea6348d89f459e7707) | [dff21f9 · Holds and skips](https://github.com/groovybits/ffmpeg-phalign/blob/dff21f96d9a4e401f22357db84f49030d4476e78/EXCURSION.md) | Checked for a brief change of offset hidden by a compensating edit. Across 648 comparisons, wrong identities fell from 8 to 3 and ambiguous copies from 22 to 4. Both builds missed 18,611 of 50,592 eligible pairs. |
| [Bridge.5](https://github.com/groovybits/framealign/tree/v0.3.0-alpha.9-bridge.5) · [c46df51](https://github.com/groovybits/framealign/commit/c46df51146070f40aafa4dcf42965feb8c00ad83) | [f34b1c6 · Small moving regions](https://github.com/groovybits/ffmpeg-phalign/blob/f34b1c6a36cdf40c12db9820516f5b7e918d6871/SPARSE.md) | Screened motion confined to small areas. Withheld 166 additional blends in 144 mixed comparisons without losing a correct pair. The adapter also fixed 11 of 48 hash distances that differed on a BT.709 control. |
| [Bridge.4](https://github.com/groovybits/framealign/tree/v0.3.0-alpha.9-bridge.4) · [e60505e](https://github.com/groovybits/framealign/commit/e60505e6440f8f7fab278726466e25d9b87f99ba) | [05ab6fb · Neighboring exposures](https://github.com/groovybits/ffmpeg-phalign/blob/05ab6fb820fe2d04331a8bdc9d56bc983020feab/EXPOSURE.md) | Tested each neighboring exposure separately. Withheld 179 additional blends without losing a correct pair. A keyframe control showed how compression differences can persist after a blend ends. |
| Bridge.3 · [e794deb](https://github.com/groovybits/framealign/commit/e794deb38888f806d0c6c35a91402205421cfd00) | [e057d33 · Motion context](https://github.com/groovybits/ffmpeg-phalign/blob/e057d33ab79eae671b8430f1515e647dd8f93f53/CONTEXT.md) | Compared motion on both sides and tested gaps between verified pairs. On 54 reference comparisons, wrong pairs fell from 3 to 1 at 3,248 correct. A separate 40-case set lost one correct match. |
| Bridge.2 · [ffb8a46](https://github.com/groovybits/framealign/commit/ffb8a46edb94822c28f3c635c6d1a491dbb7300f) | [1d7f7d5 · Texture and blends](https://github.com/groovybits/ffmpeg-phalign/blob/1d7f7d55aa4cf7e05db6cf7b8c788375d5a13bda/ACCURACY.md) | Added optional texture recovery and a regional motion check. On the 54 reference comparisons, correct pairs rose from 2,673 to 3,248 of 3,359 and wrong pairs fell from 99 to 3. The fresh challenge set still had 34 wrong pairs. |
| Bridge.1 · [7956890](https://github.com/groovybits/framealign/commit/795689021024ebe696d8d1747644d6ffc140ae19) | [9c47a7c · Shared engine](https://github.com/groovybits/ffmpeg-phalign/blob/9c47a7cf8af4c06c9484a9a818614590d0d3aa20/BRIDGE.md) | Added the Rust interface, distant search and timing evidence. On 11 generated gap and cadence cases, distant search raised matches from 510 to 870 of 870 with no incorrect pair. The broader 54-case test exposed errors. |

**Experiments kept separate.** The [motion-window study](https://github.com/groovybits/ffmpeg-phalign/blob/2c1d72ff2ae79ff6d74476012f4f80bf801b3338/MOTION-WINDOWS.md) used bridge.3. A proposed three-picture rule added 106 genuine pairs and 31 wrong pairs, all weak blends. It stayed out of the matcher. Earlier [phase review](https://github.com/groovybits/framealign/pull/1) reduced wrong accepts from 99 to 2 across 48 comparisons. On 16 further boundary tests it lost 13 genuine pairs and still accepted 18 wrong ones. This draft remains independent of both alpha.8 and the shared Rust branch.

### Standalone history

| Version | Change |
| --- | --- |
| 0.3.0-alpha.8 · [d897b78](https://github.com/groovybits/framealign/commit/d897b78caff62c8a983e416477563ae9ef64c48c) | Added optional blend checks, fixed-overlay recovery, sample range controls and interval tests. The five-second edit demo finds 119 shared frames and leaves two gaps. On the separate 24-comparison review, 1,419 of 1,575 eligible pairs matched and all 48 false accepts were blends. |
| 0.3.0-alpha.4 · [a2aecce](https://github.com/groovybits/framealign/commit/a2aeccea455e1f641a3a4b76b51d45bfaba9fb0f) | Separated timing evidence in quiet intervals from unique picture matches. Added mean-threshold hashing, a [hash audit](https://github.com/groovybits/framealign/blob/a2aeccea455e1f641a3a4b76b51d45bfaba9fb0f/HASH-AUDIT.md) and [streaming tests](https://github.com/groovybits/framealign/blob/a2aeccea455e1f641a3a4b76b51d45bfaba9fb0f/STREAMS.md). |
| 0.3.0-alpha.3 · [99c30c6](https://github.com/groovybits/framealign/commit/99c30c6afa7ebb3eb9e169b1db909049ae1e7a2f) | Used nearby motion to distinguish potential matches and added luma and chroma measurements. |
| 0.3.0-alpha.1 · [dd9ce09](https://github.com/groovybits/framealign/commit/dd9ce09cbc67f27e1fa453d8cc8e2d18207023da) | Added optional sequence matching, input controls and reproducible comparisons for edits and format changes. |
| 0.1.0 preview · [e9e1c14](https://github.com/groovybits/framealign/commit/e9e1c14a430ff4669ad7d26d6a47808ef41049b3) | Introduced moving-window matching, the frame and gap report, tests and a standalone HTML viewer. |

[Full main history](https://github.com/groovybits/framealign/commits/81a3f732f99a17faf115a33eaed98af72646006e/) · [Shared Rust history](https://github.com/groovybits/framealign/commits/4d86476f08d5eec51bcb75e60a303fe0d1d35a11/) · [FFmpeg adapter history](https://github.com/groovybits/ffmpeg-phalign/commits/a9029d655d65533cffab89d6cea2bc9bf91afb12/)

### Research notes on main

[7807929](https://github.com/groovybits/framealign/commit/7807929826687cacb28d8843200e84e2698430c5) collected the standalone, phase and FFmpeg experiments here with pinned commands and test results. The bridge.7 release packages the tested Rust revision without changing the default matcher.

- The [original demo credit](https://github.com/groovybits/framealign/commit/d733d8f70ec5c845e622436504354b1a6a48be18) and [development note](https://github.com/groovybits/framealign/commit/65b3059d86f153ba857ece04d8450fa1972ef459) preceded the [first accuracy report](https://github.com/groovybits/framealign/commit/c4523e1111ce6da1e37941a8b4b31481e6302684) and [short-blend regression](https://github.com/groovybits/framealign/commit/f6822e2a07919aba4c91e1c2e9a83f7c19294de3).
- Reports on the [shared engine](https://github.com/groovybits/framealign/commit/2c772b07441fc50fc2411457943c14b48ebf0880), [accuracy tradeoffs](https://github.com/groovybits/framealign/commit/7531194132f6fe75eae70ab9d13aff141ce0681b) and [motion context](https://github.com/groovybits/framealign/commit/b05b26a07e9e080c890ce6ae1491d90f182f6747) explain why the [motion-only proposals](https://github.com/groovybits/framealign/commit/6a213d868e60595edd9b6c0730805f261bc32d55) stayed experimental.
- The next tests covered [compression history](https://github.com/groovybits/framealign/commit/82702be29403620d7e50584068c0106473c80f29), [small moving regions](https://github.com/groovybits/framealign/commit/72c31914ada9fb4dd14844823adc7c9313645185), [short edits](https://github.com/groovybits/framealign/commit/c753dfc3642783ca8a49be99c0f8624dd685d8bd) and [sequence recovery](https://github.com/groovybits/framealign/commit/81a3f732f99a17faf115a33eaed98af72646006e).

## Reproduce the results

Use a fresh directory for each example and keep Python assertions enabled. The examples generate their own video. The recorded runs used FFmpeg 9.0.1. Encoder, decoder and library versions can affect the counts.

### Alpha.8 demo and blend review

Use Rust and Cargo, Python 3.10 or newer, NumPy and FFmpeg on `PATH` with `testsrc2`, FFV1 and libx264.

```sh
git clone https://github.com/groovybits/framealign.git baseline
cd baseline
git switch --detach f6822e2a07919aba4c91e1c2e9a83f7c19294de3
cargo test --offline --locked
cargo build --offline --locked --release --target-dir target
python3 -B motion.py target/release/framealign --generate demo
python3 -B review.py target/release/framealign
```

The demo asserts the exact 119-pair map in both directions. Open `demo/edits.json` in `FrameAlign.html` to inspect the drop at reference 27 and the black insert at candidate 77. The review prints **1,419 correct, 156 missed and 48 wrong** per direction. Compare with the [saved per-case counts](https://github.com/groovybits/framealign/blob/f6822e2a07919aba4c91e1c2e9a83f7c19294de3/holdout-results.json). The script automatically checks saved counts and wrong-pair samples only when the executable hash and FFmpeg version match.

### Bridge.6 versus bridge.7

The [sequence runner](https://github.com/groovybits/ffmpeg-phalign/blob/816c98ebd8bbcfaa03e2701b96024f6291187b3c/test_sequence.py) uses the previous and current CLIs plus the current Rust-backed FFmpeg filter. The [replay revision](https://github.com/groovybits/ffmpeg-phalign/blob/a9029d655d65533cffab89d6cea2bc9bf91afb12/SEQUENCE.md) adds a test and documentation to [816c98e](https://github.com/groovybits/ffmpeg-phalign/commit/816c98ebd8bbcfaa03e2701b96024f6291187b3c). The study runner, generator and adapter are unchanged. The commands use that later checkout so both tests run from one build.

In addition to the baseline tools, use FFmpeg with libx265, libvpx-vp9 and libsvtav1 for encoding, plus a C compiler, Make, pkg-config, libdav1d development files, curl, patch and tar with xz support. The [build script](https://github.com/groovybits/ffmpeg-phalign/blob/a9029d655d65533cffab89d6cea2bc9bf91afb12/build-bridge.sh) verifies the FFmpeg 9.0.1 source archive and builds an isolated executable. Keep the ordinary FFmpeg on `PATH` for generating the samples.

```sh
set -e
git clone https://github.com/groovybits/framealign.git core
git -C core switch --detach 4d86476f08d5eec51bcb75e60a303fe0d1d35a11
git -C core worktree add --detach ../prior ad7ccc64f85477c69cb983ea6348d89f459e7707
git clone https://github.com/groovybits/ffmpeg-phalign.git adapter
git -C adapter switch --detach a9029d655d65533cffab89d6cea2bc9bf91afb12
for source in prior core
do
    cargo build --manifest-path "$source/Cargo.toml" --offline --locked \
        --release --target-dir "$source/target"
done
cd adapter
OLD=../prior/target/release/framealign
CLI=../core/target/release/framealign
sh build-bridge.sh ../core --enable-parser=hevc,vp9,av1 \
    --enable-decoder=hevc,vp9,libdav1d --enable-libdav1d > build.log
FF=$(sed -n 's/^Research executable: //p' build.log)
test -x "$FF"
python3 -B test_late_replay.py "$CLI" "$FF"
for codec in h264 hevc vp9 av1
do
    python3 -B test_sequence.py "$OLD" "$CLI" "$FF" "run-$codec.json" \
        --codec "$codec" --check
done
```

The replay check prints **80, 80, 0**. For each codec, `--check` fails if the new matcher loses a correct pair, adds a wrong pair or accepts a new ambiguous copy. The runner also checks the candidate CLI against the filter in both input orders, including indices, hash distances, input timestamps and cadence steps. Agreement alone cannot establish accuracy.

**Compare the figures with the published results.** Stay in `adapter`. The following check compares every codec total and the combined counts with `sequence-summary.json`. It also counts gains on the long interruption. A run can pass `--check` but produce different totals on another encoder build.

```sh
python3 -B - <<'PY'
from collections import Counter
import json
from pathlib import Path

saved = json.loads(Path("sequence-summary.json").read_text())
total = Counter()
long_gap = 0
for key, label in (("h264", "H.264"), ("hevc", "HEVC"), ("vp9", "VP9"), ("av1", "AV1")):
    run = json.loads(Path(f"run-{key}.json").read_text())
    assert run["totals"] == saved["codecs"][label]["totals"], label
    total.update(run["totals"])
    long_gap += run["by_case"]["lead_600_insert_30"]["gained_correct"]
assert dict(total) == saved["totals"]
assert long_gap == 119
print(dict(total))
print("Gains on the long interruption", long_gap)
PY
```

### Separate motion phase experiment

Draft revisions include the [phase check](https://github.com/groovybits/framealign/commit/c2bd583567557ae8e3a2b65bf37b4e3f99b2eba3), [first comparison](https://github.com/groovybits/framealign/commit/af43f7b552e846c97f5652cbbf2ef9518d86fa1c) and [boundary tests](https://github.com/groovybits/framealign/commit/778bdc4cd7fa1faefe0e7a07e7598dfe0fcca8cf).

Run the two comparisons from the same draft revision. The first compares mixture and phase review. The second tests five- and 21-frame blends. The [48-case results](https://github.com/groovybits/framealign/blob/778bdc4cd7fa1faefe0e7a07e7598dfe0fcca8cf/phase-results.json) and [16 boundary cases](https://github.com/groovybits/framealign/blob/778bdc4cd7fa1faefe0e7a07e7598dfe0fcca8cf/phase-edges.json) retain the individual measurements.

```sh
git clone https://github.com/groovybits/framealign.git phase
cd phase
git switch --detach 778bdc4cd7fa1faefe0e7a07e7598dfe0fcca8cf
cargo build --offline --locked --release --target-dir target
python3 -B phase_review.py target/release/framealign --json run-phase.json
python3 -B phase_edges.py target/release/framealign --json run-edges.json
```

## Scope of the FFmpeg prototype

The shared filter waits for both inputs to end. It accepts fixed-size, limited-range 8-bit YUV420P and limits each input to 2,048 frames, with 268,435,456 pixels across both inputs. Its output clock enumerates pairs at the reference rate. Use the original input timestamps for timing analysis. An observed sampling pattern cannot establish picture identity or audio synchronization.

For future tests, report missing matches alongside wrong identities and ambiguous copies. Keep footage with no shared frames, repeated sequences, blends and changes of speed in the controls. Review the selected source pairs before using PSNR, SSIM or VMAF to assess an encode.

### December 20 documentation and test history

- [`9087b64`](https://github.com/groovybits/framealign/commit/9087b645de534f83dd8dae6b836111f9b78440b4) Document the preliminary library, CLI license and shared package test
- [`7f7630c`](https://github.com/groovybits/framealign/commit/7f7630cad98f93b8aced17bfc9134f12d8392d9f) Link the blend quality comparison and repeated brightness tests
- [`7ef4cab`](https://github.com/groovybits/framealign/commit/7ef4cabad52524b94bf7643b79aae7e06d5a2748) Link the short-gap recovery study and compressed video evidence
- [`daca7c7`](https://github.com/groovybits/framealign/commit/daca7c7367e8479fe576242d0e3bce6932d55065) Document bridge.10 color timing results and link the reproducible comparison
- [`495c4d7`](https://github.com/groovybits/framealign/commit/495c4d797236a7b16dad52cf5eed3cd62022d9f6) Link the chroma motion study and its single-plane limits
- [`66c735a`](https://github.com/groovybits/framealign/commit/66c735a055a3938b6b75c9c55b66e4a6b9f21320) Link color and combined fingerprint results with their limits
- [`0cadf21`](https://github.com/groovybits/framealign/commit/0cadf218b6e1b5021d2efe4bdf35dd5098fa9d63) Link the regional fingerprint study and reproducible edit maps
- [`5894fde`](https://github.com/groovybits/framealign/commit/5894fdee51c443b01f2a7b82f466b48136b02677) Link the tail recovery study and its decoded controls
- [`749abcc`](https://github.com/groovybits/framealign/commit/749abcc81fb55d973eddb8be6df68c0084310e91) Link the local delay diagnostic, generated blend controls and limits
- [`4f334ac`](https://github.com/groovybits/framealign/commit/4f334ac7bb76c5f8b3815af159852c34b08c7148) Link mixed-cadence measurements, limitations and reproducible tests
- [`bf8ee69`](https://github.com/groovybits/framealign/commit/bf8ee699f1411237f7bc55db8523723df39ad31d) Link bridge.9, replay accuracy results and reproducible tests
- [`6cfc87d`](https://github.com/groovybits/framealign/commit/6cfc87da79573af7f4fb55d5186007b37f5d40e0) Link the two-edit timing study and its generated controls
- [`0458d37`](https://github.com/groovybits/framealign/commit/0458d3726526ec1f3bab57dc3081a607596c0ccb) Index the bridge.8 scene tests and document the alternating-frame control
- [`f3f4ddf`](https://github.com/groovybits/framealign/commit/f3f4ddfefcaad31c474a160298f42a1f44caf737) Record cut location findings and alignment regressions

<details>
<summary>Additional research and documentation commits through December 21, 2026</summary>

* [a7ce244](https://github.com/groovybits/framealign/commit/a7ce24435712adf1c4f3027be37a71c63fc41856) · Link two-way splice evidence and document the limits of the research check
* [966bc43](https://github.com/groovybits/framealign/commit/966bc437f373718edfd17f86714fcb9ffcaf7547) · Document the shared crop and deletion endpoint results
* [b42ec50](https://github.com/groovybits/framealign/commit/b42ec501c9af31d2646c19bc57bef2e984259f40) · Link the shared broadcast geometry study and matching adapter
* [bc6e19f](https://github.com/groovybits/framealign/commit/bc6e19feb3560e73fa85d53db760030ab596652a) · Link the shared regional normalization evidence and blend regression
* [ff822f8](https://github.com/groovybits/framealign/commit/ff822f83f15e9cc282c01b95f6c9a6c48beb269d) · Link the Beta 1 native sources, measured coverage and reproduction steps
* [78dfd00](https://github.com/groovybits/framealign/commit/78dfd00a6041f7fcd6e7a92d3d7640131187e681) · Link published audio sources and pin both crates to the tested bridge.12 pair
* [96b78f5](https://github.com/groovybits/framealign/commit/96b78f5d0cb0825c139d2de99fd76942ff47ea1d) · Retain clean motion between independently verified blended exposures
* [bf1836d](https://github.com/groovybits/framealign/commit/bf1836d051a37999611fb9af6cfc54f02fc61812) · Require a majority of locked centers after clean transcode and restoration regressions
* [a772105](https://github.com/groovybits/framealign/commit/a77210520a3f6bd250872fc99d82cb6aa789b011) · Screen first-pass pairs with independent motion tracks and timestamp-aligned source neighbors
* [4395436](https://github.com/groovybits/framealign/commit/43954363be0936f36767cc2115b3414027d4edc0) · Screen initial pairs for local temporal mixtures after regional search
* [ea9bc7a](https://github.com/groovybits/framealign/commit/ea9bc7a2554d136e731d3229bd2f2c1be6ded9a7) · Screen retained neighbors in 3:2 cadence with local color motion and seven-picture checks
* [b233147](https://github.com/groovybits/framealign/commit/b233147e83f9d74f009f22f118a1d56526970d64) · Keep distinct microsecond timestamps on the internal regional decode pipe
* [2c3f716](https://github.com/groovybits/framealign/commit/2c3f71642492e4df8b54116d199ccf6f3492c711) · Check neighboring motion and 2:1 cadence before restoring regional pairs
* [af41b18](https://github.com/groovybits/framealign/commit/af41b18e48963e41108c8b245c71f23645575429) · Add opt-in reciprocal regional recovery with motion, chroma and fractional timing checks
* [48cda30](https://github.com/groovybits/framealign/commit/48cda30e3268074264cd409f2d78fef244dfbad4) · Retry distant gaps on completed files without re-decoding or displacing local pairs

</details>
