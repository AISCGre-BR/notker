// Presentation only. The commands themselves live in the reactive menu registry.
import type { Component } from 'vue'
import {
  ArrowDown, ArrowUp, BrushCleaning, Keyboard, Plus, Redo2, Settings, SquareDashed,
  FileCode, FileImage, FolderOpen, Image, TextInitial, Trash2, Undo2, WrapText,
  BookOpenCheck, BookOpen, BookImage, ClipboardPaste, Copy, Scissors, CopyPlus, FilePlus, FolderPlus, FolderInput,
  Save, Search, Printer, Download, Maximize2, MousePointer2, Pencil, Settings2,
  MessageSquareText, Languages, Split, Merge, Type, Heading, Eraser, LayoutTemplate,
  AlignLeft, GitBranch, Ruler, Palette, Layers, ScanSearch, Music, AudioLines, SkipBack, RotateCcw, SwatchBook, TextCursorInput, PenLine, Music2, Piano,
} from '@lucide/vue'
import { AboveIcon, ScoreIcon, ModernIcon, PorrectusIcon, LyricIcon, InsertIcon } from './scoreIcons'
import { sectionIcons } from './paletteSections'
import type { MenuAction } from './actions'
import { enhancedPlaybackReady, rhythmicInterpretationReady } from './preferences'

export type ToolbarTabId = 'home' | 'edit' | 'notation' | 'lyrics' | 'nabc' | 'appearance' | 'study' | 'project'
export type ToolbarGroup = { label: string; actions: readonly string[] }
export type ToolbarTab = { id: ToolbarTabId; label: string; groups: readonly ToolbarGroup[] }
const group = (label: string, ...actions: string[]): ToolbarGroup => ({ label, actions })
export const toolbarTabs: readonly ToolbarTab[] = [
  { id: 'home', label: 'Início', groups: [
    group('Começar', 'file.new', 'file.open', 'file.gregobase', 'file.metadata'),
    group('Escrita', 'lyrics.edit', 'notation.insert', 'notation.shape', 'syllable.open', 'lyrics.chord'),
    group('Conteúdo entre pautas', 'booklet.text', 'booklet.image'),
    group('Saída', 'file.save', 'file.print'),
    group('Ensaio', 'maestro.panel'),
    group('Trecho', 'edit.cut', 'edit.copy', 'edit.paste', 'edit.duplicate'),
    group('Seleção', 'select.neume', 'select.syllable'),
  ] },
  { id: 'edit', label: 'Editar', groups: [
    group('Peça', 'edit.clean'),
    group('Histórico', 'edit.undo', 'edit.redo'),
    group('Trecho', 'edit.cut', 'edit.copy', 'edit.paste', 'edit.duplicate', 'edit.delete', 'edit.eraser'),
    group('Seleção', 'select.all', 'select.neume', 'select.syllable'),
    group('Nota', 'note.up', 'note.down', 'note.advanced'),
    group('Sílaba', 'lyrics.edit', 'syllable.annotations', 'syllable.open', 'syllable.split', 'syllable.join'),
    group('Geral', 'settings.general'),
  ] },
  { id: 'notation', label: 'Notação', groups: [
    group('Escrita', 'notation.insert', 'notation.shape', 'notation.figures'),
    group('Entrada', 'note.insertAfter', 'notation.keyboard', 'notation.break'),
    group('Sinais', 'palette.rhythm', 'palette.liquescence', 'palette.marks'),
    group('Pauta', 'palette.bars', 'palette.extraBars', 'palette.accidentals', 'palette.clefs'),
    group('Ajustes', 'note.advanced', 'edit.clean'),
  ] },
  { id: 'lyrics', label: 'Texto', groups: [
    group('Escrita', 'lyrics.edit', 'lyrics.translate', 'lyrics.above', 'lyrics.aboveMode', 'lyrics.chord', 'lyrics.comment'),
    group('Sílaba', 'syllable.open', 'syllable.split', 'syllable.join', 'syllable.annotations'),
    group('Conteúdo entre pautas', 'booklet.text', 'booklet.image'),
    group('Peça', 'file.metadata'),
  ] },
  { id: 'nabc', label: 'NABC', groups: [
    group('Notação antiga', 'nabc.insert', 'nabc.edit', 'nabc.catalog'),
    group('Disposição', 'appearance.nabc', 'nabc.review'),
  ] },
  { id: 'appearance', label: 'Aparência', groups: [
    group('Estilos', 'view.appearance', 'settings.styles'),
    group('Seções', 'appearance.heading', 'appearance.text', 'appearance.music',
      'appearance.layout', 'appearance.spacing', 'appearance.nabc'),
  ] },
  { id: 'study', label: 'Estudo', groups: [
    group('Leitura', 'view.modern', 'view.score', 'view.staffLetters', 'view.reference'),
    group('Som', ...(enhancedPlaybackReady ? ['play.chords'] : []), ...(rhythmicInterpretationReady ? ['play.rhythm'] : []), 'play.resetPitch', 'play.start'),
    group('Ensaio', 'maestro.panel'),
  ] },
  { id: 'project', label: 'Projeto', groups: [
    group('Organizar', 'project.new', 'project.convert', 'file.saveAs'),
    group('Saída', 'project.printAll', 'file.saveAsGabc'),
    group('Histórico', 'file.git'),
    group('Exportar', 'file.svg', 'file.print', 'file.png', 'file.latex'),
  ] },
]

