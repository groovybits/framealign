# FrameAlign research log

**Goal** — recover every uniquely identifiable pair without accepting a false match. A blend can land at the right time and still be the wrong picture. A repeated frame or a quiet interval can provide timing evidence without establishing a unique pair.

[Run the demo](README.md#run-the-five-second-demo) · [Open experiments](https://github.com/groovybits/framealign/pulls) · [Commit history](https://github.com/groovybits/framealign/commits/main/)

## How to read a result

The denominator is the number of eligible one-to-one correspondences defined before running the matcher. Count a match once after checking both input orders. Report misses and false accepts separately. A blend accepted inside an interval with no eligible pairs still counts as a false accept. Keep timing estimates, repeats, overlays and modified pictures visible in the analysis. Two directions can agree on the same mistake.

The main branch is a working research baseline. Record the question, a reproducible comparison, regressions and the decision. Use a branch or pull request when it helps review the experiment. Keep useful negative results here. A new experiment should be tested on fresh scenes as well as the existing regression cases.

## December 20, 2026 · Checking the location and length of a missing run

[Did one frame disappear?](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/CUT-BOUNDARY.md) · [Rust probe](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/cut_boundary.rs) · [Generate tests](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/test_cut_boundary.py) · [200 result maps](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/cut-boundary.jsonl) · [Totals](https://github.com/groovybits/ffmpeg-phalign/blob/42a6242e8ce08740cbab4c308ef83b34a915227e/cut-totals.json)

Three deleted pictures and two repeats can look like one deletion. On 992 generated events, adjacent matches located 108. Checking nearby alternatives kept 14 additional correct locations and rejected 32 wrong proposals at a cost of one correct location. In total 122 events were located, none misplaced and 870 left open. The Rust CLI and FFmpeg filter agreed in both orders, missing 6,681/14,312 eligible pairs and accepting 80 wrong among 7,711. The diagnostic changed no exact pairs and lost none. Keep it separate from quality scoring.

## December 20, 2026 · Tracing frame rate and bit depth through FFmpeg

[Which pictures survived?](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/SAMPLE-RELATIONS.md) · [Rust comparator](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/sample_relation.rs) · [16 generated tests](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/test_sample_relation.py) · [Per-frame results](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/sample-relations.json) · [OpenCV check](https://github.com/groovybits/ffmpeg-phalign/blob/2433a5d9196ecb3c1570cfa18d9c67aea194ab38/test_opencv_hash.py)

On a 10-bit to 8-bit FFmpeg conversion, truncation and rounding explained 0/60 pictures. A repeating 2 × 2 quantization pattern explained all the samples. Three independent rate-only decodes confirmed all 180 proposed source positions. The millisecond clock kept source frames 0, 2, 5, 6, 8, 11 and so on. An exact 1/60 clock kept all evens. After three separate single-bit edits, the cadence predicted the three missing times while sample comparison withheld all three links.

Five other rate tests located all 188 interior skips and 72 repeats. The H.264 control had no sample links. On identical thumbnails, all 4,608 generated Rust Mean64 and OpenCV PHash fingerprints agreed. Changing the resizing method changed 113/128 gradient hashes. OpenCV remains an optional test dependency. This short-clip diagnostic leaves both front ends, quality scores and defaults unchanged.

## December 20, 2026 · Timing a half-rate stream with a short window

[Timing with nine groups](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/PHASE-WINDOW.md) · [Rust code](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/phase_window.rs) · [140 generated comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/test_phase_window.py) · [Recorded results](https://github.com/groovybits/ffmpeg-phalign/blob/f715e0875b7e16a528dbce3fc1d8b7ede6cd7287/phase-window.json)

Which half of a 60 fps stream survived conversion to 30 fps? We ran both phases through the shared Rust matcher with four future groups. Comparing both center pictures removed three wrong timings at a cost of eight correct timings. The probe located 2,269/4,000 time positions, missed 1,731 and made zero timing errors among those proposals. It abstained on all 40 unrelated or incompatible-clock comparisons. Of the proposed times, 474 landed on blends.

Both front ends agreed on their original frame maps. Across the 100 compatible comparisons the original matcher missed 2,823/3,180 eligible pairs and accepted 77 wrong out of 434. The timing diagnostic added and removed zero exact pairs. It remains outside the quality measurement path. The released filter still buffers both inputs.

## December 20, 2026 · Searching both sampling phases

[Two-to-one sampling](https://github.com/groovybits/ffmpeg-phalign/blob/c2f810a3024c70ba6ce21eda32f84e2c22c9a104/STRIDE.md) · [Motion across regions](https://github.com/groovybits/ffmpeg-phalign/blob/c2f810a3024c70ba6ce21eda32f84e2c22c9a104/TILE-MOTION.md) · [Compression and picture identity](https://github.com/groovybits/ffmpeg-phalign/blob/c2f810a3024c70ba6ce21eda32f84e2c22c9a104/RESIDUAL.md)

We tried both sampling phases on 40 clean generated comparisons. The baseline found 257/1,600 pairs. The two extra searches proposed another 1,150 correct pairs and zero wrong ones. Adding a single 5% blend per clip exposed 29 additional wrong matches. Use the proposals to study timing. Keep them out of fidelity measurements.

A separate five-position motion warning flagged 44 of 1,319 wrong pairs and zero of 4,501 correct pairs across 120 comparisons, all 44 in two scene families. In a small-edit test, nine of 108 distinct changed inputs decoded identically to their controls over all 80 pictures. The studies overlap. Neither the numbers nor the encoder settings represent an overall accuracy rate.

The standalone CLI and the Rust-backed FFmpeg filter agreed in both orders. The experimental rules run offline in Python. Bridge.7 and its defaults are unchanged.

## December 20, 2026 · When blending starts again

[Blend and compression study](https://github.com/groovybits/ffmpeg-phalign/blob/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e/BLEND-GRID.md) · [Restart and alternating-frame tests](https://github.com/groovybits/ffmpeg-phalign/blob/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e/RESTART.md) · [Per-pair evidence](https://github.com/groovybits/ffmpeg-phalign/blob/3e0dc3ecade02aa4b789c07ea9a50d34ef14d40e/blend-restart.json)

The Rust CLI and FFmpeg adapter agreed in both orders. The 48-encode H.264 comparison varied blend strength independently from compression. With no blending, the matcher recovered 556/640 pictures at CRF 31 and 236/640 at CRF 39, with zero wrong pairs in both groups. The set includes 32 encodes from the earlier study.

We traced three lost matches to motion votes from earlier blended pictures. Discounting those votes recovered the three pairs. When blending restarted after a pause, the experiment increased wrong acceptances from 22 to 33 of 60 restart positions. We rejected the change. In separate timing controls, bridge.7 accepted zero pairs in 30 opposite-phase comparisons and recovered 400/400 on ten positive controls. These are generated examples. No matcher or default changed.

## December 20, 2026 · What carries over after a blend?

[Study and commands](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/TAIL-CONTEXT.md) · [Per-frame evidence](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/tail-context.json) · [Metric checks](https://github.com/groovybits/ffmpeg-phalign/blob/441fe65f98d59943f50099389142d168e8704bca/paired-tail-metrics.json) · [Engineering note](https://ensomnia.net/lab/news/after-the-blend/)

We crossed the decoded beginnings and endings of generated clips. On 11 comparisons, ordinary H.264 compression changed all 121 frames after the last blend. Forcing a keyframe at position 69 made all 121 frames byte-identical between the clean and edited copies. The earlier pictures still changed three match decisions. On the eight new edited comparisons the forced keyframe gained seven valid ending pairs and lost four.

The shared Rust CLI and FFmpeg filter agreed in both directions. Across 12 fixed encodes Rust missed 8/732 eligible pairs and accepted 86 wrong out of 810. Across 32 new encodes it missed 767/1,952 and accepted 136 wrong out of 1,321. All wrong matches involved blends. The scenes are synthetic and related. Keep bridge.7 unchanged and isolate which decisions depend on motion before the edit.

## December 20, 2026 · Four-codec sequence recovery

[Shared Rust matcher](https://github.com/groovybits/framealign/blob/4d86476f08d5eec51bcb75e60a303fe0d1d35a11/FFMPEG.md#sequence-recovery) · [Reproduction and limits](https://github.com/groovybits/ffmpeg-phalign/blob/816c98ebd8bbcfaa03e2701b96024f6291187b3c/SEQUENCE.md) · [Generated results](https://github.com/groovybits/ffmpeg-phalign/blob/816c98ebd8bbcfaa03e2701b96024f6291187b3c/sequence-summary.json)

Can a run of similar hashes still identify where the search should resume? In bridge.7, four reciprocal winners can move the search window. Once there are confirmed matches, two or more adjacent ambiguous pictures can join the map if each passes motion, uniqueness and mixture checks. The CLI and the FFmpeg filter use the same Rust implementation.

The first extension admitted two ambiguous copies in a short replay in HEVC and VP9. The revised extension checks for a second plausible copy even if it lost by a clear margin. Both encodes now withhold the two proposals.

Across 192 generated comparisons in H.264, HEVC, VP9 and AV1, correct pairs rose from 8,644 to 8,905 of 12,272. No correct pair was lost. The same 503 wrong pairs and 174 ambiguous copies were accepted in both builds. A long lead-in followed by a second interruption accounted for 119 of the 261 gains. Blends accounted for 499 of the 503 wrong pairs. These patterns were used to refine the copy check. Their scores do not predict accuracy on other footage.

Keep this on the research branches. Use `--check` in the paired test to detect individual regressions. Test timing estimates separately from picture identity, especially where no usable anchors survive. A live version still needs a deadline for uncertain pairs and a bound on retained pictures.

## December 20, 2026 · Short holds and skips

[Shared Rust check](https://github.com/groovybits/framealign/blob/ad7ccc64f85477c69cb983ea6348d89f459e7707/FFMPEG.md#short-holds-and-skips) · [FFmpeg study and commands](https://github.com/groovybits/ffmpeg-phalign/blob/dff21f96d9a4e401f22357db84f49030d4476e78/EXCURSION.md)

Can a repeat and a nearby deletion fool a longer motion comparison? In the fish test, candidate 42 contains source 41. The previous matcher accepted 42 in both directions. The optional bridge.6 context check looks for a better one-frame path near a hold, then tests for a jump consistent with two source steps. Both programs now withhold the bad pair and keep all 75 correct pairs in this case.

Across 648 generated comparisons, wrong source IDs fell from 8/32,011 to 3/31,988 accepted. Ambiguous copies fell from 22 to 4. No correct pairs were gained or lost. Both versions missed 18,611 of 50,592 eligible pairs. On the last two scenes, the check withheld two ambiguous copies but neither wrong source ID. Every remaining wrong or repeated acceptance occurred with a deletion first.

Keep the check experimental. Run `python3 -B test_excursion.py "$OLD" "$CLI" "$FF" extra.json --extra` in the paired FFmpeg checkout for the final scenes at the central edit position. Next, test the motion across the deletion when the wrong picture looks closer or a confirming match is missing on one side.

## December 20, 2026 · Small regions and BT.709 agreement

[Shared Rust check](https://github.com/groovybits/framealign/blob/c46df51146070f40aafa4dcf42965feb8c00ad83/FFMPEG.md#small-moving-regions) · [FFmpeg adapter, results and commands](https://github.com/groovybits/ffmpeg-phalign/blob/f34b1c6a36cdf40c12db9820516f5b7e918d6871/SPARSE.md)

Can motion in a small part of the image reveal a blend? With the context option enabled, research build bridge.5 retains the strongest 32 changes from each input. The two sets must share at least 16 positions at the tested center. Neighbors must agree on the direction and size of the delay. Spatial shifts and broad compression noise caused false warnings during development, so the final check tests for those too.

Across 144 generated mixed comparisons, the check withheld 166 more blends and lost no correct pairs. It recovered no additional pairs. The 36 clean controls retained every earlier match. On the new fish and drafting wheel scenes, 494 of 1,008 eligible pairs were missed. Wrong matches fell from 466/980 to 412/926. The two final held-out scenes were harder. They missed 685 of 1,008 eligible pairs and wrong matches fell only from 110/433 to 108/431. The frosted window had no first match. An edit test also exposed an existing error where candidate picture 42 contains source 41 but the matcher selected 42.

The two programs selected the same pairs on a BT.709 test but disagreed on 11 of 48 distances. The FFmpeg adapter now uses the frame's color information for gray conversion. The updated adapter agreed on all distances and returned the original YUV bytes. Run `python3 -B test_matrix.py "$CLI" "$FF"` in the linked FFmpeg checkout. Keep the new screen optional and investigate the missing first match separately.

## December 20, 2026 · A compression error can outlast a blend

[Shared Rust change](https://github.com/groovybits/framealign/blob/e60505e6440f8f7fab278726466e25d9b87f99ba/FFMPEG.md#screening-the-last-accepted-pairs) · [Paired FFmpeg tests, source and commands](https://github.com/groovybits/ffmpeg-phalign/blob/05ab6fb820fe2d04331a8bdc9d56bc983020feab/EXPOSURE.md)

Can an untouched picture look like a weak blend? In the generated courtyard clip the last mixture ended at picture 68. The two encoder inputs then had 11 identical pictures. Every one of the resulting 11 gray thumbnails differed between the two encodes. Forcing a keyframe at 69 in both files reduced the count to zero. Reproduce with `python3 -B test_exposure_tail.py "$CLI" "$FF" run-tail.json` on the linked filter revision.

The first rule incorrectly withheld picture 69. We now require the neighboring picture to explain at least a third of the residual energy and compare that evidence with eight nearby observations. The stricter rule kept picture 69 and gave up 18 blend detections across the two development sets. In the final 120 comparisons the CLI and Rust-backed FFmpeg filter agreed in both directions.

| Generated mixed cases | Misses / eligible | Wrong / accepted before | Wrong / accepted after | Correct lost |
| --- | ---: | ---: | ---: | ---: |
| Four fixed patterns | 344 / 2,016 | 705 / 2,377 | 580 / 2,252 | 0 |
| Two refinement patterns | 283 / 1,008 | 528 / 1,253 | 515 / 1,240 | 0 |
| Two held-out patterns | 356 / 1,008 | 320 / 972 | 279 / 931 | 0 |

The new check runs only under the context option in research version `0.3.0-alpha.9-bridge.4`. It excluded 179 more blends and added no pairs. No direct pairs were lost in the 24 clean controls. Weak mixtures still pass, particularly when only a small part of the picture moves. Next test local motion evidence against the same compression control. Keep defaults unchanged.

## December 20, 2026 · When the sequence is right but the picture is wrong

[Generated scenes, measurements and commands](https://github.com/groovybits/ffmpeg-phalign/blob/2c1d72ff2ae79ff6d74476012f4f80bf801b3338/MOTION-WINDOWS.md) · [Weak blend sweep](https://github.com/groovybits/ffmpeg-phalign/blob/2c1d72ff2ae79ff6d74476012f4f80bf801b3338/test_trend_blends.py)

Can we start an alignment from motion alone? The shared Rust CLI and FFmpeg filter agreed in both directions on 270 generated comparisons with context enabled. A seven-picture search in Python added 63 good pairs and one wrong pair to the 96 fixed comparisons. It chose a deleted picture at a cut. Requiring earlier and later matches removed that error but retained only three of the additions. Neither rule found a first match on the two new quiet scenes across 3,936 opportunities.

Following the movement of a pointer for 13 pictures found all 68 interior positions at CRF 25 using larger thumbnails. The same search also produced 54 timing candidates across two tests in which alternating samples shared no source frames. Even a convincing trajectory needs a test of the individual exposure.

Run `python3 -B test_trend_blends.py "$CLI" "$FF" run-blends.json` on the linked PHAlign branch. In the mixed cases, the engine missed 344 of 2,016 eligible pairs and accepted 705 blends among 2,377 matches. A new rule requiring three consecutive observations of motion into and out of the center would add 106 genuine pairs with no losses, but also 31 wrong pairs. All 31 were 5% or 10% blends. Keep the engine unchanged. Next compare explicit weak-blend predictions with the typical compression error nearby.

## December 20, 2026 · Using motion before and after a candidate

[Shared Rust engine](https://github.com/groovybits/framealign/blob/e794deb38888f806d0c6c35a91402205421cfd00/FFMPEG.md) · [FFmpeg checks, reproducible controls and commands](https://github.com/groovybits/ffmpeg-phalign/blob/e057d33ab79eae671b8430f1515e647dd8f93f53/CONTEXT.md)

A 15% contribution from the next exposure measured as a median shift of 0.147 frame at H.264 CRF 27 and 0.128 at CRF 39 on a generated zoom. Under stronger compression the unmodified picture and the blend produced overlapping estimates. The new context option compares a neighborhood with more distant pictures on both sides to account for the ordinary bias in that stretch. It also tests individual missing pictures between two screened matches, using the neighboring residuals to predict persistent spatial error.

* The reference suite retained 3,248 of 3,359 direct pairs. False accepts fell from three to one. In the zoom and spiral suite, the same 1,494 of 2,792 genuine pairs were recovered. False accepts fell from 34 to 26. The weave and shapes suite lost one genuine pair and rejected three more blends.
* A disjoint brightness ramp exposed eight false recoveries in an early version. Removing uniform changes from the motion check fixed that control. In a moving-marker trial an early version gained 30 genuine pairs and admitted two additional blends. The stricter version gained ten with no new wrong pairs. The 62 existing false accepts in that trial still require work.
* The 48 additional ticks and waves comparisons found 587 of 3,030 eligible pairs and accepted 12 wrong pairs. The small moving ticks alone had no matches in 1,515 opportunities. A separate [moving-region study](https://github.com/groovybits/ffmpeg-phalign/blob/e057d33ab79eae671b8430f1515e647dd8f93f53/LOCAL-PATCH.md) recovered 414 of those positions. It needs further validation outside generated scenes.

Keep the option experimental. The next challenge is obtaining a reliable first match when the moving part of the image is small. Preserve the disjoint, compensated-edit, blend and repeat controls, and continue testing both input orders with the same shared engine. The original default configuration is unchanged.

## December 20, 2026 · Recovering fine detail without scoring blends

[Shared implementation](https://github.com/groovybits/framealign/blob/ffb8a46edb94822c28f3c635c6d1a491dbb7300f/FFMPEG.md) · [Tests and results](https://github.com/groovybits/ffmpeg-phalign/blob/1d7f7d55aa4cf7e05db6cf7b8c788375d5a13bda/ACCURACY.md)

The difficult question is whether the candidate contains one original exposure after compression or some of the next exposure too. Time alignment cannot settle this. A second problem arises when fine motion carries useful evidence that the low-frequency hash loses.

We added two optional checks to both research branches. The texture check can rescue a reciprocal run of four clearly distinguishable pictures, including cases with a small stationary graphic. The blend guard compares spatially corrected motion evidence across regions. It stops at known changes in offset.

| Comparison | Missed among eligible, before → after | Wrong among accepted, before → after |
| --- | ---: | ---: |
| 54 reference tests | 20.42% → 3.30% | 3.57% → 0.09% |
| 40 development tests | 32.67% → 20.09% | 3.76% → 0.86% |
| 48 fresh stress tests | 48.50% → 46.49% | 5.21% → 2.23% |

The CLI and in-process filter agreed on pairs, distances and timing observations. A 15% blend in a compressed zoom still caused 22 of the 34 wrong accepts on the fresh set. On the 16 earlier blend-boundary tests, the Rust CLI eliminated 24 false accepts and lost seven genuine pairs. Both checks stay off by default. The next experiment should compare compressed clean and blended versions of the same motion to measure how much evidence compression alone can create.

## December 20, 2026 · One Rust engine in two programs

[FrameAlign source prerelease](https://github.com/groovybits/framealign/releases/tag/v0.3.0-alpha.8) · [Native PHAlign source prerelease](https://github.com/groovybits/ffmpeg-phalign/releases/tag/v0.1.0-alpha.2)

The two prereleases preserve the earlier baselines. The new work lives on paired research branches. [Standalone Rust and the C interface](https://github.com/groovybits/framealign/blob/795689021024ebe696d8d1747644d6ffc140ae19/FFMPEG.md) share one matcher with the [FFmpeg filter](https://github.com/groovybits/ffmpeg-phalign/blob/9c47a7cf8af4c06c9484a9a818614590d0d3aa20/BRIDGE.md). FFmpeg sends matched pictures to ordinary downstream filters. The prototype holds a bounded batch until both inputs end.

**Long gaps and changes in sampling.** The 11 generated tests improved from 510 to 870 correct out of 870 eligible pairs with distant recovery. The two programs agreed in both directions. A 1,200-frame insertion went from 40 to 120 of 120 correct, including the H.264 trial. We observed 2 to 1, 5 to 2 and 4 to 5 sampling on the original timestamps. Repeated exposures stayed out of the direct score.

**Broader accuracy.** Across [54 generated comparisons](https://github.com/groovybits/ffmpeg-phalign/blob/9c47a7cf8af4c06c9484a9a818614590d0d3aa20/parity.json), the shared CLI and filter agreed on the indices, distances and timing observations. They found 2,673 of 3,359 genuine pairs with 99 wrong accepts. Native PHAlign with SADD and window 32 found 2,659 with 208 wrong. The separate phase experiment below still needs work on compressed material.

**Next.** Keep the same tests on both sides of the C interface. Measure how much look-ahead is needed to keep memory bounded while preserving recovery, original timestamps, color fidelity and explicit gaps.

## December 20, 2026 · Short blends and compression

[Draft pull request #1](https://github.com/groovybits/framealign/pull/1) · [Generated test](https://github.com/groovybits/framealign/blob/research/phase-check/phase_edges.py) · [Per-case counts](https://github.com/groovybits/framealign/blob/research/phase-check/phase-edges.json)

The first comparison below left two mistakes, both at the edge of a blend. To test whether this explains the remaining failures, we generated 16 more cases. We used a panning chart with and without a separately moving object. Each mixture incorporated 25% of the previous or next frame. Both directions agreed.

| Length | Correct before → after | False accepts before → after | Remaining at edges | Remaining inside |
| --- | ---: | ---: | ---: | ---: |
| 5 frames | 612 → 605 of 728 | 13 → 12 | 5 | 7 |
| 21 frames | 514 → 508 of 600 | 31 → 6 | 0 | 6 |

All 18 remaining errors occurred at H.264 CRF 41. No false pairs appeared at CRF 28. Six of the 13 newly missed genuine pairs were more than five frames from a blend. This changes the next step. Test whether the motion estimate agrees across separate regions and whether it can distinguish a short blend from compression noise.

To reproduce the two experiments on the draft branch, build it as shown below and run `python3 phase_review.py target/release/framealign` followed by `python3 phase_edges.py target/release/framealign`. These scripts generate the inputs locally and report counts for each mode. The matcher on main remains alpha.8.

## December 20, 2026 · Motion phase in compressed blends

**Question.** Can weak evidence spread over several frames identify mixtures that survive the single-picture checks?

The experimental [phase branch](https://github.com/groovybits/framealign/tree/research/phase-check) compares the difference between the two pictures with the motion in both videos. A persistent fractional offset suggests a blend. Testing for horizontal and vertical translations helps avoid rejecting a pan. The extra test can only withhold pairs.

| Generated cases | Eligible | Correct with alpha.8 review | Correct with phase review | False accepts with alpha.8 review | False accepts with phase review |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original scene family, 24 comparisons | 1,575 | 1,419 | 1,419 | 48 | 1 |
| Moving tiles and FFmpeg testsrc2, 24 comparisons | 1,232 | 702 | 702 | 51 | 1 |

Each row uses the same files for both modes. Input order agreed in every comparison. The additional scenes were generated after the first prototype was fixed. The tiles account for all 530 misses in the second row. These scenes now belong to the regression set.

**What failed.** Both remaining false accepts sit at the boundary of a blend. In the original scene, the last blended frame at index 61 contained 20% of the next picture. In testsrc2 the first blend at index 19 contained 32% of the preceding picture. Both were mistaken for direct matches. Stronger checks also rejected genuine pairs in separate compressed sequences, including sections well away from cuts.

**Decision.** Keep phase review experimental. Compare evidence on both sides of blend boundaries and check whether it persists across separate moving regions. Measure the cost on genuine compressed footage before enabling the check more broadly.

## December 20, 2026 · Alpha.8 and earlier work

| Change | Why it matters |
| --- | --- |
| [Alpha.8 blend review and overlays](https://github.com/groovybits/framealign/commit/d897b78) | Check projection, midpoints and alternating cadence. Recover matches outside fixed overlays. On the original generated set, alpha.7 accepted 120 false pairs and alpha.8 accepted 48. Both recovered 1,419 eligible pairs. |
| [Quiet intervals and mean-threshold hashing](https://github.com/groovybits/framealign/commit/a2aecce) | Keep timing evidence separate when nearly still pictures lack a unique identity. Compare the hash with FFmpeg on equivalent thumbnails. |
| [Motion and color](https://github.com/groovybits/framealign/commit/99c30c6) | Use nearby motion and chroma when a luminance hash leaves several possibilities. |
| [Sequence matching and input controls](https://github.com/groovybits/framealign/commit/dd9ce09) | Compare sequences under trims, edits and changes to input format. |
| [First moving-window preview](https://github.com/groovybits/framealign/commit/e9e1c14) | Pair frames across an edit and show the gaps in a local viewer. |

Reproduce the alpha.8 review with Rust, Python 3.10 or later, NumPy and FFmpeg with FFV1 and libx264. The recorded run used FFmpeg 9.0.1. Decoder and encoder versions can change the results.

```sh
cargo build --locked --offline --release
python3 review.py target/release/framealign
```

[Generated cases](holdout.py) · [Saved comparison](holdout-results.json) · [Hash audit](HASH-AUDIT.md) · [Streaming tests](STREAMS.md)

## Where the same map is used

- [PHAlign](https://github.com/groovybits/ffmpeg-phalign) uses accepted pairs for quality metrics. The generated drop and insert example produced identical PSNR and SSIM on 119 accepted pairs through both matchers.
- [TapeDeck](https://ensomnia.net/hls-video-gallery/) and [Ensomnia Labs](https://ensomnia.net/lab/) show how the frame map relates to playback. Across six rendition comparisons, the matcher recovered 1,101 of 1,152 pairs. The 51 missing pairs all came from Alpine at 180p.

## Open question · Can a short interruption guide picture review?

The [scene report](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/SCENES.md) already identifies recurring shots. Could an opt-in check also flag a single picture from another shot between similar neighbors, or a short sequence of repeated fingerprints within a shot? A flash or an intentional replay could look similar. These would be review markers only. They would never change the pair map, edit the video or switch feeds.

The [native filter](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/vf_phalign.c#L583-L601) and the [Rust adapter](https://github.com/groovybits/ffmpeg-phalign/blob/719721a35173b426fb98b5aae87970b044f40fe0/vf_framealign.c#L506-L539) already attach `lavfi.phalign.*` metadata to accepted pairs. A future marker could travel with those pictures inside the FFmpeg graph. An unmatched picture has no output frame to carry a marker. For those cases, we could inspect each input before alignment or write a sidecar report keyed by input, frame index and original timestamp when available. A gap would stay a gap.
