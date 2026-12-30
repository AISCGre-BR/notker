# Da imagem ao GABC com o notker-omr

O Notker usa a biblioteca Rust `notker-omr` para reconhecer canto gregoriano impresso.
Em **Arquivo → Abrir…**, escolha um PDF ou uma imagem. Se o arquivo não trouxer
GABC incorporado, o editor inicia a leitura local (beta) e abre o rascunho editável
com o original ao lado. A leitura automática usa a notação quadrada e a letra.
O reconhecimento experimental de NABC continua disponível no terminal.

## Experimentar

Na raiz do repositório, com Rust 1.91 ou superior, experimente a
[imagem de Ite, missa est](../tests/visual/expected/620-notker.png).

```sh
cargo run --release -p notker-omr -- tests/visual/expected/620-notker.png -o ite.gabc
```

Sem `-o`, o programa escreve o GABC na saída padrão. Com `-o`, cria um arquivo
`.gabc` e recusa substituir um arquivo existente. Os avisos vão para a saída de
erros. Para inspecionar as coordenadas e a semelhança de cada figura ou letra, use
`--verbose`. Um valor próximo de 1 indica um contorno parecido com o modelo da
fonte. Ainda pode haver figuras omitidas ou identificadas incorretamente.

| Opção | Como a letra entra na partitura |
| --- | --- |
| Sem opção | Reconhecimento automático da letra e da capitular. |
| `--no-lyrics` | Só a música, com os grupos separados para receber o texto. |
| `--lyrics letra.txt` | Texto UTF-8 com hífen entre sílabas e espaço entre palavras. |

Por exemplo, para a imagem acima, salve em `letra.txt` a linha
`I-te, mis-sa est. De-o grá-ti-as.` e execute

```sh
cargo run --release -p notker-omr -- tests/visual/expected/620-notker.png --lyrics letra.txt
```

A letra fornecida deve ter uma sílaba por grupo musical detectado. As barras
não consomem sílabas. Se as contagens divergirem, o programa exibe ambas e
interrompe a gravação. Use `--no-lyrics` para rever os grupos no editor.

## Conferir a leitura em vermelho

```sh
cargo run --release -p notker-omr -- imagem.jpg -o canto.gabc
```

Toda leitura cria também um SVG, com a imagem original e, por cima, o que foi reconhecido. No
exemplo, é o `canto.svg`. Sem `-o`, ele fica na pasta atual, como `imagem-leitura.svg`. Se o nome já
existir, o programa acrescenta um número. Para escolher outro nome, use `--overlay revisao.svg`.

Abra o SVG em um navegador. O fundo é o arquivo de entrada, com as cores dele. A camada
vermelha mostra os contornos escolhidos pelo reconhecimento nas posições
detectadas, inclusive quando a leitura está errada. Passe o ponteiro sobre uma
figura para ver o código e a semelhança. Uma marca sem vermelho pode ser
um sinal ignorado. As linhas da pauta ficam como no original.

Em páginas do *Graduale Triplex*, os neumas de Laon e de São Galo também aparecem
em vermelho. Passe o ponteiro sobre um deles para ver se ficou apenas na imagem
ou em qual grupo da pauta entrou no GABC. A contagem começa em 1 e inclui
as barras, sem contar a clave inicial.

As letras vermelhas são as hipóteses do OCR antes de alinhar as sílabas. Com
`--no-lyrics` ou `--lyrics` o SVG mostra só a leitura musical sobre a imagem.
O arquivo incorpora a imagem e os contornos. A biblioteca oferece a mesma
saída por `resultado.overlay_svg(&imagem)`.

Para gerar a galeria das sete peças de teste, execute na raiz do projeto

```sh
cargo run --release -p notker-omr --example gallery
```

Abra `target/omr/Notker-OMR.html` para alternar entre o original, a sobreposição
e a leitura isolada. É possível ampliar, ocultar a letra, ajustar a opacidade
e conferir o GABC de cada peça. Se já houver imagens do GregorioTeX em
`target/visual`, o seletor de origem também oferece essas imagens. Cada execução
renova a galeria e os SVGs de teste em `target/omr`.

## Separar cantos de uma página

```sh
cargo run --release -p notker-omr -- pagina.jpg -o pagina.gabc --split partes
```

Além do GABC e do SVG da página, o comando cria uma pasta nova com
`01.gabc`, `02.gabc` e assim por diante. Cada arquivo tem cabeçalho e
clave próprios. Se a pasta já existir, o programa interrompe a gravação.
O primeiro arquivo pode ser a continuação de uma peça da página anterior.

O leitor procura uma capitular em cada pauta. Para separar dois cantos,
combina barra dupla final, recuo, capitular e mudança de clave. Confira as
divisões entre versículos e antífonas. O leitor só separa peças nas mudanças
de pauta e processa uma página de cada vez.

## Exportar NABC experimental

Por padrão o OMR grava a notação quadrada e a letra. Para incluir também
os neumas adiastemáticos, use

```sh
cargo run --release -p notker-omr -- imagem.jpg --nabc -o triplex.gabc
```

O leitor procura Laon acima da pauta e São Galo entre a pauta e a letra. Para
a disposição inversa, acrescente `--laon-below`. Essa opção também funciona
na conferência visual sem `--nabc`. A ordem no arquivo é sempre São Galo no
primeiro campo e Laon no segundo.

