"""Generate constant-luma sequences with independent Cb and Cr changes."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def picture(i, shift=(0, 0, 0)):
    y = bytes(60 + (j % 32) * 3 + shift[0] for j in range(1024))
    u = bytes([55 + i * 5 + shift[1]]) * 1024
    v = bytes([165 - i * 3 + shift[2]]) * 1024
    return y + u + v


def run(binary):
    with tempfile.TemporaryDirectory() as t:
        def make(name, ids, shift=(0, 0, 0)):
            p = Path(t) / (name + '.mkv')
            raw = b''.join(picture(i, shift) for i in ids)
            subprocess.run(['ffmpeg','-nostdin','-v','error','-f','rawvideo','-pix_fmt',
                            'yuv444p','-color_range','pc','-s','32x32','-r','24','-i','pipe:0','-c:v',
                            'ffv1','-color_range','pc',p], input=raw, check=True)
            return p

        def align(a, b, *options):
            p = subprocess.run([binary, *options, a, b], capture_output=True, timeout=15)
            if p.returncode not in (0, 2):
                raise RuntimeError(p.stderr.decode())
            return json.loads(p.stdout)

        ref = make('ref', range(24))
        ids = [i for i in range(24) if i != 10]
        edited = make('edited', ids)
        assert not align(ref,edited)['pairs']
        r = align(ref,edited,'--sadd')
        assert r['sadd_left'] == ids
        assert r['pairs'] == [[i,j,0] for j,i in enumerate(ids)]
        assert all(d == [0]*6 for d in r['sadd']['pairs'])
        assert r['sadd']['right_steps'][9][1:3] == [640,384]
        reverse = align(edited,ref,'--sadd')
        assert reverse['pairs'] == [[j,i,0] for j,i in enumerate(ids)]
        hold = make('hold', [3]*20)
        changed = make('changed', [3]*20, (6, 8, -4))
        r = align(hold, changed, '--sadd', '--temporal')
        assert not r['pairs']
        assert r['sadd']['left_quiet'] == r['sadd']['right_quiet'] == [[0, 20]]
        chunks = r['static_chunks']
        assert chunks['left'][0]['first_last_pts_us'] == [0,792000], chunks
        assert chunks['comparisons'][0]['shift_y_cb_cr'] == [6,8,-4]
        shorter = make('short', [3]*12, (6,8,-4))
        short_report = align(hold, shorter, '--sadd', '--temporal')
        assert not short_report['pairs']
        assert short_report['static_chunks']['right'][0]['frames'] == [0,12]
        assert short_report['static_chunks']['comparisons'][0]['shift_y_cb_cr'] == [6,8,-4]
        ramp = make('ramp', range(24), (0, 5, -3))
        assert not align(ref, ramp, '--sadd', '--temporal')['pairs']
        assert not align(ramp, ref, '--sadd', '--temporal')['pairs']
        shifts = [b-a for a,b in zip(r['sadd']['left_mean'], r['sadd']['right_mean'])]
        assert shifts == [6,8,-4], shifts
        print('PASS 23 color-only matches, drop at 10, reverse map, static hold, Y/Cb/Cr shifts', shifts)


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Enable assertions for this test.')
    run(sys.argv[1])
