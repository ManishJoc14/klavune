from pathlib import Path
from tempfile import TemporaryDirectory
from import_pack import compile_pack
import json,shutil
base=Path('apps/website/public/audio/velvet')
with TemporaryDirectory() as folder:
    d=Path(folder)
    for f in base.glob('*.wav'):shutil.copyfile(f,d/f.name)
    m=d/'profile.json'
    shutil.copyfile('soundpacks/velvet/profile.json',m)
    assert Path('soundpacks/velvet/bank.ktb').read_bytes()[8:].startswith(compile_pack(d)[8:])
    doc=json.loads(m.read_text())
    for name in ['../bad.wav','C:/bad.wav','CON.wav','tool.exe','a:b.wav']:
        doc['sounds']['default']['down']=[name]
        m.write_text(json.dumps(doc))
        try:compile_pack(d)
        except ValueError:continue
        raise AssertionError(name)
    doc['sounds']['default']['down']=['bad.wav']
    m.write_text(json.dumps(doc))
    for bad in [b'bad',bytes(50000),bytes(150)]:
        (d/'bad.wav').write_bytes(bad)
        try:compile_pack(d)
        except ValueError:continue
        raise AssertionError('Bad audio accepted')
print('Pack round trip and eight negative cases passed.')
