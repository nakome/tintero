import markdown, sys, os, subprocess
from pygments.formatters import HtmlFormatter
CSS = """
@page { size: A4; margin: 18mm 16mm 18mm 16mm; }
body { font-family: 'DejaVu Sans', 'Segoe UI', Arial, sans-serif; font-size: 10.2pt; line-height: 1.5; color: #23282e; }
h1 { font-size: 22pt; color: #303841; border-bottom: 4px solid #f9ae58; padding-bottom: 6px; margin-top: 0; }
h2 { font-size: 15pt; color: #303841; border-bottom: 1px solid #d5dae0; padding-bottom: 3px; margin-top: 26px; page-break-after: avoid; }
h3 { font-size: 12.5pt; color: #3d6b6b; margin-top: 20px; page-break-after: avoid; }
h4 { font-size: 11pt; margin: 16px 0 4px; page-break-after: avoid; }
h4 code { font-size: 10.5pt; background: #fdf1e2; color: #a0522d; }
code { font-family: 'DejaVu Sans Mono', Consolas, monospace; font-size: 8.8pt; background: #eef1f4; padding: 1px 4px; border-radius: 3px; }
pre { background: #303841; color: #d8dee9; padding: 10px 12px; border-radius: 6px; white-space: pre-wrap; word-wrap: break-word; font-size: 8.4pt; line-height: 1.4; border-left: 4px solid #f9ae58; }
pre code { background: none; padding: 0; color: inherit; font-size: inherit; }
table { border-collapse: collapse; width: 100%; margin: 10px 0; font-size: 9pt; page-break-inside: auto; }
tr { page-break-inside: avoid; }
th { background: #303841; color: #fff; text-align: left; padding: 5px 7px; }
td { border-bottom: 1px solid #dde2e7; padding: 4px 7px; vertical-align: top; }
tr:nth-child(even) td { background: #f6f8fa; }
blockquote { border-left: 4px solid #5fb4b4; margin: 0; padding: 4px 12px; background: #eef7f7; }
hr { border: none; border-top: 1px solid #d5dae0; margin: 22px 0; }
a { color: #2f7d7d; }
.portada { color: #65737e; font-size: 9pt; margin-bottom: 18px; }
"""
src, out = sys.argv[1], sys.argv[2]
md = open(src, encoding='utf-8').read()
import re
_lin, _enc, _prev = [], False, ''
_item = re.compile(r'^\s*([-*]|\d+\.)\s')
for l in md.split('\n'):
    if l.startswith('```'): _enc = not _enc
    if not _enc and _item.match(l) and _prev.strip() and not _item.match(_prev) and not _prev.startswith('|'):
        _lin.append('')
    _lin.append(l); _prev = l
md = '\n'.join(_lin)
html = markdown.markdown(md, extensions=['tables', 'fenced_code', 'codehilite', 'sane_lists'], extension_configs={'codehilite': {'guess_lang': False, 'noclasses': False}})
pyg = HtmlFormatter(style='monokai').get_style_defs('.codehilite')
doc = f"<!doctype html><html lang='es'><head><meta charset='utf-8'><title>{os.path.basename(src)}</title><style>{CSS}{pyg}\n.codehilite {{ background: none; }} .codehilite .err {{ border: none; background: none; color: inherit; }} .codehilite pre {{ background:#303841; }}</style></head><body>{html}</body></html>"
h = out.replace('.pdf', '.html')
open(h, 'w', encoding='utf-8').write(doc)
subprocess.run(['google-chrome', '--headless=new', '--no-sandbox', '--disable-gpu', '--no-pdf-header-footer', f'--print-to-pdf={out}', 'file://' + os.path.abspath(h)], check=True, capture_output=True)
os.remove(h)
