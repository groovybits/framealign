"""Run with python3 edits.py PATH_TO_BINARY. Requires ffmpeg with libx264."""

import json
import random
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from functools import lru_cache
from pathlib import Path


FFMPEG = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
SIZE = 128
REASONS = {"flat", "distant", "ambiguous", "conflict"}


@lru_cache(None)
def frame(key):
    if key is None:
        return bytes([128]) * SIZE**2
    # Large, unique tiles survive downsampling. A fine checkerboard moves over them.
    rng = random.Random(3591 + key)
    tiles = [rng.randrange(32, 224) for _ in range(64)]
    return bytes(
        tiles[(y // 16) * 8 + x // 16] + (12 if ((x + key) // 2 + y // 2) % 2 else -12)
        for y in range(SIZE) for x in range(SIZE)
    )


def encode(path, ids, lossy=False):
    codec = ["libx264", "-crf", "32", "-threads", "1"] if lossy else ["ffv1"]
    subprocess.run(
        [FFMPEG, "-v", "error", "-y", "-f", "rawvideo", "-pixel_format", "gray",
         "-video_size", f"{SIZE}x{SIZE}", "-framerate", "24", "-i", "pipe:0",
         "-c:v", *codec, "-pix_fmt", "yuv420p", str(path)],
        input=b"".join(map(frame, ids)), check=True, timeout=30,
    )


def check(binary, folder, left, right, lossy=False):
    a, b = folder / "left.mkv", folder / "right.mkv"
    encode(a, left)
    encode(b, right, lossy)
    result = subprocess.run([binary, str(a), str(b)], capture_output=True, text=True, timeout=30)
    if result.returncode not in (0, 2):
        raise AssertionError(f"exit {result.returncode}: {result.stderr}")
    data = json.loads(result.stdout)

    # Ground truth comes only from the edit list. Duplicates on either side are unsafe.
    lc, rc = Counter(left), Counter(right)
    expected = [(i, right.index(k)) for i, k in enumerate(left)
                if k is not None and lc[k] == rc[k] == 1]
    full = len(expected) == len(left) == len(right)
    status = "complete" if full else "partial" if expected else "unresolved"
    assert (data["status"], result.returncode) == (status, 0 if expected else 2), data
    assert [(i, j) for i, j, _ in data["pairs"]] == expected, (expected, data)
    for _, _, distance in data["pairs"]:
        assert type(distance) is int and 0 <= distance <= (8 if lossy else 0), data

    for side, ids, other, paired in [
        ("left", left, rc, {i for i, _ in expected}),
        ("right", right, lc, {j for _, j in expected}),
    ]:
        gaps = data[side + "_gaps"]
        assert data[side + "_count"] == len(ids), data
        assert sorted(i for i, _ in gaps) == sorted(set(range(len(ids))) - paired), data
        for i, reason in gaps:
            assert reason in REASONS, data
            if ids[i] is None:
                assert reason == "flat", data
            elif other[ids[i]] > 1:
                assert reason == "ambiguous", data


def main(binary):
    base = list(range(12))
    duplicate = base[:6] + base[5:]
    doubled = [k for k in base for _ in range(2)]
    cases = [
        ("lossless identity", base, base),
        ("H.264 shift", base, [80, 81] + base, True),
        ("equal counts with insertion and deletion", base, base[:3] + [82] + base[3:8] + base[9:]),
        ("trimmed ends", base, base[2:-3]),
        ("padded ends", base[2:-3], base),
        ("duplicate candidate", base, duplicate),
        ("duplicate reference", duplicate, base),
        ("2x slow motion with repeated frames", base, doubled),
        ("duplicates on both sides", doubled, doubled),
        ("flat frame among matches", [0, None, 1], [0, None, 1]),
        ("uniform clips", [None] * 4, [None] * 4),
        ("independent clips", base, list(range(100, 112))),
    ]
    with tempfile.TemporaryDirectory(prefix="framequality-edits-") as tmp:
        for name, *args in cases:
            try:
                check(binary, Path(tmp), *args)
            except Exception as error:
                raise AssertionError(f"{name}: {error}") from error
            print("PASS", name)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    if not __debug__:
        sys.exit("This suite requires Python assertions. Disable optimized mode.")
    main(str(Path(sys.argv[1]).resolve()))