Cada pauta pode ter as duas faixas de neumas ou apenas uma. Se houver
somente Laon, o primeiro campo fica vazio. Com a letra abaixo de São Galo,
o OCR pode ampliar a faixa de texto em 2× quando a entrelinha for menor
que 23 pixels. O leitor mantém a escala original das notas e dos neumas.

O módulo compara conjuntos de até sete manchas próximas com os glifos das
fontes, inclusive combinações e letras significativas. Um sinal precisa atingir
semelhança de pelo menos 0,73 e ficar próximo de um grupo musical. Letras
avulsas precisam ainda de um neuma de apoio na mesma tradição e sílaba.
O SVG mantém as hipóteses mais fracas para revisão. Se nenhum sinal passar
pelos filtros, o programa avisa e omite o cabeçalho `nabc-lines: 2;`.

A unidade de alinhamento é o grupo musical. Vários sinais no mesmo grupo
ficam normalmente separados por `/`; em Laon uma pequena sobreposição
horizontal entre bases distintas pode indicar o recuo NABC (acento grave).
A divisão exata em segmentos dentro de um melisma ainda exige revisão manual.

A posição vertical é estimada com `--nabc-heights auto` (padrão).
A origem padrão `hf` é a faixa mais populosa de glifos; os outros níveis
são relativos a ela. A altura é aproximada e independente do tetragrama.
Use `--nabc-heights off` para omitir as novas alturas geométricas, ou
`--nabc-heights novum` para a calibração experimental da faixa superior
de Laon do Graduale Novum. Neste último modo, São Galo conserva apenas as
alturas contidas nas formas do catálogo. Na sobreposição e em `--verbose`,
a hipótese da forma e a altura exportada podem ser conferidas; a aderência
à malha vertical no título SVG não é uma probabilidade de acerto.

### Usar e treinar o modelo do Graduale Novum

```sh
cargo run --release -p notker-omr -- pagina.jpg --nabc \
  --nabc-model omr/data/novum.model --nabc-heights novum --split cantos -o leitura.gabc
```

O modelo opcional contém 36 exemplos de sinais e letras significativas do
recorte de *Omnes qui in Christo*, 21 de São Galo e 15 de Laon. Cada amostra
guarda a forma em uma grade de 32 × 32, a proporção e o tamanho relativo à
entrelinha. O classificador compara a amostra mais próxima da mesma tradição
com os glifos das fontes. O SVG e `--verbose` indicam a origem da hipótese.
Sem `--nabc`, as hipóteses continuam visíveis no SVG.

Para recriar o modelo com o recorte original de 1600 × 1000, execute

```sh
cargo run --release -p notker-omr --example train -- \
  omnes.jpg omr/data/omnes.tsv > meu-modelo.model
```

É possível passar mais pares de imagem e arquivo de anotações ao mesmo
comando. Cada linha de [omnes.tsv](../omr/data/omnes.tsv) contém a tradição
(`gall` ou `laon`), o código de um glifo do catálogo, a entrelinha em pixels
e os limites esquerdo, superior, direito e inferior da figura. Meça a partir
do canto superior esquerdo da imagem na orientação de leitura, antes de
corrigir a inclinação. Os limites direito e inferior são exclusivos.

## Que imagem usar

- Um PNG ou JPEG por vez, com uma coluna de pautas de quatro linhas, tinta escura e fundo
  claro ou transparente. Recorte margens grandes, ilustrações e páginas vizinhas.
- Prefira pelo menos 12 pixels entre as linhas. O mínimo para a detecção é 6.
  Cada pauta deve ocupar ao menos um terço da largura. O limite é de 40 megapixels
  e 16.384 pixels por lado.
- Se a procura horizontal falhar, o módulo tenta corrigir uma inclinação de até
  aproximadamente 3°. Páginas curvas, perspectiva, manchas e pautas interrompidas
  podem impedir a leitura.

O programa identifica claves de dó e fá no início da pauta, posições na pauta,
figuras simples e alguns neumas compostos, como *pes*, *clivis*, *torculus*,
*porrectus* e *scandicus*. Também procura barras, alterações e pontos de mora.
Se a clave não for reconhecida, reaproveita a anterior ou assume `c4` na primeira
pauta e avisa. Também reconhece o quilisma e a virga de impressões como as de Solesmes, em
pautas com pelo menos 16 pixels entre as linhas. Uma barra entre parênteses entra como barra comum.
Mudanças de clave internas, fusões, abreviações, hastes, liquescências,
episemas, notas suplementares e grupos muito próximos exigem atenção especial.

O reconhecimento da letra foi ajustado para a Latin Modern Roman e, nas páginas do *Triplex*, também
para a letra delas: separa hífens e letras que se tocam e usa as letras mais nítidas da página
para decidir as duvidosas. Imagens desfocadas ou reduzidas erram mais na letra que nas notas. Confira
acentos, ligaduras, pontuação e divisão das palavras. Outras fontes, traduções
e rubricas podem confundir a leitura. O módulo não transcreve manuscritos avulsos,
notação moderna, cabeçalhos ou instruções tipográficas. Ele não recupera a grafia
exata do GABC que originou uma imagem.

## Usar como biblioteca

Adicione `notker-omr = { path = "omr" }` às dependências do projeto, ajustando o
caminho relativo ao seu Cargo.toml.

```rust
use notker_omr::{Image, recognize};

fn ler(arquivo: &[u8]) -> Result<String, String> {
    let imagem = Image::from_bytes(arquivo)?;
    let resultado = recognize(&imagem)?;
    for aviso in resultado.warnings {
        eprintln!("{aviso}");
    }
    Ok(resultado.gabc)
}
```

