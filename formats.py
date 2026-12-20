#!/usr/bin/env python3
"""Synthetic format and edit sweep. Run python3 formats.py PATH_TO_BINARY.

Requires FFmpeg, FFprobe and Python 3.10+. Outputs JSON Lines. Each source ID
denotes one distinct picture before encoding. The same edit is reused across
formats, so aggregate pair counts are repeated trials, not independent samples.
Challenge scores describe limits and do not gate recall. A fixture error,
invalid report, or incorrect or incomplete ordinary map fails the run.
"""
import argparse
from collections import Counter
from dataclasses import dataclass
from fractions import Fraction
from functools import cache
import json
import os
from pathlib import Path
import subprocess
import tempfile


W, H = 320, 192
SIZE = f"{W}x{H}"
RATE = "30000/1001"
FULL = tuple(range(80))
# Trim the head, drop a picture and a run, then insert three unseen pictures.
EDIT = FULL[5:22] + FULL[23:47] + FULL[52:63] + (80, 81, 82) + FULL[63:]
FFMPEG = os.environ.get("FRAMEALIGN_FFMPEG", "ffmpeg")
ENV = {k: v for k, v in os.environ.items() if k != "FFREPORT"}


def run(args, data=b"", exits=(0,)):
    proc = subprocess.run(args, input=data, capture_output=True, timeout=45, env=ENV)
    if proc.returncode not in exits:
        raise ValueError(f"exit_{proc.returncode}")
    return proc.stdout, proc.returncode


def ffmpeg(*args, data=b""):
    return run([FFMPEG, "-nostdin", "-hide_banner", "-v", "error", "-n", *args], data)[0]


def check(ok, label):
    if not ok:
        raise ValueError(label)


