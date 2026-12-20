"""Validate a local H.264 source through HLS and pipe inputs without serving it."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile


def check(binary, ref, root):
    def ff(*flags):
        subprocess.run(['ffmpeg', '-nostdin', '-loglevel', 'error', '-n', '-i', ref,
                        '-an', '-map', '0:v:0', '-map_metadata', '-1', '-c:v', 'copy',
                        *flags], cwd=root, check=True, timeout=45)

    def scan(name, path, extra=(), data=None):
        p = subprocess.run([binary, '--temporal', '--frames', '192', *extra, ref, path],
                           cwd=root, input=data, capture_output=True, timeout=35)
        if p.returncode not in (0, 2):
            raise RuntimeError(name + ' decode failed')
        r = json.loads(p.stdout)
        if min(r['left_count'], r['right_count']) < 48 or not r['pairs']:
            raise ValueError(name + ' needs at least 48 frames and a matchable sequence')
        if r['left_count'] != r['right_count'] or any(i != j or d for i, j, d in r['pairs']):
            raise ValueError(name + ' remux changed alignment')
        print(json.dumps(dict(name=name, frames=r['right_count'], pairs=len(r['pairs']))),
              flush=True)
        return r['pairs']

    baseline = scan('file', ref)
    for kind in ('mpegts', 'fmp4'):
        target = kind + '.m3u8'
        ff('-f', 'hls', '-hls_time', '1', '-hls_playlist_type', 'vod',
           '-hls_segment_type', kind, target)
        if (root / target).read_text().count('#EXTINF:') < 2:
            raise ValueError('Use a multi-GOP H.264 clip')
        if scan(kind, target) != baseline:
            raise ValueError('HLS frame map differs')
    master = root / 'master.m3u8'
    master.write_text('#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=3000000\nmpegts.m3u8\n'
                      '#EXT-X-STREAM-INF:BANDWIDTH=3500000\nfmp4.m3u8\n')
    for number in ('0', '1'):
        if scan('variant-' + number, master, ('--right-video', number)) != baseline:
            raise ValueError('Variant map differs')
    ff('-f', 'mpegts', 'video.ts')
    ff('-movflags', 'frag_keyframe+empty_moov+default_base_moof', 'video.mp4')
    for name in ['video.ts', 'video.mp4']:
        if scan('pipe-' + name, '-', ('--duration', '10'), (root / name).read_bytes()) != baseline:
            raise ValueError('Pipe map differs')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('source', type=Path, help='Short H.264 clip at 24 fps with regular keyframes')
    args = parser.parse_args()
    os.umask(0o077)
    with tempfile.TemporaryDirectory() as tmp:
        check(args.binary.resolve(), args.source.resolve(strict=True), Path(tmp))
