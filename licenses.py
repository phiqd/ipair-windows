#!/usr/bin/env python3
"""Gom giấy phép các thư viện mã nguồn mở nằm trong app thành dist/licenses.txt (đi kèm bộ cài)."""
import glob, os, pathlib, re, subprocess
here = pathlib.Path(__file__).parent
out = subprocess.run(['cargo', 'tree', '--target', 'x86_64-pc-windows-gnu', '-e', 'normal', '--prefix', 'none', '-f', '{p}|{l}'],
                     cwd=here, capture_output=True, text=True, check=True).stdout
crates = sorted({re.sub(r' \(.*?\)', '', x) for x in out.splitlines() if '|' in x and not x.startswith('ipair_app')})
texts = {}
for c in crates:
    name, ver = c.split('|')[0].split(' v')
    for d in glob.glob(os.path.expanduser(f'~/.cargo/registry/src/*/{name}-{ver.strip()}')):
        for f in sorted(glob.glob(d + '/*')):
            if re.match(r'(licen[sc]e|copying|notice)', os.path.basename(f), re.I) and os.path.isfile(f):
                t = open(f, encoding='utf-8', errors='replace').read().strip()
                texts.setdefault(t, []).append(f'{name} {ver.strip()}')
texts.setdefault((here / 'web/fonts/OFL.txt').read_text(encoding='utf-8').strip(), []).append('Be Vietnam Pro (font)')
texts.setdefault((here / 'THIRD_PARTY.md').read_text(encoding='utf-8').strip(), []).append('Parts of the iPair page')
with open(here / 'dist/licenses.txt', 'w', encoding='utf-8', newline='\r\n') as w:
    w.write('iPair for Windows uses these open source components:\n\n' + '\n'.join(c.replace('|', '  -  ') for c in crates) + '\nBe Vietnam Pro (font)  -  OFL-1.1\n\niPair for Windows itself: GNU General Public License v3.0, https://github.com/phiqd/ipair-windows\n')
    for t, names in texts.items():
        w.write('\n\n' + '=' * 78 + '\n' + ', '.join(names) + '\n' + '=' * 78 + '\n' + t + '\n')
print('licenses.txt', len(crates), 'crates', len(texts), 'texts')
