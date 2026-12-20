"""Check mean64 against native phash on the same 32x32 grayscale bytes."""
import argparse
import json
import random
import re
import subprocess
import tempfile
from pathlib import Path

RUST = r'''
#[path = "hash.rs"] mod hash;
#[path = "mean64.rs"] mod mean64;
use std::io::{self, Read};
fn main() {
    let mut bytes=Vec::new();
    io::stdin().read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes.len()%1024,0);
    let x=hash::Hasher::new();
    let y=mean64::Mean64::new();
    for p in bytes.chunks_exact(1024) {
        let a=p.try_into().unwrap();
        let raw=y.raw(a);
        let guarded=y.hash(a);
        assert!(guarded.is_none() || guarded==Some(raw));
        println!("{:016x} {} {}",raw,x.hash(a).map_or_else(||"-".to_owned(),|h|format!("{h:016x}")),guarded.is_some() as u8);
    }
}
'''

def run(args, data=None):
    try:
        return subprocess.run(args, input=data, capture_output=True, check=True, timeout=90).stdout
    except (subprocess.SubprocessError, OSError):
        raise RuntimeError(f'{Path(args[0]).name} failed or timed out during the hash audit') from None


def native(binary, args, data=None):
    if data is None:
        args = ['-protocol_whitelist', 'file', *args]
    result = run([binary, '-nostdin', '-v','error', *args, '-vf',
                  'phash,metadata=print:key=lavfi.phash.hash:file=-', '-an','-f','null','-'], data)
    return [int(x,16) for x in re.findall(rb'lavfi.phash.hash=([a-fA-F0-9]{16})',result)]


def hashes(opts, helper, data, label):
    expected=native(opts.ffmpeg_phalign,['-f','rawvideo','-pixel_format','gray','-s','32x32','-i','pipe:0'],data)
    lines=run([helper],data).splitlines()
    if len(lines)!=len(expected) or not lines or len(expected)*1024!=len(data):
        raise RuntimeError(f'Wrong picture count for {label}')
    out={'median63':[], 'mean64':[], 'raw':expected}
    for i,(line,c) in enumerate(zip(lines,expected)):
        raw, old, keep=line.split()
        if int(raw,16)!=c:
            raise RuntimeError(f'{label} mismatch at {i}: Rust {raw.decode()} C {c:016x}')
        out['median63'].append(None if old==b'-' else int(old,16))
        out['mean64'].append(c if keep==b'1' else None)
    return out


def clip(opts,helper,path,count):
    data=run(['ffmpeg','-v','error','-nostdin','-threads','1','-protocol_whitelist','file','-i',path.resolve(),'-an','-map','0:v:0',
              '-vf','scale=32:32:flags=area,format=gray','-fps_mode','passthrough',
              '-frames:v',str(count),'-f','rawvideo','pipe:1'])
    if len(data)!=count*1024:
        raise RuntimeError('Unexpected frame count')
    return hashes(opts,helper,data,'video thumbnail')


def compare(a,b,pairs):
    stats={}
    for mode in ('median63','mean64'):
        left,right=a[mode],b[mode]
        distances=[]
        wins=0
        for i,j in pairs:
            if left[i] is None or right[j] is None:
                continue
            d=(left[i]^right[j]).bit_count()
            distances.append(d)
            runners=[(left[i]^h).bit_count() for k,h in enumerate(right) if k!=j and h is not None and abs(k-j)<=4]
            wins+=int(bool(runners) and d<min(runners))
        stats[mode]={'usable':len(distances),'mean_bits':round(sum(distances)/len(distances),4) if distances else None,
                     'within_8_bits':sum(d<=8 for d in distances),'unique_local_best':wins}
    return dict(eligible=len(pairs),**stats)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('ffmpeg_phalign',type=Path)
    p.add_argument('demo',type=Path,help='FrameAlign motion.py or PHAlign demo.py output folder')
    p.add_argument('--rustc',default='rustc')
    here=Path(__file__).resolve().parent
    src=here if (here/'mean64.rs').is_file() else here.parent/'src'
    p.add_argument('--src',type=Path,default=src,help='Directory with hash.rs and mean64.rs')
    p.add_argument('--footage',type=Path,nargs='+',help='Optional footage.py fixture directories')
    opts=p.parse_args()
    opts.ffmpeg_phalign=opts.ffmpeg_phalign.resolve()
    opts.demo=opts.demo.resolve()
    if not all((opts.src/name).is_file() for name in ('hash.rs', 'mean64.rs')):
        p.error('Cannot locate hash.rs and mean64.rs. Specify their directory with --src.')
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        for name in ['hash.rs','mean64.rs']:
            (tmp/name).write_bytes((opts.src/name).read_bytes())
        (tmp/'audit.rs').write_text(RUST)
        helper=tmp/'audit'
        run([opts.rustc,'--edition','2021','-O',tmp/'audit.rs','-o',helper])
        rng=random.Random(31)
        vectors=[bytes([v])*1024 for v in range(256)]
        vectors.extend(bytes((220-6*(i%32 if side==0 else i//32)) for i in range(1024)) for side in range(2))
        vectors.extend(rng.randbytes(1024) for _ in range(1024))
        controls=hashes(opts,helper,b''.join(vectors),'synthetic')
        if controls['raw'][:256]!=[0]*256 or controls['mean64'][:256]!=[None]*256:
            raise RuntimeError('Flat guard failed')
        count=len(vectors)
        demo=[opts.demo/'reference.mkv',opts.demo/'edited.mp4']
        a,b=[clip(opts,helper,f,120) for f in demo]
        count+=240
        matched=[(i,i-int(i>27 and i<=77)) for i in range(120) if i!=27]
        result={'controls':len(vectors),'demo':compare(a,b,matched)}
        raw=[v for h in [a,b] for v in h['raw']]
        direct=[v for f in demo for v in native(opts.ffmpeg_phalign,['-i',f])]
        if len(raw)!=len(direct):
            raise RuntimeError('Direct hash count mismatch')
        result['demo_native_vs_scaled_gray']={'total':len(raw),'identical':sum(x==y for x,y in zip(raw,direct))}
        trials={}
        for idx,folder in enumerate(opts.footage or []):
            ref=clip(opts,helper,folder/'ref.mkv',192)
            count+=192
            expected=[(i,j) for j,i in enumerate(k for k in range(7,192) if k not in (71,72,73,132))]
            names = {'libx264':[16,24,32,38,44,50], 'libx265':[20,32,42,50],
                     'libvpx-vp9':[24,40,55], 'libsvtav1':[24,40,55]}
            for path in (folder/f'{codec}-{q}.mkv' for codec in sorted(names) for q in names[codec]):
                score=compare(ref,clip(opts,helper,path,181),expected)
                trials[f'clip{idx}/{path.stem}']=score
                count+=181
        result['compression']=trials
        result['identical_thumbnail_hashes']=count
        print(json.dumps(result,indent=2))


if __name__=='__main__':
    try:
        main()
    except (RuntimeError, OSError) as exc:
        raise SystemExit(str(exc) if isinstance(exc, RuntimeError) else 'Cannot access local test files') from None
