"""Exercise frame timestamp and scene-edge guards using generated FFV1 files."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from static_intervals import picture, ZERO, read


def check(binary):
    with tempfile.TemporaryDirectory() as t:
        def clip(name, ids, rate, expr="PTS"):
            raw = b"".join(picture(i, ZERO) for i in ids)
            p = Path(t) / (name + ".mkv")
            subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-f", "rawvideo",
                            "-pix_fmt", "yuv444p", "-s", "32x32", "-color_range", "pc",
                            "-r", str(rate), "-i", "pipe:0", "-vf", "setpts=" + expr,
                            "-fps_mode", "passthrough", "-c:v", "ffv1", "-color_range", "pc", p],
                           input=raw, check=True, timeout=15)
            return p

        normal = clip("hold", [1] * 24, 24)
        flash = clip("flash", [1] * 7, 120)
        stretched = clip("stretch", [1] * 24, 4)
        duplicate = clip("duplicate", [1] * 24, 24, "floor(N/2)")
        a = clip("up", [0] + [1] * 24, 24)
        b = clip("down", [2] + [1] * 24, 24)
        for name, x, y in (("short", flash, flash), ("long", normal, stretched),
                           ("nonmonotonic", normal, duplicate), ("edges", a, b)):
            for left, right in ((x, y), (y, x)):
                r = read(binary, left, right, 96)
                s = r["static_chunks"]
                if not s["left"] or not s["right"] or s["comparisons"] or r["pairs"]:
                    raise RuntimeError(f"{name} unexpected comparison {s}, raw pairs {r['pairs']}")
                pts = [s[k][0]["first_last_pts_us"] for k in ("left", "right")]
                if (None in pts) != (name == "nonmonotonic"):
                    raise RuntimeError(f"{name} wrong timing {pts}")
            print(json.dumps(dict(case=name, accepted=0, exact=0, ok=True)))


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve(strict=True))