`Image::new(largura, altura, pixels)` aceita um `Vec<u8>` em tons de cinza, linha
por linha, de 0 (preto) a 255 (branco). Para controlar a letra, use
`transcribe(&imagem, Lyrics::Skip)` ou `Lyrics::Supplied(texto)`.

Para ativar o NABC na biblioteca, chame
`recognize_with(&imagem, Options { export_nabc: true, ..Options::default() })`
com os tipos de `notker_omr`. Cada `System` expõe as regiões em `triplex` e os
sinais em `ancient`. O índice `AncientSign::group` começa em zero dentro da
pauta e vale `None` se o sinal ficou fora do GABC.

`Recognition::pieces` traz os GABCs separados e seus intervalos de pautas,
com início em zero e fim exclusivo. `System::starts_piece` indica o começo
de cada fragmento. Para usar as amostras, carregue o texto com
`NabcModel::decode` e passe `nabc_model: Some(&modelo)` em `Options`.

O processamento é local. A biblioteca usa o leitor GABC do Notker para validar a
saída e incorpora as fontes Greciliae e Latin Modern Roman do repositório.
Dispensa Tauri, TeX, serviços de OCR e fontes instaladas.

## Como funciona

1. O módulo encontra quartetos de linhas equidistantes pela projeção horizontal
   da tinta e mede a entrelinha de cada pauta.
2. Ao retirar as linhas, preserva os traços que as atravessam. Compara as
   colunas de tinta com contornos da Greciliae em múltiplas alturas. Para
   figuras encostadas, procura a divisão de menor erro por programação dinâmica.
3. O OCR estima a linha de base e ajusta modelos das letras à escala da imagem.
   A distância entre figuras, caracteres e hífens orienta a divisão em sílabas.
4. O resultado inclui o GABC, avisos e uma lista de pautas com coordenadas,
   figuras musicais e caracteres. Após corrigir a inclinação, as abscissas
   permanecem iguais. Para recuperar a ordenada na imagem original, some
   `(x - largura / 2) * resultado.slope` a `y`.

## Verificar o reconhecimento

```sh
cargo test -p notker-omr --release -- --nocapture
```

O [teste de regressão](../omr/tests/recognition.rs) compara as posições das notas
com as dos sete GABCs de referência. Para repetir a comparação com os PNGs do
GregorioTeX, gere antes os arquivos em `target/visual` com
[`npm run test:visual`](desenvolvimento.md) e execute

```sh
cargo test -p notker-omr --release compares_gregorio_pages -- --ignored --nocapture
```

A métrica conta as inserções, remoções e substituições necessárias para igualar
as sequências de posições. Os dois conjuntos usam as mesmas sete peças. Na
implementação inicial, foram necessárias 10 edições para 569 posições em cada
conjunto. Esse teste não mede claves, sinais, texto, agrupamentos nem a qualidade
em fotografias ou livros digitalizados.

### Teste de ida e volta do Triplex

Com as dependências do teste de impressão e `pdftoppm` do Poppler, execute

```sh
npm run test:omr
```

O teste gera PDFs do [Allelúia](../examples/edicao-09-nabc.gabc) no Notker,
rasteriza a página inteira, executa o OMR e guarda PNG, SVG e GABC em
`target/omr/triplex`. Compara alturas, claves, texto, limites de palavra e
dois campos NABC por sílaba. Para a comparação, junta com `/` os segmentos
de uma mesma tradição na sílaba. Uma letra significativa ou um modificador
diferente basta para o campo inteiro contar como divergente.

| Resolução | Alturas | Sílabas | São Galo | Laon |
| --- | --- | --- | --- | --- |
| 150 dpi | 21/21 | 8/8 | 2/8 | 5/8 |
| 200 dpi | 21/21 | 8/8 | 7/8 | 6/8 |
| 240 dpi | 21/21 | 8/8 | 7/8 | 7/8 |
| 300 dpi | 21/21 | 8/8 | 7/8 | 7/8 |
| 300 dpi invertido | 21/21 | 8/8 | 7/8 | 7/8 |

São cinco versões da mesma peça com as fontes usadas no reconhecimento.
A tabela não estima a precisão em outras edições. O teste padrão de Rust
também desenha duas pautas com uma palavra dividida entre elas e confere
a ordem das tradições, o GABC e o SVG, sem precisar dos PDFs.

## Corpus sintético de notação quadrada

O gerador [synthetic.py](../tests/omr/synthetic.py) cria pautas GABC de exercícios
isolados, desenha cada uma com o renderizador Rust do Notker e rasteriza em PNG.
O conjunto padrão tem 7.605 imagens, em três fontes (Greciliae, Gregorio e
Granapadano), com entrelinhas de 12 e 24 pixels e uma versão desfocada de 18
pixels. O manifesto TSV conserva a referência, a família, a fonte e a condição.
Com `--full` o gerador explora todas as transposições válidas e intervalos de
um a cinco graus das famílias compostas listadas no programa.

Na raiz do repositório, com as mesmas dependências Python (Pillow, Cairo,
PyGObject e librsvg) usadas pelo teste visual:

```sh
npm run test:omr:square
```

O comando gera o corpus em `target/omr/synthetic` e avalia as imagens com
o OMR sem fornecer os códigos de referência ao reconhecedor. O diretório
contém `samples.tsv` (rótulos), `results.tsv` (leitura imagem por imagem)
e `gallery.html` (acertos e divergências ilustrados em vermelho, com a
opção de ocultar a sobreposição). Se o corpus já existir, basta executar:

