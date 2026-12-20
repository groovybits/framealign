#!/usr/bin/env python3
"""Test stream inputs with Python 3.10+, FFmpeg (libx264, AAC) and synthetic media.

Run python3 streams.py target/release/framealign [--http].
Only --http opens a socket, on IPv4 loopback with an ephemeral port.
Each output line is JSON. An error in any fixture or trial fails the run.
"""

import argparse
from contextlib import contextmanager
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import tempfile
import threading
import time


ENV = {k: v for k, v in os.environ.items()
       if k != "FFREPORT" and not k.lower().endswith("_proxy")}
ENV["no_proxy"] = "127.0.0.1"
FRAMES = ("--frames", "24")
DURATION = ("--duration", "1.5")
SOURCE = "source.mp4"
SINGLE = "single.ts"
MULTI = "multi.ts"
PLAYLISTS = ("mpegts.m3u8", "fmp4.m3u8")


def emit(**record):
    print(json.dumps(record), flush=True)


def fixtures(folder):
    def ffmpeg(*args):
        subprocess.run([ENV.get("FRAMEALIGN_FFMPEG", "ffmpeg"), "-v", "error",
                        "-nostdin", "-n", *args], cwd=folder, env=ENV, timeout=30, check=True)

    # Encode once. Every positive case must recover an exact prefix of this sequence.
    ffmpeg("-f", "lavfi", "-i", "testsrc2=size=320x192:rate=24:duration=3",
           "-c:v", "libx264", "-threads:v", "1", "-preset", "veryfast",
           "-crf", "16", "-g", "24", "-sc_threshold", "0",
           "-movflags", "+frag_keyframe+empty_moov+default_base_moof", SOURCE)
    ffmpeg("-i", SOURCE, "-c", "copy", "-mpegts_service_id", "100", SINGLE)
    # Audio, black video, real video. Only video ordinal 1 in program 200 matches.
    ffmpeg("-i", SOURCE, "-f", "lavfi", "-i", "color=black:s=160x96:r=24:d=3",
           "-f", "lavfi", "-i", "sine=duration=3", "-map", "2:a", "-map", "1:v",
           "-map", "0:v", "-c:a", "aac", "-c:v:0", "libx264", "-c:v:1", "copy",
           "-program", "program_num=100:st=0:st=1", "-program", "program_num=200:st=2", MULTI)
    for playlist in PLAYLISTS:
        kind = Path(playlist).stem
        ffmpeg("-i", SOURCE, "-c", "copy", "-f", "hls", "-hls_time", "1",
               "-hls_segment_type", kind, "-hls_playlist_type", "vod", playlist)
        manifest = (folder / playlist).read_text()
        if manifest.count("#EXTINF:") != 3 or ("#EXT-X-MAP:" in manifest) != (kind == "fmp4"):
            raise ValueError(f"unexpected segments in {playlist}")


@contextmanager
def serve(folder):
    waiting = threading.Event()
    stop = threading.Event()
    opened = {"/" + name: threading.Event() for name in (SINGLE, SOURCE)}

    class Handler(SimpleHTTPRequestHandler):
        def do_GET(self):
            if self.path == "/stall.ts":
                waiting.set()
                stop.wait(15)
                return
            if self.path in opened:
                # Paired URLs must both open before either receives media.
                opened[self.path].set()
                if not all(event.wait(4) for event in opened.values()):
                    self.send_error(503)
                    return
            super().do_GET()

        def log_message(self, *args):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=folder)) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/", waiting
        finally:
            stop.set()
            server.shutdown()
            thread.join()


def verify(report, count):
    if report["format"] != "framealign/1" or report["status"] != "complete":
        raise ValueError("expected a complete framealign/1 map")
    if report["matched_count"] != count or report["pairs"] != [[i, i, 0] for i in range(count)]:
        raise ValueError(f"expected {count} identity pairs at zero distance")
    for side in ("left", "right"):
        if report[side + "_count"] != count or report[side + "_gaps"]:
            raise ValueError(f"wrong {side} count or gaps")
        timing = report[side + "_timing"]
        pts = timing["pts_us"]
        if not pts or len(pts) != count or timing["cadence"] != "constant":
            raise ValueError(f"missing or inconsistent {side} timing")
        if any(abs(p - pts[0] - i * 1_000_000 / 24) > 2 for i, p in enumerate(pts)):
            raise ValueError(f"wrong {side} spacing")