export const paletteCommands = [
  ['palette.rhythm', 'Sinais rítmicos'],
  ['palette.liquescence', 'Liquescência'],
  ['palette.marks', 'Marcas da nota'],
  ['palette.bars', 'Divisões'],
  ['palette.extraBars', 'Divisões complementares'],
  ['palette.accidentals', 'Acidentes e custos'],
  ['palette.clefs', 'Claves e quebras'],
] as const

export const appearanceCommands = [
  ['appearance.heading', 'Título e subtítulo'],
  ['appearance.text', 'Textos'],
  ['appearance.music', 'Pauta e notas'],
  ['appearance.layout', 'Composição'],
  ['appearance.spacing', 'Dimensões e espaços'],
  ['appearance.nabc', 'Notações antigas'],
] as const

const presentation: Record<string, [Component, string?]> = {
  'file.open': [FolderOpen, 'Abrir'],
  'file.save': [Save],
  'file.print': [Printer, 'Exportar PDF'],
  'file.new': [FilePlus, 'Nova partitura'],
  'file.gregobase': [Search, 'GregoBase'],
  'file.metadata': [Heading, 'Título e dados'],
  'edit.undo': [Undo2],
  'edit.redo': [Redo2],
  'edit.cut': [Scissors],
  'edit.copy': [Copy],
  'edit.paste': [ClipboardPaste],
  'edit.duplicate': [CopyPlus],
  'edit.delete': [Trash2],
  'edit.eraser': [Eraser],
  'select.all': [SquareDashed],
  'select.neume': [MousePointer2, 'Selecionar neuma'],
  'select.syllable': [TextCursorInput, 'Selecionar sílaba'],
  'syllable.open': [Maximize2, 'Abrir melisma'],
  'notation.insert': [InsertIcon, 'Inserir notas'],
  'notation.shape': [Pencil, 'Mudar forma'],
  'notation.figures': [PorrectusIcon, 'Neumas compostos'],
  ...Object.fromEntries(paletteCommands.map(([id, name]) => [id, [sectionIcons[name], name]])),
  'note.up': [ArrowUp],
  'note.down': [ArrowDown],
  'note.insertAfter': [Plus, 'Nota após a selecionada'],
  'notation.keyboard': [Keyboard],
  'notation.break': [WrapText, 'Quebra de linha'],
  'settings.general': [Settings, 'Configurações'],
  'note.advanced': [Settings2, 'Ajustes da nota'],
  'edit.clean': [BrushCleaning, 'Retirar sinais'],
  'booklet.text': [AlignLeft, 'Adicionar texto'],
  'booklet.image': [Image, 'Adicionar imagem'],
  'lyrics.edit': [LyricIcon, 'Editar letra'],
  'lyrics.translate': [Languages, 'Tradução'],
  'lyrics.chord': [Music2, 'Cifra'],
  'lyrics.above': [TextInitial, 'Texto acima da pauta'],
  'lyrics.aboveMode': [AboveIcon],
  'lyrics.comment': [MessageSquareText, 'Comentário'],
  'syllable.split': [Split, 'Dividir sílaba'],
  'syllable.join': [Merge, 'Unir sílabas'],
  'syllable.annotations': [Type, 'Anotações'],
  'nabc.insert': [PorrectusIcon, 'Inserir neumas NABC'],
  'nabc.edit': [Pencil, 'Editar neuma NABC'],
  'nabc.catalog': [BookOpen, 'Catálogo e nomes'],
  'appearance.nabc': [Layers, 'Duplex e Triplex'],
  'nabc.review': [ScanSearch, 'Revisar campos'],
  'view.appearance': [Palette, 'Aparência da peça'],
  'settings.styles': [SwatchBook, 'Gerenciar estilos'],
  'appearance.heading': [Heading, 'Título e subtítulo'],
  'appearance.text': [Type, 'Textos'],
  'appearance.music': [ScoreIcon, 'Pauta e notas'],
  'appearance.layout': [LayoutTemplate, 'Composição'],
  'appearance.spacing': [Ruler, 'Dimensões e espaços'],
  'view.modern': [ModernIcon],
  'view.score': [ScoreIcon],
  'view.staffLetters': [Music, 'Letras GABC na pauta'],
  'view.reference': [BookImage, 'Referência'],
  'maestro.panel': [PenLine],
  'play.chords': [Piano],
  'play.rhythm': [AudioLines],
  'play.resetPitch': [RotateCcw, 'Altura original'],
  'play.start': [SkipBack],
  'file.git': [GitBranch, 'Git'],
  'project.new': [FolderPlus, 'Novo projeto'],
  'project.convert': [FolderInput],
  'file.saveAs': [Save, 'Salvar como'],
  'project.printAll': [BookOpenCheck, 'PDF do projeto'],
  'file.saveAsGabc': [Download],
  'file.svg': [FileImage, 'SVG'],
  'file.png': [Image, 'PNG'],
  'file.latex': [FileCode, 'LaTeX + GABC'],
}

export type ResolvedAction = { id: string; icon: Component; short?: string; action: MenuAction }
export type ResolvedTab = { id: ToolbarTabId; label: string; groups: { label: string; items: ResolvedAction[] }[] }
export function resolveToolbar(index: ReadonlyMap<string, MenuAction>, tabs = toolbarTabs): ResolvedTab[] {
  return tabs.map(tab => {
    const seen = new Set<string>()
    return {
      id: tab.id, label: tab.label,
      groups: tab.groups.map(({ label, actions }) => ({
        label, items: actions.map(id => {
          const action = index.get(id)
          const display = presentation[id]
          if (!action || !display || seen.has(id)) throw new Error('Comando da faixa inválido: ' + id)
          seen.add(id)
          return { id, icon: display[0], short: display[1], action }
        }),
      })),
    }
  })
}
