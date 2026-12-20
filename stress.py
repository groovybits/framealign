#!/usr/bin/env python3
"""Benchmark framealign on known edits. Requires Python 3 and FFmpeg with libx264.

Run from the project root with python3 stress.py target/release/framealign
and append framealign flags after the executable. Benchmark flags go before it.

The first JSON line identifies the fixture. Each remaining line scores one
encode. Recall counts correct matches over unique shared IDs. Precision counts
correct matches over all accepted pairs, including ambiguous ones. False match
coordinates are zero-based. The cache defaults to target/stress inside the
project. Use --cache DIR to choose a different location.
"""

import argparse
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import tempfile


SIZE, FPS, FRAMES = "320x180", 24, 192
FRAME_BYTES = 320 * 180 * 3 // 2
CACHE = Path(__file__).resolve().parent / "target" / "stress"
FFMPEG = [os.environ.get("FRAMEALIGN_FFMPEG", "ffmpeg"), "-nostdin", "-v", "error"]


def fixture():
    # Raw YUV frame identities are assigned before editing and encoding.
    def source(n, filters):
        data = subprocess.check_output(FFMPEG + [
            "-f", "lavfi", "-i", f"testsrc2=size={SIZE}:rate={FPS}" + filters,
            "-frames:v", str(n), "-pix_fmt", "yuv420p", "-f", "rawvideo", "-"])
        if len(data) != n * FRAME_BYTES:
            raise ValueError("incomplete raw video")
        return [data[i:i + FRAME_BYTES] for i in range(0, len(data), FRAME_BYTES)]

    frames = (source(FRAMES, "") + source(20, ",hflip,negate") +
              source(1, ",drawbox=color=black:t=fill"))
    if len(set(frames)) != len(frames):
        raise ValueError("unexpected duplicate in the source pool")
    black = len(frames) - 1
    left = list(range(FRAMES))
    left[150:156] = [black] * 6
    extra = list(range(FRAMES, FRAMES + 20))
    right = (
        extra[:5] + left[:26] + left[27:55] + left[77:103] +  # Drop frame 26 and 55-76.
        extra[5:17] + left[103:131] + [130] * 8 +  # Insert a shot, then freeze.
        left[131:150] + [black] * 4 +  # Shorten the six-frame black run.
        left[156:188] + extra[17:]  # Replace the last four frames with three.
    )
    return left, right, [b"".join(frames[i] for i in ids) for ids in (left, right)]


def encode(cache, version, raw, name, codec, crf):
    args = ["-f", "rawvideo", "-s", SIZE, "-r", str(FPS), "-pix_fmt", "yuv420p",
            "-i", "-", "-c:v", codec, "-threads", "2", "-preset", "fast", "-crf", str(crf)]
    if codec == "libx265":
        args.extend(["-x265-params", "pools=1:frame-threads=1:log-level=error"])
    digest = sha256(version + repr(args).encode())
    digest.update(raw)
    path = cache / f"{name}-{codec}-{crf}-{digest.hexdigest()[:20]}.mkv"
    marker = path.with_suffix(".sha256")
    if path.is_symlink() or marker.is_symlink():
        raise ValueError(f"unexpected symlink in cache for {path}")
    if path.exists() or marker.exists():
        if (path.is_file() and marker.is_file() and
                sha256(path.read_bytes()).hexdigest() == marker.read_text()):
            return path
        raise ValueError(f"refusing to overwrite unverified cache entry {path}")
    with tempfile.TemporaryDirectory(dir=cache) as folder:
        out = Path(folder) / "out.mkv"
        subprocess.run(FFMPEG + ["-n"] + args + [out], input=raw, check=True)
        os.link(out, path)  # Fails if an entry appeared during encoding.
        with marker.open("x") as f:
            f.write(sha256(out.read_bytes()).hexdigest())
    return path


def score(report, left, right):
    pairs = [(i, j) for i, j, distance in report["pairs"]]
    for k, (side, ids) in enumerate((("left", left), ("right", right))):
        indices = [p[k] for p in pairs] + [i for i, reason in report[side + "_gaps"]]
        if report[side + "_count"] != len(ids) or sorted(indices) != list(range(len(ids))):
            raise ValueError(f"invalid {side} frame coverage")
    a, b = Counter(left), Counter(right)
    unique = {x for x in a if a[x] == b[x] == 1}
    correct = [(i, j) for i, j in pairs if left[i] == right[j] and left[i] in unique]
    wrong = [(i, j) for i, j in pairs if left[i] != right[j]]
    # Every occurrence of a duplicated identity is ambiguous, even the first.
    ambiguous = len(pairs) - len(correct) - len(wrong)
    # Delay is the number of missed reference frames in the next unique run.
    # Null means no recovery before the next edit.
    delays = {}
    for label, start, stop in [("lead", 0, 26), ("drop", 27, 55), ("cut", 77, 103),
                               ("insert", 103, 130), ("freeze", 131, 150), ("black", 156, 188)]:
        delays[label] = min((i - start for i, _ in correct if start <= i < stop), default=None)
    return dict(correct=len(correct), wrong=len(wrong), ambiguous_accepted=ambiguous,
                unique_shared=len(unique), recall=round(len(correct) / len(unique), 5),
                precision=round(len(correct) / len(pairs), 5) if pairs else None,
                false_matches=wrong, recovery_frames=delays)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cache", type=Path, default=CACHE)
    parser.add_argument("--codec", choices=("libx264", "libx265"))
    reference = parser.add_mutually_exclusive_group()
    reference.add_argument("--reference-crf", type=int, default=12, help="reference CRF (default 12)")
    reference.add_argument("--matched", action="store_true", help="match reference CRF to candidate")
    parser.add_argument("binary", type=Path)
    parser.add_argument("flags", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    version = subprocess.check_output(FFMPEG + ["-version"])
    encoders = subprocess.check_output(FFMPEG + ["-encoders"]).split()
    codecs = [args.codec or "libx264"]
    if not args.codec and b"libx265" in encoders:
        codecs.append("libx265")
    left, right, raw = fixture()
    print(json.dumps(dict(size=SIZE, fps=FPS, left=len(left), right=len(right),
                          preset="fast", flags=args.flags, ffmpeg=version.splitlines()[0].decode())), flush=True)
    for codec in codecs:
        for crf in (12, 23, 34, 43, 48):
            ref = crf if args.matched else args.reference_crf
            paths = [encode(args.cache, version, raw[0], "left", codec, ref),
                     encode(args.cache, version, raw[1], "right", codec, crf)]
            run = subprocess.run([args.binary.resolve()] + args.flags + paths, stdout=subprocess.PIPE)
            if run.returncode not in (0, 2):
                run.check_returncode()
            metrics = score(json.loads(run.stdout), left, right)
            print(json.dumps(dict(codec=codec, reference_crf=ref, crf=crf, **metrics)), flush=True)


if __name__ == "__main__":
    main()
