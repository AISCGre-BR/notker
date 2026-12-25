"""Busque no JSON local do GregoBase. Baixe a base apenas com --download."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import unicodedata
from urllib.request import urlopen

URL = 'https://gregobase.net/downloads/'
CACHE = Path('target/gregobase.json.gz')


def download():
    with urlopen(URL + 'index.json', timeout=30) as index:
        manifest = json.load(index)
    entry = next(f for f in manifest['files'] if f['path'] == CACHE.name)
    with urlopen(URL + CACHE.name, timeout=60) as response:
        data = response.read()
    if hashlib.sha256(data).hexdigest() != entry['sha256']:
        raise ValueError('O arquivo diverge do índice do GregoBase. Tente baixar novamente.')
    CACHE.parent.mkdir(exist_ok=True)
    CACHE.write_bytes(data)


def records(path):
    with (gzip.open if path.suffix == '.gz' else open)(path, 'rt', encoding='utf-8-sig') as file:
        data = json.load(file)
    # A cópia antiga do Scribio foi exportada pelo phpMyAdmin.
    if isinstance(data, list):
        for table in data:
            if table.get('name') == 'gregobase_chants' and table.get('type') == 'table':
                return table['data']
        return data
    chants = data.get('chants', data.get('gregobase_chants', data.get('data')))
    if isinstance(chants, dict):
        chants = chants.get('chants', chants.get('data', list(chants.values())))
    if not isinstance(chants, list) or not chants:
        raise ValueError('Tabela de cantos não encontrada no JSON')
    return chants


def music(record):
    value = record.get('gabc') or ''
    if isinstance(value, str) and value.lstrip().startswith(('"', '[[')):
        try:
            value = json.loads(value)
        except ValueError:
            pass
    if isinstance(value, list):
        value = '\n'.join(v[1] for v in value if v and v[0] == 'gabc')
    if not isinstance(value, str):
        raise ValueError(f"Formato GABC desconhecido no registro {record['id']}")
    return value.partition('%%')[-1] if '%%' in value else value


def normalize(text):
    return ''.join(c for c in unicodedata.normalize('NFD', text.casefold())
                   if not unicodedata.combining(c))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('query', nargs='?', default='Dominus dixit')
    source = parser.add_mutually_exclusive_group()
    source.add_argument('--download', action='store_true')
    source.add_argument('--file', type=Path, default=CACHE)
    parser.add_argument('--nabc', action='store_true', help='exigir segmentos com | na música')
    parser.add_argument('--check', action='store_true', help='conferir as duas peças de teste')
    args = parser.parse_args()
    if args.download:
        download()
    chants = records(args.file)
    if args.check:
        for key, name in [('16312', 'aleluia'), ('1175', 'introito')]:
            record = next(c for c in chants if str(c['id']) == key)
            test = Path('tests/dominus-dixit', name + '.gabc').read_text()
            if music(record).split() != test.split('%%', 1)[1].split():
                raise ValueError(f'A música de {key} diverge do teste {name}')
    results = []
    query = normalize(args.query)
    for c in chants:
        title = c.get('incipit') or c.get('name') or ''
        if query not in normalize(title):
            continue
        nabc = '|' in music(c)
        if not args.nabc or nabc:
            results.append(dict(id=c['id'], incipit=title, version=c.get('version'),
                                usage=c.get('usage') or c.get('office-part') or c.get('office_part'),
                                mode=c.get('mode'), nabc=nabc))
    print(json.dumps(dict(source=str(args.file), total=len(chants), matches=results),
                     ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
