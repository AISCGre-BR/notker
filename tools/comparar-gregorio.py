"""Compare os glifos escolhidos pelo Notker e pelo Gregorio, grupo a grupo.

Os grupos musicais vêm dos cantos do GregoBase (tools/gregobase.py --download).
O .gtex do Gregorio traz o nome de cada glifo; o SVG do Notker, o caractere.
Só a escolha dos glifos é comparada: posições, pontos, episemas, claves, barras,
alterações e NABC ficam de fora. Requer gregorio e texlua.
"""
import argparse
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from difflib import SequenceMatcher
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from gregobase import CACHE, records

ROOT = Path(__file__).resolve().parent.parent
RENDER = ROOT / 'target/release/notker-render'
BATCH = 300
STEPS = '(?:One|Two|Three|Four|Five)+'


def body(chant):
    gabc = chant.get('gabc')
    if isinstance(gabc, dict):
        return '\n'.join(
            e.get('content') or '' for e in gabc['elements'] if e.get('type') == 'gabc'
        )
    return gabc or ''


def groups(chants):
    """Conta os usos de cada grupo e guarda os cantos em que ele aparece."""
    uses, where = Counter(), defaultdict(set)
    for chant in chants:
        for music in re.findall(r'\(([^()]*)\)', body(chant)):
            music = music.split('|')[0].strip()
            plain = re.fullmatch(r"[a-npA-NPvVoOwWqs~<>'_.0-9!/@ ]+", music)
            if plain and re.search('[a-npA-NP]', music) and not re.search(r'[cf]b?[1-5]', music):
                uses[music] += 1
                where[music].add(chant['id'])
    return uses, where


def gregorio_glyphs(tex):
    parts = re.split(r'\\Gre(?:Bar)?Syllable\{\\GreSetThisSyllable\{\}\{([^}]*)\}', tex)
    glyph = re.compile(r'\\GreGlyph\{(.*?)\}\{-?\d+\}\{\\GreNextCustos')
    # Um glifo composto por GreFuseTwo aparece como "Início+Fim".
    return {
        label: ['+'.join(re.findall(r'\\GreCP([A-Za-z]+)', g)) for g in glyph.findall(text)]
        for label, text in zip(parts[1::2], parts[2::2])
    }


def notker_glyphs(svg, names):
    found = {}
    for part in svg.split('<g data-group="')[1:]:
        signs = found.setdefault(int(part[: part.index('"')]), [])
        for note in part.split('<g data-note="')[1:]:
            drawn = re.match(r'\d+"><title>[^<]*</title>((?:<[^/g][^>]*>(?:[^<]*</text>)?)*)', note)
            for text in re.findall(r'<text font-family="greciliae"[^>]*>([^<]*)<', drawn[1]):
                signs.append('+'.join(names.get(ord(c), hex(ord(c))) for c in text))
    return found


def compare(batch, names):
    """Devolve (grupo, Gregorio, Notker, erro). Um grupo inválido é isolado por bisseção."""
    source = 'name: t;\n%%\n(c4) x(g) '
    source += ' '.join(f's{i}({music})' for i, music in enumerate(batch)) + ' (::)\n'
    with tempfile.TemporaryDirectory() as folder:
        Path(folder, 't.gabc').write_text(source)

        def run(*command):
            return subprocess.run(command, cwd=folder, capture_output=True, text=True)

        tex = run('gregorio', '-o', 't.gtex', 't.gabc')
        svg = run(str(RENDER), 't.gabc')
        output = Path(folder, 't.gtex')
        error = (
            'Notker: ' + svg.stderr if svg.returncode
            else 'Gregorio: ' + tex.stderr if tex.returncode or not output.exists()
            else ''
        )
        if error and len(batch) == 1:
            return [(batch[0], None, None, ' '.join(error.split())[:160])]
        if error:
            half = len(batch) // 2
            return compare(batch[:half], names) + compare(batch[half:], names)
        expected = gregorio_glyphs(output.read_text())
    actual = notker_glyphs(svg.stdout, names)
    return [(m, expected.get(f's{i}', []), actual.get(i + 2, []), '') for i, m in enumerate(batch)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    parser.add_argument('--file', type=Path, default=ROOT / CACHE)
    parser.add_argument('--limite', type=int, default=40, help='tipos de divergência a mostrar')
    parser.add_argument('--minimo', type=float, default=100, help='%% de usos iguais exigida')
    args = parser.parse_args()
    if not args.file.exists():
        sys.exit(f'{args.file} não existe. Execute python3 tools/gregobase.py --download.')
    subprocess.run(
        ['cargo', 'build', '-q', '--release', '-p', 'notker-render'], cwd=ROOT, check=True
    )
    listing = subprocess.run(
        ['texlua', ROOT / 'tools/font-names.lua', ROOT / 'ui/fonts/greciliae.ttf'],
        capture_output=True, text=True, check=True,
    ).stdout
    names = {int(code): name for code, name in map(str.split, listing.splitlines())}
    uses, where = groups(records(args.file))
    music = list(uses)
    batches = [music[i : i + BATCH] for i in range(0, len(music), BATCH)]
    with ThreadPoolExecutor(max(1, (os.cpu_count() or 2) - 2)) as pool:
        results = [r for part in pool.map(lambda b: compare(b, names), batches) for r in part]

    kinds = defaultdict(lambda: [0, set(), []])
    errors = [r for r in results if r[3]]
    wrong = [r for r in results if not r[3] and r[1] != r[2]]
    for group, expected, actual, _ in wrong:
        for op, a, b, x, y in SequenceMatcher(None, expected, actual, False).get_opcodes():
            if op == 'equal':
                continue
            # Junte as variantes que só mudam os intervalos.
            key = tuple(re.sub(STEPS, '*', ' '.join(s)) or '—' for s in (expected[a:b], actual[x:y]))
            kind = kinds[key]
            kind[0] += uses[group]
            kind[1] |= where[group]
            kind[2].append(group)
    order = sorted(kinds.items(), key=lambda item: -item[1][0])
    for (expected, actual), (count, chants, examples) in order[: args.limite]:
        best = sorted(set(examples), key=lambda g: (-uses[g], len(g)))[:3]
        print(f'{count:6} usos, {len(chants):5} cantos  {"  ".join(best)}')
        print(f'       Gregorio: {expected}\n       Notker:   {actual}')
    same = sum(uses.values()) - sum(uses[r[0]] for r in wrong + errors)
    affected = set().union(*(where[r[0]] for r in wrong))
    print(f'\n{len(kinds)} tipos de divergência em {len(affected)} cantos.')
    print(f'{len(results)} grupos distintos, {len(wrong)} divergentes, {len(errors)} recusados.')
    share = 100 * same / sum(uses.values())
    print(f'{same} de {sum(uses.values())} usos iguais ({share:.3f}%).')
    print('Recusados:', Counter(re.split('[:]', r[3])[0] for r in errors).most_common())
    report = ROOT / 'target/comparar-gregorio.json'
    report.write_text(json.dumps([[*r, uses[r[0]]] for r in wrong + errors], ensure_ascii=False))
    print('Lista completa em', report.relative_to(ROOT))
    return share < args.minimo


if __name__ == '__main__':
    sys.exit(main())
