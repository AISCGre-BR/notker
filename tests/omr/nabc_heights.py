"""Avalia alturas gráficas em exercícios NABC originais renderizados pelo Notker."""
import argparse
import csv
import os
from pathlib import Path
import re
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from xml.sax.saxutils import escape

import cairo
import gi
gi.require_version('Rsvg', '2.0')
from gi.repository import Rsvg

PITCHES = 'fghfgefh'
HEIGHTS = ('', 'hd', '', 'hh', '', 'he', '', 'hg')
CASES = {
    'repetidos': (['vi'] * 8, ['un'] * 8),
    'mistos': (['vi', 'cl', 'ta', 'pe', 'to', 'vi', 'cl', 'to'],
               ['un', 'cl', 'pu', 'pe', 'to', 'un', 'cl', 'to']),
    'compostos': (['cl!po', 'cl!po', 'vi', 'cl!po', 'vi', 'vi', 'cl!po', 'vi'],
                  ['ql!po', 'ql!po', 'un', 'ql!po', 'un', 'un', 'ql!po', 'un']),
    'controle': (['vi', 'cl', 'ta', 'pe', 'to', 'vi', 'cl', 'to'],
                 ['un', 'cl', 'pu', 'pe', 'to', 'un', 'cl', 'to']),
}
VARIANTS = [(24, 100, False), (32, 100, False), (42, 125, False), (32, 110, True)]


def raised(code, height):
    return '!'.join(base + height for base in code.split('!'))


def generate(out, holdout=False):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp, (out / 'samples.tsv').open('w') as manifest:
        config = Path(tmp) / 'fonts.conf'
        fonts = Path('ui/fonts').resolve()
        config.write_text(f'<fontconfig><dir>{escape(str(fonts))}</dir>'
                          f'<cachedir>{escape(tmp)}</cachedir></fontconfig>')
        old = os.environ.get('FONTCONFIG_FILE')
        os.environ['FONTCONFIG_FILE'] = str(config)
        table = csv.writer(manifest, delimiter='\t', lineterminator='\n')
        table.writerow(['image', 'case', 'gap', 'nabc_size', 'inverted', 'source'])
        try:
            variants = [(28, 115, False), (36, 135, True)] if holdout else VARIANTS
            pitches = 'gfhgfhge' if holdout else PITCHES
            for case, (gall, laon) in CASES.items():
                heights = ('',) * 8 if case == 'controle' else (
                    ('', 'hg', '', 'hb', '', 'hi', '', 'hd') if holdout else HEIGHTS)
                if holdout:
                    gall, laon = gall[2:] + gall[:2], laon[2:] + laon[:2]
                fields = ' '.join(f'la({p}|{raised(g, h)}|{raised(l, h)})'
                                  for p, g, l, h in zip(pitches, gall, laon, heights))
                source = f'nabc-lines: 2;\n%%\n(c4) {fields}\n'
                for gap, size, inverted in variants:
                    stem = f'{case}-{gap}-{size}-{"inv" if inverted else "normal"}'
                    path = out / (stem + '.gabc')
                    path.write_text(source)
                    svg = subprocess.check_output([
                        'target/release/notker-render', path, '--background',
                        '--set', 'initialLines=0', '--set', 'nabcMode=triplex',
                        '--set', 'wordGap=220', '--set', f'nabcSize={size}',
                        '--set', 'nabcTop=' + ('gregall' if inverted else 'grelaon')])
                    root = ET.fromstring(svg)
                    line, = root.findall('{*}g')
                    y = float(line.get('transform').removeprefix('translate(0 ').removesuffix(')'))
                    x1 = float(line.find('{*}line').get('x1'))
                    x2 = float(line.find('{*}line').get('x2'))
                    width, height = x2 - x1 + 200, 1450
                    w, h = round(width * gap / 100), round(height * gap / 100)
                    root.set('viewBox', f'{x1 - 100} {y - 500} {width} {height}')
                    root.set('width', str(w))
                    root.set('height', str(h))
                    ET.register_namespace('', 'http://www.w3.org/2000/svg')
                    handle = Rsvg.Handle.new_from_data(ET.tostring(root))
                    surface = cairo.ImageSurface(cairo.FORMAT_RGB24, w, h)
                    ctx = cairo.Context(surface)
                    ctx.set_source_rgb(1, 1, 1)
                    ctx.paint()
                    rect = Rsvg.Rectangle()
                    rect.width, rect.height = w, h
                    handle.render_document(ctx, rect)
                    surface.write_to_png(str(out / (stem + '.png')))
                    table.writerow([stem + '.png', case, gap, size, int(inverted), path.name])
        finally:
            if old is None:
                os.environ.pop('FONTCONFIG_FILE', None)
            else:
                os.environ['FONTCONFIG_FILE'] = old


