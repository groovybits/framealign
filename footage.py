"""FrameAlign local footage test. Provide owned media. Never upload the input."""
import argparse, json, subprocess, tempfile, os
from pathlib import Path
from collections import Counter

def ff(*args):
    subprocess.run(['ffmpeg','-v','error','-nostdin','-n',*args],check=True,timeout=120)

def make(src, start, dest):
    dest.mkdir(mode=0o700)
    ref=dest/'ref.mkv'
    ff('-ss',str(start),'-i',src,'-map','0:v:0','-an','-map_metadata','-1',
       '-vf','fps=24,scale=640:360:flags=lanczos,format=yuv420p','-frames:v','192',
       '-c:v','ffv1',ref)
    for enc,levels,opts in [
        ('libx264',[16,24,32,38,44,50],['-preset','fast']),
        ('libx265',[20,32,42,50],['-preset','fast','-x265-params','pools=2:log-level=error']),
        ('libvpx-vp9',[24,40,55],['-b:v','0','-cpu-used','5','-row-mt','1']),
        ('libsvtav1',[24,40,55],['-preset','10','-svtav1-params','lp=2'])]:
        for level in levels:
            name=f'{enc}-{level}'
            ff('-i',ref,'-vf',r"select=gte(n\,7)*not(between(n\,71\,73))*not(eq(n\,132)),setpts=N/(24*TB),scale=320:180",
               '-c:v',enc,*opts,'-crf',str(level),'-g','24','-threads','3',dest/(name+'.mkv'))
    for label,sel in [('even','not(mod(n,2))'),('odd','mod(n,2)'),('trim','gte(n,23)')]:
        ff('-i',ref,'-vf',f"select='{sel}',setpts=N/(24*TB)",'-c:v','libx264','-crf','28',dest/(label+'.mkv'))
    ff('-i',ref,'-vf','loop=loop=4:size=1:start=80,setpts=N/(24*TB)','-c:v','libx264','-crf','31',dest/'repeat.mkv')

def compare(binary,a,b,opts):
    p=subprocess.run([binary,*opts,a,b],capture_output=True,timeout=35)
    if p.returncode not in (0,2):
        raise RuntimeError(p.stderr.decode()[-450:])
    return json.loads(p.stdout)

def test(binary,folder,opts):
    for f in sorted(folder.glob('*.mkv')):
        if f.stem in ('ref','even'): continue
        ref=folder/'ref.mkv'
        x=list(range(192))
        y=[i for i in x[7:] if i not in (71,72,73,132)]
        if f.stem=='odd':ref=folder/'even.mkv';x,y=x[::2],x[1::2]
        if f.stem=='repeat':y=x[:80]+[79]*4+x[80:]
        if f.stem=='trim':y=x[23:]
        counts=Counter(y)
        truth={(i,j) for i,u in enumerate(x) for j,v in enumerate(y) if u==v and counts[v]==1}
        a=compare(binary,ref,f,opts)
        b=compare(binary,f,ref,opts)
        if (a['left_count'],a['right_count'])!=(len(x),len(y)) or (b['left_count'],b['right_count'])!=(len(y),len(x)):
            raise ValueError('Unexpected frame count, use a longer source')
        pairs={(i,j) for i,j,_ in a['pairs']}
        back={(i,j) for j,i,_ in b['pairs']}
        yield dict(case=f.stem,eligible=len(truth),correct=len(truth & pairs),
                   missed=len(truth-pairs),wrong=len(pairs-truth),reverse_wrong=len(back-truth),
                   asymmetric=len(back^pairs),bad=sorted(pairs-truth)[:6],
                   gaps=dict(Counter(v for _,v in a['left_gaps'])))

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('binary',type=Path)
    p.add_argument('video',type=Path)
    p.add_argument('--start',type=float,default=0)
    p.add_argument('--temporal',action='store_true')
    p.add_argument('--sadd',action='store_true')
    p.add_argument('--phash',choices=['mean64','median63'],default='median63')
    opts=p.parse_args()
    flags=['--phash',opts.phash]
    if opts.temporal: flags.append('--temporal')
    if opts.sadd: flags.append('--sadd')
    os.umask(0o077)
    with tempfile.TemporaryDirectory() as t:
        d=Path(t)/'cases'
        make(opts.video,opts.start,d)
        errors=0
        for row in test(opts.binary.resolve(),d,flags):
            print(json.dumps(row),flush=True)
            errors+=row['wrong']+row['reverse_wrong']+row['asymmetric']
        raise SystemExit(int(errors>0))
