#!/usr/bin/env python3
"""Check local HLS variants, discontinuities, ad breaks, limits and DASH.

Run python3 adaptive.py FRAMEALIGN [--strict] [--dash-ffmpeg PATH] [--http].
Keep hls_periods.py beside this script. --strict checks that FrameAlign itself
rejects unsupported local playlists. Only --http opens a loopback socket.
"""
import argparse
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import threading
import time


ENV = {k: v for k, v in os.environ.items() if k != "FFREPORT" and not k.lower().endswith("_proxy")}
ENV["no_proxy"] = "127.0.0.1"
HELPER = Path(__file__).resolve().with_name("hls_periods.py")
FORMATS = ("mpegts", "fmp4")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def fixtures(root):
    def ff(*args):
        subprocess.run(["ffmpeg", "-nostdin", "-loglevel", "error", "-n", *args],
                       cwd=root, env=ENV, check=True, timeout=30)

    for name, size, seconds, filt, crf in (
        ("ref", "320x192", 4, "null", "15"),
        ("low", "160x96", 4, "null", "26"),
        ("ad", "320x192", 1, "hflip,negate", "16"),
    ):
        source = f"testsrc2=s={size}:r=24:d={seconds}"
        ff("-f", "lavfi", "-i", source, "-vf", filt, "-an", "-c:v", "libx264",
           "-preset", "veryfast", "-crf", crf, "-threads:v", "1", "-g", "24",
           "-bf", "0", "-sc_threshold", "0", name + ".mp4")
        for fmt in FORMATS:
            ff("-i", name + ".mp4", "-c", "copy", "-f", "hls", "-hls_time", "1",
               "-hls_playlist_type", "vod", "-hls_segment_type", fmt,
               "-hls_fmp4_init_filename", name + "-init.mp4", f"{name}-{fmt}.m3u8")

    for fmt in FORMATS:
        def write(label, content):
            (root / f"{label}-{fmt}.m3u8").write_text(content, encoding="ascii")

        def read(label):
            return (root / f"{label}-{fmt}.m3u8").read_text(encoding="ascii")

        write("master", f"#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=200000,RESOLUTION=160x96\n"
              f"low-{fmt}.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=320x192\n"
              f"ref-{fmt}.m3u8\n")
        ref = read("ref").split("#EXTINF:")
        ad = read("ad").split("#EXTINF:")
        require(len(ref) == 5 and len(ad) == 2, "unexpected GOP count")
        before = "#EXTINF:".join(ref[:3])
        after = "#EXTINF:" + "#EXTINF:".join(ref[3:])
        reset = "#EXT-X-DISCONTINUITY\n"
        init = '#EXT-X-MAP:URI="{}-init.mp4"\n' if fmt == "fmp4" else ""
        spot = (reset + init.format("ad") + "#EXTINF:" +
                ad[1].split("#EXT-X-ENDLIST")[0] + reset + init.format("ref"))
        write("insert", before + spot + after)
        write("replace", before + spot + "#EXTINF:" + ref[4])
        write("gap", before + "#EXT-X-GAP\n" + after)
        write("missing", before + after.replace(f"ref-{fmt}2.", "missing2."))
        write("live", read("ref").replace("#EXT-X-ENDLIST\n", "").replace(
            "#EXT-X-PLAYLIST-TYPE:VOD\n", ""))
    return ff


def verify(report, left, right, count, left_gap=(), right_gap=()):
    a = [n for n in range(left) if n not in left_gap]
    b = [n for n in range(right) if n not in right_gap]
    expected = [[i, j, 0] for i, j in zip(a, b)]
    require(report["status"] == ("partial" if left_gap or right_gap else "complete"),
            "unexpected report status")
    require(len(a) == len(b) == count == report["matched_count"] and
            expected == report["pairs"], "frame map changed")
    for side, total, gaps in (("left", left, left_gap), ("right", right, right_gap)):
        require(report[side + "_count"] == total, "unexpected decoded count")
        require([n for n, _ in report[side + "_gaps"]] == list(gaps), "wrong gap")
        timing = report[side + "_timing"]
        pts = timing["pts_us"]
        require(pts and len(pts) == total and timing["cadence"] == "constant" and
                all(abs(p - pts[0] - i * 1_000_000 / 24) < 3 for i, p in enumerate(pts)),
                "missing or inconsistent timestamps")


