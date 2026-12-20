"""Compare silent lossless holds in both directions. All pictures are generated."""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path

ZERO = (0,0,0)
SHIFT = (6,8,-4)


def picture(i, bias):
    # Slates differ in structure and color. Each has a known, constant color bias.
    y = bytes(52 + (p % 32 if i % 2 == 0 else p // 32) * 3 + bias[0]
              for p in range(1024))
    return y + bytes([64+32*i+bias[1]])*1024 + bytes([164-22*i+bias[2]])*1024


def make(path, runs, fps, bias=ZERO, vfr=False):
    raw = b''.join(picture(i, bias)*n for i, n in runs)
    cmd = ['ffmpeg','-nostdin','-v','error','-f','rawvideo','-pixel_format','yuv444p',
           '-color_range','pc','-s','32x32','-r',str(fps),'-i','pipe:0']
    if vfr:
        cmd += ['-vf', 'setpts=PTS+floor(N/4)', '-fps_mode','passthrough']
    subprocess.run([*cmd,'-an','-c:v','ffv1','-color_range','pc',path],input=raw,
                   check=True,timeout=10)
    def pts(i):
        return round((i+(i//4 if vfr else 0))*1000/fps)*1000
    chunks=[]
    start=0
    for _,n in runs:
        if n>=6:
            chunks.append(dict(frames=[start,start+n],first_last_pts_us=[pts(start),pts(start+n-1)]))
        start+=n
    return chunks


def read(exe, a, b, search):
    cmd = [exe,'--sadd','--temporal','--phash','mean64','--search',str(search),a,b]
    proc=subprocess.run(cmd,capture_output=True,timeout=15)
    if proc.returncode not in (0,2):
        raise RuntimeError(proc.stderr.decode())
    return json.loads(proc.stdout)


def trial(tmp, exe, name, runs1, runs2, expected, rates=(24,24), shift=ZERO,
          vfr=False, search=96):
    a,b=tmp/(name+'-a.mkv'),tmp/(name+'-b.mkv')
    x=make(a,runs1,rates[0])
    y=make(b,runs2,rates[1],shift,vfr=vfr)
    p=read(exe,a,b,search)
    r=read(exe,b,a,search)
    c=p['static_chunks']
    d=r['static_chunks']
    pairs=[(v['left'],v['right']) for v in c['comparisons']]
    rev=[(v['right'],v['left']) for v in d['comparisons']]
    checks=dict(no_exact=not p['pairs'] and not r['pairs'],
                timestamps=(c['left']==d['right']==x and c['right']==d['left']==y),
                reverse=sorted(pairs)==sorted(rev),
                shifts=all(t['shift_y_cb_cr']==list(shift) for t in c['comparisons'])
                     and all(t['shift_y_cb_cr']==[-v for v in shift] for t in d['comparisons']),
                ordered=all(u[1]<v[1] for u,v in zip(pairs,pairs[1:])),
                comparisons=(expected is None or pairs==expected))
    result=dict(case=name,passed=all(checks.values()),checks=checks,
                forward_exact=len(p['pairs']),reverse_exact=len(r['pairs']),
                compared=pairs,expected=expected,observed=c)
    print(json.dumps(result),flush=True)
    return result


def run(root,exe):
    def t(*args,**kw):
        return trial(root,exe,*args,**kw)
    return [
        t('length',[(0,20)],[(0,12)],[(0,0)],shift=SHIFT),
        t('mixed_rate',[(0,24),(1,48)],[(0,30),(1,60)],[(0,0),(1,1)],(24,30),SHIFT),
        t('irregular_pts',[(0,17),(1,13)],[(0,21),(1,15)],[(0,0),(1,1)],(25,25),SHIFT,True),
        t('unmatched',[(0,24)],[(1,24)],[]),
        t('short',[(0,5)],[(0,6)],[]),
        t('color_bias_limit',[(0,16)],[(0,16)],[(0,0)],shift=(16,0,0)),
        t('color_bias_outside',[(0,16)],[(0,16)],[],shift=(17,0,0)),
        t('repeated',[(0,20),(1,16),(0,20)],[(0,20)],[]),
        t('repeated_with_unique_center',[(0,12),(1,16),(0,12)],
          [(0,16),(1,18),(0,16)],[(1,1)]),
        # A hold near each end has several indistinguishable locations over the entire clip.
        t('repeat_outside_radius',[(0,15),(1,110),(0,12)],[(0,12)],[]),
        # Exact labels may each be correct visually but a chronological map cannot contain both.
        t('reordered',[(0,16),(1,16)],[(1,16),(0,16)],None),
        # A later slate has identical real start time but falls outside a fixed frame search.
        t('fps_drift',[(0,240),(1,24)],[(0,480),(1,48)],[(0,0),(1,1)],(24,48),SHIFT),
        t('fps_drift_wide',[(0,240),(1,24)],[(0,480),(1,48)],[(0,0),(1,1)],(24,48),SHIFT,search=260),
    ]


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary',type=Path)
    options=parser.parse_args()
    with tempfile.TemporaryDirectory(dir=Path(__file__).resolve().parent) as folder:
        rows=run(Path(folder),options.binary.resolve(strict=True))
    failures=[r['case'] for r in rows if not r['passed']]
    print(json.dumps(dict(tested=len(rows),failures=failures,
        exact=sum(r['forward_exact']+r['reverse_exact'] for r in rows))))
    raise SystemExit(bool(failures))
