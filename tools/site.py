from validate_audio import validate, REGISTRY
from pathlib import Path as P
import json,shutil,base64
validate(json.loads(REGISTRY.read_text()))
site=P('apps/website')
out=site/'downloads'
out.mkdir(exist_ok=True)
downloads=['THIRD_PARTY_NOTICES.md','Klavune-Setup.exe','SHA256SUMS.txt']
release=P('releases/windows/0.4.0')
from hashlib import sha256
metadata=json.loads((release/'release.json').read_text())
installer=(release/'Klavune-Setup.exe').read_bytes()
expected=sha256(installer).hexdigest()
if expected!=metadata['sha256'] or len(installer)!=metadata['bytes'] or (release/'SHA256SUMS.txt').read_text().split()!=[expected,'Klavune-Setup.exe']:
    raise ValueError('Installer checksum mismatch')
for f in downloads:
    shutil.copyfile(P(f) if f=='THIRD_PARTY_NOTICES.md' else release/f,out/f)
banks=[base64.b64encode((P('soundpacks')/name/'bank.ktb').read_bytes()).decode() for name in ['velvet','obsidian','crystal','midnight','black-abs', 'black-pbt', 'blue', 'brown', 'panda', 'hako-violet']]
def read(name):return json.loads(P('benchmarks',name+'.json').read_text(encoding='utf-8-sig'))
metrics=f"On one Windows 11 laptop, the 0.1.0 background audio test used {read('idle')['workingSet']/1e6:.1f} MB of working memory. During synthetic typing, CPU use averaged {read('active')['cpuPercent']:.2f}% across eight logical processors. Each measurement lasted about four seconds."
(site/'banks.js').write_text('const banks='+json.dumps(banks)+',metrics='+json.dumps(metrics)+';')
documents={'guide':'USER_GUIDE.txt','release':'CHANGELOG.txt','performance':'PERFORMANCE.md','privacy':'PRIVACY.md','terms':'TERMS.txt','eula':'EULA.txt'}
for target,source in documents.items():
    shutil.copyfile(P('docs',source),site/(target+'.txt'))

from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
from urllib.parse import urlsplit
import re
files=['index.html','app.js','banks.js','style.css','mark.svg']
files += [name+'.txt' for name in documents] + ['downloads/'+name for name in downloads]
for url in re.findall(r'(?:href|src)="([^"]+)"', (site/'index.html').read_text(encoding='utf8')):
    path=urlsplit(url).path
    if not urlsplit(url).scheme and path and path not in files:
        raise ValueError('Missing site file '+path)
with ZipFile('dist/site-preview.zip','w',ZIP_DEFLATED) as archive:
    for name in files:
        archive.write(site/name,name)
print('Verified downloads and packaged',len(files),'site files')