def groups(text):
    return [value.split('|') for value in re.findall(r'\(([^()]*)\)', text.split('%%', 1)[-1])
            if not re.fullmatch('[cf]b?[1-4]', value)]


def noheight(field):
    return re.sub(r'h[a-np]', '', field)


def evaluate(out, binary, label, mode):
    with (out / 'samples.tsv').open() as f:
        samples = list(csv.DictReader(f, delimiter='\t'))
    results = out / f'results-{label}.tsv'
    review = out / label
    review.mkdir(exist_ok=True)
    with results.open('w') as f:
        table = csv.writer(f, delimiter='\t', lineterminator='\n')
        table.writerow(['image', 'case', 'index', 'tradition', 'expected', 'actual',
                        'shape_match', 'literal', 'pitch_sequence_match', 'raw_actual'])
        for sample in samples:
            image = out / sample['image']
            source = out / sample['source']
            target = groups(source.read_text())
            overlay = review / (image.stem + '.svg')
            if overlay.exists():
                overlay.unlink()
            args = [binary, image, '--no-lyrics', '--nabc', '--overlay', overlay]
            if sample['inverted'] == '1':
                args.append('--laon-below')
            if mode:
                args += ['--nabc-heights', mode]
            run = subprocess.run(args, capture_output=True, text=True)
            actual = groups(run.stdout) if run.returncode == 0 else []
            pitch_match = [g[0] for g in target] == [g[0] for g in actual]
            (review / (image.stem + '.gabc')).write_text(run.stdout)
            (review / (image.stem + '.log')).write_text(run.stderr)
            for i, want in enumerate(target):
                raw = actual[i] if i < len(actual) else []
                found = raw if pitch_match else []
                for j, tradition in [(1, 'gall'), (2, 'laon')]:
                    expected = want[j]
                    got = found[j] if len(found) > j else ''
                    table.writerow([image.name, sample['case'], i + 1, tradition, expected, got,
                                    int(noheight(expected) == noheight(got)),
                                    int(expected == got), int(pitch_match), raw[j] if len(raw)>j else ''])
    with results.open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    for t in ('gall', 'laon'):
        subset = [r for r in rows if r['tradition'] == t]
        raised_rows = [r for r in subset if r['expected'] != noheight(r['expected'])]
        controls = [r for r in subset if r['case'] == 'controle']
        print(t, 'literal', sum(int(r['literal']) for r in subset), '/', len(subset),
              'formas', sum(int(r['shape_match']) for r in subset),
              'alturas não padrão literais', sum(int(r['literal']) for r in raised_rows),
              '/', len(raised_rows), 'alturas extras no controle',
              sum(r['raw_actual'] != noheight(r['raw_actual']) for r in controls))
    print(results)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, default=Path('target/omr/nabc-heights'))
    parser.add_argument('--generate', action='store_true')
    parser.add_argument('--holdout', action='store_true', help='novas sequências, alturas e tamanhos de validação')
    parser.add_argument('--recognizer', type=Path, default=Path('target/release/notker-omr'))
    parser.add_argument('--mode', choices=('auto', 'novum', 'off'))
    parser.add_argument('--label', default='auto')
    args = parser.parse_args()
    if args.generate:
        generate(args.out, args.holdout)
    evaluate(args.out, args.recognizer, args.label, args.mode)
