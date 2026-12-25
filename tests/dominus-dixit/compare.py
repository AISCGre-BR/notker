"""Compare os glifos de São Galo e meça as páginas a 6 pixels por mm."""
import json
from pathlib import Path
import subprocess
from glyphs import notker_glyphs

from PIL import Image, ImageChops


def measure(path):
    image = Image.open(path).convert('L')
    bands = []
    for y in range(image.height):
        row = image.crop((0, y, image.width, y + 1))
        if sum(row.histogram()[:200]) > image.width / 2:
            if not bands or y > bands[-1][-1] + 1:
                bands.append([])
            bands[-1].append(y)
    lines = [sum(band) / len(band) for band in bands]
    assert len(lines) == 12, (path, lines)
    _, top, _, bottom = ImageChops.invert(image).getbbox()
    return dict(height_mm=round((bottom - top) / 6, 1),
                staff_top_mm=[round(y / 6, 1) for y in lines[::4]])


out = Path('target/dominus-dixit')
report = {}
for name in ('aleluia', 'introito'):
    folder = out / name
    gregorio = json.loads((folder / 'gregall.json').read_text())
    notker = notker_glyphs(folder / 'notker.pdf')
    assert len(gregorio) == (78 if name == 'aleluia' else 0)
    assert gregorio == notker, (gregorio, notker)
    report[name] = {'same_gregall_glyphs': len(notker)}
    for engine in ('gregorio', 'notker'):
        pdf = folder / (engine + '.pdf')
        subprocess.run(['gs', '-q', '-dBATCH', '-dNOPAUSE', '-dPDFSTOPONERROR',
                        '-sDEVICE=nullpage', pdf], check=True)
        report[name][engine] = measure(pdf.with_suffix('.png'))
    print(name, report[name])
(out / 'medidas.json').write_text(json.dumps(report, indent=2) + '\n')
