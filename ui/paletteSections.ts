import {
  AccidentalIcon,
  BarsIcon,
  ClefIcon,
  RhythmIcon,
  VirgaIcon,
  VirgulaIcon,
} from './scoreIcons'
import type { Component } from 'vue'

/** Cada grupo da paleta tem um ícone, também no painel recolhido. */
export const sectionIcons: Record<string, Component> = {
  'Neumas simples': VirgaIcon,
  'Sinais rítmicos': RhythmIcon,
  Divisões: BarsIcon,
  'Divisões complementares': VirgulaIcon,
  'Acidentes e custos': AccidentalIcon,
  'Claves e quebras': ClefIcon,
}