```sh
cargo run --release -p notker-omr --example synthetic -- target/omr/synthetic
```

Resultado da primeira rodada de desenvolvimento, antes e depois da ampliação
do catálogo e do reconhecimento de sinais:

| Métrica | Antes | Depois |
| --- | ---: | ---: |
| Sequência completa de alturas | 4.973/7.605 | 7.212/7.605 |
| Sequência completa de figuras e modificadores | 1.700/7.605 | 6.032/7.605 |
| Sinais rítmicos nas amostras com sinais | 27/216 | 165/216 |
| GABC musical literalmente igual | 1.480/7.605 | 5.949/7.605 |
| Nenhuma leitura | 53 | 10 |

Os números medem amostras completas. Alturas e figuras são comparadas
separadamente, usando os eventos de nota do parser GABC. A figura inclui
orientação, liquescência e ataque, e o ritmo inclui a posição e os modificadores
do sinal. Formas compactas de repetição e grafias equivalentes podem divergir
nessa comparação. O corpus foi usado durante os ajustes do classificador por
templates; os resultados não constituem uma avaliação independente nem um
treinamento de rede neural. As imagens de livros continuam necessárias para
medir a generalização.

O catálogo agora usa os glifos das três fontes, acrescentando porrectus flexus,
torculus resupinus e terminações liquescentes, além de novas figuras simples.
O reconhecimento de sinais rítmicos separa os pontos duplos e traços isolados
antes da comparação da figura. O reconhecedor também elimina linhas suplementares
locais e conserva as alturas graves e agudas. A sobreposição usa a fonte escolhida
para o modelo e desenha cada sinal rítmico reconhecido em suas coordenadas.
As regras de espaçamento do Triplex foram ajustadas para preservar separações
e algumas ligações visíveis.

Os 12 exemplos fixos de `omr/tests/square.rs` entram no teste Rust padrão
sem Python ou fontes instaladas. Ainda há dificuldades com todas as formas
de oriscus, stropha, losangos, liquescências, separações no interior de
melismas e episemas que se estendem por várias notas.

## Segunda rodada: formas raras e mudanças de clave

O conjunto avançado contém 1.026 imagens inéditas de exercícios em três
fontes, três condições de imagem e quatro registros de altura. Para recriá-lo
e executar o teste:

```sh
npm run test:omr:square:advanced
```

A galeria com as hipóteses vermelhas, a referência GABC e as divergências
fica em `target/omr/advanced-square/gallery.html`; os resultados individuais
ficam em `results.tsv`, no mesmo diretório.

| Família | Amostras | GABC literal antes | Agora |
| --- | ---: | ---: | ---: |
| Oriscus compostos | 288 | 0 | 208 |
| Ataques (quadratum, quilisma quadratum, initio debilis) | 180 | 0 | 146 |
| Compostos raros (salicus, ancus, torculus liquescens) | 180 | 2 | 142 |
| Repetições e formas de haste | 288 | 20 | 54 |
| Claves internas e divisões opcionais | 90 | 0 | 87 |
| Total | 1.026 | 22 | 637 |

No mesmo corpus, a sequência de posições dos eventos de nota passou de
618 para 877 amostras exatas, e a sequência de figuras de 49 para 638.
O conjunto original de 7.605 imagens passou de 7.212 para 7.240 sequências
de alturas exatas, de 6.032 para 6.068 sequências de figuras e de 5.949
para 5.969 leituras literais. Os sinais rítmicos continuam em 165/216.
As métricas de notas seguem os eventos do parser (uma bivirga compacta
não é contabilizada como dois eventos). Não se trata de uma medida de
generalização independente: as fontes do corpus também fornecem os
contornos dos modelos.

As novas formas só concorrem em faixas inteiras e com limiar conservador.
O código conserva o ataque fraco e os modificadores da segunda nota.
O reconhecedor também combina virgas repetidas próximas, recupera mudanças
de clave de dó e fá e preserva a barra mínima entre parênteses como `,?`
no GABC, no SVG de conferência e nos dois renderizadores. A identificação da
clave considera a presença do custos de antecipação; ainda não transcreve
custodes manuais nem todas as variantes de clave com bemol.

Foram acrescentados 21 exercícios fixos ao teste `omr/tests/square.rs`.
Nas cinco páginas reais, manteve-se a soma de 62 edições em 534 letras.
O recorte de Omnes mantém suas 61 alturas, 22/22 campos de notação quadrada
e 22/22 sílabas corretas, além da barra opcional reconhecida. Os resultados
NABC permanecem iguais (9/22 São Galo e 0/22 Laon). As strophae,
orientações finas, sinais rítmicos compostos e variantes impressas fora
das três fontes ainda precisam de trabalho.

## Terceira rodada: componentes conexos e resolução nativa

O módulo continua exclusivamente baseado em visão computacional clássica.
A segmentação rítmica agora analisa componentes conexos de oito vizinhos,
além das bandas horizontais. Isso permite distinguir um ictus da haste de
uma clivis mesmo quando compartilham a mesma altura, recuperar traços finos
em 12 px por entrelinha e identificar um episema que alcança várias cabeças.
Os componentes são removidos somente se o corpo restante coincidir com um
neuma e sua posição corresponder à de um sinal rítmico. A sobreposição
conserva os recortes dos traços detectados, inclusive um traço único que
representa vários episemas.

