"""Verify one explicit range tag without changing either raw input."""
import json, subprocess, sys, tempfile, hashlib
from pathlib import Path

def test(binary):
    with tempfile.TemporaryDirectory() as folder:
        a,b=(Path(folder)/name for name in ('limited.yuv','full.yuv'))
        for name,mode in [(a,'limited'),(b,'full')]:
            subprocess.run(['ffmpeg','-v','error','-nostdin','-f','lavfi','-i',
                'testsrc2=size=320x180:rate=24','-frames:v','120','-vf',
                'scale=in_range=limited:out_range='+mode+',format=yuv420p','-f','rawvideo',name],
                check=True,timeout=30)
        def digest():
            return tuple(hashlib.sha256(f.read_bytes()).hexdigest() for f in (a,b))
        original=digest()
        assert original[0]!=original[1]
        results=[]
        for inv in [False,True]:
            left,right=('full','limited') if inv else ('limited','full')
            spec='320x180:yuv420p:24'
            p=subprocess.run([binary,'--sadd','--temporal','--phash','mean64',
                '--left-raw',spec,'--right-raw',spec,'--left-range',left,'--right-range',right,
                *([b,a] if inv else [a,b])],capture_output=True,timeout=35,check=True)
            d=json.loads(p.stdout)
            assert d['settings']['left_range']==left and d['settings']['right_range']==right
            matches={(i,j) for i,j,_ in d['pairs']}
            assert matches<={(i,i) for i in range(120)}
            assert len(matches)>=110
            results.append(matches)
        assert results[0]==results[1]
        assert original==digest()
        print(f'{len(results[0])}/120 unique indices with declared sample ranges, no incorrect pairs, symmetric')
if __name__=='__main__':
    test(Path(sys.argv[1]).resolve(strict=True))
