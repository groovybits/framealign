#!/usr/bin/env python3
"""Offline watchdog, URL handling and decoder invocation tests on POSIX.

Run python3 deadline.py target/release/framealign. A temporary copy of
this script stands in for FFmpeg. No media files, sockets or DNS are used.
"""

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time


HTTPS = "https://camera.invalid:8443/private-path/a%20b.m3u8?key=fixture-token&n=1"
HTTP = "http://[::1]:8090/feed.ts?signature=fixture-token"
CANARIES = ("camera.invalid", "[::1]", "private-path", "fixture-token", "decoder-secret")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def decoder():
    inputs, modes = json.loads(os.environ["TEST_FEEDS"])
    address = sys.argv[sys.argv.index("-i") + 1]
    side = inputs.index(address)
    mode = modes[side]
    marker = Path(f"{side}.tmp")
    marker.write_text(json.dumps(dict(args=sys.argv[1:], report="FFREPORT" in os.environ)))
    marker.rename(f"{side}.json")
    # Neither decoder may complete until its peer has started.
    end = time.monotonic() + 3
    while not Path(f"{1 - side}.json").exists():
        if time.monotonic() >= end:
            return 20
        time.sleep(0.005)
    # Fill stderr beyond pipe capacity before writing to stdout, then leave
    # a sensitive-looking last line as a regression check on error reporting.
    print("x" * 131072, file=sys.stderr)
    print("decoder-secret", address, file=sys.stderr, flush=True)
    if mode == "stdin":
        sys.stdin.buffer.read(1)
        return 21
    if mode == "stall":
        time.sleep(10)
        return 22
    # A distinct non-flat thumbnail, also emitted before a nonzero exit.
    sys.stdout.buffer.write(bytes(range(256)) * 4)
    return 23 if mode == "fail" else 0


def invocation(record, address, timeout):
    args = record["args"]
    check(not record["report"], "decoder inherited FFREPORT")
    cut = args.index("-i")
    before, after = args[:cut], args[cut + 2:]
    check(args[cut + 1] == address, "changed input address")
    check(after[-3:] == ["-f", "rawvideo", "pipe:1"], "wrong decoder output")
    check(not set(after) & {"-protocol_whitelist", "-rw_timeout", "-timeout",
                            "-tls_verify", "-rtsp_transport"}, "input option on output")

    def value(flag):
        return before[before.index(flag) + 1]

    protocols = set(value("-protocol_whitelist").split(","))
    if address == "pipe:0":
        check(protocols == {"pipe"}, "stdin protocols")
        return
    scheme = address.split(":", 1)[0]
    check(scheme in protocols and not protocols & {"file", "pipe"}, "URL protocols")
    if scheme in ("https", "rtmps", "rtsps"):
        check(value("-tls_verify") == "1", "missing TLS verification")
    if scheme == "https":
        check("http" not in protocols, "HTTP allowed on HTTPS input")
    rtsp = scheme in ("rtsp", "rtsps")
    if rtsp:
        check(value("-rtsp_transport") == "tcp", "wrong RTSP transport")
    micros = int(value("-timeout" if rtsp else "-rw_timeout"))
    check(0 < micros <= timeout * 1_000_000, "input I/O timeout out of bounds")