Para revisar figuras simples, `native.rs` rasteriza os contornos das três
fontes com 48 unidades por entrelinha, integra a cobertura dos pixels na
resolução observada e considera pequenas translações subpixel. A região
da linha do tetragrama é excluída da comparação. A segunda hipótese só
substitui a primeira quando a semelhança é alta e supera a classe anterior
por uma margem. A altura não é alterada nessa revisão. A orientação de
inclinata isolados pode ser recuperada se o contorno for suficientemente
distinto; nos grupos conserva-se a orientação automática GABC.

| Métrica | Corpus | Antes | Agora |
| --- | ---: | ---: | ---: |
| Sequência de alturas (eventos GABC) | 7.605 | 7.240 | 7.282 |
| Sequência de figuras | 7.605 | 6.068 | 6.235 |
| Notação literalmente igual | 7.605 | 5.969 | 6.183 |
| Sinais rítmicos nos exercícios marcados | 216 | 165 | 213 |
| Sinais extras em exercícios sem marca | 7.389 | 0 | 0 |
| Figuras/repetições do conjunto padrão | 324 | 148 | 231 |
| Inclinata | 135 | 30 | 77 |
| Liquescências simples | 81 | 38 | 56 |
| Sequência de alturas avançada | 1.026 | 877 | 933 |
| Sequência de figuras avançada | 1.026 | 638 | 785 |
| Notação literalmente igual avançada | 1.026 | 637 | 784 |
| Repetições e formas de haste avançadas | 288 | 54 | 201 |

Nos exercícios rítmicos de 24 pixels por entrelinha, foram 72/72 leituras
de sinais corretas; nos de 18 px com desfoque, 71/72; nos de 12 px, 70/72.
Não foram detectados sinais extras nos exercícios sem sinais dos dois
conjuntos. Isso não garante a mesma precisão nas impressões reais.
A sequência de posições ainda conta eventos GABC, não necessariamente
cabeças individuais de uma figura compacta.

Foram incorporados 16 recortes fixos para validar esses ganhos. As
cinco páginas reais mantiveram 62/534 edições de letra; o recorte do
Omnes mantinha 61/61 alturas, 22/22 sílabas e campos quadrados, 9/22
campos de São Galo e 0/22 de Laon. A melhoria ainda não resolve
todas as ligaduras complexas, nem os episemas encostados ao glifo ou a
posição de todos os sinais rítmicos variantes. A etapa de revisão
na resolução nativa aumenta o tempo de processamento.

As duas galerias continuam disponíveis em
`target/omr/synthetic/gallery.html` e
`target/omr/advanced-square/gallery.html`.

## Quarta rodada: interpretação geométrica de ligaduras

A etapa `structure.rs` continua inteiramente baseada em visão computacional
clássica. Constrói uma lista de candidatos por sequência de intervalos e
estima, no contorno de cada candidato, os centros das cabeças de nota a partir
da densidade de tinta nas alturas discretas da pauta. Usa programação dinâmica
para manter a ordem dos centros e permite o empilhamento de duas alturas no
mesmo eixo horizontal. O porrectus pode ter uma extremidade de diagonal
em vez de uma cabeça independente no ponto intermediário.

A comparação com a imagem da página integra a cobertura dos pixels, exclui
as linhas da pauta e mede separadamente a semelhança global da ligação e a
semelhança local de cada cabeça. Com margem de melhoria suficiente, revisa
os ataques (principalmente quilisma) e as terminações liquescentes. As alturas
continuam fixas nesta revisão. Uma borda de recorte que encosta na próxima
figura não serve para inferir uma terminação liquescente.

Se a primeira leitura divide uma faixa contínua em várias figuras, ou tem
baixa semelhança, uma segunda busca pode propor outra sequência de alturas.
A lista curta é obtida pela sobreposição dos contornos; a proposta só
substitui as figuras anteriores se a comparação na resolução da página
explicar melhor a faixa inteira, com margem explícita e sem apagar sinais
rítmicos já detectados. A etapa ainda usa os modelos de fontes como referência;
não é uma decomposição completamente independente da tipografia.

| Métrica | Corpus | Antes | Agora |
| --- | ---: | ---: | ---: |
| Sequências de alturas (eventos GABC) | 7.605 | 7.282 | 7.425 |
| Sequências de figuras | 7.605 | 6.235 | 6.932 |
| Notação literalmente igual | 7.605 | 6.183 | 6.885 |
| Sinais rítmicos nos exercícios marcados | 216 | 213 | 213 |
| Pes | 180 | 136 | 172 |
| Clivis | 180 | 126 | 166 |
| Porrectus | 900 | 802 | 855 |
| Torculus | 900 | 742 | 842 |
| Scandicus | 450 | 355 | 399 |
| Quilisma-pes | 180 | 106 | 166 |
| Quilisma-torculus | 900 | 524 | 779 |
| Torculus resupinus | 972 | 904 | 947 |
| Quilisma-torculus resupinus | 972 | 803 | 859 |
| Porrectus flexus | 972 | 926 | 939 |
| Sequências de alturas avançadas | 1.026 | 933 | 948 |
| Sequências de figuras avançadas | 1.026 | 785 | 840 |
| Notação literalmente igual avançada | 1.026 | 784 | 839 |

As linhas de famílias específicas medem GABC literal. A comparação
amostra por amostra confirmou 702 novas leituras exatas no conjunto
padrão e 55 no avançado, sem que nenhuma leitura que já era literalmente
exata deixasse de ser exata nesses dois conjuntos. Nos dois conjuntos
de torculus resupinus, com e sem quilisma, todas as 972 sequências de
alturas de cada conjunto coincidiram com a referência. Não equivale a
100% de precisão em livros: são exercícios sintéticos de três fontes.

