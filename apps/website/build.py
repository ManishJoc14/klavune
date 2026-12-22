"""Build only the public website from the repository's reviewed assets."""
import os
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile

site = Path(__file__).resolve().parent
root = site.parents[1]
os.chdir(root)
Path('dist').mkdir(exist_ok=True)
subprocess.run([sys.executable, 'tools/site.py'], check=True)
with ZipFile('dist/site-preview.zip') as archive:
    archive.extractall(site / 'out')
