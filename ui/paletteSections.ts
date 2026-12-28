import {
  AccidentalIcon,
  BarsIcon,
  ClefIcon,
  LiquescenceIcon,
  MarkIcon,
  RhythmIcon,
  VirgaIcon,
  VirgulaIcon,
} from './scoreIcons'
import type { Component } from 'vue'

/** Cada grupo da paleta tem um ícone, também no painel recolhido. */
export const sectionIcons: Record<string, Component> = {
  'Neumas simples': VirgaIcon,
  'Sinais rítmicos': RhythmIcon,
  Liquescência: LiquescenceIcon,
  Divisões: BarsIcon,
  'Divisões complementares': VirgulaIcon,
  'Acidentes e custos': AccidentalIcon,
  'Claves e quebras': ClefIcon,
  'Marcas da nota': MarkIcon,
}