A galeria do conjunto padrão e a do conjunto avançado mantêm as hipóteses
sobrepostas em vermelho. Foram acrescentados 14 recortes de regressão
em `omr/tests/square.rs` e dois testes geométricos de centros de cabeças,
incluindo cabeças empilhadas, sem depender da fonte. Nas cinco páginas
do Graduale Novum, foram mantidas as 62 edições em 534 letras; no recorte
de Omnes, as 61 alturas, 22/22 sílabas e 22/22 campos quadrados também foram
preservados. Os campos de NABC continuam em 9/22 São Galo e 0/22 Laon.

Esses testes sintéticos continuam empregando as fontes do catálogo. A
precisão em fontes desconhecidas e em fotografias deformadas precisa ser
estimada separadamente. A etapa adicional aumenta o custo computacional.

## Quinta rodada: iluminação, perspectiva vertical e curvatura

O reconhecimento agora estima a luminosidade do papel antes de localizar as
pautas. Em `lighting.rs`, o quantil 85% de pequenas células fornece a superfície
de iluminação, interpolada para a resolução de origem. A normalização conserva
os tons de cinza dos símbolos; imagens suficientemente claras permanecem
inalteradas. A correção linear de inclinação passou a procurar ângulos de cerca
de ±6° em vez de ±3°.

Quando as pautas horizontais não são encontradas ou parecem incompletas ou
espessas, `warp.rs` procura tetragramas em 11 faixas da página, com dois limiares
de projeção. A continuidade das quatro linhas fornece um deslocamento vertical
quadrático e uma escala vertical variável em x. A hipótese é aceita apenas
quando melhora a extensão/nitidez das pautas sem reduzir seu número.
O modelo é compartilhado por toda a página e não consulta a partitura GABC.
A imagem original não é modificada. `Recognition::original_point` converte as
coordenadas de leitura de volta à foto; o SVG aplica essa mesma transformação
através de faixas estreitas, mantendo a sobreposição vermelha.

### Ensaios fotográficos determinísticos

Com os corpora padrão e avançado já gerados:

```sh
python3 tests/omr/stress.py
cargo run --release -p notker-omr --example synthetic -- target/omr/photo-stress

python3 tests/omr/stress.py --per-family 3 --seed 20261230 \
  --exclude target/omr/photo-stress/samples.tsv --out target/omr/photo-holdout
cargo run --release -p notker-omr --example synthetic -- target/omr/photo-holdout
```

Cada recorte tem um controle limpo e sete versões degradadas. O primeiro
conjunto contém 84 códigos, usados durante os ajustes; o segundo, 63 códigos
distintos, excluídos do primeiro manifesto. São 1.176 imagens no total, com
entrelinha nominal de 24 px, em três fontes já conhecidas pelo reconhecedor.
A inclinação é de ±4,5°, o papel cinza retém 70% da intensidade original, a
sombra varia suavemente, a curvatura usa um deslocamento parabólico e a
perspectiva altera a escala vertical em ±11%. Não são fotografias reais nem
representam todas as deformações de uma página encadernada.

| Condição | Ajuste: literal antes → depois (84 cada) | Validação separada: literal antes → depois (63 cada) |
| --- | ---: | ---: |
| Controle | 78 → 78 | 58 → 58 |
| Papel cinza | 0 → 78 | 0 → 61 |
| Sombra | 0 → 76 | 0 → 59 |
| Sombra + desfoque | 0 → 74 | 0 → 57 |
| Inclinação | 1 → 75 | 2 → 59 |
| Inclinação + sombra | 0 → 76 | 0 → 58 |
| Curvatura | 0 → 74 | 0 → 57 |
| Perspectiva vertical | 1 → 76 | 0 → 58 |
| **Total** | **80/672 → 607/672** | **60/504 → 467/504** |

Na validação separada, as sequências de alturas passaram de 92/504 para
497/504 e os sinais rítmicos de 4/24 para 24/24, sem acrescentar sinais aos
controles que não os contêm. Quatro imagens ficaram sem leitura (antes, 380).
O corpus padrão de 7.605 recortes e o avançado de 1.026 mantiveram os
resultados da quarta rodada; as cinco páginas fornecidas do Graduale Novum
também mantiveram as 62 edições de letra em 534 caracteres e o recorte do
Omnes manteve 61/61 alturas e 22/22 campos quadrados. A galeria em
`target/omr/photo-stress/gallery.html` permite conferir o original e a
hipótese em vermelho por condição; a validação tem galeria análoga.

A retificação ainda não é uma homografia 2D completa nem uma reconstrução
tridimensional da lombada: não altera x, requer linhas reconhecíveis em várias
faixas e pressupõe uma deformação vertical comum. Antes de processar livros,
é necessário testar fotografias reais mais deformadas, resoluções mais baixas,
sombras abruptas, páginas duplas e tipografias não presentes no catálogo.

## Sexta rodada: alturas e contexto dos sinais NABC

Diferentemente da notação quadrada, a altura NABC é uma coordenada gráfica
aproximada. A partir dos limites das formas e das métricas da fonte,
`symbols/heights.rs` estima a origem vertical de cada base, o passo da malha
e a origem padrão da faixa. O modo automático requer repetição de formas
com escala coerente e aderência à malha; a altura absoluta continua ambígua
quando não há referência tipográfica. Não usa a posição da nota quadrada.
A escala das amostras manuscritas treinadas não é tomada como métrica da
fonte. O perfil Novum usa uma origem a 1,20 entrelinha acima da pauta e
um passo de 1/4 de entrelinha, calibração experimental da edição, não uma
regra geral do NABC.

