# Referência detalhada do editor

Complementa o [manual](manual.md) com o comportamento de cada função em detalhe.
Para começar, siga o [tutorial](tutorial.md).

## GregoBase

Abra a busca na tela inicial ou em **Arquivo → Buscar no GregoBase**. O app
baixa a base do dia de
[gregobase.net/downloads](https://gregobase.net/downloads/) e guarda as três
últimas cópias, usadas quando não há conexão ou o site está fora do ar. Cada
resultado mostra a primeira pauta, e um selo com um neuma indica os cantos com NABC.

## Menus e busca de ações

Os menus **Arquivo**, **Editar**, **Inserir**, **Exibir**, **Ouvir** e **Ajuda**
reúnem os comandos do editor. `Ctrl+Shift+P` abre a busca de ações: digite parte
do nome, escolha com ↑ ↓ e confirme com `Enter`. `Ctrl+S` grava no
arquivo aberto; `Ctrl+Shift+S` e o menu **Arquivo** permitem outro nome.

## Primeiros passos

O editor abre com uma partitura nova, ou com o arquivo recebido na linha de
comando. Passe o ponteiro sobre uma nota para ver a altura, o neuma
e a sílaba no canto inferior da mesa. Arraste para cima ou para baixo, um grau por linha
ou espaço. A prévia verde recompõe o neuma sem mover a pauta. Solte para
ouvir a nova altura e confirmar a edição. Use `Ctrl+Z` para desfazê-la.
Um clique simples seleciona a nota para edição com ↑ ou ↓.

Para cancelar o arrasto, use `Esc`, o botão direito ou volte à altura
inicial. Soltar fora dos limites de altura também cancela a mudança.
Se estiver inserindo notas, pressione `Esc` antes de arrastar.

Dê um clique duplo em uma sílaba ou pressione `F2` para escrever na própria pauta.
Confirme com `Enter`, cancele com `Esc` ou avance com hífen ou espaço.
Para editar várias sílabas em conjunto, abra **Texto**. Cada
campo corresponde a um grupo da partitura. As notas da sílaba ativa aparecem
acima dos campos. Digite `-` para avançar na mesma palavra ou pressione
`Espaço` para começar outra. Na última sílaba, as duas teclas criam um campo novo sem notas.
Use `Ctrl+←` e `Ctrl+→` para navegar sem alterar a divisão das palavras.
A opção **Unir à sílaba anterior** define onde a palavra continua.

Para preencher vários grupos, clique no primeiro campo, escolha **Colar trecho**
e digite, por exemplo, `Om-nes qui in Chri-sto`. Separe sílabas por hífen e
palavras por espaço. Use `_` para deixar um grupo sem letra. **Distribuir**
preenche os campos a partir da posição escolhida e preserva a música.
Confira os campos antes de clicar em **Aplicar** (`Ctrl+Enter`).
`Esc` volta da colagem ou cancela o menu. Um único `Ctrl+Z` desfaz a edição
inteira depois de aplicada.

Os balões amarelos indicam comentários. Passe o mouse sobre um ícone ou
use Tab para ler a anotação. Comentários no mesmo ponto compartilham um
balão. Os do cabeçalho aparecem junto ao título e os da música ficam sobre
o grupo correspondente. Em uma coleção, os comentários gerais aparecem
na primeira peça.

## Recursos do resumo GABC

Abra [resumo-gabc.gabc](../examples/resumo-gabc.gabc) para experimentar os exemplos
do [resumo do Gregorio](https://gregorio-project.github.io/gabc/summary-gabc.pdf).
Use o modo **Dividido** para acompanhar as alterações no código GABC.

| Onde editar | Como usar |
| --- | --- |
| Paleta | Escolha uma forma, clave, divisão, acidente ou custos. Aponte para a posição desejada na pauta e clique. As divisões complementares incluem a vírgula e as barras dominicanas 1, 2, 3 e 6. |
| Aba Seleção → Nota | Alterne mora e episemas. Em **Marcas da nota**, alterne mora dupla, *cavum*, *linea cava* e sinais de `r1` a `r5`. Para escrever `gr0r2`, use **Linea cava** e **Acento inv.** em um punctum na posição `g`. |
| Nota → Polifonia e arcos | Para obter `{fr}hr`, selecione um punctum em `h` e escolha `f` para a segunda voz. Para um arco ou uma chave, informe o comprimento em mm ou desmarque **Comprimento fixo** e escolha a nota final. Remova o arco pela nota inicial. |
| Aba Seleção → Neuma | Mude a terminação ou aplique um dos 19 modelos. O modelo substitui a nota clicada e transpõe os intervalos a partir dela. As demais notas e os campos NABC continuam no segmento. |
| Letra na pauta (`F2`) ou **Texto** | Selecione um trecho para alternar negrito, itálico, cor, sublinhado ou versalete. Sem seleção, a formatação vale para toda a sílaba. Insira ℣, ℟, Ⱥ, œ́, ǽ, † e ∗ com os botões da mesma barra. |

O teste `npm run test:summary` verifica a reabertura do GABC e compara a estrutura
musical de cada sílaba com a saída `dump` do Gregorio. Também confere a projeção
da pauta e gera `target/summary/notker.pdf` e `target/summary/gregorio.pdf` para
inspeção visual. Requer Gregorio, LuaLaTeX com GregorioTeX, Pillow, Ghostscript e
Poppler. A justificação, os contornos dos arcos e a tipografia podem variar
entre as duas saídas.

## Aparência da interface

A interface usa o [Parchment Design](https://github.com/AISCGre-BR/parchment-design),
linguagem visual compartilhada com o Mocquereau. As ferramentas são ícones: passe
o ponteiro para ver o nome e o atalho. Em **Editar → Configurações** (`Ctrl+,`), escolha o tema **Pergaminho**
(claro), **Vigília** (escuro) ou **Automático**, que segue o sistema. A folha
continua branca nos dois, porque suas cores são as da gravura exportada.

Cores, medidas e componentes `sc-` vêm do pacote; [ui/style.css](../ui/style.css)
acrescenta só o que é próprio do editor. Use os tokens (`var(--ink)`,
`var(--surface)`…) em vez de cores fixas. As fontes Source Sans 3 e Source Serif 4
vão embutidas, sob licença SIL OFL 1.1
([Sans](../public/fonts/SourceSans3-OFL.txt), [Serif](../public/fonts/SourceSerif4-OFL.txt)).

## GABC avançado (0.8)

O botão **Metadados** edita o cabeçalho da peça. Na aba **Seleção**, em
**Sílaba**, **Área sem quebra e anotações…** reúne as anotações da sílaba; em **Nota**, **Gravura avançada** dá acesso a
sinais corais, linhas suplementares fixas e espaços personalizados.
As anotações são gravadas em GABC e entram nas exportações do
renderizador próprio.

Use **Entrada por teclado** (Ctrl+K) para escrever GABC após a nota
selecionada, com a pauta à vista. **Editar → Configurações → Atalhos** configura as
nove ações principais. **Ctrl+Espaço** abre sugestões no editor de código;
**Ctrl+F/H** oferece regex e busca sem distinção de caixa. Há uma cópia
de recuperação local para alterações não salvas e rascunhos inválidos,
sem modificar o arquivo original.

Veja o [roteiro da versão 0.8](testes-0.8.md), os limites das diretivas
gráficas e o comando `npm run test:advanced` para comparação com GregorioTeX.

## Código GABC

Em **Código**, edite o GABC da peça. **Dividido** mostra a pauta ao lado do
mesmo texto. Após 400 ms sem digitar, o editor aplica o texto válido. Para
aplicar imediatamente, use **Aplicar** ou `Ctrl+Enter`. Editar a pauta atualiza
o código. As duas formas de edição compartilham o histórico.

Clique em uma nota da pauta para localizar sua grafia completa no GABC.
Em `Ky(gh_)`, tanto o `h` quanto o episema `_` apontam para a segunda nota.
No código, clique na letra para localizar a primeira nota da sílaba ou selecione o texto
da sílaba para marcar todas as suas notas. Você também pode selecionar uma
passagem em qualquer painel. Os campos NABC não contam como notas.

A busca é literal e distingue maiúsculas de minúsculas por padrão. Ative
`.*` para regex ou `Aa` para ignorar caixa. **Substituir** e **Todas** abrangem a peça atual, inclusive cabeçalho e comentários.
Uma substituição em lote entra no histórico de uma só vez quando o GABC é válido.

Se houver erro de leitura, a última pauta válida fica visível. Clique na
mensagem para ir à linha e à coluna indicadas. Corrija o texto ou use **Reverter**
para descartar apenas o rascunho. Enquanto ele estiver pendente, a pauta fica
bloqueada para edição e o editor impede gravar por engano a versão anterior.

A [decisão de projeto](checklist.md) é continuar usando o GABC na aba
Código. O formato `.notker` só será reconsiderado se surgir uma necessidade concreta.

## Atalhos

| Ação | Atalho |
| --- | --- |
| Nova partitura ou abrir arquivo | `Ctrl+N` ou `Ctrl+O` |
| Localizar ou substituir no GABC | `Ctrl+F` ou `Ctrl+H` |
| Ocorrência seguinte ou anterior | `F3` ou `Shift+F3` |
| Fechar a busca | `Esc` |
| Aplicar o GABC sem aguardar a pausa | `Ctrl+Enter` |
| Salvar no arquivo aberto ou com outro nome | `Ctrl+S` ou `Ctrl+Shift+S` |
| Desfazer ou refazer | `Ctrl+Z` ou `Ctrl+Shift+Z` |
| Selecionar a nota anterior ou seguinte | ← ou → |
| Subir ou descer a nota | ↑ ou ↓ |
| Inserir uma nota na sílaba ou remover a nota selecionada | `Insert` ou `Delete` |
| Abrir o menu Texto na sílaba da nota selecionada | `Ctrl+L` |
| Editar a letra na pauta | `F2` |
| Abrir o menu de contexto | Botão direito ou `Shift+F10` |
| Estender uma seleção | `Shift` + clique ou `Shift+←/→` |
| Acrescentar ou tirar um elemento da seleção | `Ctrl` + clique |
| Selecionar todas as notas ou limpar a seleção | `Ctrl+A` ou `Esc` |
| Copiar, recortar, colar ou duplicar | `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+D` |
| Transpor uma passagem um grau para cima ou para baixo | ↑ ou ↓ com a passagem selecionada |
| Reproduzir a seleção ou a partir da nota atual | Espaço |
| Mover a página ou ampliar junto ao ponteiro | Arraste com o botão central ou use `Ctrl` + roda. No trackpad, dois dedos ou pinça |
| Ampliar, reduzir ou voltar a 100% | `Ctrl++`, `Ctrl+-` ou `Ctrl+0` |

Para inserir notas com o mouse, escolha uma forma em **Neumas simples**.
A prévia verde acompanha a linha ou o espaço mais próximo. Mova o ponteiro
na horizontal para escolher a posição na sequência. A sílaba fica sublinhada
e o canto inferior da mesa indica antes ou depois de qual nota a nova entrará. No *pes*
vertical, aponte para o centro da coluna para inserir entre as duas notas.

Clique para inserir e ouvir a nota. A ferramenta continua ativa para os
próximos cliques. Use `Esc`, o botão direito na pauta ou clique novamente
na forma para voltar à seleção. Para mudar a forma da nota selecionada,
use `Shift` + clique na paleta.

Várias notas inseridas na mesma sílaba se juntam em pes, clivis, torculus e
outros neumas. Para um climacus, use virga e depois inclinatum. Os sinais rítmicos são alternados com um clique. Também é
possível arrastar um item da paleta até a pauta. Soltar fora dela cancela.

**Divisões, claves e quebras.** Escolha uma ferramenta e confira a prévia
antes de clicar. A indicação no canto inferior distingue o interior da sílaba das extremidades.
Para a clave, mova o ponteiro verticalmente para escolher a linha. A posição
escrita das notas é preservada e o som segue a nova clave até a próxima
mudança. As quebras entram entre sílabas: depois da que foi clicada, ou antes,
conforme as Configurações, e sempre depois da barra vizinha. A seta de quebra na margem aparece
só no editor. Para remover um desses sinais, pressione `Esc` e use o botão
direito sobre ele. No início da pauta, só as claves escritas na peça oferecem
essa ação. As repetições automáticas acompanham a última clave escrita.
`Shift` + clique em uma divisão a insere após a nota atual.

**Aba Seleção.** O painel lateral acompanha a nota selecionada. A aba
**Nota** altera forma, ritmo, orientação e ligação à próxima nota. A aba
**Neuma** permite mudar o ataque e a terminação, substituir a figura ou
acrescentar notas. Na troca, as marcas rítmicas seguem a ordem das notas
mantidas e a terminação passa à nova cauda. Os sinais de notas excedentes
são descartados. A aba **Sílaba** abre as anotações e permite
dividir ou unir sílabas simples. Grupos com NABC ficam protegidos contra
divisão e união. Confira os vínculos após mudar o número de notas.

**Passagens.** Arraste a partir de um espaço livre da pauta ou da margem. O
retângulo seleciona o que tocar. Para um trecho que atravesse pautas, clique na
primeira nota e use `Shift` + clique na última.
A barra de seleção mostra as notas incluídas. Uma transposição que exceda
os limites da pauta é rejeitada por inteiro.

A área de transferência é interna ao Notker. Sílabas completas levam letra,
comentários e campos NABC e são coladas após o grupo de destino. Trechos
parciais levam apenas a música. Um fragmento de uma única sílaba entra
imediatamente após a nota de destino. Passe o ponteiro sobre **Colar** para
conferir onde o trecho entrará. A colagem recusa campos NABC incompatíveis.
Recortar ou excluir remove as notas selecionadas e conserva no original a
letra, os comentários, os sinais de pauta e os campos NABC. Confira o resumo
antes de confirmar. Cada operação pode ser desfeita de uma vez.

O disquete salva no arquivo aberto. Os avisos aparecem antes da gravação.

## Notações antigas em NABC

Abra o [estudo de duas camadas](../examples/edicao-06-nabc.gabc). O Notker
desenha Laon acima da pauta e São Galo abaixo da letra. Dê um clique duplo em um neuma
ou abra **Seleção → Transcrição** no painel. Selecione o segmento
da sílaba e a tradição. Clique na paleta para acrescentar um sinal ou use
**Shift + clique** para substituir o campo. Confira a prévia e pressione
**Aplicar NABC**. O GABC da aba Código acompanha a edição.

Na **0.9**, arraste um neuma antigo na pauta para ajustar a altura e o
espaço. Solte para confirmar ou pressione **Esc** para cancelar. Para
ajustes de um passo, dê um clique duplo no sinal e use as setas do menu. Se houver
vários neumas no campo, escolha um deles na prévia ou no seletor.

Em **Letras** e **Pontos**, acrescente, reposicione ou remova sinais do
neuma selecionado. Em **Aparência**, escolha se a centralização de cada
tradição inclui as letras externas. Experimente o [estudo da 0.9](../examples/edicao-09-nabc.gabc)
e siga o [roteiro de edição e comparação Triplex](testes-0.9.md).

A aba **Catálogo** reúne 490 desenhos de São Galo e 495
de Laon. Filtre por família ou código. Em **Letras**, escolha o sinal e
sua posição em torno do neuma selecionado. Se algum campo ficar sem desenho,
clique no aviso do canto inferior para revisá-lo, inclusive em uma camada oculta.

Use **Ajustar alinhamento** para separar um segmento, mover a divisão
entre dois segmentos ou uni-los sem dividir a sílaba. A união intercala
`/` entre campos preenchidos da mesma tradição. Confira o resultado no
[estudo de alinhamento](../examples/edicao-07-nabc.gabc) e siga o
[roteiro da 0.7](testes-0.7.md). O comando `npm run test:nabc`
verifica o catálogo e compara os glifos do estudo com o GregorioTeX.

Em **Aparência → Notações antigas · NABC**, escolha a **Exibição**.

| Opção | Resultado |
| --- | --- |
| Automática (padrão) | Uma tradição acima da pauta ou Triplex quando há duas na peça. |
| Uma linha acima | Exibe a tradição selecionada acima da pauta. |
| Uma linha abaixo | Exibe a tradição selecionada abaixo da letra. |
| Triplex | Mantém cada tradição na posição escolhida, mesmo se a outra estiver ausente. |
| Sem NABC | Oculta as duas linhas e libera o espaço. |

No Triplex, ao mudar uma posição, a outra se ajusta automaticamente. Para
uma linha, escolha São Galo, Laon ou **1ª disponível** na ordem do arquivo.
O GABC não diz a qual tradição pertence o **1º campo**. Em **Automática**, o
Notker compara os códigos da peça com as duas fontes e usa a ordem que deixa
menos campos sem desenho; no empate, São Galo. Se uma peça curta só tiver
códigos comuns às duas, escolha a tradição à mão.
As preferências valem para todas as peças e são salvas localmente.
Trocar a posição ou ocultar linhas preserva o GABC.

As cores e o tamanho são ajustáveis. As fontes [gregall](../public/fonts/gregall-OFL.txt) e
[grelaon](../public/fonts/grelaon-OFL.txt), de Jakub Jelinek, acompanham o editor
sob a licença SIL OFL 1.1. SVG, PNG e PDF usam o mesmo alinhamento da pauta.

Os dois primeiros campos de cada segmento têm edição gráfica. Outros
campos são preservados no código. Uma combinação sem desenho aparece como
`?`. O modelo LaTeX usa as posições escolhidas com GregorioTeX 6.2.
O 6.1 exibe uma única linha acima da pauta e prioriza a superior se as
duas estiverem visíveis. O [roteiro da 0.6](testes-0.6.md) detalha os vínculos
entre segmentos e os testes de reabertura.

## Aparência da partitura

Abra **Aparência** ao lado de **Paletas**. As mudanças aparecem na hora e
valem também para SVG, PNG e PDF. O editor guarda as preferências localmente
para todas as peças, sem gravá-las no GABC. **Restaurar padrão** volta
ao preto sobre branco, com o modo sobre a inicial e sem cabeçalho.

| Controle | Efeito na partitura |
| --- | --- |
| Tamanho da partitura e margens | Recompõem as pautas na largura A4. O zoom só muda a visualização. |
| Inicial, modo e título | Mantêm a inicial no texto ou reservam uma ou duas pautas. O título inclui a parte litúrgica quando disponível. |
| Alinhamento | Usa a vogal, a sílaba inteira ou a primeira letra. No modo vogal, chaves como `{ia}` indicam o trecho a centralizar. |
| Última pauta | Mantém as linhas até a margem, encurta a pauta após a música ou justifica as sílabas. |
| Visibilidade | Permite ocultar as linhas, as claves, as notas e sinais ou o custos. Ocultar as notas preserva o espaço da música. |
| Dimensões e espaços | Ajustam espessura, letra, inicial e espaços entre pautas, texto, sílabas, palavras, neumas e barras. O limiar de hífen regula quando unir sílabas sem traço. |
| Cores | Separam pauta, música, letra, inicial e rubricas. **Aplicar vermelho do Gregorio** altera a pauta, a inicial e as rubricas. |

Em **Fontes**, escolha Greciliae, Gregorio ou Granapadano, inclusive nas
variantes OP. A letra, o título, a capitular e o modo têm seletores independentes.
Em **Dimensões e espaços**, digite os pixels ou use o controle percentual.
Os valores indicam medidas nominais antes da justificação, na página de
920 px a 100% de zoom. A escala geral mostra a distância entre linhas da pauta.

A letra, o título, a capitular e o modo também aceitam as fontes instaladas no
computador, no grupo **Do sistema** de cada seletor. O Notker usa a versão regular
da família e a incorpora no SVG e no PDF. Se a fonte for desinstalada, volta a
padrão. O programa `notker-render` só aceita as fontes distribuídas.

Uma entrelinha da pauta equivale a 100 unidades no SVG. As dimensões da
música seguem as métricas da Greciliae e a letra usa por padrão a
[Latin Modern Roman](../ui/fonts/lmroman10-regular.otf), distribuída sob a
[licença GUST](../public/fonts/GUST-FONT-LICENSE.TXT). O motor mede música e texto
separadamente, preserva as quebras explícitas e distribui o espaço livre da
pauta entre os grupos. A centralização automática usa uma aproximação para
o latim. O painel cobre ajustes visuais do GregorioTeX e não interpreta macros TeX.

## Impressão e PDF vetorial

Use **Ctrl+P** ou **Arquivo → Imprimir ou PDF vetorial**. A prévia começa com a
peça ativa. Escolha A4, A5 ou dimensões personalizadas de 80 a 500 mm,
ajuste a margem e acrescente cabeçalho, rodapé e numeração. A largura do
papel redistribui a música mantendo a escala definida em **Aparência**.
As quebras automáticas respeitam as pautas e a capitular. Para iniciar uma
folha em uma pauta específica, use **Quebras de página**.

É possível reunir a peça aberta e outros arquivos GABC,
mudar a ordem e iniciar cada peça em nova página. A lista e a paginação
valem só enquanto a prévia estiver aberta. Mudar a largura, as margens ou
a lista limpa as quebras manuais. O documento e seu histórico ficam intactos.

Escolha **Imprimir** para abrir o diálogo do sistema ou **PDF vetorial**
para gravar todas as páginas com as fontes incorporadas. A fonte Junicode,
sob [licença SIL OFL 1.1](../public/fonts/Junicode-OFL.txt), complementa as
fontes de texto na impressão, inclusive para ℣ e ℟. Consulte o
[roteiro da 0.5](testes-0.5.md) para reproduzir os testes.