def sweep(opts, root):
    ff = fixtures(root)
    counts = {"pass": 0, "skip": 0, "error": 0}

    def emit(name, status, **row):
        counts[status] += 1
        print(json.dumps(dict(name=name, status=status, **row)), flush=True)

    def trial(name, left, right, expected=(96, 96, 96), *, helper=False, flags=(),
              decoder=None, width=None, deadline=False, stdin=False, unbounded=False):
        env = dict(ENV)
        if decoder:
            env["FRAMEALIGN_FFMPEG"] = str(decoder)
        seconds = "1" if deadline else "8"
        bounds = [] if unbounded else ["--timeout", seconds]
        args = [opts.binary, *bounds, "--temporal", "--sadd", *flags, left, right]
        if helper:
            args[:0] = [sys.executable, HELPER]
        report = root / (name + ".json")
        if expected is None:
            args.extend(["-o", report])
        try:
            start = time.monotonic()
            with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, cwd=root, env=env) as p:
                try:
                    if stdin:
                        p.wait(timeout=5)
                    out, err = p.communicate(timeout=12)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait()
                    raise ValueError("outer timeout") from None
            elapsed = time.monotonic() - start
            if expected is None:
                require(p.returncode == 1 and err and not out and not report.exists(),
                        "expected failure without a partial report")
                if "_native_reject_" in name:
                    require(b"HLS" in err, "missing HLS preflight diagnostic")
                if deadline:
                    require(b"deadline" in err and 0.9 < elapsed < 4.5, "deadline not enforced")
                emit(name, "pass", rejected=True, seconds=round(elapsed, 3))
            else:
                require(p.returncode == 0, "unexpected decoder failure")
                result = json.loads(out)
                verify(result, *expected)
                if width:
                    require(result["right_timing"]["width"] == width, "wrong variant")
                emit(name, "pass", left=result["left_count"], right=result["right_count"],
                     matched=result["matched_count"])
        except (ValueError, TypeError, KeyError, OSError, subprocess.SubprocessError) as exc:
            emit(name, "error", reason=str(exc))

    skipped = range(48, 72)
    for fmt in FORMATS:
        master = f"master-{fmt}.m3u8"
        for idx, source, width in (("0", "low.mp4", 160), ("1", "ref.mp4", 320)):
            trial(f"{fmt}_variant_{idx}", source, master, flags=("--right-video", idx), width=width)
        trial(fmt + "_bad_ordinal", "ref.mp4", master, None, flags=("--right-video", "2"))
        trial(fmt + "_limits", "ref.mp4", f"ref-{fmt}.m3u8", (30, 30, 30),
              flags=("--frames", "35", "--duration", "1.25"))
        trial(fmt + "_insert", "ref.mp4", f"insert-{fmt}.m3u8",
              (96, 120, 96, (), skipped), helper=True)
        trial(fmt + "_remove", f"insert-{fmt}.m3u8", "ref.mp4",
              (120, 96, 96, skipped, ()), helper=True)
        trial(fmt + "_replace", "ref.mp4", f"replace-{fmt}.m3u8",
              (96, 96, 72, skipped, skipped), helper=True)
        for kind in ("missing", "gap", "live"):
            trial(f"{fmt}_reject_{kind}", "ref.mp4", f"{kind}-{fmt}.m3u8", None, helper=True)
        if opts.strict:
            for kind in ("missing", "gap", "insert"):
                trial(f"{fmt}_native_reject_{kind}", "ref.mp4", f"{kind}-{fmt}.m3u8", None)
            trial(f"{fmt}_native_reject_open", "ref.mp4", f"live-{fmt}.m3u8", None,
                  unbounded=True)
            trial(f"{fmt}_live_timeout", "ref.mp4", f"live-{fmt}.m3u8", None, deadline=True)
    trial("blocked_stdin", "ref.mp4", "-", None, deadline=True, stdin=True)
    decoder = opts.dash_ffmpeg or ENV.get("FRAMEALIGN_FFMPEG", "ffmpeg")
    formats = subprocess.check_output([decoder, "-hide_banner", "-demuxers"],
                                      env=ENV, timeout=10, text=True)
    if re.search(r"^\s*D\s+dash\s", formats, re.M):
        for timeline in ("0", "1"):
            name = f"dash_{timeline}"
            (root / name).mkdir()
            mpd = name + "/manifest.mpd"
            ff("-i", "ref.mp4", "-c", "copy", "-f", "dash", "-seg_duration", "1",
               "-use_timeline", timeline, "-use_template", "1", mpd)
            trial(name, "ref.mp4", mpd, decoder=decoder)
    else:
        emit("dash", "skip", reason="no DASH demuxer")
    if opts.http:
        class Quiet(SimpleHTTPRequestHandler):
            def log_message(self, *args):
                pass
        try:
            server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Quiet, directory=root))
        except PermissionError:
            emit("http", "skip", reason="loopback listener denied")
        else:
            with server:
                t = threading.Thread(target=server.serve_forever, daemon=True)
                t.start()
                try:
                    for fmt in FORMATS:
                        url = f"http://127.0.0.1:{server.server_port}/master-{fmt}.m3u8"
                        trial("http_" + fmt, "ref.mp4", url, flags=("--right-video", "1"), width=320)
                finally:
                    server.shutdown()
                    t.join()
    print(json.dumps(dict(summary=counts)), flush=True)
    return int(bool(counts["error"]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--strict", action="store_true")
    parser.add_argument("--http", action="store_true")
    parser.add_argument("--dash-ffmpeg", type=Path)
    options = parser.parse_args()
    options.binary = options.binary.resolve(strict=True)
    if options.dash_ffmpeg:
        options.dash_ffmpeg = options.dash_ffmpeg.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="framealign-adaptive-") as tmp:
        raise SystemExit(sweep(options, Path(tmp)))