A tradução para GABC insere o descritor antes das letras e dos sufixos e
translada conjuntamente as alturas de todas as bases de um glifo composto.
Um pequeno recuo horizontal de Laon pode ser exportado com a sintaxe de
espaçamento negativo. Se uma letra isolada não tiver nenhum neuma de apoio,
o reconhecedor pode escolher a alternativa de forma quase tão semelhante
somente quando ela se repete em pelo menos três outros grupos da mesma faixa.
A alternativa contextual fica identificada no SVG. A segmentação também
aceita faixas Triplex cuja letra fica ligeiramente mais próxima da pauta.

### Exercícios de validação

```sh
cargo build --release -p notker-render -p notker-omr
python3 tests/omr/nabc_heights.py --generate --mode auto
python3 tests/omr/nabc_heights.py --generate --holdout --mode auto \
  --out target/omr/nabc-heights-holdout
```

São exercícios originais, com neumas em alturas diferentes, formas simples
e compostas, controle sem alturas adicionais, duas ordens das camadas,
entrelinhas de 24, 32 e 42 px e diferentes tamanhos NABC. Em cada resultado,
um campo só conta como correto quando a sequência quadrada também coincide;
assim uma falha da segmentação não aparece como um acerto NABC.

| Conjunto de 16 pautas | Antes | Agora |
| --- | ---: | ---: |
| São Galo, campos literais | 64/128 | 127/128 |
| Laon, campos literais | 64/128 | 128/128 |
| São Galo, campos com altura não padrão | 0/48 | 47/48 |
| Laon, campos com altura não padrão | 0/48 | 48/48 |

Não foram inseridas alturas extras nas 32 sílabas de controle de cada
tradição. Este conjunto foi usado durante os ajustes; as fontes são as
mesmas do catálogo. A segunda seleção, gerada depois dos ajustes, usa outras
alturas, sequências e tamanhos (8 pautas, 28 e 36 px). Nela, São Galo passou
de 40/64 para 64/64 e Laon de 40/64 para 61/64 campos literais, sem alturas
extras nos controles. As três divergências restantes de Laon são alturas
de formas corretamente identificadas em uma mesma pauta. As imagens e as
sobreposições por caso ficam na pasta de saída, junto ao manifesto e ao
relatório TSV.

Os corpora quadrados padrão e avançado foram reexecutados: preservaram
6.885/7.605 e 839/1.026 campos literais, respectivamente. Os 129 testes
automatizados passaram.

No recorte fornecido de Omnes, o perfil Novum passou de 0/22 para 10/22
campos literais de Laon (e de 0 para 8/22 na página completa), preservando
9/22 de São Galo e as alturas quadradas. Este resultado não é uma validação
independente da edição: parte das formas do modelo foi anotada neste mesmo
recorte, e a proporção vertical foi calibrada a partir dele. A síntese de
prefixos/subpunctis de componentes separados, a interpretação de figuras
compostas manuscritas, as letras significativas e o alinhamento no interior
dos melismas ainda limitam o NABC literal.

## Estado em 29/12/2026

A página de teste do *Graduale Triplex* é a comunhão *Omnes qui in Christo*, uma foto de 1600 × 1000
com 30 pixels entre as linhas. A referência é
[omnes-qui-in-christo.gabc](../examples/omnes-qui-in-christo.gabc). A foto não está no repositório.

| Parte | Situação |
| --- | --- |
| Alturas na foto do Triplex | 61 de 61 |
| Claves e barras na mesma foto | Duas claves de fá; a barra entre parênteses é preservada como `,?` |
| Letra e sílabas na mesma foto | 22/22, inclusive a palavra *estis* dividida entre pautas |
| Mesma foto ampliada, reduzida, desfocada, clareada, inclinada, comprimida ou com ruído | Alturas exatas, até 2 figuras erradas e até 8 erros de letra em 59 caracteres |
| Sete peças geradas pelo Notker | 7 edições em 569 alturas (antes, 10) |
| Sete peças geradas pelo GregorioTeX | 9 edições em 569 alturas (antes, 10) |
| Notação quadrada literal no recorte de Omnes | 22/22 sílabas (antes, 14/22) |
| NABC com modelo e perfil vertical Novum | 9/22 campos de São Galo, 10/22 de Laon (antes 0/22) |

A referência do *Omnes* é uma adaptação para o *Graduale Novum*. Inclui
alturas NABC explícitas, como `unhd`, que a leitura de `un` não recupera.
A comparação literal é uma medida da revisão necessária e não uma contagem
de glifos corretos.

### Cinco páginas do Graduale Novum

Para repetir a avaliação, forneça as fotos originais em ordem, seguidas pelo
recorte em maior resolução. As fotos ficam fora do repositório.

```sh
cargo run --release -p notker-omr --example novum -- \
  47.jpg 48.jpg 49.jpg 50.jpg 51.jpg omnes.jpg
```

| Página | Pautas | Fragmentos | Edições de letra antes | Agora | Letras de referência |
| --- | ---: | ---: | ---: | ---: | ---: |
| 47 | 5 | 1 | 33 | 9 | 143 |
| 48 | 7 | 1 | 88 | 16 | 100 |
| 49 | 5 | 2 | 24 | 11 | 87 |
| 50 | 6 | 2 | 25 | 10 | 101 |
| 51 | 5 | 2 | 25 | 16 | 103 |
| Total | 28 | 8 | 195 | 62 | 534 |

