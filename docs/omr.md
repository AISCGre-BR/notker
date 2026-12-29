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

Em páginas do *Graduale Triplex*, os neumas de Laon e de São Galo também aparecem em vermelho. São
palpites ainda pouco confiáveis e não entram no GABC.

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
e rubricas podem confundir a leitura. O módulo não transcreve NABC, manuscritos,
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

## Estado em 29/12/2026

A página de teste do *Graduale Triplex* é a comunhão *Omnes qui in Christo*, uma foto de 1600 × 1000
com 30 pixels entre as linhas. A referência é
[omnes-qui-in-christo.gabc](../examples/omnes-qui-in-christo.gabc). A foto não está no repositório.

| Parte | Situação |
| --- | --- |
| Alturas na foto do Triplex | 61 de 61 |
| Figuras, barras e clave na mesma foto | Todas certas. A barra entre parênteses vira barra comum |
| Letra e sílabas na mesma foto | Sem erros |
| Mesma foto ampliada, reduzida, desfocada, clareada, inclinada, comprimida ou com ruído | Alturas exatas, até 2 figuras erradas e até 8 erros de letra em 59 caracteres |
| Sete peças geradas pelo Notker | 10 edições em 569 alturas |
| Neumas de Laon e São Galo | Separados da pauta e mostrados em vermelho, com muitos palpites errados. Não entram no GABC |

O que falta, em ordem sugerida:

1. Testar outras páginas do Triplex. As medidas de [refine.rs](../omr/src/refine.rs) e de
   [symbols.rs](../omr/src/symbols.rs) foram ajustadas com uma única página.
2. Melhorar a letra em imagens desfocadas ou reduzidas.
3. Transcrever os neumas em NABC: reconhecer melhor os sinais, ler as letras significativas, ligar
   cada sinal à sílaba e gravar no GABC.
4. Ligar o reconhecimento ao editor, por exemplo em **Copiar de um PDF ou imagem**. Hoje ele só existe como
   biblioteca e programa de terminal.
5. Criar um teste de página inteira do Triplex. Os atuais usam figuras e letras desenhadas.

A revisão das figuras em `refine.rs` só atua em pautas com 16 pixels ou mais entre as linhas. Abaixo disso,
ela corrigia algumas figuras e estragava outras.
