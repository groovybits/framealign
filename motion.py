"""Verify the supplied moving-pattern edit, or generate a new fixture directory."""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
ORDER = list(range(120))
del ORDER[27]
ORDER.insert(77, None)
EXPECTED = [(i, j) for j, i in enumerate(ORDER) if i is not None]


def ffmpeg(*args, data=None):
    return subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-n", *args],
                          input=data, stdout=subprocess.PIPE, check=True, timeout=60).stdout


def generate(folder):
    folder.mkdir()
    raw = ffmpeg("-f", "lavfi", "-i", "testsrc2=size=640x360:rate=24:duration=5",
                 "-pix_fmt", "yuv420p", "-f", "rawvideo", "pipe:1")
    size = 640 * 360 * 3 // 2
    assert len(raw) == size * 120
    black = bytes([16]) * (640 * 360) + bytes([128]) * (640 * 360 // 2)
    edit = b"".join(black if i is None else raw[i * size:(i + 1) * size] for i in ORDER)
    args = ("-f", "rawvideo", "-pixel_format", "yuv420p", "-s", "640x360", "-r", "24", "-i", "pipe:0")
    ffmpeg(*args, "-c:v", "ffv1", folder / "reference.mkv", data=raw)
    ffmpeg(*args, "-c:v", "libx264", "-crf", "24", "-threads", "2", folder / "edited.mp4", data=edit)


def verify(binary, folder, save):
    files = [folder / "reference.mkv", folder / "edited.mp4"]

    def scan(inputs, flags=()):
        result = subprocess.check_output([binary, *flags, *inputs], timeout=60)
        report = json.loads(result)
        assert report["left_count"] == report["right_count"] == 120
        assert report["matched_count"] == len(report["pairs"])
        return result, report

    baseline, sparse = scan(files, ["--hash-only"])
    full, data = scan(files)
    _, reverse = scan(list(reversed(files)))
    assert data["status"] == "partial"
    assert [(i, j) for i, j, d in data["pairs"]] == EXPECTED
    assert reverse["pairs"] == [[j, i, d] for i, j, d in data["pairs"]]
    assert reverse["left_gaps"] == data["right_gaps"] == [[77, "flat"]]
    assert reverse["right_gaps"] == data["left_gaps"]
    assert [i for i, reason in data["left_gaps"]] == [27]
    assert all(row in data["pairs"] for row in sparse["pairs"])
    assert data["resolved_left"] == [i for i, j, d in data["pairs"]
                                      if [i, j, d] not in sparse["pairs"]]
    print(f"PASS moving test pattern, {len(sparse['pairs'])} hash pairs, "
          f"{len(data['resolved_left'])} resolved by thumbnails, "
          f"{len(data['pairs'])}/119 shared pictures, 0 incorrect, symmetric")
    if save:
        for name, content in [("edits.json", full), ("hash-only.json", baseline)]:
            with (folder / name).open("xb") as out:
                out.write(content)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable Python assertions for this test.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--generate", metavar="NEW_DIR", type=Path)
    args = parser.parse_args()
    if args.generate:
        generate(args.generate)
    verify(args.binary.resolve(), args.generate or ROOT / "demo", bool(args.generate))
