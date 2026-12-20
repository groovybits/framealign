#!/usr/bin/env python3
"""Compare short, trusted local HLS VOD playlists across discontinuities.

Run python3 hls_periods.py FRAMEALIGN reference.mp4 candidate.m3u8 --temporal
Use an individual media playlist for each HLS input. Requires Python 3.10+,
a POSIX filesystem with symlinks and FFmpeg with the concat and HLS demuxers.
"""
import argparse
from decimal import Decimal
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def require(condition, message):
    if not condition:
        raise ValueError(message)


def prepare(path, folder):
    path = Path(path).resolve(strict=True)
    require(path.is_file(), "expected a regular local file")
    if path.suffix.lower() not in (".m3u8", ".m3u"):
        return path
    require(path.stat().st_size <= 1_048_576, "playlist too large")
    lines = path.read_text(encoding="utf-8").strip().splitlines()
    require(lines and lines[0] == "#EXTM3U" and lines[-1] == "#EXT-X-ENDLIST",
            "expected a closed HLS media playlist")
    folder.mkdir()
    aliases = {}

    def local(uri, suffixes):
        require(re.fullmatch(r"[a-zA-Z0-9_./ -]+", uri) and not uri.startswith("/"),
                "expected a simple relative media path")
        source = (path.parent / uri).resolve(strict=True)
        ext = source.suffix.lower()
        require(source.is_relative_to(path.parent) and source.is_file() and
                ext in suffixes and source.stat().st_size, "invalid local segment")
        if source not in aliases:
            link = folder / f"asset{len(aliases)}{ext}"
            link.symlink_to(source)
            aliases[source] = link.name
        return aliases[source]

    # Reopen the demuxer at each discontinuity so an ad can reset its
    # timestamps and supply a different MP4 initialization segment.
    periods = [[]]
    init = duration = None
    target = sequence = 0
    for line in lines[1:-1]:
        if not line:
            continue
        if line.startswith("#EXT-X-TARGETDURATION:"):
            target = int(line.split(":", 1)[1])
            require(0 < target <= 86400, "invalid target duration")
        elif line.startswith("#EXT-X-MEDIA-SEQUENCE:"):
            sequence = int(line.split(":", 1)[1])
            require(0 <= sequence < 2**64, "invalid media sequence")
        elif line.startswith("#EXT-X-MAP:"):
            tag = re.fullmatch(r'#EXT-X-MAP:URI="([^"]+)"', line)
            require(tag and duration is None and not periods[-1], "unsupported init map")
            init = local(tag[1], {".mp4", ".m4s"})
        elif line.startswith("#EXTINF:"):
            tag = re.fullmatch(r"#EXTINF:([0-9]{1,6}(?:[.][0-9]{1,12})?),.*", line)
            require(tag and duration is None, "invalid segment duration")
            duration = Decimal(tag[1])
            require(0 < duration <= 86400, "invalid duration")
        elif line == "#EXT-X-DISCONTINUITY":
            require(duration is None and periods[-1], "empty or partial period")
            periods.append([])
        elif line.startswith(("#EXT-X-VERSION:", "#EXT-X-PLAYLIST-TYPE:",
                              "#EXT-X-DISCONTINUITY-SEQUENCE:", "#EXT-X-PROGRAM-DATE-TIME:",
                              "#EXT-X-DATERANGE:", "#EXT-X-INDEPENDENT-SEGMENTS")):
            continue
        elif line.startswith("#"):
            require(not line.startswith("#EXT"), "unsupported HLS tag or missing segment")
        else:
            require(duration is not None, "missing segment duration")
            asset = local(line, {".m4s", ".mp4"} if init else {".ts"})
            periods[-1].append((init, duration, asset))
            duration = None
    require(target and periods[-1] and duration is None, "incomplete playlist")

    concat = ["ffconcat version 1.0"]
    for index, period in enumerate(periods):
        playlist = folder / f"period{index}.m3u8"
        output = ["#EXTM3U", "#EXT-X-VERSION:7", f"#EXT-X-TARGETDURATION:{target}",
                  f"#EXT-X-MEDIA-SEQUENCE:{sequence}", "#EXT-X-PLAYLIST-TYPE:VOD"]
        if period[0][0]:
            output.append(f'#EXT-X-MAP:URI="{period[0][0]}"')
        for _, seconds, name in period:
            output.extend((f"#EXTINF:{seconds:f},", name))
        playlist.write_text("\n".join(output + ["#EXT-X-ENDLIST", ""]), encoding="ascii")
        total = sum(row[1] for row in period)
        concat.extend((f"file {playlist.name}", f"duration {total:.6f}"))
        sequence += len(period)
    result = folder / "periods.ffconcat"
    result.write_text("\n".join(concat) + "\n", encoding="ascii")
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary", type=Path)
    p.add_argument("left", type=Path)
    p.add_argument("right", type=Path)
    p.add_argument("--timeout", type=int, default=30)
    p.add_argument("--temporal", action="store_true")
    p.add_argument("--sadd", action="store_true")
    p.add_argument("-o", "--output")
    opts = p.parse_args()
    try:
        with tempfile.TemporaryDirectory(prefix="framealign-vod-") as temp:
            paths = [prepare(path, Path(temp) / side)
                     for side, path in (("left", opts.left), ("right", opts.right))]
            command = [opts.binary.resolve(strict=True), "--timeout", str(opts.timeout)]
            if opts.temporal:
                command.append("--temporal")
            if opts.sadd:
                command.append("--sadd")
            if opts.output:
                command.extend(("-o", opts.output))
            return subprocess.run([*command, "--", *paths], check=False).returncode
    except (OSError, ValueError, RuntimeError) as exc:
        print(f"hls_periods: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
