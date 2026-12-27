"""Mede as fontes de texto para o renderizador, em milésimos de em.

Execute na raiz do projeto: python3 tools/text-metrics.py
Requer Pillow com Raqm, Fontconfig e a fonte Liberation Serif, usada
para os caracteres ausentes nas fontes do projeto.
"""
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import subprocess

from PIL import ImageFont, features

assert features.check('raqm'), 'O kerning das fontes OpenType depende do Raqm.'
FONTS = {
    'Latin Modern Roman': 'lmroman10-regular',
    'Latin Modern Sans': 'lmsans10-regular',
    'Latin Modern Caps': 'lmromancaps10-regular',
    'TeX Gyre Pagella': 'texgyrepagella-regular',
    'TeX Gyre Termes': 'texgyretermes-regular',
    'Crimson Pro': 'CrimsonPro-Regular',
}
CODES = [*range(0x20, 0x7F), *range(0xA0, 0x180), 0x1FC, 0x1FD, *range(0x218, 0x21C), 0x23A,
         *range(0x2010, 0x2027), 0x2030, 0x2039, 0x203A, 0x211F, 0x2123, 0x2217, 0x2720]


def coverage(path):
    text = subprocess.check_output(['fc-query', '--format=%{charset}', str(path)], text=True)
    ranges = [tuple(int(n, 16) for n in part.split('-')) for part in text.split()]
    return {c for r in ranges for c in range(r[0], r[-1] + 1)}


def number(value):
    return f'{value:g}'


def section(name, path, kerning=True, skip=frozenset()):
    font = ImageFont.truetype(str(path), 1000)
    available = coverage(path)
    chars = [chr(c) for c in CODES if c in available - skip and c != 0xAD]
    widths = {c: font.getlength(c) for c in chars}
    yield '@' + name
    groups = defaultdict(list)
    for char, width in widths.items():
        groups[width].append(char)
    for width, group in sorted(groups.items()):
        yield number(width) + '\t' + ''.join(group)
    if not kerning:
        return
    # Reúna as letras que têm exatamente os mesmos ajustes com a seguinte.
    # As ligaduras de duas letras entram como um ajuste do par.
    rows = defaultdict(list)
    for left in chars:
        row = defaultdict(list)
        for right in chars:
            delta = round(font.getlength(left + right) - widths[left] - widths[right], 3)
            if delta:
                row[delta].append(right)
        if row:
            rows[tuple((d, ''.join(r)) for d, r in sorted(row.items()))].append(left)
    for row, left in rows.items():
        for delta, right in row:
            yield ''.join(left) + '\t' + number(delta) + '\t' + right


def measure(job):
    return list(section(*job))


if __name__ == '__main__':
    liberation = subprocess.check_output(
        ['fc-match', '--format=%{file}', 'Liberation Serif:style=Regular'], text=True)
    assert 'LiberationSerif-Regular' in liberation, 'Instale a fonte Liberation Serif.'
    jobs = [(name, next(Path('ui/fonts').glob(file + '.[ot]tf'))) for name, file in FONTS.items()]
    with ProcessPoolExecutor(len(jobs)) as pool:
        lines = [line for part in pool.map(measure, jobs) for line in part]
    lines += section('*', liberation, kerning=False)
    # A Junicode cobre os sinais litúrgicos que faltam até na Liberation.
    lines += section('Junicode', Path('ui/fonts/Junicode-Regular.otf'), kerning=False,
                     skip=coverage(liberation))
    Path('render/data/text-metrics.txt').write_text('\n'.join(lines) + '\n', encoding='utf-8')
