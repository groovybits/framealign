"""Compare two FrameAlign binaries on a fixed generated holdout."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

import numpy as np

BASE_SHA = "8cbc46c89c7c9a3e835871f9b456d7ec8a5c45dd84dbc8a38b5373bcdbb084e1"
COMMON = ["--sadd", "--phash", "mean64", "--temporal"]
EXTRA = ["--check-mixes", "--recover-overlays"]
W, H, N, FPS = 288, 162, 100, 25
A, B = 37, 62
CRFS = (18, 30, 42)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def render(n, seed):
    # Pan a textured backdrop under independently moving, colored discs.
    y, x = np.indices((H, W), dtype=np.int32)
    frames = []
    for t in range(n):
        u = (x + (3*t)//2 + seed*73) % 377
        v = (y - t//3 + seed*29) % 183
        luma = 63 + ((u*2 + v*3) % 71) + 23*((u//37 + v//29) % 2)
        cb = 96 + u % 64
        cr = 101 + (v*2 + u//8) % 53
        for k in range(5):
            cx = abs(((t*(k+2) + 113*k + 51*seed) % (2*W)) - W)
            cy = abs(((t*(6-k) + 61*k + 87*seed) % (2*H)) - H)
            r = 15 + 4*k
            d = (x-cx)**2 + (y-cy)**2
            m = d < r*r
            luma[m] = (200 if k % 2 == 0 else 28) + (d[m]//23) % 24
            cb[m], cr[m] = 55 + 35*k, 208 - 37*k
        planes = [luma, cb[::2, ::2], cr[::2, ::2]]
        frames.append(np.concatenate([p.ravel() for p in planes]).astype(np.uint8))
    return np.array(frames)


def fixtures():
    ref, other = render(N, 1), render(N, 4)
    ids = list(range(N))
    hole = ids[:A] + [None]*(B-A) + ids[B:]
    yield "unaltered", ref, ref, ids
    yield "insert_25", ref, np.vstack([ref[:A], other[:B-A], ref[A:]]), ids[:A] + [None]*(B-A) + ids[A:]
    decorated = ref.copy()
    patch = decorated[:, :W*H].reshape(N, H, W)[:, 8:42, 182:278]
    patch[:] = 224
    patch[:, 5:-5, 5:-5] = 36
    patch[:, 12:-12, 14:-14] = 191
    yield "corner_badge", ref, decorated, ids
    for p in (20, 35, 50):
        mixed = ref.copy()
        m = ref[A:B].astype(np.uint16)
        n = ref[A+1:B+1].astype(np.uint16)
        mixed[A:B] = ((m*(100-p) + n*p + 50)//100).astype(np.uint8)
        yield f"blend_{100-p}_{p}", ref, mixed, hole
    yield "even_vs_odd", ref[::2], ref[1::2], [None]*(N//2)
    yield "different_motion", ref, other, [None]*N


def validated():
    for name, src, dst, labels in fixtures():
        ids = {sha(f): i for i, f in enumerate(src)}
        if len(ids) != len(src) or len(dst) != len(labels):
            raise ValueError("Fixture length or uniqueness error")
        if name == "corner_badge":
            # A spatial overlay retains the underlying temporal identity.
            mask = np.ones(src.shape[1], dtype=bool)
            mask[:W*H].reshape(H, W)[8:42, 182:278] = False
            if not np.array_equal(src[:, mask], dst[:, mask]):
                raise ValueError("Unexpected changes outside the badge")
        elif [ids.get(sha(f)) for f in dst] != labels:
            raise ValueError("Invalid reference mapping for " + name)
        yield name, src, dst, {(i, j) for j, i in enumerate(labels) if i is not None}


def execute(cmd, data=None, allowed=(0,)):
    p = subprocess.run(cmd, input=data, capture_output=True, timeout=60)
    if p.returncode not in allowed:
        raise RuntimeError(p.stderr.decode(errors="replace")[-600:])
    return p.stdout


def encode(path, frames, rate, crf=None):
    codec = (["-c:v", "ffv1"] if crf is None else
             ["-c:v", "libx264", "-preset", "veryfast", "-crf", str(crf)])
    execute(["ffmpeg", "-v", "error", "-nostdin", "-n", "-f", "rawvideo", "-pix_fmt",
             "yuv420p", "-s", f"{W}x{H}", "-r", rate, "-i", "-", "-an", *codec,
             "-threads", "2", "-fps_mode", "passthrough", path], frames.tobytes())


def mapping(cmd, a, b):
    r = json.loads(execute([*cmd, a[0], b[0]], allowed=(0, 2)))
    if (r["left_count"], r["right_count"]) != (a[1], b[1]):
        raise ValueError("Frame count changed")
    prev = (-1, -1)
    pairs = set()
    for i, j, _ in r["pairs"]:
        if not (prev[0] < i < a[1] and prev[1] < j < b[1]):
            raise ValueError("Invalid pair map")
        prev = i, j
        pairs.add(prev)
    return pairs


def compare(cmd, a, b, truth):
    fwd = mapping(cmd, a, b)
    rev = {(j, i) for i, j in mapping(cmd, b, a)}
    def score(found):
        wrong = sorted(found - truth)
        return dict(correct=len(found & truth), missed=len(truth - found), wrong=len(wrong),
                    wrong_sample=wrong[:4])
    return dict(forward=score(fwd), reverse=score(rev), asymmetric=len(fwd ^ rev))


def measure(temp, commands):
    for name, left, right, truth in validated():
        rate = "25/2" if name == "even_vs_odd" else str(FPS)
        a = (temp / f"{name}_ref.mkv", len(left))
        encode(a[0], left, rate)
        for crf in CRFS:
            b = (temp / f"{name}_{crf}.mkv", len(right))
            encode(b[0], right, rate, crf)
            row = dict(case=name, crf=crf, eligible=len(truth), candidate_frames=len(right))
            for tag, command in commands.items():
                row[tag] = compare(command, a, b, truth)
            yield row


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("baseline", type=Path)
    cli.add_argument("candidate", type=Path)
    args = cli.parse_args()
    commands = {"alpha7": [args.baseline.resolve(strict=True), *COMMON],
                "candidate": [args.candidate.resolve(strict=True), *EXTRA, *COMMON]}
    hashes = {k: sha(v[0].read_bytes()) for k, v in commands.items()}
    if hashes["alpha7"] != BASE_SHA:
        raise ValueError("Baseline is not the pinned alpha.7 binary")
    report = dict(sha256=hashes, script_sha256=sha(Path(__file__).read_bytes()),
                  flags={k: v[1:] for k, v in commands.items()},
                  ffmpeg=execute(["ffmpeg", "-version"]).decode().splitlines()[0])
    with tempfile.TemporaryDirectory(dir=Path(__file__).resolve().parent) as tmp:
        report["rows"] = list(measure(Path(tmp), commands))
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
