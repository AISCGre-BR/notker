// Passos do tour. Cada um aponta para um lugar da janela, na partitura de exemplo.
import type { ToolbarTabId } from './toolbar'

export type TourStep = { target?: string; tab?: ToolbarTabId; title: string; text: string }
export const tourSteps: TourStep[] = [
  {
    title: 'Bem-vindo ao Notker',
    text: 'Em menos de um minuto você conhece a janela. Clique em Avançar para continuar ou em Sair do tour para terminar. Nada do que está aberto é alterado.',
  },
  {
    target: '[data-tour="toolbar"]',
    title: 'Barras de ferramentas',
    text: 'Escolha uma categoria para encontrar comandos. A seta à direita recolhe a faixa. Em Exibir, alterne entre Interface iniciante e Interface avançada: os comandos são os mesmos. Selecionar, Mão e Zoom ficam na barra principal.',
  },
  {
    target: '.context-toolbar [data-action-id="notation.insert"]',
    tab: 'notation',
    title: 'Inserir é um modo',
    text: 'Na aba Notação, use Inserir notas para acrescentar ou Mudar forma para substituir uma nota selecionada. A moldura verde indica inserção. Clique em Voltar a selecionar para terminar.',
  },
  {
    target: '.workspace .sheet .note',
    title: 'As notas',
    text: 'Clique em uma nota para escolhê-la. Arraste, ou use ↑ e ↓, para mudar a altura. O botão direito mostra o mais usado e leva aos ajustes avançados.',
  },
  {
    target: '.workspace .sheet .syllable',
    title: 'A letra',
    text: 'Dê um clique duplo em uma sílaba e escreva na própria pauta. O hífen passa à próxima sílaba e o espaço começa outra palavra.',
  },
  {
    target: '[data-tour="panel"]',
    title: 'O painel lateral',
    text: 'Aqui ficam as notas, os episemas, a liquescência, as barras, as claves, o NABC e a aparência. Clique em um ícone para abrir o grupo. O painel recolhe, mas nunca some.',
  },
  {
    target: '[data-tour="eraser"]',
    title: 'A borracha',
    text: 'Com ela ligada, clique em qualquer elemento da folha: nota, episema, letra, barra ou título. Clique em Desfazer para recuperar o que apagou.',
  },
  {
    target: '[data-tour="keyboard"]',
    title: 'Escrever pelo teclado',
    text: 'Ctrl+K abre uma faixa com o código GABC, já no ponto da nota escolhida. Digite notas, sinais e letra: a pauta acompanha. Esc sai.',
  },
  {
    target: '.context-toolbar [data-action-id="lyrics.aboveMode"]',
    tab: 'lyrics',
    title: 'Comentários e textos acima',
    text: 'Estes botões abrem o comentário da sílaba e o texto acima da pauta: clique no lugar e escreva Schola, Todos…',
  },
  {
    target: '[data-tour="views"]',
    title: 'As vistas',
    text: 'Partitura mostra a pauta. Dividido põe o código GABC ao lado dela, e um acompanha o outro. Texto reúne a letra, a tradução em sílabas e o título. O botão ao lado, Referência, abre um PDF ou uma imagem para copiar.',
  },
  {
    target: '[data-tour="play"]',
    title: 'Ouvir',
    text: 'Toca a peça a partir da nota escolhida, ou só o trecho selecionado. Espaço faz o mesmo.',
  },
  {
    target: '[data-tour="search"]',
    title: 'Não achou? Busque',
    text: 'Clique na lupa Buscar ações e digite o nome de um comando. O tutorial, o manual e este tour estão no menu Ajuda.',
  },
]
const key = 'notker.tour'
export function tourSeen() {
  try {
    return localStorage.getItem(key) === 'visto'
  } catch {
    return true
  }
}
export function markTour() {
  try {
    localStorage.setItem(key, 'visto')
  } catch {
    // O convite volta a aparecer na próxima abertura.
  }
}
