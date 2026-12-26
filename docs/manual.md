# Manual do Notker

O que o editor faz e onde encontrar cada função. Para começar do zero, siga o
[tutorial](tutorial.md). No app, os dois estão no menu **Ajuda**.

- [Visão geral](#visão-geral)
- [Arquivos](#arquivos)
- [Notas e neumas](#notas-e-neumas)
- [Sinais de pauta](#sinais-de-pauta)
- [Letra e anotações](#letra-e-anotações)
- [Seleção e passagens](#seleção-e-passagens)
- [Código GABC](#código-gabc)
- [Notação antiga (NABC)](#notação-antiga-nabc)
- [Aparência](#aparência)
- [Impressão e exportação](#impressão-e-exportação)
- [Ouvir](#ouvir)
- [Proteção do trabalho](#proteção-do-trabalho)
- [Configurações](#configurações)
- [Atalhos](#atalhos)
<!-- só no repositório -->
- [Terminal e biblioteca](#terminal-e-biblioteca)
<!-- fim -->
- [Enviar sugestão ou problema](#enviar-sugestão-ou-problema)
- [Limites](#limites)

## Visão geral

| Área | Função |
| --- | --- |
| Menus | Arquivo, Editar, Inserir, Exibir, Ouvir e Ajuda. |
| Busca de ações (`Ctrl+Shift+P`) | Encontra qualquer comando disponível pelo nome, com ou sem acentos. |
| Partitura | Edição direta na pauta. |
| Dividido | Pauta e código GABC lado a lado. |
| Código | Só o GABC. |
| Inspecionar | Mostra as caixas e medidas de cada elemento do desenho. |
| Painel lateral | **Paletas**, **NABC** e **Aparência**. |
| Canto inferior da mesa | Avisos de NABC, nota sob o ponteiro e zoom. O estado de gravação fica ao lado do título. |

![Busca de ações](tutorial/busca-acoes.png)

**Zoom:** `Ctrl++`, `Ctrl+-`, `Ctrl+0`, `Ctrl` + roda, ou o controle no canto inferior direito.
Arraste com o botão central para mover a página.

**Referência:** **Exibir → Referência (PDF ou imagem)** abre um PDF ou uma imagem ao lado da
pauta, para copiar de um livro.

## Arquivos

Ao abrir sem arquivo, a tela inicial oferece **Nova partitura**, **Abrir…**,
**Buscar no GregoBase**, **Partitura de exemplo** e os arquivos recentes. O exemplo
é a comunhão *Omnes qui in Christo*, conforme o Graduale Novum, com os neumas de Laon e de São Galo.

| Tarefa | Onde |
| --- | --- |
| Nova partitura | **Arquivo → Nova partitura** |
| Abrir `.gabc` ou `.nabc` | **Arquivo → Abrir…** |
| Buscar um canto no GregoBase | **Arquivo → Buscar no GregoBase…** |
| Salvar no arquivo aberto | **Arquivo → Salvar** (`Ctrl+S`) |
| Salvar com outro nome | **Arquivo → Salvar como GABC…** (`Ctrl+Shift+S`) |
| Reabrir um arquivo recente | Fim do menu **Arquivo** |
| Título, modo, autor e outros cabeçalhos | **Arquivo → Metadados da peça…** |

**GregoBase.** O Notker baixa a base de
[gregobase.net/downloads](https://gregobase.net/downloads/) e guarda as três
últimas cópias, usadas quando não há conexão. A primeira busca precisa de rede.
Cada resultado mostra a primeira pauta do canto. O selo vermelho com um neuma
indica que ele tem notação NABC.

**Preservação.** Sem edições, a regravação mantém o arquivo como estava. Se uma
edição exigir reformatar, aparece um aviso antes de gravar.

**Gravação.** Peças novas, recuperadas ou do GregoBase pedem um nome na primeira
vez. Se o arquivo mudou fora do Notker depois de aberto, o app pergunta antes de
substituí-lo. Arquivos antigos em Windows-1252 são abertos e gravados em UTF-8,
também com aviso.

**Uma janela.** Abrir outro arquivo com o Notker em uso troca a peça na janela
existente, depois de confirmar o descarte de alterações não salvas.

<!-- só no repositório -->
**Instalação.** Use o pacote `.deb`, `.rpm` ou AppImage no Linux e o instalador
`.exe` no Windows. A partir do código, `./tools/instalar-linux.sh` instala o app
e associa os arquivos `.gabc` e `.nabc`.
<!-- fim -->

## Notas e neumas

### Inserir

| Como | O que faz |
| --- | --- |
| Clicar numa forma da paleta e depois na pauta | Insere onde a prévia indicar. `Esc` termina. |
| Arrastar um item da paleta até a pauta | Aplica no ponto em que soltar. |
| **Adicionar nota** ou `Insert` | Acrescenta uma nota após a selecionada. |
| **Abrir sílaba** | Janela ampliada para compor um melisma, com as mesmas ferramentas da janela principal: paletas, NABC, aparência, borracha, teclado, atalhos e botão direito. Os comandos valem só para a sílaba aberta. |
| **Entrada por teclado** (`Ctrl+K`) | Digitar posições GABC em sequência. |

Formas simples: Punctum, Virga, Inclinatum, Quilisma, Oriscus, Stropha,
Virga invertida, Scapus, Quadratum, Quilisma quadratum e Linea.

Os neumas maiores se formam ao inserir várias notas na mesma sílaba. O climacus
usa uma Virga seguida de Inclinata descendentes. Para trocar um neuma pronto por
outro, use o botão direito → **Neuma**.

### Alterar

- **Altura:** arraste, ou `↑` e `↓`. `Esc` cancela o arrasto.
- **Forma:** `Shift` + clique em uma forma da paleta.
- **Apagar:** `Delete`, ou a **Borracha** (clique em notas e barras).

### Opções da nota e do neuma

Clique com o botão direito na nota, pressione `Shift+F10`, ou use
**Editar → Opções da nota e do neuma…**. As opções menos usadas ficam em seções
recolhidas. Cada aba reabre a última seção usada.

| Aba | Opções |
| --- | --- |
| Nota | Forma; mora e episemas; orientação do oriscus e do inclinatum; acrescentar ou excluir nota. |
| Nota → Marcas da nota | Mora dupla, cavum, linea cava, acentos e semicírculos (`r1`–`r5`). |
| Nota → União com a próxima nota | Fusão e espaço até a nota seguinte da mesma sílaba. |
| Nota → Inserir sinal de pauta | Barra, acidente, quebra ou clave, antes ou depois da nota. |
| Nota → Gravura avançada | Sinal coral (comum e NABC), linha suplementar fixa, espaço personalizado. |
| Nota → Polifonia e arcos | Segunda voz com puncta cava; arco, chave ou chave com acento, de comprimento fixo ou até outra nota. |
| Neuma | Initio debilis; deminutus e auctus; 19 modelos de neuma; substituir a figura ou acrescentar notas. |
| Sílaba | Letra, tradução, comentários, dividir e unir. |
| NABC | Edição da notação antiga. |

## Sinais de pauta

Escolha na paleta (ou pela busca de ações, `Ctrl+Shift+P`) e clique na posição desejada:

- **Divisões:** mínima, menor, maior, final, vírgula e dominicanas 1, 2, 3 e 6;
- **Claves:** dó, fá e dó com bemol, na linha apontada;
- **Acidentes:** bemol, bequadro e sustenido;
- **Custos** manual e **Quebra** de linha (entre sílabas).

`Shift` + clique numa divisão a insere após a nota atual. Para remover um sinal,
use o botão direito sobre ele ou a Borracha.

## Letra e anotações

| Tarefa | Como |
| --- | --- |
| Criar as sílabas de uma peça nova | Campo **Comece pela letra**. |
| Editar uma sílaba na pauta | Clique nela ou `F2`. |
| Editar várias | **Editar texto** (`Ctrl+L`). `Ctrl+←/→` navega entre os campos. |
| Colar um trecho | Em **Editar texto**, **Colar trecho**: `Om-nes qui in Chri-sto`. `_` deixa um grupo sem letra. |
| Formatar | Negrito, itálico, elisão, cor, sublinhado e versalete. |
| Símbolos | ℣, ℟, Ⱥ, œ́, ǽ, † e ∗. |
| Tradução, texto acima da pauta, área sem quebra | **Editar → Anotações da sílaba…** (`Ctrl+Shift+T`). |
| Dividir ou unir sílabas | **Editar → Opções da sílaba (dividir, comentar)…** ou **Editar → Unir com a próxima sílaba**. |
| Comentários | Na mesma janela, em **Comentários**. Aparecem como balões amarelos. |

Dividir exige duas notas. Sílabas com NABC não podem ser divididas nem unidas.

## Seleção e passagens

Selecione arrastando a partir de um espaço vazio, com `Shift` + clique,
`Shift+←/→`, ou `Ctrl+A` para tudo.

Com um trecho selecionado você pode copiar, recortar, colar, duplicar, transpor
um grau (`↑` `↓`), excluir ou ouvir.

- Sílabas completas levam letra, comentários e NABC.
- Trechos parciais levam só a música.
- Recortar e excluir conservam a letra, os sinais de pauta e o NABC no lugar.
- A área de transferência é interna ao Notker.

`Ctrl+Z` desfaz e `Ctrl+Shift+Z` refaz (até 100 alterações).

## Código GABC

Em **Dividido** ou **Código**, o texto válido é aplicado após uma pausa de
400 ms, ou já com `Ctrl+Enter`. Clicar numa nota localiza o código, e o inverso.

- `Ctrl+Espaço` sugere cabeçalhos, marcas e diretivas.
- `Ctrl+F` localiza e `Ctrl+H` substitui; `.*` ativa expressões regulares e
  `Aa` ignora maiúsculas.
- Um erro mostra linha e coluna; a última pauta válida continua visível.
  **Reverter** descarta o rascunho.

## Notação antiga (NABC)

São Galo e Laon, em até duas camadas editáveis na interface.

1. Abra a aba **NABC** do painel lateral.
2. Escolha a tradição e um neuma (há busca por nome ou código).
3. Clique na pauta para acrescentá-lo ao segmento.

Pelo botão direito (aba **NABC**) há o catálogo completo, letras significativas,
pontos e o ajuste de alinhamento entre segmentos. Na pauta, arraste um neuma
antigo para ajustar altura e espaço. O canto inferior avisa quando um código não tem
desenho.

<!-- só no repositório -->
Exemplos: [duas camadas](../examples/edicao-06-nabc.gabc),
[alinhamento](../examples/edicao-07-nabc.gabc) e
[sinais](../examples/edicao-09-nabc.gabc).
<!-- fim -->

## Aparência

**Exibir → Aparência…**. Vale para todas as peças e para a exportação, fica
salva neste computador e não altera o GABC.

![Painel de aparência](tutorial/aparencia.png)

| Seção | Ajustes |
| --- | --- |
| Fontes | Greciliae, Gregorio ou Granapadano (e variantes OP); fontes da letra, título, capitular e modo, inclusive as instaladas no sistema. |
| Notações antigas | Automática, uma linha acima ou abaixo, Triplex ou oculta; alinhamento de cada tradição. |
| Composição | Inicial, alinhamento da letra, última pauta, modo, título e o que mostrar. |
| Dimensões e espaços | Escala, margens, espessuras e espaçamentos. |
| Cores | Pauta, música, letra, inicial e rubricas; botão para o vermelho do Gregorio. |

## Impressão e exportação

**Impressão** (`Ctrl+P`): papel A4, A5 ou de 80 a 500 mm; margem, cabeçalho,
rodapé e numeração; várias peças e arquivos na ordem desejada; cada peça em
nova página; quebras de página manuais. Saída para a impressora ou **PDF
vetorial**.

No menu **Arquivo**, para a peça ativa:

| Exportação | Resultado |
| --- | --- |
| SVG | Vetorial, com as fontes incorporadas. |
| PNG | Imagem com 1840 pixels de largura. |
| PDF contínuo | Uma página longa, em imagem. |
| LaTeX + GABC | Pasta com `main.tex` e `partitura.gabc` para o GregorioTeX. |

Para compilar a pasta LaTeX:

```sh
gregorio -o partitura.gtex partitura.gabc
lualatex main.tex
lualatex main.tex
```

## Ouvir

`Espaço` toca a partir da nota atual, ou só o trecho selecionado. O andamento
vai de 30 a 240 BPM. O som é sintetizado, serve para conferir a melodia e não
interpreta as nuances rítmicas do canto. Notas com mora duram o dobro.

## Proteção do trabalho

- Fechar, abrir ou criar uma peça com alterações pede confirmação.
- Há uma cópia de recuperação local; se o app for encerrado de forma
  inesperada, ele oferece recuperá-la. O arquivo original não é alterado.
- A recuperação não guarda o histórico de desfazer.

## Configurações

**Editar → Configurações…** (`Ctrl+,`). As mudanças valem na hora e ficam neste computador.

| Opção | Efeito |
| --- | --- |
| **Tema** | **Automático** segue o sistema; **Pergaminho** é claro e **Vigília** é escuro. A folha continua branca. |
| **Vista inicial** | Partitura, Dividido ou Código ao abrir o app. |
| **Começar com** | Tela inicial ou partitura em branco, quando nenhum arquivo é aberto. |
| **Ouvir a nota ao editar** | Toca a nota inserida ou movida. |
| **Andamento padrão, em BPM** | Andamento ao abrir o app. O campo ao lado do botão de tocar vale só para a sessão. |
| **Atalhos** | Troca as combinações das nove ações principais. |

## Atalhos

| Ação | Atalho |
| --- | --- |
| Buscar ações | `Ctrl+Shift+P` |
| Configurações | `Ctrl+,` |
| Nova, abrir, salvar, imprimir | `Ctrl+N`, `Ctrl+O`, `Ctrl+S`, `Ctrl+P` |
| Salvar como | `Ctrl+Shift+S` |
| Editar letra / entrada por teclado | `Ctrl+L` / `Ctrl+K` |
| Metadados / anotações | `Ctrl+Shift+M` / `Ctrl+Shift+T` |
| Desfazer / refazer | `Ctrl+Z` / `Ctrl+Shift+Z` ou `Ctrl+Y` |
| Nota anterior ou seguinte | `←` `→` |
| Subir ou descer | `↑` `↓` |
| Inserir / apagar nota | `Insert` / `Delete` |
| Letra na pauta | `F2` |
| Menu de contexto | `Shift+F10` |
| Selecionar tudo | `Ctrl+A` |
| Copiar, recortar, colar, duplicar | `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+D` |
| Ouvir ou pausar | `Espaço` |
| Sair da ferramenta ou seleção | `Esc` |

Os nove atalhos das quatro primeiras linhas depois das configurações podem ser trocados em
**Editar → Configurações…**, aba **Atalhos**.

<!-- só no repositório -->
## Terminal e biblioteca

O conversor de linha de comando não precisa da interface:

```sh
cargo run -p notker -- --help
```

Ele também converte GABC e GLY, um recurso experimental sem suporte nesta
versão. A biblioteca Rust é descrita no
[guia de desenvolvimento](desenvolvimento.md#modelo-musical-em-rust).

Para testes com usuários, defina `NOTKER_SESSAO` com um caminho de arquivo: o
app registra cliques, teclas e a partitura, e avisa na barra de menus.
<!-- fim -->

## Enviar sugestão ou problema

**Ajuda → Enviar sugestão ou problema** abre uma janela para escrever o relato. Você
escolhe se inclui os dados técnicos e o GABC da partitura, confere em **Ver o que será
enviado** e usa **Copiar relato** para colar em uma mensagem. O Notker não envia nada
sozinho. Quando uma operação falha, o aviso fica na tela até ser fechado, e **Relatar**
abre a mesma janela.

## Limites

- A pauta é uma prévia de trabalho; neumas complexos e sinais especiais podem
  sair simplificados em relação ao GregorioTeX.
- Só as duas primeiras camadas NABC são desenhadas; as demais são preservadas.
- Diretivas TeX arbitrárias são mantidas no código, sem desenho.
