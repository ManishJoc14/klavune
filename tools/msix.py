from pathlib import Path
from tempfile import TemporaryDirectory
from xml.sax.saxutils import quoteattr, escape
from PIL import Image
import os, subprocess, sys, shutil, zipfile

name, publisher, display = sys.argv[1:]
preview = not any((name,publisher,display))
if preview:
    name,publisher,display='Klavune.LocalPreview','CN=Klavune Local Preview','Dharmananda Joshi'
elif not all(x.strip() for x in (name,publisher,display)):
    raise SystemExit('Supply all three Partner Center values')
sdk=Path(os.environ['ProgramFiles(x86)'])/'Windows Kits/10/bin'
makeappx=max(sdk.glob('10.*/x64/makeappx.exe'),key=lambda p:tuple(map(int,p.parents[1].name.split('.'))))
out=Path('dist')/('Klavune-LocalPreview.msix' if preview else 'Klavune-Store.msix')
out.parent.mkdir(exist_ok=True)
with TemporaryDirectory() as folder:
    root=Path(folder)
    shutil.copyfile('target/release/klavune.exe',root/'Klavune.exe')
    for file in ['THIRD_PARTY_NOTICES.md','docs/EULA.txt','docs/PRIVACY.md','docs/TERMS.txt']:
        shutil.copy(file,root)
    logo=Image.open('apps/desktop/assets/keytone.ico').convert('RGBA')
    for n in (44,50,150,300):
        logo.resize((n,n),Image.Resampling.LANCZOS).save(root/f'Logo{n}.png')
    (root/'AppxManifest.xml').write_text(f"""<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name={quoteattr(name)} Publisher={quoteattr(publisher)} Version="1.0.0.0" ProcessorArchitecture="x64"/>
 <Properties><DisplayName>Klavune</DisplayName><PublisherDisplayName>{escape(display)}</PublisherDisplayName><Logo>Logo50.png</Logo></Properties>
 <Resources><Resource Language="en-US"/></Resources>
 <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.22000.0"/></Dependencies>
 <Applications><Application Id="Klavune" Executable="Klavune.exe" EntryPoint="Windows.FullTrustApplication">
 <uap:VisualElements DisplayName="Klavune" Description="Mechanical keyboard sounds for Windows" BackgroundColor="transparent" Square150x150Logo="Logo150.png" Square44x44Logo="Logo44.png"/>
 </Application></Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>""",encoding='utf8')
    subprocess.run([makeappx,'pack','/o','/d',root,'/p',out],check=True)
    with zipfile.ZipFile(out) as z:
        for p in root.iterdir():
            if z.read(p.name)!=p.read_bytes(): raise ValueError(p.name)
    print(out,'verified')
