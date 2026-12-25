# Notker

![Notker](ui/logo-completo.svg)

O Notker abre e salva partituras GABC em UTF-8.
A interface gráfica usa Tauri 2 e Vue. A biblioteca e o programa de terminal
continuam usando apenas a biblioteca padrão do Rust.

> **GLY.** O aplicativo não oferece GLY na versão inicial. A leitura, a gravação e a
> conversão continuam na biblioteca e no terminal como recurso experimental, sem
> compromisso de suporte. Para reativá-las no app, veja `GLY_SUPPORT` em
> [files.rs](src-tauri/src/files.rs). Os roteiros antigos em `docs/testes-*.md` ainda citam GLY.

**[Tutorial](docs/tutorial.md)** · **[Manual](docs/manual.md)**

[Checklist do projeto](docs/checklist.md) · [Teste com usuário](docs/roteiro-usuario.md) · [Sugestões](docs/sugestoes.md) · [Edição com o mouse](docs/edicao-com-mouse.md) · [Exemplo da pauta com Greciliae](docs/pauta-greciliae.png)

[Triplex e testes da 0.9](docs/testes-0.9.md) · [Estudo de sinais NABC](examples/edicao-09-nabc.gabc) · [GABC avançado e testes da 0.8](docs/testes-0.8.md) · [Estudo avançado](examples/edicao-08.gabc) · [Novidades e testes da 0.7](docs/testes-0.7.md) · [Estudo de alinhamento](examples/edicao-07-nabc.gabc) · [NABC e testes da versão 0.6.0](docs/testes-0.6.md) · [Exemplo com São Galo e Laon](examples/edicao-06-nabc.gabc) · [Impressão e testes da 0.5](docs/testes-0.5.md) · [Testes da 0.4](docs/testes-0.4.md) · [Testes da 0.3](docs/testes-0.3.md) · [Peça de teste](examples/edicao-03.gabc) · [Testes da 0.2](docs/testes-0.2.md) · [Peça com NABC](examples/edicao-02-nabc.gabc)

## Editor gráfico

![Interface do editor antes da adoção de Greciliae](docs/editor.png)

Para desenvolver, use Rust 1.91 ou superior, Node.js 22.12 ou superior e os
[pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/) para
seu sistema. No Linux, a compilação requer os pacotes de desenvolvimento do
GTK 3, WebKitGTK 4.1 e D-Bus. No Fedora, instale-os com

```sh
sudo dnf install gtk3-devel webkit2gtk4.1-devel dbus-devel
```

Na raiz do projeto, execute `cargo run` para abrir o editor. O Cargo instala
as dependências da interface com `npm ci` se o Vite estiver ausente, compila
o Vue e incorpora a interface ao executável. Depois de alterar as dependências
do frontend, execute `npm ci` para sincronizá-las.

Para apenas compilar, use `cargo build` ou `cargo build --release`. No Linux,
os executáveis ficam em `target/debug/notker-desktop` e
`target/release/notker-desktop`, respectivamente.

Para desenvolver com recarga automática, use `npm ci` e `npm run tauri dev`.
Esse modo inicia o Vite e a janela nativa. A página do Vite sozinha não tem
acesso aos comandos Rust.

### Gerar instaladores

`npx tauri build` gera os pacotes do sistema em uso, em `target/release/bundle`:
`.deb`, `.rpm` e AppImage no Linux ou o instalador NSIS no Windows. Em parte das
distribuições, o AppImage exige `NO_STRIP=true`. No GitHub, o fluxo
[instaladores](.github/workflows/instaladores.yml) faz o mesmo ao receber uma tag `v*`
ou quando iniciado manualmente. O [fluxo de testes](.github/workflows/testes.yml) roda a cada envio.
macOS ainda não é gerado nem testado.

### Manter a documentação em dia

O [tutorial](docs/tutorial.md) e o [manual](docs/manual.md) também aparecem no app, em
**Ajuda**, ao lado da pauta. Os textos são incorporados na compilação.

`npm run test:docs` falha se eles citarem um menu, controle, atalho, arquivo ou seção que
não existe, com a linha e uma sugestão. Neles, **negrito** é sempre um nome da interface;
para ênfase, use *itálico*. O que só interessa a quem lê no repositório fica entre
`<!-- só no repositório -->` e `<!-- fim -->`. O teste não confere explicações nem imagens.

Depois de mudar a aparência, execute `cargo build --release` e `npm run docs:imagens` para
refazer as capturas (Linux). O comando para se um botão usado nelas tiver sumido.

### Instalar no Linux a partir do código

`./tools/instalar-linux.sh` instala o app para o usuário atual e associa os
arquivos `.gabc` e `.nabc`.

### GregoBase

