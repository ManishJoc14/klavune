"""Reproducible original modal impacts. Standard library only; 48 kHz PCM16."""
from pathlib import Path
import math, random, struct, wave, json, hashlib
ROOT=Path(__file__).resolve().parents[1]
PROFILES={
 'velvet':dict(base=540,decay=.010,noise=.42,cut=2600,snap=.25,level=.53,seed=107),
 'obsidian':dict(base=330,decay=.016,noise=.30,cut=1850,snap=.17,level=.62,seed=211),
 'crystal':dict(base=820,decay=.008,noise=.73,cut=6500,snap=.83,level=.47,seed=307),
 'midnight':dict(base=430,decay=.007,noise=.26,cut=1250,snap=.08,level=.30,seed=419),
}
CATEGORIES=['default','space','enter','backspace','shift','tab','escape','arrows','function']
SCALES=[1,.58,.77,.71,.83,.94,1.15,1.08,1.2]
RATE=48000

def synth(p,category,up,variant):
 rng=random.Random(p['seed']+category*73+int(up)*997+variant*313)
 # Independent case, plate and cap resonances excited by short contact bursts.
 base=p['base']*SCALES[category]*(1.36 if up else 1)*rng.uniform(.965,1.035)
 decay=p['decay']*(.68 if up else 1)*(1.42 if category==1 else 1)
 n=int(RATE*max(.080,decay*7))
 data=[0.0]*n
 snap=p['snap']
 events=[(0,.55 if up else .32),(rng.uniform(.0011,.0026),1)]
 if category in (1,2,3,4):events.append((rng.uniform(.004,.007),.34))
 if snap>.6:events.append((.0042,.42))
 for t0,strength in events:
  start=round(t0*RATE)
  modes=[(base,1,decay),(base*1.24,.68,decay*.8),(base*1.89,.51,decay*.58),
         (base*2.7,.39,decay*.52),(1370,.24, .004),(2270,snap,.003),
         (3720,snap*.58,.002),(5100,.14*snap,.009),(230,.19,.012)]
  for freq,amp,tau in modes:
   # Complex rotation with a damped pole. A cluster of detuned modes breaks up ringing.
   angle=math.tau*freq*rng.uniform(.91,1.09)/RATE
   pole=complex(math.cos(angle),math.sin(angle))*math.exp(-1/(RATE*tau))
   z=complex(1,rng.uniform(-.5,.5))*amp*strength*rng.uniform(.69,1.1)
   for i in range(start,min(n,start+int(7*tau*RATE))):
    data[i]+=z.imag
    z*=pole
  lp=slow=0
  alpha=1-math.exp(-math.tau*p['cut']/RATE)
  for j in range(min(n-start,1100)):
   lp+=alpha*(rng.uniform(-1,1)-lp)
   slow+=.042*(lp-slow)
   data[start+j]+=(lp-slow)*p['noise']*6*strength*math.exp(-j/165)
 # Soft contact, decaying tail and DC blocking
 dc=0
 for i,x in enumerate(data):
  dc+=.009*(x-dc)
  data[i]=math.tanh((x-dc)*.58)*min(1,i/8,(n-1-i)/360)
 gain=p['level']*rng.uniform(.93,1.02)*(.74 if up else 1)/max(map(abs,data))
 return [round(x*gain*32767) for x in data]

def main():
 report=[]
 for name,preset in PROFILES.items():
  path=ROOT/'soundpacks'/name;path.mkdir(parents=True,exist_ok=True)
  web=ROOT/'apps/website/public/audio'/name;web.mkdir(parents=True,exist_ok=True)
  bank=bytearray(b'KEYTONE1');manifest={'schemaVersion':1,'id':name,'name':name.title(),'sampleRate':RATE,'author':'Klavune project','source':'tools/generate.py','license':'SEE ../../LICENSE','settings':preset,'sounds':{}}
  for c,category in enumerate(CATEGORIES):
   manifest['sounds'][category]={}
   for up in (False,True):
    phase='up' if up else 'down';manifest['sounds'][category][phase]=[]
    for v in range(4):
     pcm=synth(preset,c,up,v);blob=struct.pack('<'+'h'*len(pcm),*pcm);bank+=struct.pack('<I',len(pcm))+blob
     filename=f'{category}-{phase}-{v+1}.wav';manifest['sounds'][category][phase].append(filename)
     with wave.open(str(web/filename),'wb') as wav:wav.setparams((1,2,RATE,0,'NONE','not compressed'));wav.writeframes(blob)
     report.append(dict(profile=name,category=category,phase=phase,variant=v,frames=len(pcm),peak=max(abs(x) for x in pcm)/32768,rms=math.sqrt(sum((x/32768)**2 for x in pcm)/len(pcm)),dc=sum(pcm)/len(pcm)/32768,first=pcm[0],last=pcm[-1],sha256=hashlib.sha256(blob).hexdigest()))
  (path/'bank.ktb').write_bytes(bank);(path/'profile.json').write_text(json.dumps(manifest,indent=2))
 (ROOT/'docs/audio-analysis.json').write_text(json.dumps(report,indent=2))
 # Original keycap application icon: 32-bit DIB in ICO container.
 size=64;pixels=bytearray()
 for y in reversed(range(size)):
  for x in range(size):
   inside=7<=x<57 and 8<=y<55
   face=12<=x<52 and 11<=y<48
   r,g,b,a=(184,214,173,255) if face else ((75,91,72,255) if inside else (0,0,0,0))
   if face and ((25<=x<=29 and 22<=y<=38) or (30<=x<=41 and abs((x-30)-abs(y-30))<3)):r,g,b=30,39,31
   pixels+=bytes((b,g,r,a))
 dib=struct.pack('<IiiHHIIiiII',40,size,size*2,1,32,0,len(pixels),0,0,0,0)+pixels+bytes(size*size//8)
 ico=struct.pack('<HHH',0,1,1)+struct.pack('<BBBBHHII',size,size,0,0,1,32,len(dib),22)+dib
 icon=ROOT/'apps/desktop/assets/keytone.ico';icon.parent.mkdir(parents=True,exist_ok=True);icon.write_bytes(ico)
 print(f'Generated {len(report)} original samples; maximum peak {max(r["peak"] for r in report):.4f}; all boundaries zero: {all(r["first"]==r["last"]==0 for r in report)}')
if __name__=='__main__':
 from recorded import main as build_current
 build_current()
