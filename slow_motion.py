#!/usr/bin/env python3
"""Score the three synthetic gallery scenes with Python 3.10+ and FFmpeg.

python3 slow_motion.py target/release/framealign [--media DIR] [--temporal]

Run python3 render.py media to generate the three local fixtures.
DIR contains alpine, current and orbit. Each rendition starts at source index
zero and contains 192 pictures at 24 fps. Edited views use the decoded YUV
bytes directly, with fresh zero-based timestamps. No encoder or audio cues
are involved. Source IDs are assigned before edits, independently of timing,
the matcher and its fingerprints. Repeated freeze IDs are ineligible.

JSON Lines include separate groups for same-resolution controls, cross-size
trials and negatives. Both directions are measured, but only forward trials
enter the aggregate. Counts reuse the same three sequences across tests.
This is a diagnostic benchmark. Misses and false matches are reported, while
fixture, report or symmetry failures cause a nonzero exit.
"""

import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
import json
import os
from pathlib import Path
import subprocess
import tempfile


SCENES = ("alpine", "current", "orbit")
ROOT = Path(__file__).resolve().parent
MEDIA = ROOT / "media"
FFMPEG = os.environ.get("FRAMEALIGN_FFMPEG", "ffmpeg")
ENV = {k: v for k, v in os.environ.items() if k != "FFREPORT"}
N = 192


def check(ok, why):
    if not ok:
        raise ValueError(why)


def emit(**row):
    print(json.dumps(row), flush=True)


@dataclass(frozen=True)
class Clip:
    path: Path
    ids: tuple
    height: int
    raw: bool = False

    def flags(self, side):
        if not self.raw:
            return []
        return [f"--{side}-raw", f"{self.height * 16 // 9}x{self.height}:yuv420p:24"]