Abra a busca na tela inicial ou em **Arquivo → Buscar no GregoBase**. O app
baixa a base do dia de
[gregobase.net/downloads](https://gregobase.net/downloads/) e guarda as três
últimas cópias, usadas quando não há conexão ou o site está fora do ar. Cada
resultado mostra a primeira pauta, e um selo com um neuma indica os cantos com NABC.

### Menus e busca de ações

Os menus **Arquivo**, **Editar**, **Inserir**, **Exibir**, **Ouvir** e **Ajuda**
reúnem os comandos do editor. `Ctrl+Shift+P` abre a busca de ações: digite parte
do nome, escolha com ↑ ↓ e confirme com `Enter`. `Ctrl+S` grava no
arquivo aberto; `Ctrl+Shift+S` e o menu **Arquivo** permitem outro nome.

### Primeiros passos

O editor abre com uma partitura nova, ou com o arquivo recebido na linha de
comando. Passe o ponteiro sobre uma nota para ver a altura, o neuma
e a sílaba no canto inferior da mesa. Arraste para cima ou para baixo, um grau por linha
ou espaço. A prévia verde recompõe o neuma sem mover a pauta. Solte para
ouvir a nova altura e confirmar a edição. Use `Ctrl+Z` para desfazê-la.
Um clique simples seleciona a nota para edição com ↑ ou ↓.

Para cancelar o arrasto, use `Esc`, o botão direito ou volte à altura
inicial. Soltar fora dos limites de altura também cancela a mudança.
Se estiver inserindo notas, pressione `Esc` antes de arrastar.

Clique em uma sílaba ou pressione `F2` para escrever na própria pauta.
Confirme com `Enter`, cancele com `Esc` ou avance com hífen ou espaço.
Para editar várias sílabas em conjunto, abra **Texto**. Cada
campo corresponde a um grupo da partitura. As notas da sílaba ativa aparecem
acima dos campos. Digite `-` para avançar na mesma palavra ou pressione
`Espaço` para começar outra. Na última sílaba, as duas teclas criam um campo novo sem notas.
Use `Ctrl+←` e `Ctrl+→` para navegar sem alterar a divisão das palavras.
A opção **Unir à sílaba anterior** define onde a palavra continua.

Para preencher vários grupos, clique no primeiro campo, escolha **Colar trecho**
e digite, por exemplo, `A-ve ma-ris stel-la`. Separe sílabas por hífen e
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

### Recursos do resumo GABC

Abra [resumo-gabc.gabc](examples/resumo-gabc.gabc) para experimentar os exemplos
do [resumo do Gregorio](https://gregorio-project.github.io/gabc/summary-gabc.pdf).
Use o modo **Dividido** para acompanhar as alterações no código GABC.

| Onde editar | Como usar |
| --- | --- |
| Paleta | Escolha uma forma, clave, divisão, acidente ou custos. Aponte para a posição desejada na pauta e clique. As divisões complementares incluem a vírgula e as barras dominicanas 1, 2, 3 e 6. |
| Botão direito → Nota | Alterne mora e episemas. Em **Marcas da nota**, alterne mora dupla, *cavum*, *linea cava* e sinais de `r1` a `r5`. Para escrever `gr0r2`, use **Linea cava** e **Acento inv.** em um punctum na posição `g`. |
| Nota → Polifonia e arcos | Para obter `{fr}hr`, selecione um punctum em `h` e escolha `f` para a segunda voz. Para um arco ou uma chave, informe o comprimento em mm ou desmarque **Comprimento fixo** e escolha a nota final. Remova o arco pela nota inicial. |
| Botão direito → Neuma | Mude a terminação ou aplique um dos 19 modelos. O modelo substitui a nota clicada e transpõe os intervalos a partir dela. As demais notas e os campos NABC continuam no segmento. |
| Letra na pauta (`F2`) ou **Texto** | Selecione um trecho para alternar negrito, itálico, cor, sublinhado ou versalete. Sem seleção, a formatação vale para toda a sílaba. Insira ℣, ℟, Ⱥ, œ́, ǽ, † e ∗ com os botões da mesma barra. |

O teste `npm run test:summary` verifica a reabertura do GABC e compara a estrutura
musical de cada sílaba com a saída `dump` do Gregorio. Também confere a projeção
da pauta e gera `target/summary/notker.pdf` e `target/summary/gregorio.pdf` para
inspeção visual. Requer Gregorio, LuaLaTeX com GregorioTeX, Pillow, Ghostscript e
Poppler. A justificação, os contornos dos arcos e a tipografia podem variar
entre as duas saídas.

### Aparência da interface

A interface usa o [Parchment Design](https://github.com/AISCGre-BR/parchment-design),
linguagem visual compartilhada com o Mocquereau. As ferramentas são ícones: passe
o ponteiro para ver o nome e o atalho. Em **Editar → Configurações** (`Ctrl+,`), escolha o tema **Pergaminho**
(claro), **Vigília** (escuro) ou **Automático**, que segue o sistema. A folha
continua branca nos dois, porque suas cores são as da gravura exportada.

Cores, medidas e componentes `sc-` vêm do pacote; [ui/style.css](ui/style.css)
acrescenta só o que é próprio do editor. Use os tokens (`var(--ink)`,
`var(--surface)`…) em vez de cores fixas. As fontes Source Sans 3 e Source Serif 4
vão embutidas, sob licença SIL OFL 1.1
([Sans](public/fonts/SourceSans3-OFL.txt), [Serif](public/fonts/SourceSerif4-OFL.txt)).

### GABC avançado (0.8)

O botão **Metadados** edita o cabeçalho da peça. No menu de contexto da
sílaba, **Tradução e texto auxiliar** insere traduções, textos acima da
pauta e áreas sem quebra; na nota, **Gravura avançada** dá acesso a
sinais corais, linhas suplementares fixas e espaços personalizados.
As anotações são gravadas em GABC e entram nas exportações do
renderizador próprio.

Use **Teclado** (Ctrl+K) para inserir sucessivamente as posições GABC
após a nota selecionada. **Editar → Configurações → Atalhos** configura as
nove ações principais. **Ctrl+Espaço** abre sugestões no editor de código;
**Ctrl+F/H** oferece regex e busca sem distinção de caixa. Há uma cópia
de recuperação local para alterações não salvas e rascunhos inválidos,
sem modificar o arquivo original.

Veja o [roteiro da versão 0.8](docs/testes-0.8.md), os limites das diretivas
gráficas e o comando `npm run test:advanced` para comparação com GregorioTeX.

### Código GABC

Em **Código**, edite o GABC da peça. **Dividido** mostra a pauta ao lado do
mesmo texto. Após 400 ms sem digitar, o editor aplica o texto válido. Para
aplicar imediatamente, use **Aplicar** ou `Ctrl+Enter`. Editar a pauta atualiza
o código. As duas formas de edição compartilham o histórico.

Clique em uma nota da pauta para localizar sua grafia completa no GABC.
Em `Ky(gh_)`, tanto o `h` quanto o episema `_` apontam para a segunda nota.
Clique na letra para localizar a primeira nota da sílaba ou selecione o texto
da sílaba para marcar todas as suas notas. Você também pode selecionar uma
passagem em qualquer painel. Os campos NABC não contam como notas.

A busca é literal e distingue maiúsculas de minúsculas por padrão. Ative
`.*` para regex ou `Aa` para ignorar caixa. **Substituir** e **Todas** abrangem a peça atual, inclusive cabeçalho e comentários.
Uma substituição em lote entra no histórico de uma só vez quando o GABC é válido.

Se houver erro de leitura, a última pauta válida fica visível. Clique na
mensagem para ir à linha e à coluna indicadas. Corrija o texto ou use **Reverter**
para descartar apenas o rascunho. Enquanto ele estiver pendente, a pauta fica
bloqueada para edição e o editor impede gravar por engano a versão anterior.

A [decisão de projeto](docs/checklist.md) é continuar usando o GABC na aba
Código. O formato `.notker` só será reconsiderado se surgir uma necessidade concreta.

### Atalhos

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
| Selecionar todas as notas ou limpar a seleção | `Ctrl+A` ou `Esc` |
| Copiar, recortar, colar ou duplicar | `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+D` |
| Transpor uma passagem um grau para cima ou para baixo | ↑ ou ↓ com a passagem selecionada |
| Reproduzir a seleção ou a partir da nota atual | Espaço |
| Mover a página ou ampliar junto ao ponteiro | Arraste com o botão central ou use `Ctrl` + roda |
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
mudança. Insira quebras entre sílabas. A seta de quebra na margem aparece
só no editor. Para remover um desses sinais, pressione `Esc` e use o botão
direito sobre ele. No início da pauta, só as claves escritas na peça oferecem
essa ação. As repetições automáticas acompanham a última clave escrita.
`Shift` + clique em uma divisão a insere após a nota atual.

**Menu de contexto.** Clique com o botão direito sobre uma nota. A aba
**Nota** altera forma, ritmo, orientação e ligação à próxima nota. A aba
**Neuma** permite mudar o ataque e a terminação, substituir a figura ou
acrescentar notas. Na troca, as marcas rítmicas seguem a ordem das notas
mantidas e a terminação passa à nova cauda. Os sinais de notas excedentes
são descartados. A aba **Sílaba** edita a letra e os comentários e permite
dividir ou unir sílabas simples. Grupos com NABC ficam protegidos contra
divisão e união. Confira os vínculos após mudar o número de notas.

**Passagens.** Arraste a partir de um espaço livre da pauta ou da margem.
Para atravessar pautas, aproxime o ponteiro da borda da área de trabalho.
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

### Como a interface funciona

O [aplicativo Tauri](src-tauri/src/main.rs) é um pacote Cargo separado.
O [editor em Rust](src-tauri/src/editor.rs) mantém um `music::Document` e o
histórico das últimas 100 alterações. Cada [operação musical](src-tauri/src/edit.rs)
modifica os eventos de uma peça. Desfazer e refazer recuperam versões do modelo.
Na vista **Partitura**, essas operações não geram GABC nem passam
pelos parsers.

O editor e o terminal usam a [mesma leitura e gravação](src/document.rs).
Uma `Revision` reúne o documento musical e a grafia da entrada. As versões
do histórico compartilham essa grafia. Ao salvar no formato de origem,
o escritor tenta manter a disposição original e relê o resultado para conferir
se ele corresponde ao modelo editado. Se for necessário reformatar, o Notker
emite um aviso. Ao salvar em outro formato, o escritor recebe o mesmo modelo.

A [projeção](render/src/projection.rs) envia ao Vue os símbolos necessários para
[distribuir as sílabas](ui/layout.ts) e [desenhar a pauta em SVG](ui/Sheet.vue).
O editor usa a [Greciliae 6.1.0](ui/fonts/greciliae.ttf), distribuída com a
[licença SIL OFL 1.1](public/fonts/Greciliae-OFL.txt). As métricas e os códigos
dos caracteres ficam em [ui/greciliae.ts](ui/greciliae.ts). Cada nota conserva
seu índice de edição, inclusive quando a fonte desenha um neuma com um único
caractere. O editor não precisa instalar o Gregorio ou o TeX.

Veja também a [comparação dos três caminhos de renderização](docs/renderizacao.md),
com medições locais e uma [comparação visual das três saídas](docs/comparar.html).

A prévia é uma representação de trabalho. Neumas complexos e sinais especiais
podem aparecer simplificados. A reprodução sintetizada serve para conferir a sequência melódica.
Usa andamento regular e prolonga notas com mora, sem interpretar todos os
acidentes ou as nuances rítmicas do canto.

### Notações antigas em NABC

Abra o [estudo de duas camadas](examples/edicao-06-nabc.gabc). O Notker
desenha Laon acima da pauta e São Galo abaixo da letra. Clique em um neuma
ou use o botão direito em uma nota e escolha **NABC**. Selecione o segmento
da sílaba e a tradição. Clique na paleta para acrescentar um sinal ou use
**Shift + clique** para substituir o campo. Confira a prévia e pressione
**Aplicar NABC**. O GABC da aba Código acompanha a edição.

Na **0.9**, arraste um neuma antigo na pauta para ajustar a altura e o
espaço. Solte para confirmar ou pressione **Esc** para cancelar. Para
ajustes de um passo, clique no sinal e use as setas do menu. Se houver
vários neumas no campo, escolha um deles na prévia ou no seletor.

Em **Letras** e **Pontos**, acrescente, reposicione ou remova sinais do
neuma selecionado. Em **Aparência**, escolha se a centralização de cada
tradição inclui as letras externas. Experimente o [estudo da 0.9](examples/edicao-09-nabc.gabc)
e siga o [roteiro de edição e comparação Triplex](docs/testes-0.9.md).

A aba **Catálogo** reúne 490 desenhos de São Galo e 495
de Laon. Filtre por família ou código. Em **Letras**, escolha o sinal e
sua posição em torno do neuma selecionado. Se algum campo ficar sem desenho,
clique no aviso do canto inferior para revisá-lo, inclusive em uma camada oculta.

Use **Ajustar alinhamento** para separar um segmento, mover a divisão
entre dois segmentos ou uni-los sem dividir a sílaba. A união intercala
`/` entre campos preenchidos da mesma tradição. Confira o resultado no
[estudo de alinhamento](examples/edicao-07-nabc.gabc) e siga o
[roteiro da 0.7](docs/testes-0.7.md). O comando `npm run test:nabc`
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

As cores e o tamanho são ajustáveis. As fontes [gregall](public/fonts/gregall-OFL.txt) e
[grelaon](public/fonts/grelaon-OFL.txt), de Jakub Jelinek, acompanham o editor
sob a licença SIL OFL 1.1. SVG, PNG e PDF usam o mesmo alinhamento da pauta.

Os dois primeiros campos de cada segmento têm edição gráfica. Outros
campos são preservados no código. Uma combinação sem desenho aparece como
`?`. O modelo LaTeX usa as posições escolhidas com GregorioTeX 6.2.
O 6.1 exibe uma única linha acima da pauta e prioriza a superior se as
duas estiverem visíveis. O [roteiro da 0.6](docs/testes-0.6.md) detalha os vínculos
entre segmentos e os testes de reabertura.

## Uso no terminal

Na raiz do projeto, com Rust 1.91 ou superior e Cargo, escolha a operação
pelas extensões de entrada e saída.

| Operação | Comando |
| --- | --- |
| Regravar GLY | `cargo run -p notker -- canto.gly copia.gly` |
| Salvar GLY como GABC | `cargo run -p notker -- canto.gly canto.gabc` |
| Regravar GABC | `cargo run -p notker -- canto.gabc copia.gabc` |
| Salvar GABC como GLY | `cargo run -p notker -- canto.gabc canto.gly` |

Também é possível usar `-o` ou `--output` antes do destino. Sem destino, o
Notker salva no outro formato na mesma pasta e mantém o nome base.
O destino deve ser diferente da entrada.

**Um destino individual existente é substituído** após a escrita
do arquivo temporário. O original é preservado. Avisos saem em stderr.
Erros de leitura, estrutura ou escrita encerram o programa com código diferente de zero.

Para gerar o executável otimizado, use `cargo build -p notker --release`. Para consultar as
opções, execute `target/release/notker --help`.

## Renderizador separado

O [notker-render](render/src/lib.rs) desenha uma peça como um único elemento
`<svg>`, sem interface gráfica nem dependências externas. Ele funciona como
biblioteca Rust, programa de terminal e módulo WebAssembly.

```sh
cargo run -p notker-render -- canto.gabc -o canto.svg
cargo run -p notker-render -- canto.gabc -o canto.svg --set scale=120 --set title=true
cargo run -p notker-render -- canto.gabc -o canto.svg --embed-fonts ui/fonts --background
```

As opções de `--set` têm os nomes e os limites de [ui/engraving.ts](ui/engraving.ts).
Use `--help` para ver as demais opções.

As notas são caracteres das fontes musicais. Por padrão, o SVG só cita as fontes
e quem o exibe precisa tê-las. `--list-fonts` mostra quais são. `--embed-fonts`
produz um arquivo independente, com mais de 1 MB.

Em Rust, use `notker_render::render(score, &Options::default())`. Para a web, compile
com o alvo `wasm32-unknown-unknown` do `rustup`:

```sh
cargo build -p notker-wasm --profile wasm --target wasm32-unknown-unknown
```

O módulo fica em `target/wasm32-unknown-unknown/wasm/notker_wasm.wasm`.
[notker-render.js](wasm/notker-render.js) o carrega e busca as fontes de cada peça.
Insira o resultado diretamente no HTML, pois um SVG dentro de `<img>` não enxerga
as fontes da página. Veja o [exemplo](wasm/exemplo.html), que precisa de um
servidor local, como `python3 -m http.server` na raiz do projeto.

O editor ainda usa o próprio layout em TypeScript. Enquanto os dois existirem,
`npm run test:render` confere se produzem o mesmo desenho. Ao mudar as fontes de
texto, execute `python3 tools/text-metrics.py` para atualizar as larguras.

## Modelo musical em Rust

O [documento musical](src/music.rs) contém os dados da partitura e pode ser
editado mesmo depois de liberar o texto original. O leitor depende apenas
do formato de entrada. O escritor depende apenas do formato escolhido ao salvar.

| Operação na biblioteca | Função |
| --- | --- |
| Abrir com a grafia da entrada | `Revision::parse(format, text)?` |
| Salvar a versão atual | `revision.write(format)?` |
| Ler apenas o modelo musical | `Format::Gabc.parse(text)?` ou `Format::Gly.parse(text)?` |
| Percorrer e editar peças | `document.scores_mut()` |
| Gravar diretamente do modelo | `Format::Gabc.write(&document)?` ou `Format::Gly.write(&document)?` |

Os tipos `Revision` e `Format` ficam em `notker::document`. O resultado da
gravação reúne os textos em `files` e os avisos em `warnings`. Ao salvar
uma coleção em GABC, cada peça ocupa uma posição de `files`.

### Como editar uma nota

O [exemplo executável](examples/edit.rs) altera a segunda nota de `Ky(gh)`
para `f` e imprime a partitura nos dois formatos. Execute com
`cargo run -p notker --example edit`.

```rust
use notker::document::{Format, Revision};
use notker::music::StaffPosition;

let mut revision = Revision::parse(Format::Gabc, "%%\n(c4) Ky(gh)ri(g)e(f.) (::)").unwrap();
let score = revision.document.scores_mut().next().unwrap();
let note = score.notes_mut().nth(1).unwrap();
note.position = StaffPosition::from_letter('f').unwrap();

let saved = revision.write(Format::Gabc).unwrap();
assert!(saved.files[0].contains("Ky(gf)"));
```

### Organização da partitura

- Cada `Comment` armazena o texto e a linha de origem. Ele pertence ao
  documento, à peça ou ao grupo musical. Essa associação acompanha as
  edições e as mudanças de posição na pauta.
- Um `Document` mantém cabeçalhos de documento, rubricas e peças em ordem.
- Um `Score` contém cabeçalhos repetíveis, grupos e eventuais sílabas sem música.
- Um `Group` associa texto opcional a segmentos. Uma clave isolada, uma barra
  e um grupo vazio têm lugar próprio, mesmo sem notas. A fronteira anterior
  indica se a palavra continua, se muda ou se há uma nova linha de letra.
- Um `Segment` reúne eventos ordenados e os campos NABC correspondentes.
  O cabeçalho `nabc-lines` define quando recomeça a notação quadrada.
- Um [`Event`](src/music/event.rs) representa uma nota, clave, alteração,
  divisão, espaço, quebra, custos, diretiva ou trecho ainda sem interpretação.
  Uma nota tem posição, forma, ataque e sinais ordenados.

O [parser musical](src/music/parser.rs) é compartilhado pelos dois formatos.
`score.notes()` percorre as notas escritas. Abreviações como `gvv` são uma
única forma escrita, a bivirga. `score.notes_with_pitch()` calcula a classe
diatônica a partir da clave primária explícita. Antes da primeira clave,
a altura fica indeterminada. O cálculo não aplica alterações nem atribui oitava.

A [classificação de neumas](src/music/neume.rs) é calculada por
`segment.neumes()` sobre sequências contíguas de notas. Assim a alteração
de `gh` para `gf` muda o resultado de `Pes` para `Clivis` sem manter uma
segunda cópia das notas. A classificação cobre padrões simples. Sequências
mais complexas podem resultar em `Other`.

Para desenhar a peça, `score.engraving()` agrupa os eventos em
[glifos](src/music/glyph.rs) e [elementos](src/music/element.rs) por grupo
musical. Assim, a próxima altura diferente pode determinar a orientação de
um *oriscus* mesmo em outra sílaba. Para um trecho isolado, use
`segment.elements()`. As duas operações referenciam os eventos originais
e recalculam as figuras após uma edição.

Em `ghgf`, há um *torculus* e um *punctum* em dois elementos. Com a
terminação diminuta, `ghgf~` forma um único *torculus liquescens*.
Em `hvGF`, a *virga* e as duas notas inclinadas ficam no mesmo elemento.
A [fusão automática](src/music/fusion.rs) em `@[ghg]` produz o mesmo
agrupamento que `g@hg`. O editor preserva a escrita escolhida pelo músico.
Abra o [Estudo de glifos](examples/glifos.gabc) para explorar as variantes
ou consulte a [prévia da pauta](docs/estudo-glifos.png).

## Leitura e gravação de GLY (experimental)

O [parser GLY](src/gly/parser.rs) reconhece cabeçalhos, música, letra,
comentários, rubricas e várias peças no mesmo documento. O
[escritor](src/gly/writer.rs) recompõe as linhas a partir do modelo. Sem
edições, preserva a formatação, os comentários e os finais de linha.

### Alinhamento da letra e gravação em GABC

O [leitor de música](src/conversion/from_gly.rs) alinha as sílabas e os grupos musicais na
ordem em que aparecem dentro de cada peça. Música e letra podem vir em blocos
ou intercaladas. Para evitar ambiguidades, use `\m` e `\l` em linhas individuais,
ou `\music` e `\lyrics` para iniciar blocos. Escreva `A -- men` com espaços em
torno de `--`. Uma quebra de linha na letra termina a palavra.

Para uma coleção, `cargo run -p notker -- livro.gly canto.gabc` gera `canto_1.gabc`,
`canto_2.gabc` e assim por diante. A numeração segue a ordem das peças
não vazias, inclusive aquelas que contêm só cabeçalhos. Se algum desses
nomes já existir, o Notker interrompe a operação antes de iniciar a gravação.

O Notker emite avisos nas seguintes situações.

- Cabeçalhos de documento (`\header`) e rubricas (`\markup`) ficam no GLY.
- Campos de peça desconhecidos e sílabas excedentes ficam em comentários GABC.
- Os campos NABC seguem com a música, sem validação dos neumas adiastemáticos.

Um comentário no fim de uma linha de música ou letra acompanha o último
grupo daquela linha, após o alinhamento. Ao salvar uma coleção em GABC, os
comentários gerais vão para o primeiro arquivo. Os demais seguem com cada peça.

## Leitura e gravação de GABC

O [parser](src/gabc/parser.rs) separa cabeçalhos, sílabas, limites de palavra e
campos musicais, incluindo os campos vazios de NABC. O [escritor](src/gabc/writer.rs)
reconstrói o arquivo a partir desses dados. A formatação original fica associada
aos elementos da partitura, incluindo comentários, espaços e finais de linha.
Sem edições, a regravação preserva os bytes originais.

Exemplo de edição pela biblioteca Rust

```rust
use notker::gabc;

let mut score = gabc::parse("%%\n(c4) Ky(gh)% guardar\nri(g)e(h)").unwrap();
score.groups[1].fields[0] = "gf";
assert_eq!(gabc::write(&score), "%%\n(c4) Ky(gf)% guardar\nri(g)e(h)");
```

Esse exemplo altera o campo de texto diretamente. Para editar posições,
formas e sinais individuais, use o modelo musical descrito acima.

## Exportação para GLY (experimental)

Entrada GABC

```text
name: Amen;
%%
(c4) A(ghg)men.(f.g.) (::)
```

Saída GLY

```text
\score
name: Amen
\m c4 ghg f.g. ::
\l A -- men. !
```

A linha `\m` contém os grupos musicais e `\l` contém a letra. O separador
`--` une sílabas da mesma palavra. A clave isolada `c4` não consome sílaba.
O `!` reserva uma posição sem texto para a barra final. Como prefixo, ele
permite, por exemplo, associar `!V.` a uma divisão.

### Compatibilidade

Ao salvar em GLY, os comentários do cabeçalho ficam no início da peça.
Os comentários dos grupos encerram a linha de música correspondente.
A letra pode continuar na mesma linha para preservar a união entre sílabas.

O escritor em [src/conversion/to_gly.rs](src/conversion/to_gly.rs) segue o leitor GLY local
na versão 0.1.0.dev. A conversão continua com aviso nos seguintes casos.

- **NABC** — mantém `nabc-lines`, os segmentos e os campos vazios. O conversor
  preserva também as grafias que a interface ainda não desenha.
- **Cabeçalhos** — mantém campos repetidos e desconhecidos. O conversor Ruby
  padrão pode transformar campos desconhecidos em comentários ao voltar para
  GABC. Para mantê-los ativos, use `comment_headers: false` nesse conversor.
- **Conteúdo multilinha** — reúne as linhas de um mesmo campo ou grupo com espaços.
- **Literais reservados** — usa as formas de largura cheia `％` e `＿` para
  porcentagem literal e sublinhado na letra. Também troca `%` por `％` em
  cabeçalhos e música, e `)` por `）` dentro de grupos que precisam de parênteses
  no GLY. Essas substituições alteram os caracteres originais e podem afetar
  comandos TeX.
- **Texto em clave isolada** — guarda o texto em um comentário GLY quando o
  leitor ignoraria a sílaba. Isso evita deslocar a letra seguinte.

## Verificação

```sh
cargo test -p notker
cargo clippy -p notker --all-targets -- -D warnings
```

Para verificar também a interface, com as dependências do editor instaladas,
execute

```sh
npm run build
npm run test:drag
npm run test:print
cargo test -p notker-desktop
cargo clippy -p notker-desktop --all-targets -- -D warnings
```

O [teste de interação](tests/drag.mjs) monta o editor Vue sem janela com
partituras projetadas pelo Rust. Simula o ponteiro, a ponte Tauri e o áudio
para verificar arrasto, inserção, menus, passagens, edição de sílabas e
sincronização da seleção. O teste usa as posições calculadas pelo leitor Rust
e confere também a busca e o tratamento de erros no painel GABC.
Os testes Rust também editam os dois exemplos do [roteiro manual](docs/testes-0.2.md),
desfazem e refazem a mudança de altura e conferem a reabertura em GABC e GLY.
Para incluir a comparação visual com o Gregorio e a compilação da exportação
personalizada em LaTeX, execute [`npm run test:visual`](#exportação-e-comparação-visual).

Para comparar as decisões de agrupamento com o Gregorio 6.2.0, execute o
[teste de gravura](tests/engraving.rs). Ele confronta a saída `dump` com os
elementos, tipos de glifo, alturas, ataques, terminações e algumas formas
especiais por sílaba. O teste de repertório usa também as cinco partituras
em `reference/gregorio/gregorio-6.2.0/`. O comando `cargo test -p notker` já verifica
exemplos locais sem o Gregorio.

```sh
GREGORIO=/caminho/para/gregorio cargo test -p notker --test engraving -- --include-ignored
```

O teste opcional [tests/reference.rb](tests/reference.rb) requer Ruby, as cópias
locais de GLY e dos exemplos em `reference/gregorio/`, e o Gregorio 6.2.0. Compara cada
GABC e GLY regravado com a entrada byte a byte. Confere as saídas GLY → GABC
com as referências locais, incluindo uma coleção de quatro peças. Nessa
comparação, desconta os comentários que o leitor Ruby descarta e aceita espaço
ou quebra de linha entre palavras. Os [testes de comentários](tests/comments.rs)
verificam a preservação e a posição das anotações. O teste Ruby também compara os
tokens dos exemplos GLY e as saídas `dump` e `gtex` das peças do Gregorio antes
e depois da conversão GABC → GLY → GABC. Ignora o hash dos arquivos no GTeX.

```sh
cargo build -p notker
GREGORIO=/caminho/para/gregorio ruby tests/reference.rb
```

### Aparência da partitura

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
[Latin Modern Roman](ui/fonts/lmroman10-regular.otf), distribuída sob a
[licença GUST](public/fonts/GUST-FONT-LICENSE.TXT). O motor mede música e texto
separadamente, preserva as quebras explícitas e distribui o espaço livre da
pauta entre os grupos. A centralização automática usa uma aproximação para
o latim. O painel cobre ajustes visuais do GregorioTeX e não interpreta macros TeX.

### Impressão e PDF vetorial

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
sob [licença SIL OFL 1.1](public/fonts/Junicode-OFL.txt), complementa as
fontes de texto na impressão, inclusive para ℣ e ℟. Consulte o
[roteiro da 0.5](docs/testes-0.5.md) para reproduzir os testes.

### Exportação e comparação visual

No editor, abra o menu **Arquivo** e escolha **Exportar em SVG**, **PNG** ou
**PDF contínuo (imagem)**. A exportação usa a peça ativa com as edições atuais, independentemente
do zoom. Não marca o documento como salvo. O SVG incorpora as fontes escolhidas. O PNG
tem 1840 pixels de largura e o PDF usa a mesma resolução em uma página contínua
com largura de A4. Para preservar os vetores, escolha SVG ou o PDF vetorial da prévia.

Para comparar a peça ativa com o Gregorio, escolha **Arquivo → Exportar em
LaTeX + GABC** e indique uma pasta nova. O editor grava a peça atual em
`partitura.gabc` e as configurações de **Aparência** em comandos editáveis
no `main.tex`. As fontes escolhidas precisam estar disponíveis no LuaLaTeX.
Na pasta exportada, execute os três comandos abaixo.

```sh
gregorio -o partitura.gtex partitura.gabc
lualatex main.tex
lualatex main.tex
```

Compare `main.pdf` com o PDF do Notker. Repita os três comandos após alterar
o GABC. Se editar apenas o `main.tex`, repita as duas chamadas do LuaLaTeX.

O modelo aplica as margens em A4, as fontes, as cores, o título, a capitular,
o modo, a visibilidade dos elementos, o alinhamento das sílabas e a última
pauta. A escala e a espessura usam os valores inteiros do GregorioTeX. Os
espaçamentos e o limiar do hífen são aproximações e as quebras podem mudar.
Desativar o custos suprime os automáticos e mantém os explícitos do GABC.
O recorte da última pauta e a reserva de espaço para notas ocultas usam
recursos da versão 6.2. Na 6.1, a última pauta curta fica inteira e sem
justificação, e ocultar as notas pode redistribuir a letra.

Os sete exemplos CC0 em `tests/visual/scores` vieram da tabela
`gregobase_chants` da cópia de [GregoBase](https://gregobase.net/downloads/)
em `reference/scribio-main/test/gregobase-test/grego.json`. Os arquivos usam o
ID original, o incipit e o modo, com a melodia do campo GABC. O teste funciona
sem a cópia completa.

Requer as dependências do editor, Python 3 com Pillow, PyGObject, Pycairo e
librsvg 2.52+ e Fontconfig. Para gerar as referências do
Gregorio, instale também Gregorio, LuaLaTeX com gregoriotex e pdftoppm (Poppler).

```sh
npm run test:visual
xdg-open target/visual/index.html
```

O relatório mostra os dois resultados lado a lado e permite abrir os PDFs do
Gregorio e os SVGs do Notker. O teste usa a projeção Rust do editor e o
componente Vue de exportação. No ambiente sem janela, as medidas de texto
vêm do FreeType via Pillow e o SVG é rasterizado pelo librsvg. Pode haver
diferenças em relação ao WebKit e entre versões das bibliotecas de fontes.

A comparação automática verifica os pixels do Notker contra
`tests/visual/expected`. Se as dimensões coincidirem, uma divergência produz
`target/visual/<id>-diff.png`. Para os exemplos de uma página, o teste também
compara o número de linhas da pauta e sua posição vertical com o Gregorio.
O limite de desvio é meia entrelinha. Para o espaçamento horizontal, o teste
compara a distribuição da tinta da notação ao longo de cada pauta, excluindo
as linhas. A distância média entre as distribuições deve ficar em até uma
entrelinha e meia. A posição de cada sinal e a hifenização ainda exigem
revisão visual. O teste verifica ainda os
limites dos controles, a preservação dos índices das notas e as opções de
exportação em SVG. Para testar só o Notker, rode
`npm run test:visual -- --check-only`. Após revisar uma mudança intencional,
rode `npm run test:visual -- --update` para renovar as imagens esperadas.

### Dominus dixit e busca local no GregoBase

O teste usa o [Aleluia Triplex](https://gregobase.net/chant/16312), com uma
linha de São Galo, e o [introito de Solesmes](https://gregobase.net/chant/1175),
sem NABC. Os GABC estão em `tests/dominus-dixit` e dispensam acesso à rede.
O teste requer as dependências de impressão, Gregorio, LuaLaTeX com
GregorioTeX, Poppler (pdftoppm e pdftohtml), Ghostscript e Pillow.

```sh
npm run test:dominus
```

Em `target/dominus-dixit`, cada peça recebe os PDFs, PNGs e dados de
diagramação. O arquivo `medidas.json` registra a altura da área impressa e o
topo das pautas em milímetros. O teste verifica os índices das notas, os campos
NABC e a sequência de glifos gregall enviada pelo LuaLaTeX para a página
contra a extraída do PDF do Notker. A posição de cada sinal exige revisão visual.

Para procurar outras peças, o primeiro comando baixa o [JSON do GregoBase](https://gregobase.net/downloads/),
confere o SHA-256 do índice e grava `target/gregobase.json.gz`. Os demais
consultam arquivos locais. A opção `--check` confere a música das duas peças
acima, desconsiderando diferenças de espaços e quebras de linha.

```sh
python3 tools/gregobase.py --download
python3 tools/gregobase.py "Dominus dixit" --nabc --check
python3 tools/gregobase.py --file reference/scribio-main/test/gregobase-test/grego.json --check
```

### Comparação de glifos com o Gregorio

Os testes que comparam o editor com o renderizador em Rust não percebem um neuma
que falta nos dois. Este comando extrai do GregoBase os grupos musicais distintos, cerca
de 36 mil, e confere se o Notker escolhe os mesmos glifos que o Gregorio instalado:

```sh
python3 tools/gregobase.py --download
npm run test:gregorio
```

As divergências saem agrupadas por tipo, das mais usadas às mais raras, com exemplos.
A lista completa fica em `target/comparar-gregorio.json`. O comando termina com erro
se menos de 99,93% dos usos forem iguais. O que resta são sobretudo ligações com `@`
e hastes de virga. Ele não roda no GitHub, porque depende da base baixada, e não compara
posições, pontos, episemas, claves, barras, alterações nem NABC. Requer Gregorio e texlua.

## Materiais de referência

Alguns testes opcionais comparam o Notker com outros projetos. Eles procuram cópias
locais em `reference/`, que não faz parte do repositório: `gregorio/gregorio-6.2.0`
([Gregorio](https://github.com/gregorio-project/gregorio)), `gregorio/gly-master` (GLY) e
`scribio-main` (Scribio). Sem elas, não funcionam `npm run test:triplex`,
`tests/reference.rb` nem os testes ignorados de `tests/engraving.rs`.

## Licença

A partitura de exemplo, [Omnes qui in Christo](examples/omnes-qui-in-christo.gabc), vem da
documentação do Gregorio (GPL-3.0), transcrita por Andrew Hinkley e Jakub Jelínek.

O Notker é distribuído sob a [GNU GPL, versão 3](LICENSE). As fontes incluídas
conservam as próprias licenças, em [public/fonts](public/fonts).
