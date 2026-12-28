"""Extrai da fonte Bravura os contornos usados na partitura moderna.

Execute na raiz do projeto: python3 tools/modern-glyphs.py Bravura.otf
Requer fontTools. A fonte está em https://github.com/steinbergmedia/bravura
"""
from pathlib import Path
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

# Nomes e códigos do padrão SMuFL.
GLYPHS = {
    'G_CLEF': 0xE050,
    'G_CLEF_8VB': 0xE052,
    'F_CLEF': 0xE062,
    'NOTE_BLACK': 0xE0A4,
    'NOTE_HALF': 0xE0A3,
    'RECITATION': 0xE0A0,
    'FLAT': 0xE260,
    'NATURAL': 0xE261,
    'SHARP': 0xE262,
    'QUILISMA': 0xE56C,
    'BREATH': 0xE4CE,
}
HEAD = '''//! Contornos da fonte Bravura, da Steinberg, sob a licença SIL OFL 1.1
//! (public/fonts/Bravura-OFL.txt). Gerado por `tools/modern-glyphs.py`.

/// Desenho com o y para baixo. Um espaço da pauta mede [`SPACE`] unidades.
pub struct Outline {
    pub path: &'static str,
    /// Limites do desenho: esquerda, topo, direita e base.
    pub bounds: [f64; 4],
}

pub const SPACE: f64 = 250.0;
'''


class Pen(SVGPathPen):
    """Só M, L, C e Z absolutos, com espaço entre os números, como o PDF espera."""

    def _moveTo(self, pt):
        self._commands.append('M%s %s' % tuple(map(self._ntos, pt)))

    def _lineTo(self, pt):
        self._commands.append('L%s %s' % tuple(map(self._ntos, pt)))

    def _curveToOne(self, a, b, c):
        self._commands.append('C' + ' '.join(self._ntos(n) for p in (a, b, c) for n in p))


font = TTFont(sys.argv[1])
glyphs, names = font.getGlyphSet(), font.getBestCmap()
assert font['head'].unitsPerEm == 1000
out = [HEAD]
for name, code in GLYPHS.items():
    glyph = glyphs[names[code]]
    pen, bounds = Pen(glyphs, ntos=lambda n: f'{n:g}'), BoundsPen(glyphs)
    glyph.draw(TransformPen(pen, (1, 0, 0, -1, 0, 0)))
    glyph.draw(bounds)
    left, bottom, right, top = bounds.bounds
    box = ', '.join(f'{float(n):.1f}' for n in (left, -top, right, -bottom))
    out.append(
        f'pub const {name}: Outline = Outline {{\n'
        f'    path: "{pen.getCommands()}",\n    bounds: [{box}],\n}};\n'
    )
Path('render/src/smufl.rs').write_text('\n'.join(out))
