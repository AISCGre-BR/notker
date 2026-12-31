# Landing page do Notker

## Retomada da reformulação

**Direção de 30/12/2026** — apresentar o produto em uma sequência de telas
reais que acompanha a rolagem. O esboço substitui a demonstração interativa
da primeira proposta. Não há editor, som nem exercício de arrastar na página.

### Roteiro e critérios de aceite

1. **Início.** Desenhar o logotipo em dois segundos e preservar o título, “Um editor gráfico de canto
   gregoriano”, o crédito da AISCGre Brasil e as ações. Na folha do editor,
   mostrar à esquerda *Omnes qui in Christo* com tinta preta irregular
   e papel craquelado. Uma borda rasgada em diagonal separa a impressão
   antiga da pauta limpa à direita, mantendo as quatro linhas alinhadas.
   Sobrepor o ícone oficial do aplicativo ao canto inferior direito da foto.
   A ampliação abre a captura original do editor.
2. **Para quem.** Ao rolar, a captura gira apenas no eixo vertical (Y).
   O verso mostra um painel vinho com um ícone para cada público.
   Iniciantes seguem para o tutorial,
   editores para a impressão e pesquisadores para a notação antiga. O botão
   “Conhecer o editor” leva ao painel.
3. **Edição.** Mostrar a paleta e a pauta em um recorte panorâmico central.
   Oferecer a vista dividida com o código GABC em uma ampliação separada.
4. **GregoBase.** Dispor em escada seis pautas vetoriais do Notker.
   As iniciais formam NOTKER e a busca destaca *Regina caeli*.
   Explicar os filtros, a prévia e o acesso offline.
5. **Reconhecimento óptico.** Sobrepor os contornos das notas e a letra
   detectada à pauta. Mostrar o GABC correspondente e orientar a revisão
   do rascunho produzido pelo OMR experimental. Identificar a versão
   de *Ite XV/XVI*, GregoBase nº 620, em clave de fá na terceira linha.
6. **Semiologia gregoriana.** Relacionar a expressão do texto ao estudo
   dos neumas. Apresentar o manuscrito e a transcrição da mesma peça.
   Explicar a notação triplex com Laon e São Galo.
7. **Edição e impressão.** Comparar três versões ampliáveis do mesmo canto,
   inspiradas nos livretos do Vaticano, nas capitulares medievais e nas
   necessidades de leitura à distância. Usar EileenCaps Black em uma
   única pauta na prova medieval. Mostrar as opções de gravura e impressão.
8. **Notação moderna.** Apresentar a exportação em PDF para organistas
   e coros. Revelar o *Kyrie XVI* em cinco linhas da esquerda para a direita
   e permitir alternar entre as duas notações. Sem script, exibir as duas.
9. **Código aberto.** Explicar o valor da GPL, do formato GABC e da
   possibilidade de continuar a desenvolver a ferramenta em comunidade.
10. **Downloads e projeto.** Apresentar os logotipos de Windows, macOS e Linux.
   Quando o navegador indica um sistema desktop conhecido, destacá-lo
   no centro, em tamanho maior, com as duas opções restantes em uma lista
   compacta abaixo, formando um triângulo. No celular e em sistemas
   desconhecidos, não recomendar um pacote; empilhar as opções em telas
   estreitas. Orientar a escolha conforme `tools/pacotes-release.sh`,
   identificar a fase de testes e oferecer suporte.
11. **Por que Notker?** Relacionar as sequências de Notker Balbulus à memória
    dos cantores e a carta a Lantbert ao uso das letras significativas no editor.
12. **Quem somos.** Exibir o logotipo da AISCGre Brasil, apresentar a
    orientação de Dom Eugène Cardine e indicar o site da Seção Brasileira.
    Separar os créditos e a licença em uma seção com âncora própria.

A virada é reversível e acompanha a rolagem nativa. Ativá-la a partir de
961 × 620 quando as duas faces couberem na área útil. Manter o fluxo normal
em telas menores, com movimento reduzido, sem JavaScript ou quando o texto
exigir mais espaço. Preservar os atalhos de navegação e a ampliação das
imagens. A pauta de fundo mostra os dois primeiros versos de *Veni Creator
Spiritus* sem a letra e acompanha a rolagem até Licença e créditos.
Percorre 20% de sua largura no desktop e 48% até 960 px. Com
movimento reduzido a pauta permanece imóvel.

