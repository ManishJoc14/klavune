"""Extract isolated mechanical transients from CC0 sources. No network at build time."""
from pathlib import Path
import json,struct,hashlib,wave
import numpy as np
from scipy import signal
import soundfile as sf

ROOT=Path(__file__).resolve().parents[1]
RATE=48000
# Source, speed, low-pass cutoff, peak ceiling
SPECS={'velvet':(499773,.97,8500,.62),'obsidian':(546165,.86,5400,.68),
       'crystal':(546166,1.02,14500,.61),'midnight':(546165,1.04,3200,.39),
       'black-abs':(499773,.89,9700,.63),'black-pbt':(499773,.79,6500,.69),
       'blue':(546166,1.09,17900,.59),'brown':(499773,.98,7600,.6),
       'panda':(546167,.81,11500,.69),'hako-violet':(546167,1,15700,.58)}
# Delay in ms, playback rate and relative level of an independent switch transient.
LAYERS={'black-abs':(3.6,1.19,.16),'black-pbt':(1.9,.69,.35),
        'blue':(7.8,1.59,.76),'brown':(4.2,1.15,.32),'panda':(3.4,.68,.57)}
CATS='default space enter backspace shift tab escape arrows function'.split()
KEYS=['Key'+c for c in 'ABCDEFGHIJKLMNOPQRSTUVWXYZ']+['Digit'+str(i) for i in range(10)]+ 'Delete AltLeft AltRight ControlLeft ControlRight CapsLock MetaLeft Insert Home End PageUp PageDown ArrowLeft ArrowUp ArrowRight ArrowDown ShiftLeft ShiftRight'.split()+['Numpad'+str(i) for i in range(10)]
assert len(KEYS)==64

