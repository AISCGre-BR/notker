# grelaon: connected quilisma variants (`ql1`, `ql1!po`)

Hi! First of all, thank you for grelaon.

In most quilisma glyphs of the font, the initial hook is separated from the rest of
the neume by a small gap. This follows the manuscript images stored in the background
layer: the gap is visible in the sources of `qllsst2` (L53C, from which `ql` is
derived), `ql!po` (L82O) and `un1ppn1ppq1sun2` (L112O, *Omnes qui in Christo*).

Laon 239 also has the hook drawn in one continuous stroke, and the font already
reproduces it in some compound glyphs, e.g. `qlsu1sun1` (L43L) and `qlppz1su2` (L40Q).
Graduale Novum prints the connected form in *Omnes qui in Christo*, including at
*estis* and *Christum*. There is currently no way to ask for that form in a plain
`ql` or in `ql!po`.

I would like to propose it as a numbered variant, like `un1` or `clG1`, leaving the
existing glyphs untouched:

| Code | Glyph name | Code point | Width |
| --- | --- | --- | --- |
| `ql1` | `ql1` | U+E63C | 1104, same as `ql` |
| `ql1!po` | `ql1Epo` | U+E63D | 1714, same as `ql!po` |

![Current and proposed glyphs](preview.png)

The outlines are those of `ql` and `ql!po`. Only the gap was replaced, by one outer
and one inner curve modelled on `qlsu1sun1` and `qlppz1su2`. They are not traced from
a specific manuscript image. `grelaon-ql1.patch` adds both glyphs to
`fonts/grelaon.sfd` from Gregorio 6.2.0. I have not opened or built it with FontForge
yet, and `GregorioNabcRef.tex` is not updated.

Questions:

1. Is a separate variant welcome, or do you consider the gap a detail of the ink that
   should not be distinguished in nabc?
2. Is there an occurrence of a plain connected quilisma, or of one with porrectus, in
   the manuscript that you would rather trace?
3. How should the variant be written when the quilisma is a prepunctis (`ppq1`)? The
   digit there is the number of repetitions, so `un1ppn1ppq1sun2` cannot take a `1`.

The drawings were prepared with the help of an AI assistant (Claude) and are offered
under the same license as the font (SIL OFL 1.1).