O menu inclui Perguntas frequentes e Por que Notker? O submenu Recursos
leva às seis demonstrações. A legenda da comparação em Semiologia gregoriana
identifica a fotografia, sua origem e sua licença.

A fotografia do manuscrito de Einsiedeln, Cod. 121(1151), p. 225, é exibida
em recorte por CSS. Os [créditos das imagens](../site/assets/FONTES.md)
documentam a identificação e a licença CC BY-NC 4.0 da fotografia,
independente da GPL do Notker; a imagem não deve ser usada comercialmente.
Os ícones de plataformas usam os arquivos vetoriais do Simple Icons,
versão 12.0.0.

### Implementação e verificação em 30/12/2026

**Revisão da abertura, GregoBase e exportação**

- [x] Prévia local no LibreWolf com movimento reduzido em 390 × 844 e
  1440 × 900. A primeira composição aproximava a letra do Kyrie da
  pauta seguinte. Ajustado o espaço e revista a cascata em 1440 × 900.
  Conferida a troca de notação por cliques simulados em 390 × 844.
- [x] Verificados o tempo final dos traços no SVG (2 s), as iniciais
  NOTKER, a sintaxe XML, `node --check site/site.js`, `npm run test:docs`
  e `git diff --check`.
- [ ] Rever o ritmo do desenho e da transição automática em dispositivo físico.

**Revisão da virada e das composições**

- [x] Conferidas a cascata SVG, a indicação de clave, a prova medieval
  e a apresentação da AISCGre Brasil. Verificados menu, ampliações,
  larguras e âncoras em 320 × 568, 390 × 844, 1024 × 768 e 1440 × 900,
  além do fluxo com movimento reduzido em 1366 × 768.
- [x] Conferidos o giro vertical, os ícones dos públicos, as ilustrações de
  busca e OMR e a galeria de estilos no LibreWolf. Verificadas as ampliações
  e a navegação em telas grandes, pequenas e com movimento reduzido.
- [x] Conferidas abertura, verso e novas seções em arquivos locais no LibreWolf.
  A primeira versão da virada cortava o verso embaixo e o ícone à direita.
  Após ajustar o cálculo, a amostragem de 1% em 1% na ida e na volta
  manteve as faces e o ícone dentro da janela em 961 × 620, 1024 × 640,
  1366 × 768, 1440 × 900, 1600 × 650 e 1920 × 768.
- [x] Conferidos menu, âncoras, ampliações e fluxo sem virada em 320 × 568,
  390 × 844 e com movimento reduzido em 1366 × 768. Conferida a abertura
  sem script em 390 × 844. Os eventos de foco foram simulados, pois a
  janela sem interface gráfica não recebeu foco do sistema.
- [ ] Conferir a fluidez e a navegação com teclado e toque em dispositivos físicos.

**Histórico da revisão com nove capturas e downloads**

- [x] Nove capturas e textos, seção de código aberto, menu agrupado e
  recomendação de pacote desktop na disposição triangular.
- [x] Renderização da abertura e dos downloads em 1668 × 990; passagem
  pelos nove momentos, ida e volta, em 1366 × 768 e 1024 × 768.
  Em 390 × 844 e com movimento reduzido em 1440 × 900, os pares fluem
  normalmente. A página sem script permanece navegável em 390 × 844.
- [x] Testes no LibreWolf verificaram âncoras, seção ativa, posição fixa,
  largura da janela, ampliação, FAQ, menu móvel, detecção simulada de
  Windows, macOS, Linux, celulares e ChromeOS. A lista de downloads
  foi renderizada com disponibilidade de pacotes simulada. O botão geral
  do GitHub ocupa o destaque quando não há link direto para aquele sistema.
- [ ] Confirmar a versão publicada e seus arquivos reais por HTTP; avaliar
  fluidez da rolagem e adequação do destaque de plataforma em dispositivos físicos.

**Primeira implementação (antes da revisão):**

- [x] Abertura, sequência de quatro telas, ampliação, navegação por âncoras,
  downloads, perguntas frequentes, créditos e licença em [site/](../site/index.html).
  GregoBase, projetos e revisão de imagens são explicados em texto.
