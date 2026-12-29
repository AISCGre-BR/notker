# Da imagem ao GABC com o notker-omr

O `notker-omr` é uma biblioteca Rust e um programa de terminal para reconhecer canto
gregoriano impresso. O resultado é um rascunho editável. Abra o GABC no Notker com
a imagem ao lado para conferir a transcrição.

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
ficam separados por `/`. A posição vertical dos sinais e a divisão exata
em segmentos dentro de um melisma ainda exigem revisão manual.

### Usar e treinar o modelo do Graduale Novum

```sh
cargo run --release -p notker-omr -- pagina.jpg --nabc \
  --nabc-model omr/data/novum.model --split cantos -o leitura.gabc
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

## Estado em 29/12/2026

A página de teste do *Graduale Triplex* é a comunhão *Omnes qui in Christo*, uma foto de 1600 × 1000
com 30 pixels entre as linhas. A referência é
[omnes-qui-in-christo.gabc](../examples/omnes-qui-in-christo.gabc). A foto não está no repositório.

| Parte | Situação |
| --- | --- |
| Alturas na foto do Triplex | 61 de 61 |
| Claves e barras na mesma foto | Duas claves de fá na terceira linha. A barra entre parênteses vira barra comum |
| Letra e sílabas na mesma foto | 22/22, inclusive a palavra *estis* dividida entre pautas |
| Mesma foto ampliada, reduzida, desfocada, clareada, inclinada, comprimida ou com ruído | Alturas exatas, até 2 figuras erradas e até 8 erros de letra em 59 caracteres |
| Sete peças geradas pelo Notker | 10 edições em 569 alturas |
| NABC na foto com `--nabc` | 39 sinais exportados. Coincidiram literalmente 4/22 campos de São Galo e 0/22 de Laon |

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
Ainda há erros de alturas no início das páginas 49 e 51.

Na primeira pauta da página 47, o teste procura 20 sinais simples marcados
à mão. Exige exportação do código esperado na tradição correta, com tolerância
de três pixels na borda esquerda. Encontrou 11 com as fontes e 17 com o
modelo. Essa amostra pequena deixa de fora sinais extras, variantes e
alinhamento silábico. A página 47 ficou fora do treino.

## Próximos passos

1. Testar outras páginas digitalizadas com transcrições da mesma edição.
2. Melhorar o reconhecimento de traços finos e sinais fragmentados em baixa resolução.
3. Recuperar alturas NABC, diferenças entre variantes e alinhamento dentro dos melismas.
4. Ligar a conferência e a correção das hipóteses ao editor.

A revisão das figuras em `refine.rs` só atua em pautas com pelo menos 16 pixels
entre as linhas. Abaixo disso, ela corrigia algumas figuras e estragava outras.