def decode(clip):
    size = clip.height * (clip.height * 16 // 9) * 3 // 2
    args = [FFMPEG, "-nostdin", "-v", "error", "-xerror", "-protocol_whitelist", "file",
            "-i", clip.path, "-map", "0:V:0", "-fps_mode", "passthrough", "-pix_fmt",
            "yuv420p", "-threads:v", "1", "-f", "rawvideo", "pipe:1"]
    data = memoryview(subprocess.run(args, capture_output=True, check=True, timeout=30,
                                     env=ENV).stdout)
    check(len(data) == size * N, "unexpected source size or frame count")
    frames = dict(zip(clip.ids, (data[i:i + size] for i in range(0, len(data), size))))
    check(len(set(frames.values())) == N, "source includes an exact repeat")
    return frames


def cases(media, tmp):
    high, low, pool = {}, {}, {}
    for name in SCENES:
        ids = tuple((name, i) for i in range(N))
        high[name] = Clip(media / name / "fallback.mp4", ids, 360)
        low[name] = Clip(media / name / "180p.m3u8", ids, 180)
        pool.update(decode(low[name]))

    for scene, other in zip(SCENES, SCENES[1:] + SCENES[:1]):
        ref = high[scene]
        ids = ref.ids
        with tempfile.TemporaryDirectory(dir=tmp) as work:
            def edit(key, order, frames=pool, height=180):
                path = Path(work) / (key + ".yuv")
                with path.open("xb") as stream:
                    for frame_id in order:
                        stream.write(frames[frame_id])
                return Clip(path, order, height, True)

            # The two same-duration inputs in shifted have different start frames.
            large = decode(ref)
            first = edit("first", ids[:-17], large, 360)
            even = edit("even", ids[::2], large, 360)
            del large
            trimmed = edit("trim", ids[17:])
            # One lost source picture and a foreign insert restore the duration.
            spliced = ids[:53] + ids[54:131] + ((other, 37),) + ids[131:]
            # Drop eight and repeat picture 124 eight more times.
            frozen = ids[:49] + ids[57:125] + (ids[124],) * 8 + ids[125:]
            control = Clip(media / scene / "360p.m3u8", ids, 360)
            for group, test, left, right in [
                ("control", "360p_hls", ref, control),
                ("cross_size", "identity", ref, low[scene]),
                ("cross_size", "trim_1", ref, edit("short", ids[1:])),
                ("cross_size", "trim_17", ref, trimmed),
                ("cross_size", "shifted", first, trimmed),
                ("cross_size", "drop_insert", ref, edit("splice", spliced)),
                ("cross_size", "drop_freeze", ref, edit("freeze", frozen)),
                ("negative", "even_odd", even, edit("odd", ids[1::2])),
                ("negative", "unrelated", ref, low[other]),
            ]:
                yield scene, group, test, left, right


def align(binary, flags, left, right):
    args = [binary, *flags, *left.flags("left"), *right.flags("right"), left.path, right.path]
    result = subprocess.run(args, env=ENV, stdin=subprocess.DEVNULL, capture_output=True, timeout=30)
    check(result.returncode in (0, 2), "CLI error: " + result.stderr.decode(errors="replace")[:240])
    report = json.loads(result.stdout)
    pairs = report["pairs"]
    check(report["format"] == "framealign/1" and report["matched_count"] == len(pairs),
          "wrong report format or pair count")
    check(result.returncode == (0 if pairs else 2), "exit status disagrees with pairs")
    check(all(len(p) == 3 and all(type(v) is int for v in p) and 0 <= p[2] <= 63
              for p in pairs), "invalid pair")
    for column, (side, clip) in enumerate((("left", left), ("right", right))):
        n = len(clip.ids)
        used = [p[column] for p in pairs]
        gaps = [idx for idx, reason in report[side + "_gaps"]]
        check(report[side + "_count"] == n and used == sorted(used)
              and sorted(used + gaps) == list(range(n)), "indices must partition each side")
        info = report[side + "_timing"]
        check(info["height"] == clip.height and len(info["pts_us"]) == n,
              "wrong rendition or timestamp count")
    return pairs


def score(left, right, pairs):
    a, b = Counter(left.ids), Counter(right.ids)
    unique = {identity for identity in a.keys() & b.keys() if a[identity] == b[identity] == 1}
    wrong, ambiguous = [], []
    adjacent = 0
    for i, j, distance in pairs:
        x, y = left.ids[i], right.ids[j]
        if x != y:
            wrong.append([i, j])
            adjacent += int(x[0] == y[0] and abs(x[1] - y[1]) == 1)
        elif x not in unique:
            ambiguous.append([i, j])
    correct = len(pairs) - len(wrong) - len(ambiguous)
    return dict(unique_shared=len(unique), accepted=len(pairs), correct=correct,
                missed=len(unique) - correct, wrong=len(wrong), adjacent_errors=adjacent,
                ambiguous=len(ambiguous), wrong_indices=wrong, ambiguous_indices=ambiguous)


def rates(row):
    return dict(recall=round(row["correct"] / row["unique_shared"], 6)
                if row["unique_shared"] else None,
                precision=round(row["correct"] / row["accepted"], 6) if row["accepted"] else None)


def sweep(binary, media, flags, tmp):
    totals = defaultdict(Counter)
    failures = 0
    emit(kind="fixture", scenes=SCENES, frames=N, fps=24, flags=flags,
         ffmpeg=subprocess.check_output([FFMPEG, "-version"], timeout=10, env=ENV)
         .decode().split()[2])
    for scene, group, test, left, right in cases(media, tmp):
        row = dict(kind="trial", scene=scene, group=group, test=test,
                   decoded=[len(left.ids), len(right.ids)])
        try:
            forward = align(binary, flags, left, right)
            reverse = align(binary, flags, right, left)
            symmetric = forward == [[j, i, d] for i, j, d in reverse]
            metrics = score(left, right, forward)
            if not symmetric:
                failures += 1
                row["reverse"] = score(right, left, reverse)
            emit(**row, symmetric=symmetric, **metrics, **rates(metrics))
            totals[group].update({k: v for k, v in metrics.items() if isinstance(v, int)})
            totals[group]["trials"] += 1
        except (ValueError, TypeError, KeyError, IndexError, OSError, subprocess.SubprocessError) as e:
            emit(**row, status="error", error=str(e))
            failures += 1
    summary = {group: dict(counts, **rates(counts)) for group, counts in totals.items()}
    emit(kind="summary", **summary, errors=failures)
    return int(failures != 0)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--media", type=Path, default=MEDIA,
                        help="Fixture directory from render.py (default: media beside this script)")
    parser.add_argument("--temporal", action="store_true", help="pass --temporal to FrameAlign")
    args = parser.parse_args()
    try:
        with tempfile.TemporaryDirectory(prefix="framealign-motion-") as tmp:
            raise SystemExit(sweep(args.binary.resolve(), args.media.resolve(),
                                   ["--temporal"] if args.temporal else [], tmp))
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        emit(kind="fixture", status="error", error=str(exc))
        raise SystemExit(1)
