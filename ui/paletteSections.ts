import { AudioWaveform, Hash, KeyRound, Music, SeparatorHorizontal, SeparatorVertical } from '@lucide/vue'
import type { Component } from 'vue'

/** Cada grupo da paleta tem um ícone, também no painel recolhido. */
export const sectionIcons: Record<string, Component> = {
  'Neumas simples': Music,
  'Sinais rítmicos': AudioWaveform,
  Divisões: SeparatorVertical,
  'Divisões complementares': SeparatorHorizontal,
  'Acidentes e custos': Hash,
  'Claves e quebras': KeyRound,
}