def pictures():
    size = W * H * 3 // 2

    def source(length, filters=""):
        raw = ffmpeg("-f", "lavfi", "-i", f"testsrc2=size={SIZE}:rate={RATE}" + filters,
                     "-frames:v", str(length), "-pix_fmt", "yuv420p", "-f", "rawvideo", "-")
        check(len(raw) == length * size, "source_count")
        return [raw[i:i + size] for i in range(0, len(raw), size)]

    pool = source(40)
    # A second shot: three independently moving rectangles on a neutral field.
    for n in range(43):
        y = bytearray([42]) * (W * H)
        for x0, y0, w, h, tone in (
            (6 * n, 16 + abs(20 - n) * 3, 62, 66, 219),
            (250 - 5 * n, 104 - abs(17 - n) * 3, 52, 80, 116),
            (26 + 3 * n, 150 - 3 * n, 122, 26, 175),
        ):
            for row in range(y0, y0 + h):
                off = row * W + x0
                y[off:off + w] = bytes([tone]) * w
        pool.append(bytes(y) + bytes([128]) * (W * H // 2))
    pool.extend(source(101, ",hflip,negate"))
    check(len(set(pool)) == len(pool) and all(len(p) == size for p in pool), "source_ids")
    return pool


@dataclass(frozen=True)
class Clip:
    name: str
    ext: str = "mkv"
    encoder: str = "ffv1"
    pix: str = "yuv420p"
    ids: tuple = EDIT
    rate: str = RATE
    field: str = ""
    vf: str = ""
    multi: bool = False

    def raw_args(self):
        return ["-f", "rawvideo", "-pixel_format", self.pix, "-video_size", SIZE,
                "-framerate", self.rate] if self.encoder == "rawvideo" else []


CODECS = {
    "libx264": ("h264", "-preset veryfast -crf 20 -bf 2"),
    "libx265": ("hevc", "-preset fast -crf 22 -x265-params pools=1:frame-threads=1:log-level=error"),
    "mpeg2video": ("mpeg2video", "-q:v 2 -bf 2"),
    "prores_ks": ("prores", "-profile:v 2"),
    "libvpx-vp9": ("vp9", "-deadline realtime -cpu-used 6 -b:v 0 -crf 25"),
    "libsvtav1": ("av1", "-preset 11 -crf 28"),
    "libaom-av1": ("av1", "-cpu-used 8 -crf 28 -b:v 0"),
}
RAW = ("yuv420p", "yuv422p", "yuv444p", "nv12", "gray", "gray10le",
       "yuv420p10le", "yuv422p10le", "yuv444p10le")
MUXER = {"mkv": "matroska", "ts": "mpegts", "yuv": "rawvideo"}


@cache
def formats(encoder):
    for line in ffmpeg("-h", f"encoder={encoder}").decode().splitlines():
        if line.strip().startswith("Supported pixel formats:"):
            return set(line.split(":", 1)[1].split())
    return None


def unavailable(clips, encoders, muxers):
    missing = set()
    for clip in clips:
        muxer = MUXER.get(clip.ext, clip.ext)
        if muxer not in muxers:
            missing.add("muxer=" + muxer)
        if clip.multi and "pcm_s16le" not in encoders:
            missing.add("encoder=pcm_s16le")
        if clip.encoder not in encoders:
            missing.add("encoder=" + clip.encoder)
        elif formats(clip.encoder) and clip.pix not in formats(clip.encoder):
            missing.add(clip.encoder + "=" + clip.pix)
    return sorted(missing)


def cases(encoders):
    av1 = "libsvtav1" if "libsvtav1" in encoders else "libaom-av1"
    ref = Clip("reference", ids=FULL)
    ordinary = [
        Clip("ffv1"),
        Clip("rgb", pix="bgr0"),
        Clip("avc", "mp4", "libx264"),
        Clip("hevc10", "mp4", "libx265", "yuv420p10le"),
        Clip("prores422", "mov", "prores_ks", "yuv422p10le"),
        Clip("avc_ts", "ts", "libx264"),
        Clip("mpeg2_tff", "ts", "mpeg2video", field="tff"),
        Clip("mpeg2_bff", "ts", "mpeg2video", "yuv422p", field="bff"),
        Clip("mpeg2_mxf", "mxf", "mpeg2video", "yuv422p"),
        Clip("vp9", "webm", "libvpx-vp9"),
        Clip("av1", "mkv", av1),
        Clip("anamorphic", "mp4", "libx264", vf="setsar=4/3"),
        Clip("vfr", vf="setpts=N+floor(N/5)"),
        Clip("two_video_two_audio", multi=True),
        Clip("trim_31", ids=FULL[31:]),
        *[Clip("raw_" + pix, "yuv", "rawvideo", pix) for pix in RAW],
    ]
    for clip in ordinary:
        yield "ordinary", ref, clip
    raw_left = Clip("ref_raw", "yuv", "rawvideo", "nv12", FULL)
    yield "ordinary", raw_left, Clip("raw_yuv444p10le", "yuv", "rawvideo", "yuv444p10le")
    yield "challenge", ref, Clip("sample_half", ids=FULL[::2], rate="15000/1001")
    yield "challenge", ref, Clip("sample_four_of_five", rate="24000/1001",
                                 ids=tuple(i for i in FULL if i % 5 != 4))
    # The two streams have nearby pictures but no common source ID.
    yield "challenge", Clip("even", ids=FULL[::2], rate="15000/1001"), Clip(
        "odd", ids=FULL[1::2], rate="15000/1001")
    # 101 leading pictures exceed the default recovery radius of 96.
    yield "challenge", ref, Clip("leader_101", ids=tuple(range(83, 184)) + FULL)


def encode(folder, clip, pool):
    path = folder / (clip.name + "." + clip.ext)
    codec, flags = CODECS.get(clip.encoder, (clip.encoder, ""))
    args = ["-f", "rawvideo", "-pixel_format", "yuv420p", "-video_size", SIZE,
            "-framerate", clip.rate, "-i", "-"]
    if clip.multi:
        # An unrelated second video is marked default. The first video must win.
        args += ["-f", "lavfi", "-i", "color=c=blue:size=160x96:duration=1",
                 "-f", "lavfi", "-i", "sine=frequency=440:duration=1",
                 "-map", "2:a", "-map", "0:v", "-map", "1:v", "-map", "2:a",
                 "-disposition:v:0", "0", "-disposition:v:1", "default", "-c:a", "pcm_s16le"]
    if clip.field:
        args += ["-vf", "setfield=" + clip.field, "-flags", "+ilme+ildct"]
    if clip.vf:
        args += ["-vf", clip.vf]
    args += ["-c:v", clip.encoder, "-threads:v", "2", *flags.split(),
             "-pix_fmt", clip.pix, "-fps_mode", "passthrough"]
    if clip.raw_args():
        args += ["-f", "rawvideo"]
    ffmpeg(*args, path, data=b"".join(pool[i] for i in clip.ids))
    probe = run(["ffprobe", "-v", "error", *clip.raw_args(), "-count_frames", "-show_streams",
                 "-of", "json", path])[0]
    streams = json.loads(probe)["streams"]
    video = [s for s in streams if s["codec_type"] == "video"]
    if clip.multi:
        check(Counter(s["codec_type"] for s in streams) == {"video": 2, "audio": 2}
              and video[1]["disposition"]["default"] == 1
              and video[0]["disposition"]["default"] == 0, "stream_layout")
    first = video[0]
    check(first["codec_name"] == codec and first["pix_fmt"] == clip.pix, "codec_or_pixel_format")
    check(int(first["nb_read_frames"]) == len(clip.ids), "fixture_count")
    if clip.field:
        check(first["field_order"] == clip.field[0] * 2, "field_order")
    if clip.name == "anamorphic":
        check(first["sample_aspect_ratio"] == "4:3", "sample_aspect_ratio")
    return path


def timing(t, clip):
    n = len(clip.ids)
    vfr = clip.name == "vfr"
    check((t["width"], t["height"]) == (W, H), "dimensions")
    check(t["bit_depth"] == (10 if clip.pix.endswith("10le") else 8), "depth")
    check(t["interlaced_frames"] == (n if clip.field else 0)
          and t["top_field_first_frames"] == (n if clip.field == "tff" else 0)
          and t["bottom_field_first_frames"] == (n if clip.field == "bff" else 0), "field_counts")
    check(t["cadence"] == ("variable" if vfr else "constant"), "cadence")
    pts = t["pts_us"]
    check(pts is not None and len(pts) == n, "pts_count")
    # Compare elapsed times only. Matroska and WebM round to millisecond ticks.
    tick = 1_000_000 / float(Fraction(clip.rate))
    tolerance = 1000 if clip.ext in ("mkv", "webm") else 2
    check(all(abs(p - pts[0] - (i + (i // 5 if vfr else 0)) * tick) <= tolerance
              for i, p in enumerate(pts)), "pts_spacing")


def score(binary, clips, paths, flags):
    args = [binary, *flags]
    for side, clip in zip(("left", "right"), clips):
        if clip.raw_args():
            args += ["--" + side + "-raw", f"{SIZE}:{clip.pix}:{clip.rate}"]
    raw, code = run([*args, *paths], exits=(0, 2))
    report = json.loads(raw)
    pairs = [(i, j) for i, j, d in report["pairs"]]
    check(len(pairs) == report["matched_count"] and code == (0 if pairs else 2), "pair_count")
    expected = "complete" if all(len(c.ids) == len(pairs) for c in clips) else (
        "partial" if pairs else "unresolved")
    check(report["status"] == expected, "status")
    for index, (side, clip) in enumerate(zip(("left", "right"), clips)):
        check(len(set(clip.ids)) == len(clip.ids), "duplicate_source")
        check(report[side + "_count"] == len(clip.ids), "decoded_count")
        used = [p[index] for p in pairs]
        gaps = [i for i, reason in report[side + "_gaps"]]
        check(used == sorted(used) and sorted(used + gaps) == list(range(len(clip.ids))), "coverage")
        timing(report[side + "_timing"], clip)
    left, right = (c.ids for c in clips)
    wrong = [(i, j) for i, j in pairs if left[i] != right[j]]
    possible = len(set(left) & set(right))
    correct = len(pairs) - len(wrong)
    return dict(decoded=[len(left), len(right)], unique_shared=possible, correct=correct,
                wrong=len(wrong), false_matches=wrong, missed=possible - correct,
                recall=round(correct / possible, 5) if possible else None)


def emit(**row):
    print(json.dumps(row), flush=True)


def trials(encoders):
    for group, left, right in cases(encoders):
        yield group, left, right, []
        if right.name == "leader_101":
            yield group, left, right, ["--search", "101"]


def sweep(binary, folder):
    encoders = {w[1] for line in ffmpeg("-encoders").decode().splitlines()
                if len(w := line.split()) > 1 and w[0].startswith(("V", "A"))}
    muxers = {w[1] for line in ffmpeg("-muxers").decode().splitlines()
              if len(w := line.split()) > 1 and w[0] == "E"}
    pool = pictures()
    cache = {}
    totals = {"ordinary": Counter(), "challenge": Counter()}
    failures = 0
    emit(kind="fixture", size=SIZE, rate=RATE, ffmpeg=ffmpeg("-version").decode().split()[2])
    for group, left, right, flags in trials(encoders):
        row = dict(kind="trial", group=group, left=left.name, right=right.name,
                   container=right.ext, encoder=right.encoder, pixel_format=right.pix,
                   nominal_rates=[left.rate, right.rate], flags=flags)
        missing = unavailable((left, right), encoders, muxers)
        if missing:
            emit(**row, status="unsupported", unavailable=missing)
            totals[group]["unsupported"] += 1
            continue
        stage = "fixture"
        try:
            for clip in (left, right):
                if clip not in cache:
                    cache[clip] = encode(folder, clip, pool)
            stage = "validation"
            metrics = score(binary, (left, right), (cache[left], cache[right]), flags)
        except (ValueError, KeyError, TypeError, IndexError, OSError, subprocess.TimeoutExpired) as exc:
            reason = str(exc) if type(exc) is ValueError and str(exc).isidentifier() else type(exc).__name__
            emit(**row, status="error", stage=stage, reason=reason)
            failures += 1
            totals[group]["errors"] += 1
            continue
        exact = metrics["missed"] == metrics["wrong"] == 0
        emit(**row, status="exact" if exact else "inexact", **metrics)
        failures += int(group == "ordinary" and not exact)
        totals[group]["scored"] += 1
        totals[group]["exact"] += int(exact)
        totals[group].update({k: metrics[k] for k in ("unique_shared", "correct", "missed", "wrong")})
    failures += int(not totals["ordinary"]["scored"])
    emit(kind="summary", **totals, failures=failures)
    return int(failures > 0)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="framealign-formats-") as tmp:
        raise SystemExit(sweep(args.binary.resolve(), Path(tmp)))
