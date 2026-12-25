import argparse
import json
import os
from pathlib import Path
import subprocess
from xml.sax.saxutils import escape

import cairo
import gi
from PIL import Image, ImageChops, ImageFont

gi.require_version('Rsvg', '2.0')
from gi.repository import Rsvg


def staff_lines(image):
    # Uma linha pode ocupar mais de uma fileira de pixels com antialiasing.
    gray = image.convert('L')
    bands = []
    for y in range(gray.height):
        histogram = gray.crop((0, y, gray.width, y + 1)).histogram()
        if sum(histogram[:200]) > gray.width / 2:
            if not bands or y > bands[-1][-1] + 1:
                bands.append([])
            bands[-1].append(y)
    return [sum(band) / len(band) for band in bands]


def ink_distribution(image, staff, gap):
    # Projeção horizontal da tinta da notação, excluindo as linhas da pauta.
    gray = image.convert('L')
    rows = [y for y in range(round(staff[0] - gap), round(staff[-1] + gap))
            if all(abs(y - line) > 1 for line in staff)]
    ink = [sum(255 - gray.getpixel((x, y)) for y in rows) for x in range(gray.width)]
    total = sum(ink) or 1
    cumulative = 0
    for weight in ink:
        cumulative += weight
        yield cumulative / total


def horizontal_error(images, lines, gap):
    # Distância média em pixels entre as distribuições, por pauta.
    errors = []
    for i in range(0, len(images[0][1]), lines):
        a, b = (ink_distribution(image, bands[i:i+lines], gap) for image, bands in images)
        errors.append(sum(abs(x - y) for x, y in zip(a, b, strict=True)))
    return sum(errors) / len(errors)


parser = argparse.ArgumentParser()
parser.add_argument('--update', action='store_true')
parser.add_argument('--check-only', action='store_true')
args = parser.parse_args()
root = Path(__file__).resolve().parents[2]
os.chdir(root)
out = root / 'target/visual'
out.mkdir(parents=True, exist_ok=True)
cases = sorted(Path('tests/visual/scores').glob('*.gabc'))
pages = subprocess.check_output(['cargo', 'run', '-q', '-p', 'notker-desktop',
                                 '--example', 'visual', '--', *cases], text=True)
scores = {p.stem: json.loads(line) for p, line in zip(cases, pages.splitlines(), strict=True)}
(out / 'pages.json').write_text(json.dumps(scores))
font = ImageFont.truetype('ui/fonts/lmroman10-regular.otf', 1000)
characters = set(pages + pages.upper() + pages.lower() + '℣℟Ⱥœ́ǽ†∗- ·A & B #1')
(out / 'widths.json').write_text(json.dumps({c: font.getlength(c) for c in characters}))
subprocess.run(['node', 'tests/visual/render.mjs'], check=True)

# librsvg resolve as duas fontes locais via Fontconfig.
config = out / 'fonts.conf'
config.write_text(f'<fontconfig><include>/etc/fonts/fonts.conf</include>'
                  f'<dir>{escape(str(root / "ui/fonts"))}</dir><cachedir>{out}/cache</cachedir></fontconfig>')
os.environ.update(FONTCONFIG_FILE=str(config), TEXMFCACHE=str(out), TEXMFVAR=str(out))
failed = []
report = ['<meta charset="utf-8"><title>Gregorio × Notker</title>',
          '<style>body{font:16px system-ui;background:#eee;margin:2%}div{display:flex;align-items:start;gap:1%}section{width:49%}img{width:100%}</style>']
for case in cases:
    key = case.stem
    svg = Rsvg.Handle.new_from_file(str(out / f'{key}-notker.svg'))
    ok, w, h = svg.get_intrinsic_size_in_pixels()
    assert ok
    surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, int(w), int(h))
    rect = Rsvg.Rectangle()
    rect.width, rect.height = w, h
    svg.render_document(cairo.Context(surface), rect)
    png = out / f'{key}-notker.png'
    surface.write_to_png(str(png))
    image = Image.open(png).convert('RGB')
    baseline = case.parent.parent / 'expected' / png.name
    delta = out / f'{key}-diff.png'
    delta.unlink(missing_ok=True)
    if args.update:
        baseline.parent.mkdir(exist_ok=True)
        image.save(baseline)
    if not baseline.exists() or image.size != Image.open(baseline).size:
        failed.append(key)
    else:
        diff = ImageChops.difference(image, Image.open(baseline).convert('RGB'))
        if diff.getbbox():
            diff.save(delta)
            failed.append(key)

    if args.check_only:
        continue
    for stale in out.glob(key+'-gregorio-*.png'):
        stale.unlink()
    subprocess.run(['gregorio', '-o', key+'.gtex', case.resolve()], cwd=out, check=True)
    tex = key+'-gregorio'
    (out / (tex+'.tex')).write_text(r'''\documentclass{article}
\usepackage[a4paper,margin=20mm]{geometry}
\usepackage{gregoriotex}
\pagestyle{empty}
\begin{document}
\input{''' + key + r'''.gtex}
\end{document}
''')
    for _ in range(2):
        subprocess.run(['lualatex', '-halt-on-error', '-interaction=batchmode', tex+'.tex'],
                       cwd=out, check=True)
    subprocess.run(['pdftoppm', '-png', '-scale-to-x', '920', '-scale-to-y', '-1',
                    tex+'.pdf', tex], cwd=out, check=True)
    reference_pages = sorted(out.glob(tex+'-*.png'))
    refs = ''.join(f'<img src="{p.name}">' for p in reference_pages)
    # Os exemplos de uma página permitem comparar posições na mesma escala A4.
    metrics = ''
    if len(reference_pages) == 1:
        ref_image = Image.open(reference_pages[0])
        reference = staff_lines(ref_image)
        actual = staff_lines(image)
        lines = scores[key]['lines']
        aligned = len(reference) == len(actual) and len(reference) >= lines
        if aligned:
            gap = (reference[lines - 1] - reference[0]) / (lines - 1)
            error = max(abs(a - b) for a, b in zip(actual, reference))
            horizontal = horizontal_error([(image, actual), (ref_image, reference)], lines, gap)
            count = len(actual) // lines
            metrics = (f'{count} pauta{"s" if count > 1 else ""} · desvio vertical máximo das linhas de {error:g} px'
                       f' · distância horizontal média da tinta de {horizontal:.1f} px')
            aligned = error <= gap / 2 and horizontal <= gap * 1.5
        else:
            metrics = f'{len(reference)} linhas no Gregorio e {len(actual)} no Notker'
        print(f'{key} · {metrics}')
        if not aligned and key not in failed:
            failed.append(key)
    title = escape(scores[key]['title'])
    report.append(f'<h2>{title} · GregoBase {key}</h2><p>{metrics}</p><div><section><a href="{tex}.pdf">Gregorio (PDF)</a>{refs}</section>'
                  f'<section><a href="{key}-notker.svg">Notker (SVG)</a><img src="{png.name}"></section></div>')
if not args.check_only:
    # Compile o modelo da exportação sem mudar a referência padrão do Gregorio.
    (out / 'partitura.gtex').write_bytes((out / '132.gtex').read_bytes())
    for _ in range(2):
        subprocess.run(['lualatex', '-halt-on-error', '-interaction=batchmode', 'custom.tex'],
                       cwd=out, check=True)
    (out / 'index.html').write_text('\n'.join(report))
    print(out / 'index.html')
if failed:
    raise SystemExit('Diferenças ou referências ausentes: ' + ', '.join(failed))
print(f'{len(cases)} partituras verificadas.')
