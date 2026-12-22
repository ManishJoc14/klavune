"""Compile a flat, data-only sound pack. No archive extraction or external codecs."""
import argparse,json,os,re,struct,stat
from pathlib import Path
from generate import CATEGORIES

def check(condition,reason):
    if not condition:raise ValueError(reason)

def read(path,limit):
    attrs=path.lstat()
    check(stat.S_ISREG(attrs.st_mode) and not getattr(attrs,'st_file_attributes',0)&0x400,'Expected a regular file')
    with path.open('rb') as f:data=f.read(limit+1)
    check(len(data)<=limit,'File too large')
    return data

def compile_pack(folder):
    check(not getattr(folder.lstat(),'st_file_attributes',0)&0x400,'No linked directories')
    doc=json.loads(read(folder/'profile.json',65536))
    check(set(doc)<=set('schemaVersion name author license sounds id version description source settings sampleRate'.split()),'Unknown field')
    check(doc.get('schemaVersion')==1 and doc.get('sampleRate',48000)==48000,'Unsupported version or rate')
    for k in ('name','author','license'):
        check(isinstance(doc.get(k),str) and 0<len(doc[k])<=256,'Missing metadata')
    sounds=doc['sounds']
    check(isinstance(sounds,dict) and 'default' in sounds and set(sounds)<=set(CATEGORIES),'Invalid class')
    for f in folder.iterdir():
        check(f.name=='profile.json' or re.fullmatch('[a-zA-Z0-9_-]{1,80}[.]wav',f.name),'Only manifest and plain WAV filenames allowed')
        check(f.is_file() and not getattr(f.lstat(),'st_file_attributes',0)&0x400,'No subdirectories or links')
    bank=bytearray(b'KEYTONE1')
    for key in CATEGORIES:
        entry=sounds.get(key,sounds['default'])
        check(isinstance(entry,dict) and set(entry)<=set(['down','up']),'Invalid mapping')
        for phase in ('down','up'):
            files=entry.get(phase,sounds['default'][phase])
            check(isinstance(files,list) and 1<=len(files)<=4,'Provide one to four samples')
            for i in range(4):
                name=files[i%len(files)]
                check(isinstance(name,str) and re.fullmatch('[a-zA-Z0-9_-]{1,80}[.]wav',name),'Invalid filename')
                check(name.split('.')[0].upper() not in {'CON','PRN','AUX','NUL',*[f'{x}{i}' for x in ['COM','LPT'] for i in range(10)]},'Invalid device name')
                raw=read(folder/name,48044)
                n=len(raw)-44
                check(4<=n<=48000 and n%2==0,'Invalid length')
                header=struct.pack('<4sI8sIHHIIHH4sI',b'RIFF',n+36,b'WAVEfmt ',16,1,1,48000,96000,2,16,b'data',n)
                check(raw[:44]==header and raw[44:46]==raw[-2:]==bytes(2),'Expected canonical 48 kHz mono PCM16 with zero boundaries')
                bank.extend(struct.pack('<I',n//2)+raw[44:])
    return bank

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('folder',type=Path)
    parser.add_argument('--install',action='store_true')
    args=parser.parse_args()
    data=compile_pack(args.folder)
    print('Validated',len(data),'bytes')
    if args.install:
        out=Path(os.environ['LOCALAPPDATA'])/'Klavune'
        out.mkdir(exist_ok=True)
        import tempfile
        with tempfile.NamedTemporaryFile(dir=out,delete=False) as f:f.write(data)
        os.replace(f.name,out/'custom.ktb')
        print('Restart Klavune and select Custom.')
