# One Rust matcher for the CLI and FFmpeg

[Bridge.14 regional recovery and timing modes](CRATE.md#regional-recovery--bridge14-research) · [FFmpeg graph examples](https://github.com/groovybits/ffmpeg-phalign/blob/research/regional-rc/BRIDGE.md#regional-recovery--research-preview)

[Bridge.12 audio fingerprints, A/V timing and adaptive repeat review](AUDIO.md)

This research branch extracts feature preparation and matching from the alpha.8 CLI. [The FFmpeg adapter](https://github.com/groovybits/ffmpeg-phalign/tree/research/rust-bridge) prepares the same small planes, calls Rust in process and passes original matched frames to the rest of the graph. The older native PHAlign filter remains available separately.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
python3 motion.py target/release/framealign --generate demo
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays --relock demo/reference.mkv demo/edited.mp4 -o shared-map.json
```

## Tracing uncertain gaps

Bridge.11 adds `--trace-gaps` to the CLI and `trace_gaps=1` to the Rust-backed FFmpeg filter. Both are off by default. These options report possible timing where a picture remains ambiguous. They leave the scored map and the output video unchanged. A correct offset can point to a blended picture, even at the highest evidence tier.

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays \
  --relock --texture --blend-guard --context --guard-replays --guard-chroma \
  --trace-gaps reference.mkv candidate.mkv -o review.json
```

Use `pairs` for the existing map. Inspect `gap_hints.fields` and `gap_hints.rows` separately. `scored` is always false for these rows. Scope 0 indicates no accepted anchor, 1 precedes the first anchor, 2 follows the last and 3 lies between anchors. Step counts describe the combined review path using input timestamps. The original `matched_steps` still describes only accepted pairs. A run of zero means insufficient clock or cadence evidence.

[The search](trace.rs) compares seven-picture windows in both directions, checks neighboring offsets and measures motion over all three planes. It can search beyond 96 positions at linked cuts. A regular 2:1 sampling clock enables a comparison of both sampling phases with a shared offset requirement. A separate [region check](neighborhood.rs) measures the strongest moving tile, its neighbors and quieter background texture. [Generated cases, limits and reproduction instructions](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/GAP-TRACE.md) include blends that evade these tests.

The CLI option requires two inputs, mean64 and SADD. It retains up to 2,048 packed thumbnails per input, up to 6 MiB of sample data each. The filter reuses its bounded batch. Both still need the end of the input. The optional C entry point `framealign_batch_v3` writes a separate, zero-initialized hint array. Pass a null pointer to omit it. The previous interfaces and the safe Rust `align_frames` API keep their existing behavior.

## Checking the timing of colored graphics

Bridge.10 adds `--guard-chroma` and the equivalent `guard_chroma=1` option on the Rust-backed `framealign` filter. Both are off by default. A moving graphic can change its color between two ticks while the brightness image stays identical. When the two streams appear to be on different ticks, the [shared guard](chroma.rs) can withhold an existing match before measuring quality.

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays \
  --relock --texture --blend-guard --context --guard-replays --guard-chroma reference.mkv candidate.mkv
"$FF" -i reference.mkv -i candidate.mkv -filter_complex \
  '[0:v][1:v]framealign=relock=1:texture=1:blend_guard=1:context=1:guard_replays=1:guard_chroma=1[r][c];[c][r]ssim=stats_file=ssim.txt[out]' \
  -map '[out]' -f null -
```

The CLI marks both withheld positions as `chroma_conflict`. The filter emits only the remaining pairs. Matched steps, recovery lists and quality inputs follow that final map. A warning gives no replacement index. Independently timed graphics can also be intentional, so compare the maps with and without this check when the underlying program is the target.

The reader keeps two previous thumbnails and up to eight selected color tiles per picture. This adds storage proportional to clip length when enabled. Three consecutive votes need five decoded positions. At least the first and last two positions are outside the check. Brief conflicts, slow movement, blends, large spatial offsets and unrelated material can still fool the matcher. The FFmpeg path is still a bounded batch comparison.

See the [generated controls, limitations and independent recount](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/CHROMA-GUARD.md). The former recovery proposals remain in the separate diagnostic.

## Screening replays before scoring

Bridge.9 adds `--guard-replays` in the CLI and `guard_replays=1` on the Rust-backed FFmpeg `framealign` filter. Rebuild both parts together. The native `phalign` filter and existing defaults are unchanged.

A scoreboard, ident or edited shot can appear more than once. The same picture may be a very good visual match at two different times. Use this option when a measurement needs a unique source occurrence. It can only withhold pairs. The CLI marks both positions of a withheld pair as `possible_replay` in the gap lists. Other occurrences that had no accepted pair retain their original gap reason. The optional `--scenes` report alone still preserves the map.

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays \
  --relock --texture --blend-guard --context --guard-replays reference.mkv candidate.mkv
"$FF" -i reference.mkv -i candidate.mkv -filter_complex \
  '[0:v][1:v]framealign=relock=1:texture=1:blend_guard=1:context=1:guard_replays=1[a][b]' \
  -map '[a]' -map '[b]' -f null -
```

[The Rust implementation](replay.rs) checks both inputs separately at offsets of 6 through 96 frames. An equal-length recurring shot can nominate a more distant offset within the existing 64-shot history. It takes at least six consecutive pictures with similar luma and chroma. Each step on both occurrences must move more than twice the RMS difference between corresponding pictures at either endpoint. The post-pass runs before cadence, timestamps and output are assembled.

Short holds, stationary titles, severe compression, partial distant replays and speed changes can escape. Two independently recorded takes of nearly identical motion could be withheld. The run test uses a fixed local horizon. The shot list, frame map and adapter still operate in batches. See the [paired experiment](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/REPLAYS.md) for reproduction.

## Before and after a proposed pair

The third bridge experiment adds an optional `--context` pass. In the FFmpeg filter use `context=1`. Enable temporal matching and mixture review in the CLI. The two context recovery passes require this option. Distant search uses its own relock setting.

```sh
target/release/framealign --phash mean64 --temporal --sadd --check-mixes --recover-overlays --relock --texture --blend-guard --context demo/reference.mkv demo/edited.mp4 -o context-map.json
```

[The implementation](context.rs) uses the existing 16 × 16 luma grids and checks both sides of a picture.

* To spot a weak blend, project the brightness difference onto the motion of the two inputs. Check eight neighbors before and eight after, then compare the local shift with the larger same-direction bias on the two flanks, 13–26 frames away. The additional check requires four usable observations on each flank. It abstains in the first and last 17 positions. A known offset change stops the scan. A `context_shift` entry in `possible_mixtures` is evidence of possible mixing. It does not estimate the exact ingredients of a compressed picture.
* To recover a missing match, use two already screened endpoints at the same offset and no more than 24 positions apart. The proposed picture must win in both directions against all other pictures in that bracket. A second comparison estimates a persistent image difference from the two adjoining pictures. Both transitions need spatially varying motion, and a competing temporal displacement vetoes recovery. The hash cutoff still applies. New pairs cannot anchor other new pairs in this pass. See `context_recovered_left` in the JSON report.

Both rules are experiments. Strong compression can still mimic a blend. Near-identical pictures can leave no initial match, and two consistent endpoints cannot exclude an intervening edit. A disjoint brightness ramp exposed a false recovery during development and is now a negative control. The FFmpeg adapter still waits for both inputs to finish. See the [paired experiments and limitations](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/CONTEXT.md).

## Shot overview

[Mark cuts and recurring shots](SCENES.md) · [Offline scene viewer](SceneOverview.html)

Enable `--scenes` or `scenes=1` with bridge.8. The optional analysis preserves the frame map. Rebuild the adapter and Rust library together.

## Sequence recovery

Version `0.3.0-alpha.9-bridge.7` shares two changes between the CLI and the in-process filter. The command above enables both. They use the existing options and C interface.

* **Find the sequence again** with `--relock` or `relock=1`. When several nearby frames have similar hashes, [rank them by thumbnail error](recovery.rs). Look up four 16-bit hash bands, ignoring buckets larger than 32. Among distinct positions within three bits, the best mean absolute error must be at most three gray levels and more than 20% below the runner-up if present. A tied or duplicated winner fails. Four consecutive reciprocal winners at one offset may move the tracker. The tracker still decides each match separately.
* **Extend a confirmed sequence** with `--context` or `context=1`. After the earlier screens, [propose an offset](sequence.rs) for an ambiguous position from two surviving matches within 18 frames, at least one within 12. They may be on the same side. A competing offset close to the proposal vetoes it. Only ambiguous positions on both sides are eligible. Require a reciprocal spatial win within 18 positions, an RMS error at most two gray levels, a passing hash, and spatially varying motion into and out of the center. If a separated alternative within the same error limit fits as well as or better than both immediate neighbors of the winner, it may be a differently compressed copy. Withhold that proposal in either input order.
* **Check motion before accepting.** Compare seven consecutive centers using the existing [sparse motion records](sparse.rs). These cover nine pictures. A blend can imitate a small time shift. Require evidence of close timing both at the center and across the run. Apply the existing mixture, exposure and sparse motion vetoes. Reject crossings and ties. Require two or more consecutive new pairs, each passing independently. One proposal cannot seed another. Accepted positions appear in `context_recovered_left`.

The second step cannot start an empty map. Even several consistent timing estimates can describe a different picture. Weak blends and holds remain difficult. See the [paired compression tests and limitations](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/SEQUENCE.md).

The new logic retains no additional full-resolution pictures. Local tests reuse compact features. The search index, reciprocal choices, duplicate detection and earlier reviews still depend on the batch. A local reach of 18 frames does not establish a safe output delay. The adapter waits for both inputs to end.

## Short holds and skips

Version `0.3.0-alpha.9-bridge.6` adds a [final check for a hidden edit](excursion.rs) under `--context` and `context=1`. A hold followed by a skip can restore the previous offset. The longer motion window can then select the wrong picture inside the edit, even if both input orders agree.

The check examines three consecutive matches at the same offset, with at most 12 positions between each pair of matches. It reviews the middle match from both sides and in both input orders. It only considers a gap with at least two unmatched positions.

* Inside a suspected shift, a near-still step in one input must be surrounded by movement. Moving one frame along the other input must reduce the squared luma error at every position back to the hold. Both the middle match and the sum over the competing path must improve by at least 20%. Look for the return to the original offset on the opposite side of the disputed match.
* At the edge of a gap, the middle match itself could be one of two differently compressed copies. Check whether the adjacent picture could be a copy and whether the next picture continues that shift. Each comparison must more than halve the error, with a clear drop in motion at the suspected hold. Look for the return to the original offset on this same side.

In both cases, at the first position where the original offset wins again, a two-frame step must explain the observed change better than a single step and account for at least half its energy. The energy of the jump must also reach 1.5 times that of the larger individual step. Each component must have at least a quarter of the jump’s magnitude. This helps distinguish a skip from a pause caused by compression.

All decisions use the same surviving matches after exposure screening. A rejection marks both positions as `conflict` in the CLI. Neither path inserts a substitute, changes the mixture labels or reruns recovery. The new check uses existing grids and constant extra space. It cannot address a missing anchor, and the full FFmpeg filter still buffers both inputs.

See the [edit study and generated tests](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/EXCURSION.md).

## Small moving regions

Version `0.3.0-alpha.9-bridge.5` adds [a sparse motion check](sparse.rs) to the same optional context mode. The existing exposure check runs first. A new rejection appears as `sparse_motion` in `possible_mixtures`. The final screen can only remove a pair.

A moving subject may occupy just a few cells against a static background. Before pooling the 32 × 32 gray image, each input independently records the 32 positions with the largest brightness-corrected change to either neighbor. At least 16 positions must coincide at the tested center. A good fit must persist after accounting for contrast and the part of the change shared by both directions. Both adjacent observations and at least one further observation must indicate a similar signed delay.

A shifted image can look like a temporal blend on a moving edge. The check abstains if a spatial gradient explains a plausible shift. When the selected samples contain less than two thirds of the squared activity in either input, their fitted signal must also exceed the whole picture's pooled RMS error by a factor of 1.5.

The check needs four pictures on either side and a consistent offset wherever an existing match is known. It cannot establish the first match in an empty interval. The reader keeps two previous gray thumbnails while building a record of at most 176 bytes per interior picture for each input. The current implementation stores those records for the batch. A bounded window would suffice for this check alone. See the [paired study and limitations](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/SPARSE.md).

## Screening the last accepted pairs

Version `0.3.0-alpha.9-bridge.4` adds [a final exposure check](exposure.rs) under the same experimental `--context` and `context=1` options. All earlier recovery passes finish first. The new pass can only remove pairs. It records `neighbor_exposure` in `possible_mixtures`, marks both sides as possible mixtures, and removes those pairs from the lists of recoveries. All decisions use the same alignment snapshot. A rejected pair may have served as an anchor earlier. No new match is inferred from a rejection.

The check compares the difference between the inputs with the movement toward the previous and next pictures. It subtracts brightness and contrast effects and tests whether a direction remains convincing after removing motion shared with the other direction. The stronger explanation must account for at least a third of the remaining error energy. Projecting the same pattern onto the four residuals on each side gives a local background estimate. The center never contributes to that estimate. Known offset changes or a missing side stop this check. No extra video frames are decoded. The filter as a whole still waits for both clips to finish.

On four original generated patterns this step removed 125 blend errors. On a second pair of patterns used for refinement it removed 13. A further two held-out patterns lost 41 false accepts with no correct pair lost. Many weak mixtures remain. A codec can carry an error into later, unchanged pictures. The [paired experiment](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/EXPOSURE.md) describes this effect and includes a keyframe control.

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

Use `--relock` in the CLI or `framealign=relock=1` in the filter. The tracker keeps its short local window and ordinary recovery radius. A second index looks across the available input using four bands from a 64-bit visual hash. It ignores heavily populated buckets. A candidate must be close in both hash and thumbnail and win clearly in each direction. Four consecutive pictures have to support one offset before it can move a distant search center. Both scans must still agree. No missing frames are filled and no matches are created just to maintain a cadence.

The index can fail on long holds, repeated graphics, strong compression, slow changes, or when the next four frames have different sampling. It examines the available batch. An unbounded stream requires a different buffering strategy.

## Reading timing evidence

With `--relock`, the JSON `matched_steps` array follows the accepted pairs in order. Each entry is `[reference span, candidate span, run length]`. Positive spans give the observed index changes across the shortest supported cycle. Run length counts consecutive observations with the same spans. Zeros mark missing evidence or a discontinuity. The first observation is always zero. Both clocks must be monotonic. A cycle can contain up to six transitions and must agree in elapsed time within two milliseconds. A multi-step cycle needs three complete repetitions.

An observed 5 to 2 pattern can occur when 60 fps is sampled at 24 fps. Gaps, repeated exposures and blended frames still require separate review. The record does not infer which conversion a device used. In particular, relabeling a 60 fps clip as 24 fps without changing its pictures is different from sampling it at 24 fps.

## What was verified

On 11 generated cases, recovery increased eligible pairs found from 510 to 870 of 870. No false pair, ambiguous repeat or direction disagreement was observed in these cases. A 1,200-picture insertion was tested both losslessly and with H.264 compression. The original alpha.8 mixture limitations remain on broader trials. See [tests, measurements and constraints](https://github.com/groovybits/ffmpeg-phalign/blob/research/rust-bridge/BRIDGE.md). The separate motion phase experiment has not been merged into this branch.

Next work should avoid retaining full decoded pictures across long breaks, carry compact signatures and timestamps through discontinuities, and measure when a bounded live filter must give up on an unmatched tail.