def run(binary, folder, feeds, modes, flags):
    decoder_path = folder.parent / "ffmpeg"
    env = dict(os.environ, FRAMEALIGN_FFMPEG=str(decoder_path), FFREPORT="file=test.log",
               PATH=str(folder.parent) + os.pathsep + os.environ.get("PATH", ""),
               TEST_FEEDS=json.dumps((feeds, modes)))
    args = [binary, *flags, *("-" if f == "pipe:0" else f for f in feeds)]
    # Keep the writer open but never send data. The stdin child must be
    # terminated by FrameAlign even when its blocking read never completes.
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb") as reader, os.fdopen(write_fd, "wb"):
        start = time.monotonic()
        with subprocess.Popen(args, cwd=folder, env=env, stdin=reader, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, start_new_session=True) as process:
            try:
                out, err = process.communicate(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                raise ValueError("outer test timeout") from None
            elapsed = time.monotonic() - start
            try:
                os.killpg(process.pid, 0)
            except ProcessLookupError:
                pass
            else:
                os.killpg(process.pid, signal.SIGKILL)
                raise ValueError("decoder left running")
    check(not any(key.encode() in out + err for key in CANARIES), "leaked input or decoder log")
    return process.returncode, out, err.decode(errors="replace"), elapsed


def sweep(binary, root):
    fake = root / "ffmpeg"
    shutil.copyfile(__file__, fake)
    fake.chmod(0o700)
    passed = errors = 0

    def trial(name, feeds, modes=("ok", "ok"), timeout=None, expected=None, reject=False):
        nonlocal passed, errors
        folder = root / name
        folder.mkdir()
        flags = ["--timeout", str(timeout)] if timeout else []
        if expected or reject:
            flags += ["-o", "report.json"]
        row = dict(kind="trial", name=name)
        try:
            code, out, err, elapsed = run(binary, folder, feeds, modes, flags)
            row.update(exit=code, seconds=round(elapsed, 3))
            if reject:
                check(not any(folder.iterdir()), "invalid input reached decoder or produced a file")
            else:
                for side, address in enumerate(feeds):
                    marker = folder / f"{side}.json"
                    check(marker.exists(), f"decoder {side} never opened")
                    invocation(json.loads(marker.read_text()), address, timeout or 40)
            if expected or reject:
                check(code == 1 and not out and err.startswith("framealign:"), "wrong error outcome")
                check(not (folder / "report.json").exists(), "partial report on error")
                if expected:
                    check(expected in err, "wrong decoder error")
                if expected == "deadline":
                    check(0.9 <= elapsed <= 3, "wrong watchdog interval")
                if "fail" in modes:
                    check(elapsed < 3, "peer not cancelled promptly")
            else:
                check(code == 0 and not err, "unexpected decoder failure")
                report = json.loads(out)
                check(report["pairs"] == [[0, 0, 0]], "wrong synthetic pair")
                settings = report["settings"]
                check(settings["duration_limit"] == 10 and settings["timeout"] == 40,
                      "wrong stream defaults")
                for side, feed in zip(("left", "right"), feeds):
                    check(settings[side + "_source"] == feed.split(":")[0], "wrong source type")
        except (ValueError, KeyError, TypeError, IndexError, OSError) as exc:
            errors += 1
            print(json.dumps(dict(row, status="error", error=str(exc))), flush=True)
        else:
            passed += 1
            print(json.dumps(dict(row, status="pass")), flush=True)

    trial("web_ports_ipv6", (HTTPS, HTTP))
    trial("rtsp_multicast", ("rtsp://camera.invalid:8554/feed", "udp://@239.1.1.1:1234"))
    trial("secure_streams", ("rtsps://camera.invalid:322/feed", "rtmps://camera.invalid:443/app"))
    trial("tcp_srt", ("tcp://camera.invalid:65535", "srt://camera.invalid:9000"))
    trial("rtmp_rtp", ("rtmp://camera.invalid:1935/app", "rtp://127.0.0.1:5004"))
    trial("blocked_stdin", ("pipe:0", HTTPS), ("stdin", "ok"), 1, "deadline")
    trial("both_stalled", (HTTPS, HTTP), ("stall", "stall"), 1, "deadline")
    trial("failed_reference", (HTTPS, HTTP), ("fail", "stall"), 8, "reference: failed decoding")
    trial("failed_candidate", (HTTPS, HTTP), ("stall", "fail"), 8, "candidate: failed decoding")
    for name, url in [
        ("credentials", "https://user:fixture-token@camera.invalid:443/feed"),
        ("whitespace", "http://camera.invalid/private-path/a b"),
        ("scheme", "ftp://camera.invalid/private-path"),
        ("no_host", "https:///private-path"),
        ("port_without_host", "https://:8443/private-path"),
        ("empty_multicast", "udp://@"),
        ("empty_port", "http://camera.invalid:/feed"),
        ("zero_port", "http://camera.invalid:0/feed"),
        ("non_numeric_port", "http://camera.invalid:bad/feed"),
        ("oversized_port", "http://camera.invalid:65536/feed"),
        ("missing_ipv6_bracket", "https://[::1:8443/private-path"),
    ]:
        trial(name, (url, HTTP), reject=True)
    print(json.dumps(dict(kind="summary", passed=passed, errors=errors)))
    return int(errors > 0)


if __name__ == "__main__":
    if Path(sys.argv[0]).name == "ffmpeg":
        raise SystemExit(decoder())
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="framealign-deadline-") as tmp:
        raise SystemExit(sweep(args.binary.resolve(), Path(tmp)))
