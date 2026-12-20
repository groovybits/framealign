"""Confirm repeated holds can be resolved by exact neighboring moving frames."""
import json
import random
import sys
import tempfile
from pathlib import Path
from static_intervals import picture, read, ZERO, SHIFT
import subprocess


def run(binary,folder):
    rng = random.Random(14)
    motion = [bytes(rng.randrange(24,232) for _ in range(1024)) + bytes([128])*2048
              for _ in range(12)]

    def clip(name, before, after, shift, fps):
        path=folder/(name+'.mkv')
        slate=picture(0,shift)
        frames=[slate]*before+motion+[slate]*after
        subprocess.run(['ffmpeg','-nostdin','-v','error','-f','rawvideo','-pixel_format',
                        'yuv444p','-color_range','pc','-s','32x32','-r',str(fps),'-i',
                        'pipe:0','-c:v','ffv1','-color_range','pc',path],
                       input=b''.join(frames),timeout=15,check=True)
        return path

    a=clip('a',20,20,ZERO,24)
    failures=0
    for name,before,after,shift,fps in [('length',12,35,ZERO,24),
            ('chroma',12,35,SHIFT,24),('drop_first',0,16,ZERO,24),
            ('drop_last',16,0,SHIFT,24),('rate',25,25,SHIFT,30)]:
        b=clip(name,before,after,shift,fps)
        truth={(20+i,before+i) for i in range(12)}
        intervals=[]
        if before: intervals.append((0,0))
        if after: intervals.append((1,int(before>0)))
        x=read(binary,a,b,96)
        y=read(binary,b,a,96)
        pairs={(i,j) for i,j,_ in x['pairs']}
        reverse={(i,j) for j,i,_ in y['pairs']}
        one=[(z['left'],z['right']) for z in x['static_chunks']['comparisons']]
        two=[(z['right'],z['left']) for z in y['static_chunks']['comparisons']]
        ok=pairs==reverse==truth and one==two==intervals
        if not ok: failures+=1
        print(json.dumps(dict(case=name,passed=ok,matched=len(pairs & truth),
            wrong=len(pairs-truth),reverse_wrong=len(reverse-truth),chunks=one,
            reverse_chunks=two,expected=intervals)),flush=True)
    return failures


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=Path(__file__).resolve().parent) as tmp:
        raise SystemExit(int(run(Path(sys.argv[1]).resolve(strict=True),Path(tmp))>0))