def isolate(source):
    x,r=sf.read(ROOT/f'assets/recordings/{source}.mp3',always_2d=True)
    x=x.mean(axis=1)
    if r!=RATE:x=signal.resample_poly(x,160,147)
    x=signal.sosfilt(signal.butter(2,95,'highpass',fs=RATE,output='sos'),x)
    # One millisecond frames. Reject impacts with a second strong onset in their decay.
    env=np.sqrt(np.mean(x[:len(x)//48*48].reshape(-1,48)**2,axis=1))
    peaks=signal.find_peaks(env,distance=32,height=np.percentile(env,91))[0]
    takes=[]
    for k in peaks:
        if k<30 or k+65>=len(env):continue
        peak=env[k]
        noise=np.mean(env[k-21:k-9])/peak
        tail=np.max(env[k+24:k+46])/peak
        if noise>.29 or tail>.48:continue
        start=k
        while start>k-9 and env[start-1]>.11*peak:start-=1
        clip=x[(start-1)*48:(start+45)*48].copy()
        clip[:42]*=np.linspace(0,1,42)
        clip[-810:]*=np.linspace(1,0,810)**2
        spectrum=np.abs(np.fft.rfft(clip[:960]))**2
        brightness=np.sum(spectrum[32:])/np.sum(spectrum)
        takes.append((brightness,noise+tail,k,clip))
    # Separate lower, fuller strikes and lighter returns by spectral energy.
    # These are acoustic roles, not claims about the original typist's key sequence.
    takes.sort(key=lambda t:t[1])
    takes=sorted(takes[:480],key=lambda t:t[0])
    print(source,len(takes),'isolated hits')
    assert len(takes)>=100
    return takes

def render(take,speed,cut,level):
    x=signal.resample(take[3],round(len(take[3])/speed))
    x=signal.sosfilt(signal.butter(2,cut,fs=RATE,output='sos'),x)
    x-=np.mean(x)
    x[:28]*=np.linspace(0,1,28)
    x[-200:]*=np.linspace(1,0,200)
    x*=min(level/max(abs(x)),.146*level/np.sqrt(np.mean(x*x)))
    return np.rint(x*32767).astype('<i2')

def main():
    report=[];reel=[]
    for name,(source,speed,cut,level) in SPECS.items():
        hits=isolate(source)
        bank=bytearray(b'KLAVUNE2')
        manifest=dict(schemaVersion=1,name=name.title(),id=name,author='Klavune project',source=str(source),license='CC0-1.0',sampleRate=RATE,sounds={})
        pool={}
        rng=np.random.default_rng(source+cut)
        web=ROOT/'apps/website/public/audio'/name
        web.mkdir(exist_ok=True,parents=True)
        for i,key in enumerate(CATS+KEYS):
            special=i<9
            body=[1,.75,.84,.89,.94,.96,1.12,1.08,1.1][i] if special else 1
            if key.startswith(('Alt','Control','Shift','Caps')):body=.88
            if key=='Delete':body=1.13
            if key.startswith('Digit'):body=1.06
            body*=rng.uniform(.95,1.05)
            if special:manifest['sounds'][key]={}
            for up,phase in enumerate(['down','up']):
                center=(.26 if not up else .72)+rng.uniform(-.155,.155)
                if key in ['space','enter','backspace']:center-=.095
                if key=='Delete':center+=.11
                variants=4 if special else 2
                if special:manifest['sounds'][key][phase]=[]
                mid=round(center*(len(hits)-1))
                candidates=range(max(0,mid-13),min(len(hits),mid+14))
                for v,idx in enumerate(rng.choice(list(candidates),variants,replace=False)):
                    hit=hits[idx]
                    pcm=render(hit,speed*body*rng.uniform(.985,1.015),cut,level*(.8 if up else 1)*rng.uniform(.92,1.04))
                    if name in LAYERS:
                        delay,ratio,gain=LAYERS[name]
                        offset=round(48*delay*rng.uniform(.84,1.16)*(.73 if up else 1))
                        second=hits[int(rng.uniform(.72,.97)*len(hits))]
                        layer=render(second,ratio*body,cut,level*gain*(.62 if up else 1))
                        mix_pcm=pcm.astype(float)
                        n=min(len(layer),len(pcm)-offset)
                        mix_pcm[offset:offset+n]+=layer[:n]
                        mix_pcm[-120:]*=np.linspace(1,0,120)
                        pcm=np.rint(mix_pcm*min(1,level*32767/max(abs(mix_pcm)))).astype('<i2')
                    if key in ['space','enter','backspace'] and not up:
                        # A quieter stabilizer strike follows one side of a wide key.
                        layer=render(hits[(idx+9)%len(hits)],speed*1.09,cut,level*.26)
                        m=min(len(layer),len(pcm)-172)
                        pcm[172:172+m]+=layer[:m]
                        pcm[-160:]=np.rint(pcm[-160:]*np.linspace(1,0,160))
                    assert pcm[0]==pcm[-1]==0 and 0<max(abs(pcm.astype(int)))<32767
                    blob=pcm.tobytes()
                    bank+=struct.pack('<I',len(pcm))+blob
                    pool[key,up,v]=pcm
                    report.append(dict(profile=name,key=key,phase=phase,variant=v,source=source,peakMs=int(hit[2]),frames=len(pcm),peak=float(np.max(np.abs(pcm))/32768),sha256=hashlib.sha256(blob).hexdigest()))
                    if special:
                        f=f'{key}-{phase}-{v+1}.wav'
                        manifest['sounds'][key][phase].append(f)
                        with wave.open(str(web/f),'wb') as w:
                            w.setparams((1,2,RATE,0,'NONE','not compressed'));w.writeframes(blob)
        folder=ROOT/'soundpacks'/name
        folder.mkdir(exist_ok=True)
        (folder/'bank.ktb').write_bytes(bank)
        (folder/'profile.json').write_text(json.dumps(manifest,indent=2))
        mix=np.zeros(RATE*3)
        for j,(ms,key) in enumerate(zip([0,170,340,460,572,684,800,918,1070,1320,1560,1750,1758,1764,1960,2160,2430], 'KeyA KeyA KeyS KeyD KeyJ KeyK KeyL space KeyQ Delete AltLeft KeyA KeyS KeyD KeyF Backspace enter'.replace('Backspace','backspace').split())):
            for up,delay in enumerate([0,78+j%4*6]):
                x=pool[key,up,j%2];start=(ms+delay)*48
                mix[start:start+len(x)]+=x*(.43 if up else 1)
        reel.append(np.tanh(mix/32768)*30000)
    with wave.open(str(ROOT/'benchmarks/listen.wav'),'wb') as w:
        w.setparams((1,2,RATE,0,'NONE','not compressed'));w.writeframes(np.concatenate(reel).astype('<i2').tobytes())
    (ROOT/'docs/audio-analysis.json').write_text(json.dumps(report,indent=2))
    print(len(report),'clips validated')
if __name__=='__main__':main()