def sweep(binary, folder, http):
    passed = failed = 0

    def trial(name, left, right, flags=(), count=72, stdin=None, stalled=None):
        nonlocal passed, failed
        row = dict(kind="trial", name=name, flags=flags, expected=count)
        try:
            data = (folder / stdin).read_bytes() if stdin else b""
            start = time.monotonic()
            p = subprocess.run([binary, *flags, left, right], cwd=folder, env=ENV,
                               input=data, capture_output=True, timeout=10)
            elapsed = time.monotonic() - start
            row["exit"] = p.returncode
            error = p.stderr.decode(errors="replace")[:300]
            if count is None:
                if p.returncode != 1 or p.stdout or "framealign:" not in error:
                    raise ValueError("expected exit 1, a diagnostic and no report")
                if left == right == "-" and "stdin" not in error:
                    raise ValueError("expected a duplicate stdin diagnostic")
                if stalled is not None:
                    row["seconds"] = round(elapsed, 3)
                    if not stalled.is_set() or not 1.5 <= elapsed <= 6:
                        raise ValueError(f"deadline not enforced: {error}")
            else:
                if p.returncode:
                    raise ValueError(error or "unexpected exit")
                report = json.loads(p.stdout)
                row["decoded"] = [report["left_count"], report["right_count"]]
                row["matched"] = report["matched_count"]
                verify(report, count)
        except (OSError, subprocess.TimeoutExpired, ValueError, KeyError, TypeError) as exc:
            failed += 1
            emit(**row, status="error", error=str(exc))
        else:
            passed += 1
            emit(**row, status="pass")

    trial("seconds", SOURCE, SINGLE, DURATION, 36)
    trial("frames", SINGLE, SOURCE, FRAMES, 24)
    trial("right_video", SINGLE, MULTI, ("--left-video", "0", "--right-video", "1"))
    trial("left_video", MULTI, SINGLE, ("--left-video", "1", "--right-video", "0"))
    trial("right_program", SINGLE, MULTI, ("--left-program", "100", "--right-program", "200"))
    trial("left_program", MULTI, SINGLE, ("--left-program", "200", "--right-program", "100"))
    for playlist in PLAYLISTS:
        trial("local_" + playlist, SOURCE, playlist)
    trial("stdin_fmp4", "-", SINGLE, FRAMES, 24, stdin=SOURCE)
    trial("stdin_mpegts", SOURCE, "-", DURATION, 36, stdin=SINGLE)
    trial("missing_video", SOURCE, MULTI, ("--right-video", "2"), None)
    trial("missing_program", MULTI, SOURCE, ("--left-program", "300"), None)
    trial("double_stdin", "-", "-", FRAMES, None, stdin=SINGLE)
    if http:
        with serve(folder) as (url, waiting):
            for playlist in PLAYLISTS:
                trial("http_" + playlist, SOURCE, url + playlist, DURATION, 36)
            trial("paired_urls", url + SINGLE, url + SOURCE, FRAMES, 24)
            trial("deadline", url + "stall.ts", SOURCE, (*FRAMES, "--timeout", "2"),
                  None, stalled=waiting)
    emit(kind="summary", http=http, passed=passed, errors=failed)
    return int(failed > 0)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--http", action="store_true", help="include loopback HTTP tests")
    args = parser.parse_args()
    try:
        with tempfile.TemporaryDirectory(prefix="framealign-streams-") as tmp:
            fixtures(Path(tmp))
            raise SystemExit(sweep(args.binary.resolve(), Path(tmp), args.http))
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        emit(kind="setup", status="error", error=str(exc))
        raise SystemExit(1)
