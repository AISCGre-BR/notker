"""Grava as imagens do formulário de testes no fim de formulario-testes.gs, que assim se cola inteiro."""
import base64
from pathlib import Path
import textwrap

here = Path(__file__).parent
script = here / 'formulario-testes.gs'
mark = 'const IMAGENS = {'
entries = []
for name in ('logo', 'tela', 'kyrie'):
    data = base64.b64encode((here / 'formulario' / f'{name}.png').read_bytes()).decode()
    lines = ''.join(f"    '{line}',\n" for line in textwrap.wrap(data, 1000))
    entries.append(f'  {name}: [\n{lines}  ],\n')
source = script.read_text().split(mark)[0]
script.write_text(source + mark + '\n' + ''.join(entries) + '};\n')
