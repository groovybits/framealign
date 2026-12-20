"""Run with python3 errors.py PATH_TO_BINARY. Requires FFmpeg."""

import os
import subprocess
import sys
import tempfile
import wave
from pathlib import Path


def check(binary, folder):
    def reject(name, expected, *args, ffmpeg=None):
        env = os.environ.copy()
        if ffmpeg is not None:
            env["FRAMEALIGN_FFMPEG"] = str(ffmpeg)
        result = subprocess.run([binary, *args], cwd=folder, env=env,
                                capture_output=True, text=True, timeout=20)
        if (result.returncode != 1 or result.stdout or "framealign:" not in result.stderr
                or expected not in result.stderr or os.path.lexists(folder / "new.json")):
            raise AssertionError(f"{name}: {result}")
        print("PASS", name)

    # A single-frame input keeps the tests independent of video encoders.
    clip = folder / "test image.pgm"
    clip.write_bytes(b"P5\n32 32\n255\n" + bytes(range(256)) * 4)
    pair = [clip, clip]
    output = ["-o", "new.json"]
    reject("missing operand", "two local video files", clip)
    reject("unknown flag", "unknown option", "--bad", *pair)
    reject("missing output", "--output", *pair, "-o")
    reject("duplicate output", "only one", *output, "--output", "new.json", *pair)
    for option, value in [("--max-distance", "-1"), ("--max-distance", "64"),
                          ("--margin", "0"), ("--margin", "64"), ("--margin", "1.5")]:
        reject(f"{option} {value}", option, *output, option, value, *pair)

    reject("missing input", "regular local file", *output, "missing.mkv", clip)
    reject("directory input", "regular local file", *output, folder, clip)
    bad = folder / "broken.mp4"
    bad.write_bytes(b"invalid input")
    reject("corrupt second input", bad.name, *output, clip, bad)
    audio = folder / "audio.wav"
    with wave.open(str(audio), "wb") as stream:
        stream.setparams((1, 2, 8000, 0, "NONE", ""))
        stream.writeframes(bytes(1600))
    reject("audio only", audio.name, *output, audio, clip)

    decoder = folder / "fake-ffmpeg"
    reject("missing decoder", "cannot start FFmpeg", *output, *pair, ffmpeg=decoder)
    for size, code, expected in [(0, 0, "no video frames"), (17, 0, "truncated thumbnail"),
                                  (1024, 1, "failed decoding")]:
        # Even a complete thumbnail must be discarded on a decoder error.
        decoder.write_text("#!/usr/bin/env python3\nimport sys\n"
                           f"sys.stdout.buffer.write(bytes({size}))\nsys.exit({code})\n")
        decoder.chmod(0o700)
        reject(expected, expected, *output, *pair, ffmpeg=decoder)

    saved = folder / "saved.json"
    saved.write_bytes(b"preserve me")
    reject("existing file", "already exists", "-o", saved, *pair)
    link = folder / "link.json"
    for target in [saved, folder / "new.json"]:
        link.symlink_to(target)
        reject(f"symlink to {target.name}", "already exists", "-o", link, *pair)
        if not link.is_symlink() or os.readlink(link) != str(target):
            raise AssertionError("output symlink changed")
        link.unlink()
    if saved.read_bytes() != b"preserve me":
        raise AssertionError("overwrote existing report")
    # A file created after the initial check must also be protected.
    decoder.write_text("#!/usr/bin/env python3\nimport sys\nfrom pathlib import Path\n"
                       "Path('late.json').write_bytes(b'preserve me')\n"
                       "sys.stdout.buffer.write(bytes(1024))\n")
    reject("output created during decode", "cannot create", "-o", "late.json",
           *pair, ffmpeg=decoder)
    if (folder / "late.json").read_bytes() != b"preserve me":
        raise AssertionError("overwrote a concurrent report")
    reject("missing parent directory", "cannot create", "-o", "absent/new.json", *pair)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    with tempfile.TemporaryDirectory(prefix="framealign-errors-") as tmp:
        check(Path(sys.argv[1]).resolve(), Path(tmp))
