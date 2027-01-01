# Desenvolvimento do Notker

Compilação, arquitetura, biblioteca, terminal e testes. A apresentação do projeto está no [README](../README.md).
Para iniciar ou retomar uma tarefa, consulte [AGENTS.md](../AGENTS.md) e o [mapa de continuidade](continuidade.md).

## Compilar e executar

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

O [script da interface](../tools/build.mjs), chamado por `npm run build`, checa os tipos e roda o Vite ao
mesmo tempo. A checagem reaproveita a anterior, guardada em `node_modules/.cache`.

Para apenas compilar, use `cargo build` ou `cargo build --release`. No Linux,
os executáveis ficam em `target/debug/notker-desktop` e
`target/release/notker-desktop`, respectivamente.

Para desenvolver com recarga automática, use `npm ci` e `npm run tauri dev`.
Esse modo inicia o Vite e a janela nativa. A página do Vite sozinha não tem
acesso aos comandos Rust.

## Site do Notker

O [site estático](../site/index.html) fica em `site/`. Para conferir a publicação
sob o caminho `/notker/`, rode na raiz do repositório:

```sh
mkdir -p target/pages-preview
ln -sfn "$PWD/site" target/pages-preview/notker
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/pages-preview
```

Abra [a prévia local](http://127.0.0.1:8000/notker/). Use caminhos relativos para
arquivos do site, por exemplo `assets/logo.png`.

O GitHub Pages usa GitHub Actions como fonte. O [workflow do site](../.github/workflows/pages.yml)
publica `site/` depois de mudanças nessa pasta ou no próprio workflow na `main`.
Também é possível iniciar o workflow manualmente na `main`. O ambiente `github-pages`
aceita apenas essa branch. O endereço público fica no domínio da organização, em
[aiscgre.org.br/notker/](https://aiscgre.org.br/notker/), e a URL do deploy aparece
no ambiente do workflow.

## Gerar os arquivos para baixar

`npx tauri build` gera os pacotes do sistema em uso, em `target/release/bundle`:
`.deb`, `.rpm` e AppImage no Linux ou o instalador NSIS no Windows. Em parte das
distribuições, o AppImage exige `NO_STRIP=true`. No GitHub, o fluxo
[instaladores](../.github/workflows/instaladores.yml) roda ao receber uma tag `v*` ou quando iniciado
manualmente. Ele gera os pacotes do Linux e, no Windows, um instalador NSIS por
usuário (`npx tauri build --bundles nsis --config src-tauri/sidecar.json`), além
do executável portátil. O [fluxo de testes](../.github/workflows/testes.yml) roda a cada envio.
Para macOS, o fluxo gera um DMG por arquitetura, Apple Silicon e Intel.
O Windows distribui o editor, o serviço de diagnósticos e sua licença juntos
no instalador `Notker-Windows-Setup.exe` e na alternativa `Notker-Windows.zip`.
O instalador será obrigatório na distribuição a partir da 1.0; os scripts
aceitam artefatos 0.x antigos sem instalador. A configuração não implica
assinatura digital. Valide a instalação, abertura, associação de arquivos,
diagnósticos e desinstalação em Windows antes de anunciar o instalador.

Para compilar o gregorio-lsp, rode `bash tools/build-sidecar.sh` na raiz do Notker.
O script extrai a tag `v0.9.4` do clone em `reference/gregorio-lsp`, se disponível.
Caso contrário, baixa essa tag. A primeira compilação precisa das dependências
do Cargo e de `tree-sitter-gregorio`. Para verificar diagnósticos e formatação,
execute `cargo test -p notker-desktop gregorio_lsp_sidecar -- --ignored`.
O modo de desenvolvimento procura a ferramenta em `src-tauri/binaries`.
Para incluir o servidor no instalador, use `npx tauri build --config src-tauri/sidecar.json`.
O binário ao lado do editor tem prioridade sobre o PATH. A licença do servidor e da
gramática acompanha o pacote em [gregorio-lsp-LICENSE.txt](gregorio-lsp-LICENSE.txt).

A bateria `npm run test:editor` cobre os campos NABC, as
sugestões por tradição, a nomenclatura e as durações da reprodução.

O formato .notker da versão 0.3.0 é JSON UTF-8 com `version: 1` e `groups`.
Cada grupo guarda `name` e uma lista `chants` de textos GABC na ordem de impressão.
Marcações do maestro ficam no próprio GABC: uma linha de comentário reservado
`% notker-maestro-v1:` seguida de JSON por marca, no cabeçalho. Cada marca
guarda nota de referência, cor, forma, coordenadas em centésimos do intervalo
entre linhas e assinatura da distribuição de notas por grupo musical.
O modelo e a validação ficam em `src/maestro.rs`; as operações atômicas
passam por `src-tauri/src/maestro.rs` e pelo histórico da revisão. O prefixo
reservado não vira balão de comentário na pauta. A edição preserva o restante
do GABC byte a byte; a exportação editável em PDF, PNG e SVG incorpora a mesma
fonte com as marcas, independentemente da escolha de desenhá-las no resultado.
Gregorio ignora as linhas reservadas. Alterações estruturais que mudam a
assinatura exigem reancoragem.

O leitor .notker aceita versões 1, 2 e 3. A primeira implementação guardava
marcações num mapa `maestro` de cada grupo; ao ler, o Notker migra esse
mapa para os GABCs correspondentes, deduplica marcas idênticas e elimina a
representação separada quando grava. Projetos com marcações mantêm a versão 2
do formato para proteção em leitores anteriores; sem marcas, um projeto v1
permanece v1. A numeração do aplicativo não é alterada.

A versão 3 é gravada quando há conteúdo de livreto. Cada grupo guarda
opcionalmente o vetor `booklet`, alinhado a `chants`: cada entrada contém
uma assinatura estrutural `basis` e seus `blocks` (texto ou JPEG local com
dimensões e porcentagem de largura). A referência `before` é o índice do grupo
musical no começo de uma pauta, não uma coordenada de página. Duplicar,
mover e remover cantos movimenta seu conteúdo editorial junto. A mudança da
música invalida a assinatura, exigindo revisão antes de imprimir; não desloca
o texto silenciosamente. `project_booklet` atualiza a revisão atomicamente,
sem reescrever o GABC, e permite converter uma partitura avulsa em projeto.
O editor e a prévia forçam as fronteiras da composição em `layout.ts`.
`editorBookletLayout` em `booklet.ts` reserva espaço na folha contínua,
preserva os índices de edição e mostra alvos só durante a inserção.
`BookletPanel.vue` seleciona e edita blocos pelo mesmo comando
`project_booklet` do histórico; a prévia mantém somente ajustes temporários
e pagina `PrintedBlock` em `pagination.ts`. O PDF usa XObjects JPEG e preserva fontes
vetoriais; o renderizador independente continua responsável só pela partitura.
A versão 3 impede que um leitor antigo descarte a composição ao gravar.
Os anexos GABC de PDF não guardam a composição; seu original editável é o .notker.

O ensaio L24a para HTML/CSS usa `ui/folio.ts`, `ui/folioMarkup.ts` e
`ui/FolioMusic.vue`. Uma ocorrência `notker-chant` aceita filhos
`notker-insert` antes de grupos musicais, com a mesma assinatura
estrutural Rust dos blocos v3. O HTML devolvido é fonte editorial ainda
não validada para o compositor isolado.
`npm run test:folio` gera HTMLs independentes A4/A5 e PDFs de referência em
`target/folio/` (requer as mesmas dependências de Poppler, Ghostscript,
Python/Pillow e Rust de `test:print`). Os PDFs são referência vetorial do
exportador existente; a comparação entre motores de impressão HTML e a
integração ao formato do projeto seguem pendentes na L24.

Projetos ZIP anteriores abrem como rascunhos. A conversão traz os cantos e a ordem,
os nomes dos grupos e a tradição. A interpretação por nota fica no ZIP original.

Os dois fluxos guardam em cache as dependências do Rust. Só a `main` grava o cache, porque o GitHub não deixa uma
tag usar o de outra. Por isso, os instaladores também são compilados, sem publicar nada, quando o
`Cargo.lock` muda na `main`. Neles, `NOTKER_INTERFACE_PRONTA` avisa ao `build.rs` que a interface já foi
compilada; no uso local, deixe-a sem definir.

## Publicar uma versão

O GitHub Actions compila os instaladores e pode anexá-los a um rascunho, mas **não cria nem publica releases**.
O mantenedor utiliza seu login pessoal do GitHub CLI para criar a versão,
de modo que o autor mostrado no GitHub seja a conta autenticada, não um bot.
O arquivo de notas acompanha a tag, por exemplo
[v0.3.2.md](releases/v0.3.2.md).

Na raiz do projeto, o script [publicar-release.sh](../tools/publicar-release.sh)
reúne as etapas (execute-o localmente; não use um token de automação):

```sh
bash tools/publicar-release.sh check
bash tools/publicar-release.sh login
bash tools/publicar-release.sh commit
bash tools/publicar-release.sh push
bash tools/publicar-release.sh publish
```

- `check` verifica as versões no Cargo, npm, Tauri e lockfiles e mostra as mudanças.
- `login` autentica a sua conta no navegador e prepara a credencial Git, com
  permissão para atualizar workflows.
- `commit` exige confirmação explícita antes de incluir **todas** as mudanças
  não ignoradas que aparecem na lista. Revise a árvore antes desse modo; se
  já tiver feito seu próprio commit, pule esta etapa.
- `push` envia a main e a tag, nessa ordem. A remoção do antigo workflow
  Publicar precisa estar na branch padrão antes de enviar a tag.
- `publish` escolhe a execução de Instaladores da tag e do commit corretos
  (ou recebe seu ID como argumento), aguarda o sucesso, baixa os artefatos
  dos quatro ambientes, monta o ZIP portátil, inclui o instalador Windows e
  pede confirmação antes de publicar
  com as notas e os arquivos. Se a execução ainda não apareceu, aguarde
  alguns instantes e repita; para uma nova compilação, use o modo `build`.

### Publicar depois pelo celular

Com a tag correta já enviada, execute:

```sh
bash tools/publicar-release.sh commit
bash tools/publicar-release.sh draft
```

Se as mudanças já estiverem em um commit, pule o primeiro comando.
O modo `draft` envia somente a main, sem mudar a tag, cria o rascunho
pela conta pessoal com as notas da tag e despacha o fluxo
**Anexar instaladores ao rascunho**. Assim que o despacho for confirmado,
o computador pode ser desligado. O runner aguarda a compilação da tag e
anexa os pacotes (cinco arquivos a partir da 1.0). Após o fluxo terminar com sucesso, abra a página
de releases no navegador do celular, confira os anexos e toque em
**Publish release**. Não use esse modo para uma tag já publicada.
Se o despacho ou a compilação falhar, corrija a causa e repita `draft`
(ou informe o ID de uma execução válida de Instaladores). Não é preciso
apagar um rascunho pessoal existente.

A tag local `v0.3.1` existia antes de concluir essa versão. Se ainda não
houver release associado, o modo
`bash tools/publicar-release.sh push --retag-unpublished` permite corrigir
a tag após confirmação explícita, com proteção contra mudança concorrente
na tag remota. Não use para substituir um release já publicado: nesse
caso, prepare uma nova versão. Se houver um rascunho prévio, o script
também para no modo `push`, sem apagá-lo nem mudar seu autor.

Opcionalmente, `bash tools/publicar-release.sh notes-0.3.0` atualiza apenas
o texto da publicação anterior, se ela existir. A 0.3.1 já inclui o resumo
das novidades da 0.3.0, portanto essa etapa não é obrigatória e não modifica o autor original do release.
O teste `bash tests/release.sh` usa Git e GitHub CLI simulados: cobre
verificação de versões/ref, pacotes dos quatro ambientes (incluindo NSIS e ZIP
no Windows, ausência/ambiguidade do instalador), bloqueio de
release existente, proteção da tag antiga, criação pessoal do rascunho e anexos sem publicação. Ele não acessa a rede. Nunca
publique ou altere tags/releases a partir de uma sessão automatizada sem
solicitação explícita do mantenedor.

## Manter a documentação em dia

O [tutorial](tutorial.md) e o [manual](manual.md) também aparecem no app, em
**Ajuda**, ao lado da pauta. Os textos são incorporados na compilação.

`npm run test:docs` falha se eles citarem um menu, controle, atalho, arquivo ou seção que
não existe, com a linha e uma sugestão. Neles, **negrito** é sempre um nome da interface;
para ênfase, use *itálico*. O que só interessa a quem lê no repositório fica entre
`<!-- só no repositório -->` e `<!-- fim -->`. O teste não confere explicações nem imagens.

Depois de mudar a aparência, execute `cargo build --release` e `npm run docs:imagens` para
refazer as capturas do README e do tutorial (Linux). O comando para se um botão usado nelas tiver sumido.

### Capturas em monitor virtual

Para revisar a interface sem tomar o foco da sessão de trabalho, use um
monitor virtual do Mutter após compilar. O exemplo abaixo usa um diretório
Wayland privado e grava as imagens em `target/`. Se o monitor virtual falhar,
o aplicativo fica sem acesso à tela de trabalho.

```sh
(
  set -eu
  ambiente=$(mktemp -d)
  trap 'rm -rf "$ambiente"' EXIT
  unset DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS
  export XDG_RUNTIME_DIR="$ambiente" XDG_CONFIG_HOME="$ambiente/config"
  export XDG_DATA_HOME="$ambiente/data" XDG_CACHE_HOME="$ambiente/cache"
  export GDK_BACKEND=wayland WAYLAND_DISPLAY=notker-test
  dbus-run-session -- mutter --headless --no-x11 --wayland-display=notker-test \
    --virtual-monitor=1600x1000 -- npm run docs:imagens -- target/capturas-revisao
)
```

## Instalar no Linux a partir do código

`./tools/instalar-linux.sh` instala o app para o usuário atual e associa os
arquivos `.gabc` e `.nabc`.

## Como a interface funciona

O [aplicativo Tauri](../src-tauri/src/main.rs) é um pacote Cargo separado.
O [editor em Rust](../src-tauri/src/editor.rs) mantém um `music::Document` e o
histórico das últimas 100 alterações. Cada [operação musical](../src-tauri/src/edit.rs)
modifica os eventos de uma peça. Desfazer e refazer recuperam versões do modelo.
Na vista **Partitura**, essas operações não geram GABC nem passam
pelos parsers.

O editor e o terminal usam a [mesma leitura e gravação](../src/document.rs).
Uma `Revision` reúne o documento musical e a grafia da entrada. As versões
do histórico compartilham essa grafia. Ao salvar no formato de origem,
o escritor tenta manter a disposição original e relê o resultado para conferir
se ele corresponde ao modelo editado. Se for necessário reformatar, o Notker
emite um aviso. Ao salvar em outro formato, o escritor recebe o mesmo modelo.

A [projeção](../render/src/projection.rs) envia ao Vue os símbolos necessários para
[distribuir as sílabas](../ui/layout.ts) e [desenhar a pauta em SVG](../ui/Sheet.vue).
O editor usa a [Greciliae 6.1.0](../ui/fonts/greciliae.ttf), distribuída com a
[licença SIL OFL 1.1](../public/fonts/Greciliae-OFL.txt). As métricas e os códigos
dos caracteres ficam em [ui/greciliae.ts](../ui/greciliae.ts). Cada nota conserva
seu índice de edição, inclusive quando a fonte desenha um neuma com um único
caractere. O editor não precisa instalar o Gregorio ou o TeX.

Veja também a [comparação dos três caminhos de renderização](renderizacao.md),
com medições locais e uma [comparação visual das três saídas](comparar.html).

A prévia é uma representação de trabalho. Neumas complexos e sinais especiais
podem aparecer simplificados. A reprodução sintetizada serve para conferir a sequência melódica.
Usa andamento regular e prolonga notas com mora, sem interpretar todos os
acidentes ou as nuances rítmicas do canto.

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

O [notker-render](../render/src/lib.rs) desenha uma peça como um único elemento
`<svg>`, sem interface gráfica nem dependências externas. Ele funciona como
biblioteca Rust, programa de terminal e módulo WebAssembly.

```sh
cargo run -p notker-render -- canto.gabc -o canto.svg
cargo run -p notker-render -- canto.gabc -o canto.svg --set scale=120 --set title=true
cargo run -p notker-render -- canto.gabc -o canto.svg --embed-fonts ui/fonts --background
```

As opções de `--set` têm os nomes e os limites de [ui/engraving.ts](../ui/engraving.ts).
Use `--help` para ver as demais opções.

Para a pauta moderna, use `--modern treble`, `treble8` ou `bass`, com `--transpose N` e `--no-ictus`.
Em Rust, a função é `render_modern`. No módulo web, as opções são `modern`, `transpose` e `ictus`.
O [desenho](../render/src/modern.rs) só existe na biblioteca, e o editor o recebe pronto. Os símbolos
são [contornos](../render/src/smufl.rs) da fonte Bravura, sob a
[licença SIL OFL 1.1](../public/fonts/Bravura-OFL.txt), extraídos por `tools/modern-glyphs.py`.

As notas são caracteres das fontes musicais. Por padrão, o SVG só cita as fontes
e quem o exibe precisa tê-las. `--list-fonts` mostra quais são. `--embed-fonts`
produz um arquivo independente, com mais de 1 MB.

Em Rust, use `notker_render::render(score, &Options::default())`. Para a web, compile
com o alvo `wasm32-unknown-unknown` do `rustup`:

```sh
cargo build -p notker-wasm --profile wasm --target wasm32-unknown-unknown
```

O módulo fica em `target/wasm32-unknown-unknown/wasm/notker_wasm.wasm`.
[notker-render.js](../wasm/notker-render.js) o carrega e busca as fontes de cada peça.
Insira o resultado diretamente no HTML, pois um SVG dentro de `<img>` não enxerga
as fontes da página. Veja o [exemplo](../wasm/exemplo.html), que precisa de um
servidor local, como `python3 -m http.server` na raiz do projeto.

O editor ainda usa o próprio layout em TypeScript. Enquanto os dois existirem,
`npm run test:render` confere se produzem o mesmo desenho. Ao mudar as fontes de
texto, execute `python3 tools/text-metrics.py` para atualizar as larguras.

## Reconhecimento de partituras

O [notker-omr](omr.md) recebe um PNG, um JPEG ou uma matriz de pixels em tons de cinza e gera
GABC. A biblioteca expõe também as coordenadas e os resultados intermediários para
conferência. Execute `cargo test -p notker-omr` para comparar as alturas reconhecidas
com as das partituras de referência. Para testar a leitura de páginas Triplex
geradas pelo Notker, execute `npm run test:omr` com `pdftoppm` instalado.

## Modelo musical em Rust

O [documento musical](../src/music.rs) contém os dados da partitura e pode ser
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

As alturas lidas respeitam `staff-lines` (quatro linhas por padrão: de
`a` a `m`). `parse_staff_segments` e `next_staff_event` preservam tokens
de alturas fora da pauta como eventos opacos; eles não viram notas
renderizadas, selecionáveis ou tocáveis. O mapa de posições no GABC usa
a mesma leitura, e uma pauta explícita de cinco linhas mantém `n` e `p`.

### Como editar uma nota

O [exemplo executável](../examples/edit.rs) altera a segunda nota de `Ky(gh)`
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
- Um [`Event`](../src/music/event.rs) representa uma nota, clave, alteração,
  divisão, espaço, quebra, custos, diretiva ou trecho ainda sem interpretação.
  Uma nota tem posição, forma, ataque e sinais ordenados.

O [parser musical](../src/music/parser.rs) é compartilhado pelos dois formatos.
`score.notes()` percorre as notas escritas. Abreviações como `gvv` são uma
única forma escrita, a bivirga. `score.notes_with_pitch()` calcula a classe
diatônica a partir da clave primária explícita. Antes da primeira clave,
a altura fica indeterminada. O cálculo não aplica alterações nem atribui oitava.

A [classificação de neumas](../src/music/neume.rs) é calculada por
`segment.neumes()` sobre sequências contíguas de notas. Assim a alteração
de `gh` para `gf` muda o resultado de `Pes` para `Clivis` sem manter uma
segunda cópia das notas. A classificação cobre padrões simples. Sequências
mais complexas podem resultar em `Other`.

Para desenhar a peça, `score.engraving()` agrupa os eventos em
[glifos](../src/music/glyph.rs) e [elementos](../src/music/element.rs) por grupo
musical. Assim, a próxima altura diferente pode determinar a orientação de
um *oriscus* mesmo em outra sílaba. Para um trecho isolado, use
`segment.elements()`. As duas operações referenciam os eventos originais
e recalculam as figuras após uma edição.

Em `ghgf`, há um *torculus* e um *punctum* em dois elementos. Com a
terminação diminuta, `ghgf~` forma um único *torculus liquescens*.
Em `hvGF`, a *virga* e as duas notas inclinadas ficam no mesmo elemento.
A [fusão automática](../src/music/fusion.rs) em `@[ghg]` produz o mesmo
agrupamento que `g@hg`. O editor preserva a escrita escolhida pelo músico.
Abra o [Estudo de glifos](../examples/glifos.gabc) para explorar as variantes
ou consulte a [prévia da pauta](estudo-glifos.png).

## Leitura e gravação de GLY (experimental)

O [parser GLY](../src/gly/parser.rs) reconhece cabeçalhos, música, letra,
comentários, rubricas e várias peças no mesmo documento. O
[escritor](../src/gly/writer.rs) recompõe as linhas a partir do modelo. Sem
edições, preserva a formatação, os comentários e os finais de linha.

### Alinhamento da letra e gravação em GABC

O [leitor de música](../src/conversion/from_gly.rs) alinha as sílabas e os grupos musicais na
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

O [parser](../src/gabc/parser.rs) separa cabeçalhos, sílabas, limites de palavra e
campos musicais, incluindo os campos vazios de NABC. O [escritor](../src/gabc/writer.rs)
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

O escritor em [src/conversion/to_gly.rs](../src/conversion/to_gly.rs) segue o leitor GLY local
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

O [teste de interação](../tests/drag.mjs) monta o editor Vue sem janela com
partituras projetadas pelo Rust. Simula o ponteiro, a ponte Tauri e o áudio
para verificar arrasto, inserção, menus, passagens, edição de sílabas e
sincronização da seleção. O teste usa as posições calculadas pelo leitor Rust
e confere também a busca e o tratamento de erros no painel GABC.
Os testes Rust também editam os dois exemplos do [roteiro manual](testes-0.2.md),
desfazem e refazem a mudança de altura e conferem a reabertura em GABC e GLY.
Para incluir a comparação visual com o Gregorio e a compilação da exportação
personalizada em LaTeX, execute [`npm run test:visual`](#exportação-e-comparação-visual).

Para comparar as decisões de agrupamento com o Gregorio 6.2.0, execute o
[teste de gravura](../tests/engraving.rs). Ele confronta a saída `dump` com os
elementos, tipos de glifo, alturas, ataques, terminações e algumas formas
especiais por sílaba. O teste de repertório usa também as cinco partituras
em `reference/gregorio/gregorio-6.2.0/`. O comando `cargo test -p notker` já verifica
exemplos locais sem o Gregorio.

```sh
GREGORIO=/caminho/para/gregorio cargo test -p notker --test engraving -- --include-ignored
```

O teste opcional [tests/reference.rb](../tests/reference.rb) requer Ruby, as cópias
locais de GLY e dos exemplos em `reference/gregorio/`, e o Gregorio 6.2.0. Compara cada
GABC e GLY regravado com a entrada byte a byte. Confere as saídas GLY → GABC
com as referências locais, incluindo uma coleção de quatro peças. Nessa
comparação, desconta os comentários que o leitor Ruby descarta e aceita espaço
ou quebra de linha entre palavras. Os [testes de comentários](../tests/comments.rs)
verificam a preservação e a posição das anotações. O teste Ruby também compara os
tokens dos exemplos GLY e as saídas `dump` e `gtex` das peças do Gregorio antes
e depois da conversão GABC → GLY → GABC. Ignora o hash dos arquivos no GTeX.

```sh
cargo build -p notker
GREGORIO=/caminho/para/gregorio ruby tests/reference.rb
```

### Exportação e comparação visual

Em **Arquivo**, SVG e PNG usam a peça ativa e as edições atuais, independentemente
do zoom. O SVG incorpora as fontes escolhidas. O PNG tem 1840 pixels de largura.
Em **Imprimir ou exportar PDF**, a exportação usa o desenho SVG de cada página
da prévia para gerar um PDF vetorial com as fontes incorporadas.
As exportações mantêm o estado de edição e usam os mesmos metadados de origem.

Para comparar a peça ativa com o Gregorio, escolha **Arquivo → Exportar em
LaTeX + GABC** e indique uma pasta nova. O editor grava a peça atual em
`partitura.gabc` e as configurações de **Aparência** em comandos editáveis
no `main.tex`. A pasta também contém [`notker.sty`](../latex/notker.sty),
um pacote LaTeX independente, v1 do contrato de interoperabilidade. Reconhece
`\NotkerCifra{...}`, usa TeX Gyre Pagella, e permite ajustar
`\NotkerCifraEstilo` e mostrar/ocultar com `\NotkerMostrarCifras` /
`\NotkerOcultarCifras`. O GABC contém somente os dados e a chamada à macro;
o aplicativo reconhece declarativamente a cifra por `src/chords.rs` sem
executar TeX. As fontes escolhidas precisam estar disponíveis no LuaLaTeX.
No melisma, `[alt:…]` antecede a nota a que se aplica. O escape GABC
`$(` e `$)` protege os parênteses na diretiva. `npm run test:chords` confere
os índices na projeção, a ordem entre texto e glifos no Gregorio, SVG,
PDF, transposição moderna e LuaLaTeX.

**Reprodução estável e experimental.** O app usa o oscilador simples de
`ui/usePlayback.ts`, com mora, pausas, seleção de trecho, transposição e
audição na seleção e na edição. As flags constantes `enhancedPlaybackReady` e
`rhythmicInterpretationReady` em `ui/preferences.ts` ficam desligadas até
validação: não registram comandos experimentais na interface nem ativam
esses motores a partir de preferências antigas. As cifras continuam
editáveis e exportáveis. As configurações e atalhos experimentais são
preservados para uma retomada. `ui/playbackTiming.ts` reúne as pausas
e a interpretação rítmica compartilhadas pelos motores e testes.

O motor experimental (`ui/useExperimentalPlayback.ts`) usa a mesma projeção declarativa: `Chord::voicing` resolve as
alturas no Rust (semitons relativos ao dó 4), incluindo inversões, sétimas,
extensões, suspensões, alterações e omissões. Qualidades ambíguas (por exemplo,
`Calt` sem alterações especificadas) não geram harmonia inventada.
`ui/useExperimentalPlayback.ts` conserva a cifra efetiva até a próxima, usa a transposição
do player, libera o acorde nas respirações e recupera o anterior ao iniciar
um trecho. Acompanhamento uma oitava acima da realização original,
sem alterar a melodia nem os intervalos da cifra. Não há alteração do GABC.

`ui/playbackSamples.ts` carrega duas gravações de vogal “o” sustentada
(VocalSet, dó grave e dó central do mesmo cantor) somente ao habilitar o
áudio, sem fetch ou internet. No começo de cada frase ou trecho selecionado,
o player escolhe uma gravação segundo os extremos de altura da frase,
favorecendo o registro grave quando a alternativa requer transposição para
baixo em excesso. A fonte escolhida é mantida até uma respiração, sem trocas
de amostra no meio da frase. `AudioBufferSourceNode` mantém o sustento por
loop e afina a gravação a partir da frequência fundamental medida.
Entre notas de alturas diferentes sem pausa, `ui/useExperimentalPlayback.ts` mantém a
fonte vocal e o envelope ativos, ajustando a altura em até 12 ms.
Nas notas iguais consecutivas, a repercussão prepara uma soltura até
zero de até 28 ms ao final da primeira e um novo ataque de até 32 ms no
pulso seguinte, sem acrescentar tempo à duração ou reiniciar o buffer.
Nas barras com respiração e no fim do trecho, a voz encerra com envelope
de soltura suave; a audição de uma nota escolhe o registro pela altura, e
os sons sobrepostos continuam independentes. As gravações têm licença CC BY 4.0; créditos, fonte, blob e
licença em [ui/audio/NOTICE.txt](../ui/audio/NOTICE.txt), também em **Sobre o
Notker** quando o motor experimental estiver habilitado. `tools/preparar-amostras.py` reproduz os recortes das notas isoladas,
normalização de ganho, medição da altura e crossfade do loop a partir do
WAV original. `ui/playbackTimbres.ts` sintetiza um único registro de órgão
flautado, com fundamental dominante e poucos harmônicos; o ganho total de
0,09 é dividido pelas vozes do acorde (+20% sobre 0,075). O barramento de
ganho do órgão é independente da voz e ajustável em tempo real (0–200%,
padrão 100%, salvo em preferências). Mantém síntese vocal como fallback
e seno se o WebView não suportar ondas personalizadas. Em ambos os motores, a seleção explícita
por mouse ou setas reutiliza a audição de notas editadas; a restauração e
o avanço automático da reprodução não a disparam. `npm run test:drag` usa exercícios
originais projetados pelo Rust, amostras reais e relógio/saída Web Audio
simulados para conferir os timbres e a reprodução. `npm run test:startup`
confere que as amostras são excluídas do build estável. Esses ensaios não
substituem testes auditivos e de latência na janela desktop.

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

## GLY no aplicativo

O aplicativo não oferece GLY na versão inicial. A leitura, a gravação e a conversão continuam
na biblioteca e no terminal como recurso experimental, sem compromisso de suporte. Para
reativá-las no app, veja `GLY_SUPPORT` em [files.rs](../src-tauri/src/files.rs). Os roteiros
antigos em `docs/testes-*.md` ainda citam GLY.

## Outras notas

[Sugestões](sugestoes.md) · [Edição com o mouse](edicao-com-mouse.md)