- [x] As três primeiras capturas usam a interface Vue compilada, com a
  projeção Rust de [Omnes qui in Christo](../examples/omnes-qui-in-christo.gabc)
  e a ponte Tauri simulada. A prévia de impressão veio do aplicativo desktop.
  A página usa o [símbolo da AISCGre Brasil](https://github.com/AISCGre-BR/aiscgre-br.github.io/blob/718bc1d8185984232367a94d6843155dc21bdfdd/docs/public/brand/logo-compact.svg)
  para identificar a associação. O cartão de compartilhamento mede 1200 × 630.
- [x] `node --check site/site.js`, `npm run test:docs` e `git diff --check`.
  Verificação local com LibreWolf em 320 × 568, 390 × 844, 768 × 1024,
  1366 × 768, 1440 × 900 e 683 × 384 (área útil equivalente a zoom de 200%
  em 1366 × 768). O botão de download ficava abaixo da dobra na menor altura.
  Após o ajuste, passou em todas as larguras, sem exceder a largura da janela.
- [x] Conferidos ida e volta entre as quatro seções, posição fixa das imagens
  no desktop, menu móvel e Escape, ampliação, FAQ, movimento reduzido e
  abertura sem o script. Conferida a exibição seletiva dos pacotes com
  resposta simulada do GitHub. A lista de arquivos funciona como alternativa
  se a consulta da versão pública falhar.
- [ ] **Próxima validação.** Rever a fluidez em dispositivos físicos, com
  toque e teclado. Mostrar a abertura por 15 segundos a alguém que ainda não
  conhece o Notker. Perguntar para que serve, como se escreve e onde baixar.
- [ ] Conferir os pacotes da última versão pública e o cartão de
  compartilhamento. O ambiente bloqueou o servidor HTTP local e a consulta
  ao GitHub Releases. A prévia usou arquivos locais. Repetir por HTTP
  em `/notker/`, medir o carregamento em rede móvel e validar no endereço
  público depois da publicação autorizada. Ver [prévia e publicação](desenvolvimento.md#site-do-notker).


<details><summary>Histórico da primeira versão (substituída)</summary>

## Referência da primeira versão

Especificação da primeira versão em português do Brasil. A [implementação](../site/index.html)
usa uma pauta SVG original na abertura e a captura do Notker na seção do editor.
Os textos, medidas e interações abaixo orientam a revisão visual.

## O que se deve entender em 15 segundos

Quem chega à página deve conseguir dizer “é um editor de canto gregoriano, posso
mover uma nota com o mouse e sei onde baixar”. A página se dirige primeiro a quem
prepara uma partitura para cantar, ensaiar ou imprimir. Quem pesquisa notação
antiga, trabalha com GABC ou quer contribuir com o código encontra esses caminhos
mais abaixo.

A ideia visual é **uma pauta que começa no papel e termina sob o cursor**.
A tinta do logotipo, os sinais da partitura e a seleção no editor compartilham
o mesmo vermelho. A mudança de suporte acontece diante dos olhos, sem precisar
explicá-la em um parágrafo.

## Abertura

### Composição

Em uma tela de 1440 × 900 px, usar um miolo de até 1280 px. Reservar cerca de
42% da largura para marca, título e ações, e o restante para a pauta ampliada.
A pauta pode avançar até a borda direita da janela. Manter a nota que se pode
mover dentro do miolo, perto do centro da ilustração.

- **Topo** — alinhar o logotipo à esquerda e os links **Como funciona** e
  **Tutorial** à direita. O primeiro aponta para `#editor`. O segundo abre o
  tutorial do projeto. Fazer do logo a única assinatura no topo. Usar uma
  largura de 180 a 220 px para que o desenho seja apreciado.
- **À esquerda** — um único título, uma frase, o botão principal e uma linha
  sobre os sistemas disponíveis. Compor o título em duas ou três linhas,
  mantendo “canto gregoriano” junto quando houver espaço. Alinhar o botão
  ao início do título.
- **À direita** — mostrar a partitura em escala grande, como se o visitante
  a visse de perto sobre a mesa. As quatro linhas atravessam a junção entre
  o papel marfim e a folha branca do editor. A altura da pauta acompanha o
  centro óptico do título. Uma sombra fina na borda da folha dá profundidade.
- **Na continuação** — deixar aparecer o início da seção do editor quando
  houver altura suficiente. O conteúdo determina a altura da abertura.
  Evitar travar a tela em `100vh` ou controlar a rolagem do visitante.

### Texto proposto

| Elemento | Texto |
| --- | --- |
| Título | Edite canto gregoriano direto na pauta. |
| Apresentação | No Notker, você arrasta as notas com o mouse, escreve a letra e ouve o resultado. |
| Ação principal | Baixar o Notker |
| Sob o botão | Para Windows, macOS e Linux · Versão de testes |
| Convite junto à pauta interativa | Experimente mover a nota destacada. |
| Legenda para a versão estática | No Notker, arraste uma nota para cima ou para baixo para mudar sua altura. |

A expressão “Versão de testes” acompanha o estado indicado no [README](../README.md).
Revisar essa linha quando o projeto sair da fase de testes. A reprodução de áudio
citada no texto é uma função do aplicativo.

### Como construir a passagem do papel à tela

1. Preparar um trecho curto no próprio Notker, com clave, quatro linhas, notas
   quadradas, uma capitular e poucas sílabas. Usar um exercício original com
   uma nota simples isolada sobre uma sílaba no meio do trecho. Exportar uma
   versão limpa e registrar o mesmo trecho no editor, na mesma clave e escala.
2. No lado impresso, deixar visíveis a inicial grande e uma margem generosa.
   Usar fibra de papel discreta apenas nessa área. No lado digital, mostrar
   o fundo branco, a seleção e o cursor do editor. Escolher o ponto de encontro
   em um espaço entre grupos de notas. Conferir a continuidade das quatro
   linhas a 200% de zoom. Cada sílaba aparece uma só vez.
3. Destacar a nota editável com a seleção vinho e um contorno visível.
   Um ponteiro junto à nota indica o gesto na versão estática. Na versão
   interativa, retirar o ponteiro ilustrado ao receber foco ou aproximação
   do cursor. Manter as demais notas em tinta escura.
4. Repetir a cor e a forma da seleção na captura real logo abaixo. A barra
   de ferramentas e a folha inteira entram nesse segundo momento, quando há
   espaço para o visitante reconhecer o aplicativo.

### Interação proposta para a abertura

Uma pequena demonstração permite experimentar a edição antes do download.
A implementação pode usar três estados visuais produzidos no Notker, com a
mesma nota na posição inicial, um grau acima e um grau abaixo. Manter a
geometria da pauta e a letra fixas entre os três estados.

| Ação | Resposta esperada |
| --- | --- |
| Abrir a página | A pauta já está visível. A nota fica na posição inicial enquanto o logo é desenhado. |
| Arrastar a nota | Mover na vertical em passos de meia distância entre linhas. Ao soltar, manter a posição escolhida. |
| Tocar ou clicar em **Subir** e **Descer** | Mudar um grau por acionamento. Desabilitar a direção que atingir o limite. |
| Usar o teclado | Ao focar a nota, aceitar ↑ e ↓. Dar à nota o nome acessível “Altura da nota” e informar a posição relativa. |
| Acionar **Restaurar** | Voltar à posição inicial. Em repouso, manter o espaço do controle reservado. |
| Cancelar um gesto | Voltar à posição anterior ao gesto. Permitir rolar a página ao tocar fora da nota. |

Manter os controles próximos da pauta, em uma linha discreta. Uma mudança
feita pelo visitante permanece visível enquanto ele lê. O exercício é local
e silencioso. A página pode usar imagens já exportadas para cada posição,
sem carregar o editor desktop ou criar um segundo modelo musical.

Se o JavaScript falhar, mostrar a composição final com a legenda estática.
Só exibir convite e controles depois de a interação estar pronta. O download
deve funcionar desde a primeira pintura.

## Animação do logotipo

Usar a geometria do [SVG oficial](../ui/logo-completo.svg), cuja proporção
é 499 × 152. Reservar a área antes da primeira pintura. O efeito desejado é
o de uma pena deixando tinta, com mudanças de espessura próprias da marca.

| Tempo aproximado | Desenho |
| --- | --- |
| 0 a 0,70 s | Começar na extremidade inferior esquerda do traço principal. Acompanhar a subida, a volta e o remate do monograma. |
| 0,70 a 1,05 s | Completar os dois sinais menores, com uma breve pausa de troca de traço. |
| 1,05 a 1,90 s | Revelar as letras seguintes em ordem de leitura, com pequenas sobreposições entre o fim de uma e o começo da próxima. |
| 1,90 a 2,00 s | Terminar o último traço e deixar a marca completa em repouso. |

O SVG tem quatro caminhos preenchidos, com o restante do nome agrupado no
último. Aplicar máscaras por gesto, animando o comprimento visível de linhas
auxiliares que passam pelo centro de cada traço. Separar as máscaras onde
traços se cruzam para evitar que partes de outra letra apareçam cedo.
Preservar o preenchimento e o contorno originais. Comparar o último quadro
com o SVG estático em sobreposição.

Executar uma vez por abertura, sem repetição ao rolar ou passar o mouse.
Durante esses dois segundos, manter a pauta quieta e o resto da página
disponível. Por padrão, renderizar a marca completa. Ativar o desenho apenas
com suporte às máscaras e `prefers-reduced-motion: no-preference`. Com
movimento reduzido, mostrar o quadro final imediatamente. Expor um único
nome acessível “Notker” para a marca.

## Continuação da página

### 1. O editor em uso

**Título** — Da primeira nota à partitura pronta.

Usar a [captura do README](tutorial/tela.png) como peça principal, sobre uma
faixa mais escura de papel, com largura de até 1120 px. Preservar a barra
superior e o início da primeira pauta. A captura mede 1400 × 900 px. Há uma
grande área branca abaixo da segunda pauta que pode sair do recorte de
apresentação. Oferecer **Ver tela inteira** como link para a imagem integral.

**Legenda** — Em *Omnes qui in Christo*, os neumas de Laon aparecem acima da
pauta e os de São Galo entre a pauta e a letra.

**Texto alternativo** — O Notker com a primeira nota selecionada em vermelho,
a barra de edição no alto e duas linhas de canto na folha.

Abaixo da imagem, usar três parágrafos curtos com subtítulos, em colunas no
desktop e em sequência no celular. Separá-los com espaço e filetes finos.
Cada um deve responder a uma dúvida concreta.

| Subtítulo | Texto proposto |
| --- | --- |
| Posso escrever sem conhecer o código? | Sim. Insira as notas na pauta e dê dois cliques em uma sílaba para editar a letra. Se quiser acompanhar o GABC, o formato de texto da partitura, abra a vista dividida. |
| Como confiro a melodia? | Selecione um trecho para ouvir só aquela passagem ou reproduza a peça inteira. |
| Como levo a partitura ao ensaio? | Exporte um PDF para imprimir ou reúna os cantos em um projeto e imprima o grupo de uma vez. |

### 2. Download e próximos passos

Encerrar com uma faixa vinho de largura total. Usar título claro em serifada,
botão marfim com texto vinho e uma linha sobre os pacotes disponíveis.

- **Título** — Abra sua primeira partitura no Notker.
- **Botão** — Baixar o Notker.
- **Orientação** — Na página de versões do GitHub, escolha o arquivo para
  Windows, macOS ou Linux.
- **Primeiro uso** — Ao abrir o Notker, escolha “Partitura de exemplo” e
  arraste uma nota. Para desfazer, use o menu Editar.

Os dois botões de download apontam para a [última versão no GitHub](https://github.com/AISCGre-BR/notker/releases/latest).
Usar links comuns, que funcionem com teclado e sem scripts. No rodapé, incluir
[Tutorial](https://github.com/AISCGre-BR/notker/blob/main/docs/tutorial.md),
[Manual](https://github.com/AISCGre-BR/notker/blob/main/docs/manual.md) e
[Código-fonte](https://github.com/AISCGre-BR/notker). Preservar os créditos da
[partitura de exemplo](../README.md) e as licenças dos materiais utilizados.

## Sistema visual

| Uso | Referência |
| --- | --- |
| Fundo de papel | Marfim `#F8F4EA`, com variação `#EFE8DA` na seção do editor |
| Folha digital | Branco `#FFFFFF` |
| Texto e pauta | Tinta `#241E1A`, texto secundário `#62564C` |
| Marca, seleção e botão principal | Vinho do SVG `#A02531`, com branco no botão |
| Botão sob o ponteiro e faixa final | Vinho escuro `#781C28` |
| Títulos | [Crimson Pro Regular](../ui/fonts/CrimsonPro-Regular.ttf), com Georgia e serif como alternativas |
| Texto e controles | Fonte de sistema sem serifa. Corpo de 18 a 20 px, entrelinha de 1,5. Legendas a partir de 16 px |
| Ritmo | Espaços de 8, 16, 24, 40 e 64 px. Entre seções, 96 a 128 px no desktop e 56 a 72 px no celular |

Usar título principal de 64 a 80 px no desktop, entrelinha de 1,02 a 1,08.
Para os demais títulos, 40 a 52 px. Botões com altura mínima de 48 px,
cantos de 6 px e texto de peso médio. Reservar o vermelho saturado para a
marca, a ação e os detalhes da música. Preservar o fundo claro também em
sistemas no modo escuro, conferindo a regra de cor interna do SVG.

## Adaptação às telas

| Largura | Composição |
| --- | --- |
| A partir de 1024 px | Duas colunas na abertura. Margens de pelo menos 48 px. Ajustar a escala da pauta para manter a capitular e a seleção visíveis. |
| 768 a 1023 px | Marca e links na mesma linha. Título e ações acima da pauta panorâmica. Reduzir os espaços verticais para aproximar a demonstração do botão. |
| 320 a 767 px | Margens de 20 px. Logo de 132 a 156 px e somente **Como funciona** no topo. Título de 38 a 48 px, botão de largura total e pauta logo depois. Manter **Tutorial** no rodapé. |

Em telas estreitas, encurtar o trecho pelas extremidades e preservar as quatro
linhas, a nota editável e sua sílaba. Na seção do editor, mostrar um detalhe
da primeira pauta com a seleção e a inicial. Para a captura atual, partir de
um recorte entre x=200 e 650 e y=240 e 460, em pixels da imagem original.
Ajustar o texto alternativo ao que ficar visível. Verificar a leitura em
360 px antes de decidir se uma nova captura é necessária.

## Entrega e verificação

O site estático fica em `site/`. O [workflow](../.github/workflows/pages.yml)
publica apenas essa pasta. Incluir nela os arquivos usados pela página e
as licenças correspondentes, inclusive a [licença da Crimson Pro](../public/fonts/CrimsonPro-OFL.txt)
se a fonte for servida localmente. Usar URLs relativas para recursos.
O endereço atribuído pelo Pages é [aiscgre.org.br/notker/](https://aiscgre.org.br/notker/).
Seguir as [instruções de prévia e publicação](desenvolvimento.md#site-do-notker).

Definir `lang="pt-BR"`, título “Notker — Editor de canto gregoriano” e descrição
“Edite notas com o mouse, ouça a melodia e prepare partituras para impressão.
Baixe o Notker para Windows, macOS e Linux.” Para compartilhamento, preparar
um recorte de 1200 × 630 px com a marca completa e a passagem do papel à tela.
Usar URL absoluta da imagem publicada nos metadados.

### Critérios de aceite da implementação

- [ ] **Primeira impressão.** Mostrar a abertura por 15 segundos a alguém que
  desconhece o Notker. Perguntar o que o aplicativo faz, como mover uma nota
  e onde baixar. Registrar as respostas antes de explicar a página.
- [ ] **Composição.** Conferir em 320 × 568, 390 × 844, 768 × 1024, 1366 × 768
  e 1440 × 900. Em 390 × 844 e 1366 × 768, o botão principal aparece antes de
  rolar. Conferir em 200% de zoom, sem sobreposição ou rolagem horizontal.
- [ ] **Movimento.** Rever a marca no início, a 0,7 s, a 1,5 s e ao final.
  Conferir desenho contínuo e dimensão estável. Testar movimento reduzido
  e a página com scripts desativados.
- [ ] **Interação.** Testar mouse, toque e teclado, os dois limites da nota,
  cancelamento e restauração. O foco é visível em todos os controles. Usar
  alvos de pelo menos 44 × 44 px, contraste de 4,5:1 para texto comum e
  3:1 para texto grande e indicadores de controle.
- [ ] **Carregamento.** Reservar dimensões de imagens e fonte alternativa.
  Priorizar marca e pauta, adiar a captura abaixo da abertura. Mirar até
  1 MB transferido na abertura e medir em conexão móvel simulada.
- [ ] **Navegação.** Testar download, âncora, imagem integral e links do
  rodapé na prévia sob `/notker/`. Após o primeiro deploy, repetir no endereço
  público e verificar a imagem de compartilhamento.

### Verificações locais realizadas

- A prévia HTTP em `/notker/` foi renderizada no Chromium em 1440 × 900 e
  390 × 844. O download aparece na abertura em ambas as capturas.
- Em 390 × 844, a verificação no navegador passou para os botões de altura,
  os limites da nota, a restauração, a seta do teclado e a largura da página.
- `node --check site/demo.js`, `npm run test:docs` e `git diff --check` passaram.

</details>
