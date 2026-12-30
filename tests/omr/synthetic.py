"""Gera pautas isoladas com o notker-render. Execute na raiz do repositório."""
import argparse
import csv
from itertools import product
import os
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from xml.sax.saxutils import escape

import cairo
import gi
from PIL import Image, ImageFilter

gi.require_version('Rsvg', '2.0')
from gi.repository import Rsvg

FONTS = ('greciliae', 'gregorio', 'granapadano')
POSITIONS = 'abcdefghijklm'


def cases(full):
    for p in POSITIONS:
        yield 'punctum', p
    for p in POSITIONS if full else 'fgh':
        for suffix in ('v', 'V', 'w', 'o', 'O', 's', 'ss', 'sss', 'vv', 'vvv', 'o0', 'o1'):
            yield 'figura', p + suffix
        for suffix in ('', '0', '1', '~', '<'):
            yield 'inclinatum', p.upper() + suffix
        for tail in ('~', '<', '>'):
            yield 'liquescencia', p + tail
        for mark in ('.', '..', "'", '_', "'_"):
            yield 'ritmo', p + mark
    for code in ('gh..', 'hg..', 'hf..', 'fh..', 'gh_', 'gh__', "hg'", "g'h", 'ghg___'):
        yield 'ritmo', code
    for code in ('ghfgh', 'ghfhg', 'goh', 'gof', 'ggoe', 'hihg~', 'ghoi', 'ghiog',
                 'hgFE', 'hiHF', 'fgFE', 'f!gwh', 'g/fh', 'f!gwh!ivHG/hwihi'):
        yield 'grupo', code
    for family, pattern in [('pes', (1,)), ('clivis', (-1,)), ('torculus', (1, -1)),
                            ('porrectus', (-1, 1)), ('scandicus', (1, 1)),
                            ('porrectus-flexus', (-1, 1, -1)),
                            ('torculus-resupinus', (1, -1, 1))]:
        steps = range(1, 6) if full or len(pattern) < 3 else range(1, 4)
        for intervals in product(steps, repeat=len(pattern)):
            offsets = [0]
            for sign, step in zip(pattern, intervals):
                offsets.append(offsets[-1] + sign * step)
            lo, hi = -min(offsets), 12 - max(offsets)
            if hi < lo:
                continue
            for base in range(lo, hi + 1) if full else [(lo + hi) // 2]:
                notes = ''.join(POSITIONS[base + d] for d in offsets)
                for tail in ('', '~') if family == 'scandicus' else ('', '~', '<', '>'):
                    yield family, notes + tail
                    if family in ('pes', 'torculus', 'torculus-resupinus'):
                        yield 'quilisma-' + family, notes[0] + 'w' + notes[1:] + tail


def advanced_cases():
    # Exercícios de notação, em alturas diferentes das do corpus inicial.
    for base in (3, 5, 7, 9):
        p, q, r = POSITIONS[base:base + 3]
        for code in (p + 'o' + q, q + 'o' + p, q + 'o1' + p,
                     q + 'O' + p, p + q + 'O', p + q + 'O0',
                     p + 'o' + r + '~', q + 'o' + p + '>'):
            yield 'oriscus-composto', code
        for code in (p + 'q' + q, p + 'W' + q, '-' + p + q,
                     '-' + p + q + p, '-' + p + q + p + q):
            yield 'ataque', code
        for suffix in ('s', 'ss', 'sss', 'v', 'vv', 'vvv', 'V<', 'V>'):
            yield 'repeticao', p + suffix
        for code in (p + q + 'O' + r, p + q + 'O' + r + q,
                     r + q + p + '~', p + r + q + p + '~',
                     p + 'w' + r + q + p + '~'):
            yield 'composto-raro', code
    for code in ('g c3 h', 'g c2 h', 'h c1 e', 'g f3 g', 'g f2 h',
                 'h c4 i', 'h f4 j', 'g ,? h', 'g ,? h ; i', 'f ,? g ::'):
        yield 'sinal-estrutural', code


def raster(source, font, path):
    groups = ' '.join(f'({group})' for group in source.split())
    path.write_text(f'%%\n(c4) {groups}\n')
    svg = subprocess.check_output(['target/release/notker-render', path, '--background',
                                   '--set', 'initialLines=0', '--set', f'musicFont={font}'])
    root = ET.fromstring(svg)
    line, = root.findall('{*}g')
    x = float(line.find('{*}line').get('x1'))
    y = float(line.get('transform').removeprefix('translate(0 ').removesuffix(')'))
    # A pauta continua à direita do exemplo. Corte só a margem e a parte vazia.
    root.set('viewBox', f'{x - 100} {y - 300} 1100 900')
    root.set('width', '528')
    root.set('height', '432')
    ET.register_namespace('', 'http://www.w3.org/2000/svg')
    handle = Rsvg.Handle.new_from_data(ET.tostring(root, encoding='utf-8'))
    surface = cairo.ImageSurface(cairo.FORMAT_RGB24, 528, 432)
    rect = Rsvg.Rectangle()
    rect.width, rect.height = 528, 432
    ctx = cairo.Context(surface)
    ctx.set_source_rgb(1, 1, 1)
    ctx.paint()
    handle.render_document(ctx, rect)
    return Image.frombytes('RGB', (528, 432), surface.get_data(), 'raw', 'BGRX').convert('L')


def generate(out, full=False, advanced=False):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp, (out / 'samples.tsv').open('w') as table:
        config = Path(tmp) / 'fonts.conf'
        fonts = Path('ui/fonts').resolve()
        config.write_text(f'<fontconfig><dir>{escape(str(fonts))}</dir>'
                          f'<cachedir>{escape(tmp)}</cachedir></fontconfig>')
        os.environ['FONTCONFIG_FILE'] = str(config)
        fields = csv.writer(table, delimiter='\t', lineterminator='\n')
        fields.writerow(['image', 'family', 'gabc', 'font', 'gap', 'condition'])
        for i, (family, code) in enumerate(advanced_cases() if advanced else cases(full)):
            for font in FONTS:
                master = raster(code, font, Path(tmp) / 'sample.gabc')
                for gap, condition in [(12, 'clean'), (24, 'clean'), (18, 'blur')]:
                    image = master.resize((11 * gap, 9 * gap), Image.Resampling.LANCZOS)
                    if condition == 'blur':
                        image = image.filter(ImageFilter.GaussianBlur(0.65))
                    name = f'{i:06}-{font}-{gap}.png'
                    image.save(out / name)
                    fields.writerow([name, family, code, font, gap, condition])
    print(out / 'samples.tsv')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument('--full', action='store_true', help='todas as transposições e intervalos de 1 a 5')
    selection.add_argument('--advanced', action='store_true', help='formas raras, repetições e sinais estruturais')
    parser.add_argument('--out', type=Path, default=Path('target/omr/synthetic'))
    args = parser.parse_args()
    subprocess.run(['cargo', 'build', '--release', '--locked', '-p', 'notker-render'], check=True)
    generate(args.out, args.full, args.advanced)
