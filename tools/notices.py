import json,subprocess,pathlib
meta=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1','--filter-platform','x86_64-pc-windows-gnu']))
out=['# Klavune dependency notices','Windows GNU lockfile inventory, including build dependencies. License expressions come from Cargo metadata. Original license files follow.']
for p in sorted(meta['packages'],key=lambda p:p['name']):
 if not p['source']: continue
 root=pathlib.Path(p['manifest_path']).parent
 out.append('## '+p['name']+' '+p['version']+' • '+str(p['license'])+'\n\n'+str(p['repository'] or 'https://crates.io/crates/'+p['name']))
 for f in root.iterdir():
  if f.is_file() and f.name.lower().startswith(('license','copying','notice')):out.append(f.name+'\n\n'+f.read_text(encoding='utf8',errors='replace'))
pathlib.Path('THIRD_PARTY_NOTICES.md').write_text('\n\n'.join(out),encoding='utf8')

with pathlib.Path('THIRD_PARTY_NOTICES.md').open('a',encoding='utf8') as f:f.write('\n\n## NSIS installer (zlib)\n'+pathlib.Path('assets/licenses/NSIS.txt').read_text())

with pathlib.Path("THIRD_PARTY_NOTICES.md").open("a",encoding="utf8") as f:
    f.write("\n## Audio Credits and Licenses — CC0 1.0 keyboard source audio\nFreesound recordings by handygaber and grcekh. Edited, filtered, split, layered and pitch adjusted by Klavune. Black ABS/PBT, Blue, Brown and Panda are models. https://creativecommons.org/publicdomain/zero/1.0/\n")
    for source in sorted(pathlib.Path("assets/recordings").glob("*.txt")):f.write(source.read_text(encoding="utf8")+"\n")
