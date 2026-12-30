"""Provas determinísticas de degradação fotográfica sobre exercícios sintéticos.

Primeiro gere o corpus com synthetic.py. A referência não é usada pelo OMR.
Mantém um controle limpo para cada recorte e aplica uma transformação por vez.
"""
import argparse
from collections import defaultdict
import csv
from pathlib import Path
import random
import math

from PIL import Image, ImageFilter

CONDITIONS = ('controle', 'papel-cinza', 'sombra', 'sombra-desfoque',
              'inclinacao', 'inclinacao-sombra', 'curvatura', 'perspectiva')


def transform(im, condition, index):
    w, h = im.size
    if condition in ('inclinacao', 'inclinacao-sombra'):
        slope = (1 if index % 2 else -1) * math.tan(math.radians(4.5))
        im = im.transform(im.size, Image.Transform.AFFINE,
                          (1, 0, 0, -slope, 1, slope * w / 2),
                          Image.Resampling.BICUBIC, fillcolor=255)
    elif condition in ('curvatura', 'perspectiva'):
        # Reamostragem em tiras, com deformação exclusivamente vertical.
        # Não simula todas as componentes ópticas de uma fotografia de livro.
        dst = Image.new('L', im.size, 255)
        for x in range(w):
            t = x / max(1, w - 1)
            if condition == 'curvatura':
                dy = 17 * ((2 * t - 1) ** 2 - 0.35)
                scale = 1
            else:
                dy = 12 * (t - 0.5)
                scale = 1 + 0.22 * (t - 0.5)
            strip = im.transform((1, h), Image.Transform.AFFINE,
                                 (1, 0, x, 0, 1 / scale,
                                  h / 2 * (1 - 1 / scale) - dy / scale),
                                 Image.Resampling.BICUBIC, fillcolor=255)
            dst.paste(strip, (x, 0))
        im = dst
    if condition == 'sombra-desfoque':
        im = im.filter(ImageFilter.GaussianBlur(0.75))
    if condition in ('papel-cinza', 'sombra', 'sombra-desfoque', 'inclinacao-sombra'):
        pixels = im.load()
        for y in range(h):
            for x in range(w):
                if condition == 'papel-cinza':
                    light = 0.70
                else:
                    t = x / max(1, w - 1)
                    if index % 2:
                        t = 1 - t
                    light = 0.91 - 0.48 * math.exp(-((t - 0.1) / 0.36) ** 2)
                    light *= 0.90 + 0.10 * y / h
                # Contraste reduzido e sombra multiplicativa, sem mudar a geometria.
                pixels[x, y] = round(light * (12 + pixels[x, y] * 243 / 255))
    return im


def generate(sources, out, per_family, seed=20261229, exclude=None):
    families = defaultdict(list)
    for source in sources:
        with (source / 'samples.tsv').open() as f:
            for row in csv.DictReader(f, delimiter='\t'):
                if row['gap'] == '24' and row['condition'] == 'clean':
                    families[row['family']].append((source, row))
    excluded = set()
    if exclude is not None:
        with exclude.open() as f:
            excluded = {(r['family'], r['gabc']) for r in csv.DictReader(f, delimiter='\t')}
    out.mkdir(parents=True, exist_ok=True)
    rng = random.Random(seed)
    with (out / 'samples.tsv').open('w') as f:
        writer = csv.DictWriter(f, ('image', 'family', 'gabc', 'font', 'gap', 'condition'),
                                delimiter='\t', lineterminator='\n')
        writer.writeheader()
        index = 0
        for family, rows in sorted(families.items()):
            rng.shuffle(rows)
            seen = set()
            for source, row in rows:
                if row['gabc'] in seen or (family, row['gabc']) in excluded:
                    continue
                seen.add(row['gabc'])
                im = Image.open(source / row['image']).convert('L')
                for condition in CONDITIONS:
                    name = f'{index:04}-{condition}.png'
                    transform(im.copy(), condition, index).save(out / name)
                    writer.writerow(dict(row, image=name, condition=condition))
                index += 1
                if len(seen) >= per_family:
                    break
    print(f'{index} recortes × {len(CONDITIONS)} condições = {index * len(CONDITIONS)} imagens: {out}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, nargs='+',
                        default=[Path('target/omr/synthetic'), Path('target/omr/advanced-square')])
    parser.add_argument('--out', type=Path, default=Path('target/omr/photo-stress'))
    parser.add_argument('--per-family', type=int, default=4)
    parser.add_argument('--seed', type=int, default=20261229)
    parser.add_argument('--exclude', type=Path, help='manifesto com códigos a excluir da nova seleção')
    args = parser.parse_args()
    generate(args.source, args.out, args.per_family, args.seed, args.exclude)
