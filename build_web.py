#!/usr/bin/env python3
"""Lấy trang app khách (index.html) đóng vào app Windows: chữ nằm sẵn trong app, bỏ phần chỉ dành cho trình duyệt.
Dùng: build_web.py <index.html>"""
import re, sys, pathlib
here = pathlib.Path(__file__).parent
s = pathlib.Path(sys.argv[1]).read_text(encoding='utf-8')
VN = 'U+0102-0103,U+0110-0111,U+0128-0129,U+0168-0169,U+01A0-01A1,U+01AF-01B0,U+0300-0301,U+0303-0304,U+0308-0309,U+0323,U+0329,U+1EA0-1EF9,U+20AB'
LA = 'U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD'
css = ''.join(f'@font-face{{font-family:"Be Vietnam Pro";font-weight:{w};font-style:normal;font-display:block;'
              f'src:url(/fonts/{n}-{w}.woff2) format("woff2");unicode-range:{r}}}\n'
              for n, r in (('vietnamese', VN), ('latin', LA)) for w in (400, 500, 600, 700))
def cut(pat, new):
    global s
    s, n = re.subn(pat, lambda m: new, s)
    assert n == 1, pat
cut(r'<link href="https://fonts\.googleapis\.com[^>]*>', f'<style>\n{css}</style>')
cut(r'<link rel="manifest"[^>]*>\n', '')
cut(r'<link rel="icon"[^>]*><link rel="apple-touch-icon"[^>]*>\n', '')
assert '__IPAIR_NATIVE' in s
(here / 'web/index.html').write_text(s, encoding='utf-8')
print('web/index.html', len(s))
