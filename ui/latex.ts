import { alignment, tradition, otherTradition, type NabcPlacement, type Tradition } from './nabc'
import type { Engraving } from './engraving'
import { layout, lineGap, paperWidth, pixelBases } from './layout'
import { hasChords, type Score } from './model'

const tex = String.raw
const a4WidthPt = (210 * 72.27) / 25.4

// Cabeçalhos GABC são dados, mesmo quando contêm caracteres especiais do TeX.
function escapeTitle(value: string) {
  const symbols: Record<string, string> = {
    '\\': tex`\textbackslash{}`,
    '^': tex`\textasciicircum{}`,
    '~': tex`\textasciitilde{}`,
  }
  return value.replace(/\s+/g, ' ').replace(/[\\{}%$&#_^~]/g, (c) => symbols[c] ?? '\\' + c)
}

const number = (value: number) => Number(value.toFixed(4))
const visible = (on: boolean) => (on ? 'visible' : 'invisible')

// A distância entre pautas no Notker é medida depois da letra. No GregorioTeX,
// baselineskip vai de uma linha de base à seguinte e inclui a própria pauta.
function spacing(score: Score, style: Engraving) {
  const base = pixelBases(style, score.lines)
  const pt = a4WidthPt / paperWidth
  const gap = (base.scale * style.scale) / 100
  const textGap = (base.textGap * style.textGap) / 100
  const systems =
    gap * (score.lines - 1 + 7 / 8) + textGap + (base.systemGap * style.systemGap) / 100
  const dash = (base.hyphenThreshold * style.hyphenThreshold) / 100
  const dimensions = [
    tex`\grechangedim{spacelinestext}{${number(textGap * pt)}pt}{fixed}`,
    tex`\grechangedim{baselineskip}{${number(systems * pt)}pt plus ${number(gap * pt * 0.6)}pt minus ${number(gap * pt * 0.6)}pt}{fixed}`,
    tex`\grechangedim{maximumspacewithoutdash}{${number(dash * pt)}pt}{fixed}`,
  ]

  // Conservar a elasticidade de cada espaço do Gregorio, inclusive nas barras
  // que têm medidas distintas conforme a posição e a presença de texto.
  const relative: string[] = []
  function scale(percent: number, names: string[]) {
    if (percent === 100) return
    for (const name of names) {
      relative.push(tex`  \gre@changeonedimenfactor{${name}}{10000}{${Math.round(percent * 100)}}`)
    }
  }
  scale(style.syllableGap, ['intersyllablespacenotes', 'intersyllablespacenotes@alteration'])
  scale(style.wordGap, [
    'interwordspacenotes',
    'interwordspacetext',
    'interwordspacenotes@alteration',
    'interwordspacenotes@euouae',
    'interwordspacetext@euouae',
  ])
  scale(style.neumeGap, ['interelementspace', 'interglyphspace'])
  scale(style.barGap, [
    'notebarspace',
    'textbartextspace',
    'interwordspacetext@bars',
    'interwordspacetext@bars@notext',
    'bar@rubber',
  ])
  for (const kind of [
    'virgula',
    'minimis',
    'minima',
    'minor',
    'dominican',
    'maior',
    'finalis',
    'finalfinalis',
  ]) {
    const names = ['', '@standalone@text', '@standalone@notext'].map((s) => 'bar@' + kind + s)
    if (['virgula', 'minimis', 'minima'].includes(kind))
      names.push(...names.map((s) => s + '@short'))
    scale(style.barGap, names)
  }
  if (relative.length)
    dimensions.push(
      tex`\ifdefined\gre@changeonedimenfactor`,
      ...relative,
      tex`\else
  \PackageWarning{Notker}{Espacamento relativo indisponivel nesta versao do GregorioTeX}
\fi`,
    )
  return dimensions.join('\n')
}

// GregorioTeX 6.2 coloca a voz 1 acima e a voz 2 abaixo. Só remapeie
// a chamada de desenho, mantendo a ordem dos campos no GABC exportado.
function nabcCommands(
  score: Score,
  style: Engraving,
  points: number,
  { above, below }: NabcPlacement,
) {
  const coral = score.groups.some(g => g.symbols.some(s => s.kind === 'note' && s.extras?.some(t => t.startsWith('[cn:'))))
  const coralFont = coral ? tex`\gresetnabcfont{gregall}{${points}}` : ''
  if (!score.nabc) return coralFont
  const first = tradition(score, style, 0)
  if (!above && !below) return tex`${coralFont}
\renewcommand{\GreNABCNeumes}[4]{}`
  const top = above ?? otherTradition(below!)
  const bottom = otherTradition(top)
  const one = first === top ? 1 : 2
  const two = first === top ? 2 : 1
  const color = (font: Tradition) => (font === 'gregall' ? 'nkGall' : 'nkLaon')
  const single = above ?? below!
  return tex`\definecolor{nkGall}{HTML}{${style.gallColor.slice(1)}}
\definecolor{nkLaon}{HTML}{${style.laonColor.slice(1)}}
\let\NotkerNeumes\GreNABCNeumes
\ifdefined\gre@setnabcvoicefont
  \gresetnabcfont[1]{${top}}{${points}}
  \gresetnabcfont[2]{${bottom}}{${points}}
  \gresetnabcalignment[1]{${alignment(style, top)}}
  \gresetnabcalignment[2]{${alignment(style, bottom)}}
  \gresetnabc{1}{${visible(!!above)}}
  \gresetnabc{2}{${visible(!!below)}}
  \grechangestyle{abovelinesnabc}{\color{${color(top)}}}
  \grechangestyle{belowlinesnabc}{\color{${color(bottom)}}}
  ${coral ? tex`\let\NotkerNabcChar\GreNABCChar
  \renewcommand{\GreNABCChar}{\@ifnextchar[{\NotkerNabcChar}{\NotkerNabcChar[${top === 'gregall' ? 1 : 2}]}}` : ''}
  \renewcommand{\GreNABCNeumes}[4]{%
    \ifcase#1\relax\or\NotkerNeumes{${one}}{#2}{#3}{#4}\or\NotkerNeumes{${two}}{#2}{#3}{#4}\fi}
\else
  % GregorioTeX 6.1 aceita somente uma voz, acima da pauta.
  \gresetnabcfont{${single}}{${points}}
  \gresetnabc{1}{visible}
  \grechangestyle{nabc}{\color{${color(single)}}}
  \renewcommand{\GreNABCNeumes}[4]{\ifnum#1=${first === single ? 1 : 2}\relax\NotkerNeumes{1}{#2}{#3}{#4}\fi}
\fi`
}

export function latexSource(score: Score, style: Engraving) {
  const sheet = layout(score, style)
  const pt = (value: number) => number((value * a4WidthPt) / sheet.width)
  // O fontspec encontra também os pesos e itálicos pelo nome da família.
  const font = (name: string) => (name === 'Latin Modern Caps' ? 'Latin Modern Roman Caps' : name)
  const size = (value: number) => tex`\fontsize{${pt(value)}}{${pt(value * 1.2)}}\selectfont`
  const staff = Math.round((17 * style.scale) / 100)
  const op = style.musicFont.endsWith('-op')
  const last =
    style.lastLine === 'short'
      ? tex`\ifdefined\gre@count@lastline
  \gresetlastline{trimmed}
\else
  \gresetlastline{ragged}% GregorioTeX 6.1
\fi`
      : tex`\gresetlastline{${style.lastLine === 'justify' ? 'justified' : 'ragged'}}`
  const mode =
    style.mode === 'hidden'
      ? tex`\renewcommand{\GreMode}[3]{}`
      : tex`\gresetmodenumbersystem{roman-${style.mode === 'upper' ? 'majuscule' : 'minuscule'}}`
  const align = { title: tex`\centering`, subtitle: tex`\centering`, commentary: tex`\raggedleft\itshape` }
  const faces = { title: 'Title', subtitle: 'Subtitle', commentary: 'Reference' }
  const title = sheet.headings.length
    ? sheet.headings
        .map(
          (line) => tex`{${align[line.role]}\Notker${faces[line.role]}${size(line.size)}\color{nk${faces[line.role]}}
${escapeTitle(line.text)}\par}
`,
        )
        .join('') + tex`\vspace{${pt(lineGap / 2)}pt}
`
    : ''
  return tex`% Na pasta exportada, execute após cada edição de partitura.gabc:
% gregorio -o partitura.gtex partitura.gabc
% lualatex main.tex
% lualatex main.tex
\documentclass{article}
\usepackage[a4paper,margin=${number((20 * style.margin) / 100)}mm]{geometry}
\usepackage{fontspec}
\usepackage{gregoriotex}
${hasChords(score) ? tex`\usepackage{notker}` : tex`\IfFileExists{notker.sty}{\usepackage{notker}}{}`}
\pagestyle{empty}

\setmainfont{${font(style.textFont)}}${style.textFont === 'Latin Modern Roman' ? '[SmallCapsFont=Latin Modern Roman Caps]' : ''}
\newfontfamily\NotkerInitial{${font(style.initialFont)}}
\newfontfamily\NotkerTitle{${font(style.titleFont)}}
\newfontfamily\NotkerSubtitle{${font(style.subtitleFont)}}
\newfontfamily\NotkerReference{${font(style.commentaryFont)}}
\newfontfamily\NotkerAbove{${font(style.aboveFont)}}
\newfontfamily\NotkerMode{${font(style.modeFont)}}
\definecolor{nkStaff}{HTML}{${style.staffColor.slice(1)}}
\definecolor{nkMusic}{HTML}{${style.musicColor.slice(1)}}
\definecolor{nkText}{HTML}{${style.textColor.slice(1)}}
\definecolor{nkTitle}{HTML}{${style.titleColor.slice(1)}}
\definecolor{nkSubtitle}{HTML}{${style.subtitleColor.slice(1)}}
\definecolor{nkReference}{HTML}{${style.commentaryColor.slice(1)}}
\definecolor{nkAbove}{HTML}{${style.aboveColor.slice(1)}}
\definecolor{nkChord}{HTML}{${style.chordColor.slice(1)}}
\ifdefined\NotkerCifraEstilo
  \renewcommand{\NotkerCifraEstilo}{\NotkerCifraFont\upshape\mdseries${size((sheet.textSize * 0.85 * style.chordSize) / 100)}\color{nkChord}}
  ${style.chords ? tex`\NotkerMostrarCifras` : tex`\NotkerOcultarCifras`}
\fi
\definecolor{nkMode}{HTML}{${style.modeColor.slice(1)}}
\definecolor{nkSymbol}{HTML}{${style.symbolColor.slice(1)}}
\definecolor{nkInitial}{HTML}{${style.initialColor.slice(1)}}
\definecolor{gregoriocolor}{HTML}{${style.rubricColor.slice(1)}}

\begin{document}
${size(sheet.textSize)}
\gresetgregoriofont${op ? '[op]' : ''}{${style.musicFont.replace(/-op$/, '')}}
\grechangestaffsize{${staff}}
\grechangestafflinethickness{${Math.round((staff * style.staffWeight) / 100)}}
\gresetlinecolor{nkStaff}
\gresetlines{${visible(style.staff)}}
\gresetclef{${visible(style.clef)}}
\greseteolcustos{${style.custos && style.notes ? 'auto' : 'manual'}}
\gresetinitiallines{${style.initialLines}}
\gresetlyriccentering{${style.centering}}
\ifdefined\gresetlyrictie\gresetlyrictie{${style.lyricTie}}\fi
\grechangestyle{initial}{\NotkerInitial${size(sheet.initialSize)}\color{nkInitial}}
\grechangestyle{annotation}{\NotkerMode${size(sheet.modeSize)}\color{nkMode}}
\grechangestyle{modeline}{\NotkerMode${size(sheet.modeSize)}\color{nkMode}}
\grechangestyle{abovelinestext}{\NotkerAbove\itshape${size((sheet.textSize * 0.85 * style.aboveSize) / 100)}\color{nkAbove}}
\renewcommand{\GreStar}{\GreColored{\gresixstar}}
% ℣, ℟ e Ⱥ levam o ponto seguinte na mesma cor. O Gregorio o envolve em
% \GreProtrusion, e \futurelet conserva o espaço que \@ifnextchar perderia.
\makeatletter
\def\NotkerPeriod{.}
\newcommand{\NotkerSymbol}[1]{\def\NotkerSign{#1}\futurelet\NotkerNext\NotkerCheck}
\newcommand{\NotkerCheck}{%
  \ifx\NotkerNext\relax \expandafter\NotkerSkip
  \else\ifx\NotkerNext\GreProtrusion \expandafter\expandafter\expandafter\NotkerStop
  \else\ifx\NotkerNext.\expandafter\expandafter\expandafter\expandafter
      \expandafter\expandafter\expandafter\NotkerDot
  \else \textcolor{nkSymbol}{\NotkerSign}%
  \fi\fi\fi}
% O próprio \GreSpecial termina em \relax.
\newcommand{\NotkerSkip}[1]{\futurelet\NotkerNext\NotkerCheck}
\newcommand{\NotkerDot}[1]{\textcolor{nkSymbol}{\NotkerSign.}}
\newcommand{\NotkerStop}[3]{\def\NotkerText{#3}%
  \ifx\NotkerText\NotkerPeriod
    \textcolor{nkSymbol}{\NotkerSign#1{#2}{#3}}%
  \else
    \textcolor{nkSymbol}{\NotkerSign}#1{#2}{#3}%
  \fi}
\makeatother
\gresetspecial{V/}{\NotkerSymbol{\Vbar{}}}
\gresetspecial{R/}{\NotkerSymbol{\Rbar{}}}
\gresetspecial{A/}{\NotkerSymbol{\Abar{}}}
${mode}

\makeatletter
${nabcCommands(score, style, pt((lineGap * style.nabcSize) / 100), sheet.placement)}
${last}
${
  style.notes
    ? tex`\gresetnotes{visible}`
    : tex`\ifdefined\gre@notes@phantomwrapper
  \gresetnotes{phantom}
\else
  \gresetnotes{invisible}
\fi`
}
${spacing(score, style)}
% O GregorioTeX não oferece um estilo separado para a cor de toda a letra.
\ifdefined\gre@emit@syllabletext
  \let\NotkerSyllable\gre@emit@syllabletext
  \renewcommand{\gre@emit@syllabletext}[1]{{\color{nkText}\NotkerSyllable{#1}}}
\fi
\makeatother

${title}\color{nkMusic}
\IfFileExists{partitura.gtex}{\input{partitura.gtex}}{\gregorioscore{partitura}}
\end{document}
`
}