O [teste](../omr/examples/novum.rs) compara a letra do GABC com uma
transcrição manual sem acentos, caixa, espaços e pontuação. Expande æ e œ.
O recorte repete as duas últimas pautas da página 51 e fica fora da soma.
Nos dois tamanhos de *Omnes*, as 61 posições coincidiram com a referência.
Com o modelo NABC e `--nabc-heights novum`, o recorte atingiu 22/22 campos
quadrados, 9/22 de São Galo e 10/22 de Laon. Na página inteira, a notação
quadrada coincidiu em 18/22 e Laon em 8/22.
Ainda há erros de alturas no início das páginas 49 e 51.

Na primeira pauta da página 47, o teste procura 20 sinais simples marcados
à mão. Exige exportação do código esperado na tradição correta, com tolerância
de três pixels na borda esquerda. Encontrou 11 com as fontes e 17 com o
modelo. Essa amostra pequena deixa de fora sinais extras, variantes e
alinhamento silábico. A página 47 ficou fora do treino.

## Próximos passos

O estado acima é um registro de 29/12/2026, não uma medição executada a cada
mudança. Para retomar, siga [AGENTS.md](../AGENTS.md) e o
[mapa de continuidade](continuidade.md), e execute uma das tarefas abaixo
por vez. A prioridade é aumentar a qualidade da visão computacional e das
regras antes de introduzir redes neurais. Não altere o formato de saída
para melhorar artificialmente uma métrica.

Para o processamento de livros, consulte [OMR-5 a OMR-8](plano-implementacoes.md#3-omr-e-livros).

### OMR-1 — Medir generalização fora das amostras de ajuste

- [ ] Pendente. Depende de digitalizações e transcrições confiáveis da mesma
  edição, fornecidas ou autorizadas para uso. Não reutilize páginas de ajuste
  como teste independente.
- Escopo: ampliar o avaliador de `omr/examples/novum.rs` ou reutilizar a
  infraestrutura existente; separar os conjuntos de ajuste e avaliação, e
  guardar relatórios/overlays em `target/omr`. Não versionar fotos privadas.
- Aceite: publicar no relatório local, por página, contagens de pautas,
  alturas, claves, barras, sílabas e campos NABC com seus denominadores.
  Distinguir avaliação literal de avaliação parcial. Identificar
  sobreposições entre corpora e casos sem referência.
- Verificação: rodar `cargo test -p notker-omr` e os avaliadores sobre os
  dados disponíveis. Sem novos dados, registrar o bloqueio; não inventar
  uma taxa de acerto.

### OMR-2 — Traços finos e sinais fragmentados

- [ ] Pendente. Pode começar com o corpus sintético existente; a avaliação
  independente de fotografias fica condicionada à OMR-1.
- Escopo: localizar separadamente erros de segmentação e classificação em
  `omr/src/symbols.rs`, `omr/src/refine.rs` e etapas anteriores. Escolher
  um tipo de falha de cada vez; criar caso de teste que reproduza o erro.
- Aceite: o caso escolhido melhora com as mesmas entradas; comparar
  antes/depois no corpus padrão e avançado, sem ocultar regressões de alturas,
  sinais e claves. Revisar a sobreposição, não só a contagem agregada.
- Verificação: `cargo test -p notker-omr`,
  `npm run test:omr:square` e `npm run test:omr:square:advanced`.

### OMR-3 — Geometria e leitura de NABC

- [ ] Pendente. A avaliação completa em livros depende da OMR-1.
- Escopo: `omr/src/layers.rs`, `omr/src/align.rs` e módulos relacionados.
  Separar em intervenções pequenas: alturas relativas, reconhecimento de
  componentes (prefixo/sufixo/letras), e alinhamento dentro de melismas.
  Não mexer na classificação quadrada sem uma justificativa mensurável.
- Aceite: relatar cada tradição separadamente com os mesmos denominadores
  e controles; não inserir alturas extras nos controles negativos. Distinguir
  código literal, forma e alinhamento. A notação quadrada não pode perder
  qualidade sem que a regressão seja investigada e explicitada.
- Verificação: `cargo test -p notker-omr`, `npm run test:omr` e os ensaios
  NABC de alturas descritos acima, incluindo o conjunto holdout disponível.

### OMR-4 — Destacar leitura incerta na revisão do editor

- [ ] Pendente.
- Escopo: expor a informação de incerteza que a biblioteca já calcula,
  conferindo seus limites, na integração `src-tauri/src/omr.rs` e em
  `ui/ReferencePanel.vue`. Manter o reconhecimento independente da UI.
  Sem alterar automaticamente a música por uma hipótese incerta.
- Aceite: a pessoa distingue sinais omitidos, detecções e hipóteses de menor
  similaridade; consegue consultar a imagem original e corrigir o rascunho
  sem perder o conteúdo. Não apresentar similaridade como probabilidade
  calibrada de acerto.
- Verificação: `cargo test -p notker-omr`, `cargo test -p notker-desktop`,
  `npm run build` e `npm run test:drag`, complementados por revisão visual
  de imagens com casos conhecidos.

A revisão das figuras em `refine.rs` só atua em pautas com pelo menos 16 pixels
entre as linhas. Abaixo disso, ela corrigia algumas figuras e estragava outras.
