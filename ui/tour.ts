// Passos do tour. Cada um aponta para um lugar da janela, na partitura de exemplo.
export type TourStep = { target?: string; title: string; text: string }
export const tourSteps: TourStep[] = [
  {
    title: 'Bem-vindo ao Notker',
    text: 'Em menos de um minuto você conhece a janela. Use Enter ou → para avançar e Esc para sair. Nada do que está aberto é alterado.',
  },
  {
    target: '[data-tour="tools"]',
    title: 'As ferramentas',
    text: 'Selecionar escolhe qualquer elemento: nota, letra, neuma ou barra. Arraste um retângulo para vários, ou use Ctrl e Shift + clique. Mão só move a folha, sem mudar nada. Zoom amplia onde você clicar ou a área que você arrastar; com Shift, afasta.',
  },
  {
    target: '[data-tour="insert"]',
    title: 'Inserir é um modo',
    text: 'Com uma nota selecionada, clicar em uma forma da paleta muda a nota. Sem nenhuma, a forma escolhida entra a cada clique na pauta, e a mesa ganha uma moldura verde. Para voltar a selecionar, use Esc, o botão direito ou a ferramenta Selecionar.',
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
    text: 'Com ela ligada, clique em qualquer elemento da folha: nota, episema, letra, barra ou título. Ctrl+Z desfaz.',
  },
  {
    target: '[data-tour="keyboard"]',
    title: 'Escrever pelo teclado',
    text: 'Ctrl+K abre uma faixa com o código GABC, já no ponto da nota escolhida. Digite notas, sinais e letra: a pauta acompanha. Esc sai.',
  },
  {
    target: '[data-tour="notes"]',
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
    text: 'Ctrl+Shift+P encontra qualquer comando pelo nome. O tutorial, o manual e este tour estão no menu Ajuda.',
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
