"""Check every generated clip, then compare averaged spectra and render a listening reel."""
import wave,struct,math,cmath,json
from pathlib import Path
from generate import PROFILES,CATEGORIES,RATE,ROOT

def fft(x):
    if len(x)==1:return x
    a,b=fft(x[::2]),fft(x[1::2])
    v=[y*cmath.exp(-2j*math.pi*i/len(x)) for i,y in enumerate(b)]
    return [s+t for s,t in zip(a,v)]+[s-t for s,t in zip(a,v)]

def analyze():
    result={}
    reel=[]
    for profile in sorted(p.name for p in (ROOT/'soundpacks').iterdir() if p.is_dir()):
        data={}
        raw=(ROOT/'soundpacks'/profile/'bank.ktb').read_bytes()
        assert raw[:8]==b'KLAVUNE2'
        pos=8
        for category in CATEGORIES:
            for phase in ['down','up']:
                variants=set()
                for i in range(1,5):
                    name=f'{category}-{phase}-{i}.wav'
                    with wave.open(str(ROOT/'apps/website/public/audio'/profile/name)) as w:
                        assert (w.getnchannels(),w.getsampwidth(),w.getframerate())==(1,2,RATE)
                        n=w.getnframes()
                        blob=w.readframes(n)
                    assert raw[pos:pos+4]==struct.pack('<I',n) and raw[pos+4:pos+4+2*n]==blob
                    pos+=4+2*n
                    x=struct.unpack('<'+'h'*n,blob)
                    assert x[0]==x[-1]==0 and max(map(abs,x))<32767 and any(x)
                    data[category,phase,i]=x
                    variants.add(blob)
                assert len(variants)==4
        for _ in range(256):
            n=struct.unpack_from('<I',raw,pos)[0];pos+=4
            assert 2<=n<=24000
            pcm=struct.unpack_from('<'+'h'*n,raw,pos);pos+=2*n
            assert pcm[0]==pcm[-1]==0 and 0<max(map(abs,pcm))<32767
        assert pos==len(raw)
        result[profile]={}
        for category in ['default','space','enter','backspace']:
            x=data[category,'down',1]
            power=[abs(z)**2 for z in fft((list(x)+[0]*2048)[:2048])[:1024]]
            result[profile][category]={'peakHz':round(power.index(max(power))*RATE/2048,1),'centroidHz':round(sum(i*p for i,p in enumerate(power))*RATE/2048/sum(power),1)}
        segment=[0]*int(RATE*2)
        for i,c in enumerate(['default','default','default','space','default','backspace','enter']):
            for phase,delay,gain in [('down',0,.85),('up',3100,.4)]:
                start=8400*i+delay
                for j,sample in enumerate(data[c,phase,i%4+1]):segment[start+j]+=round(sample*gain)
        assert max(map(abs,segment))<32767
        reel.extend(segment)
    (ROOT/'docs/spectra.json').write_text(json.dumps(result,indent=2))
    with wave.open(str(ROOT/'benchmarks/classes.wav'),'wb') as w:
        w.setparams((1,2,RATE,0,'NONE','not compressed'))
        w.writeframes(struct.pack('<'+'h'*len(reel),*reel))
    print(result)
if __name__=='__main__':analyze()
