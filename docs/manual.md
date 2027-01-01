# Manual do Notker

O que o editor faz e onde encontrar cada função. Para começar do zero, siga o
[tutorial](tutorial.md). No app, os dois estão no menu **Ajuda**.

- [Visão geral](#visão-geral)
- [Arquivos](#arquivos)
- [Notas e neumas](#notas-e-neumas)
- [Sinais de pauta](#sinais-de-pauta)
- [Letra e anotações](#letra-e-anotações)
- [Seleção e passagens](#seleção-e-passagens)
- [Projetos](#projetos)
- [Código GABC](#código-gabc)
- [Notação antiga (NABC)](#notação-antiga-nabc)
- [Aparência](#aparência)
- [Notação moderna](#notação-moderna)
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
| Busca de ações (`Ctrl+Shift+P`) | Encontra comandos, formas e sinais pelo nome ou por sinônimos, com ou sem acentos. Os indisponíveis no momento aparecem apagados. |
| Partitura | Edição direta na pauta. |
| Dividido | Pauta e código GABC lado a lado. |
| Código | Só o GABC, em **Exibir → Código**. |
| Texto | Pauta com a letra, a tradução e o título ao lado, no lugar do painel lateral. |
| Moderna | A peça na pauta de cinco linhas, só para ver, imprimir e salvar em PDF. Veja [Notação moderna](#notação-moderna). |
| Inspecionar | Mostra as caixas e medidas de cada elemento do desenho, em **Exibir → Inspecionar**. |
| Painel lateral | **Paletas**, **NABC** e **Aparência**. Começa aberto no perfil iniciante e recolhido no avançado; cada ícone abre o seu grupo. **Recolher painel** volta à faixa, que nunca some. |
| Barras de ferramentas | Início, Editar, Notação, Texto, NABC, Aparência, Estudo e Projeto. A seta à direita recolhe a faixa; clicar em uma categoria a expande. Mudar de categoria não muda a vista nem a ferramenta ativa. As setas laterais aparecem quando há mais comandos ou categorias do que cabem na janela. |
| Canto inferior da mesa | Avisos de NABC, nota sob o ponteiro e zoom. O estado de gravação fica ao lado do título. |

![Busca de ações](tutorial/busca-acoes.png)

**Tour:** **Ajuda → Tour pela janela** apresenta cada parte em doze passos. Na primeira vez, a
tela inicial também oferece **Fazer o tour**.

**Zoom:** `Ctrl++`, `Ctrl+-`, `Ctrl+0`, `Ctrl` + roda, ou o controle no canto inferior direito.
O zoom escolhido fica até você abrir outra peça. **Exibir → Ajustar à largura** volta a seguir a janela.
No trackpad, a pinça amplia a partitura no ponto em que estão os dedos, e arrastar com dois dedos
move a folha em qualquer direção. Os painéis e os botões não mudam de tamanho.
Arraste com o botão central para mover a página.

### Perfis da interface

Em **Editar → Configurações → Geral**, escolha o perfil da interface. Também é possível alternar por **Exibir → Interface iniciante** ou **Exibir → Interface avançada**. O perfil iniciante mostra ícones com nomes e dicas mais detalhadas; o avançado usa uma faixa compacta. Ambos têm os mesmos comandos. O perfil, o estado do painel e o recolhimento da faixa são salvos localmente, sem modificar a partitura.

### Ferramentas

A barra mostra a ferramenta em uso. Fora de **Selecionar**, a faixa acima da pauta diz o nome do
modo. Ao inserir e com a borracha, a mesa também ganha uma moldura colorida.

| Ferramenta | O que o clique faz |
| --- | --- |
| **Selecionar** | Escolhe qualquer elemento: nota, sinal, neuma NABC, letra, barra ou título. Um clique em um elemento mostra as ferramentas e os comandos correspondentes; o painel recolhido continua recolhido. Use **Todas as ferramentas** para acessar as demais paletas. O clique duplo abre o editor do elemento. Arrastar uma nota muda a altura; arrastar a partir de um espaço vazio desenha um retângulo de seleção. |
| **Mão** (`H`) | Só move a folha. Nem o clique nem as teclas alteram a peça. |
| **Zoom** | Amplia no ponto clicado, ou o trecho que você arrastar. `Shift` + clique e o botão direito afastam. |
| **Inserir** | Cada clique na pauta põe a última forma escolhida na paleta. |
| **Borracha** | Apaga o elemento clicado. |

`Esc` volta a **Selecionar**. As três primeiras também estão no menu **Exibir**.

**Referência:** o botão **Referência**, na barra, abre um PDF ou uma imagem ao lado da pauta, para
copiar de um livro. Outro clique a esconde sem fechar o arquivo.
Arraste para mover a página, como com a ferramenta **Mão**. A pinça ou `Ctrl` + roda ampliam sob o ponteiro.
Usar **Abrir PDF ou imagem** dentro do painel troca apenas a referência e mantém a peça em edição.

## Arquivos

Na primeira abertura, escolha idioma, nome ou apelido para a saudação e, se quiser, o nome do autor da edição a gravar nos metadados dos arquivos exportados. Escolha também a **Pasta do Notker** (Documentos/Notker por padrão), perfil da interface, tema, vista e tela inicial, e se deseja ouvir cada nota ao editar. A opção de guardar a partitura editável dentro de PDFs e imagens exportados começa marcada em instalações novas; pode desmarcá-la. Confirme em **Começar a usar**. As mesmas opções ficam em **Configurações**, sem precisar refazer a configuração inicial. Instalações que já guardaram preferências não precisam responder novamente.

Ao abrir sem arquivo (com a tela inicial selecionada nas preferências), a tela inicial oferece **Nova partitura**, **Novo projeto**, **Abrir…**,
**Buscar no GregoBase**, **Copiar de um PDF ou imagem**, **Partitura de exemplo** e os últimos arquivos abertos. O exemplo
é a comunhão *Omnes qui in Christo*, conforme o Graduale Novum, com os neumas de Laon e de São Galo.

| Tarefa | Onde |
| --- | --- |
| Voltar à tela inicial | **Arquivo → Tela inicial**, ou um clique no logo do Notker |
| Nova partitura | **Arquivo → Nova partitura** |
| Abrir `.gabc`, `.nabc`, PDF ou imagem | **Arquivo → Abrir…** |
| Buscar um canto no GregoBase | **Arquivo → Buscar no GregoBase…** |
| Salvar no arquivo aberto | **Arquivo → Salvar** (`Ctrl+S`) |
| Salvar com outro nome | **Arquivo → Salvar como…** (`Ctrl+Shift+S`) |
| Reabrir um dos últimos arquivos | **Últimos arquivos abertos**, na tela inicial e no fim do menu **Arquivo** |
| Título, modo, autor e outros cabeçalhos | **Arquivo → Título e dados da peça…** (`Ctrl+Shift+M`), ou clique duplo no título da folha |

**Nova partitura** abre três opções. Escolha **Começar do zero**, procure uma peça
no GregoBase ou abra um PDF ou uma imagem como referência ao lado da pauta em
branco. Para trocar só o original durante a edição, use **Abrir PDF ou imagem**
no painel **Referência**. Também é possível arrastar uma partitura, PDF ou imagem
do gerenciador de arquivos e soltá-la na janela do editor. Solte um arquivo por
vez; o Notker confirma a saída de uma peça com alterações. No Linux e macOS,
uma partitura recebida pelo sistema pode ser vinculada ao arquivo original;
quando a WebView fornece apenas o conteúdo (inclusive no Windows), soltar
abre uma cópia editável e o primeiro salvamento pede o destino. Use **Abrir…** para editar o original no Windows ou importar arquivos
grandes.

### Histórico local com Git

Para uma partitura ou projeto já salvo, use **Arquivo → Histórico e alterações (Git)**
ou a ação Git na aba **Projeto**. Com o Git instalado e o arquivo em um
repositório local, o diálogo mostra branch, estado, histórico recente e
diferenças preparadas e não preparadas do arquivo. A consulta é somente leitura,
não inclui outros arquivos e mostra o conteúdo salvo no disco, não o rascunho
do editor. Atualize a consulta após salvar. Ainda não há inicialização de
repositórios, commits, sincronização remota ou resolução de conflitos pelo Notker.

Na vista Código ou Dividido, um GABC salvo em Git exibe a autoria da linha
atual abaixo do código: autor, data e horário local, hash abreviado e mensagem
do commit. Passe o mouse para consultar o hash completo. Linhas novas ou
alteradas sem commit são indicadas como tal, inclusive alterações ainda não
salvas; mudar a posição de uma linha intacta não muda sua autoria. Projetos
.notker não têm essa indicação por linha, pois guardam os GABC em JSON.

### Abrir PDF ou imagem

Use **Arquivo → Abrir…** ou **Copiar de um PDF ou imagem** na tela inicial. O Notker
procura primeiro o GABC incorporado no PDF, PNG ou SVG. Se encontrar, recupera o
código e mostra o original ao lado. Também é possível abrir fotos JPEG e digitalizações TIFF.

Sem o código, o reconhecimento óptico de partituras (OMR, em beta) tenta ler a
notação quadrada e a letra no próprio computador. Em PDFs, o Notker reúne as páginas
reconhecidas em um rascunho na ordem do arquivo. Confira as claves, as notas,
as sílabas e as mudanças de página. Expanda os avisos no painel de referência para
ver quais páginas ficaram de fora ou têm leitura incerta.

Marque **Mostrar leitura do OMR em vermelho** para comparar os sinais e a letra
reconhecidos com o original. A camada acompanha o zoom e mostra a leitura inicial,
mesmo depois de você editar a partitura.

Se nenhuma pauta for reconhecida, o Notker abre uma partitura nova para cópia manual.
Use **Salvar** para escolher um arquivo GABC. O PDF ou a imagem permanece intacto.

### Buscar no GregoBase

O Notker baixa a base de
[gregobase.net/downloads](https://gregobase.net/downloads/) e guarda as três
últimas cópias, usadas quando não há conexão. A primeira busca precisa de rede.
Escreva partes do título, do tipo (como *introitus*) ou do livro (como *liber usualis*) e, se quiser,
escolha o modo ao lado. Só com o modo, a lista traz todos os cantos dele.
Combine a busca com o tipo de canto e o filtro **Com NABC** ou **Sem NABC**.
Cada resultado mostra o identificador, a primeira pauta e a quantidade de pautas
calculada com o estilo padrão da prévia. Uma versão com uma única pauta pode
trazer a melodia de uma estrofe inteira. O selo vermelho indica NABC.
Com o campo vazio e sem filtros, a janela mostra as
**Últimas buscas**: clique em uma para repeti-la, ou em **Limpar** para esquecer todas.

**Retirar sinais.** A seção **Retirar sinais ao abrir** começa expandida. Clique no título para
recolhê-la e ver mais resultados. Para marcar os episemas horizontais e verticais e os pontos
mora, clique em **Como na edição Vaticana**. Confira também as escolhas da letra e das quebras
de linha. As prévias mostram o resultado. O Notker guarda as escolhas e as compartilha com
a aba **Editar** da faixa de ferramentas.

**Barras duplas.** Entre as mesmas opções, **Depois das barras duplas** pode começar outra linha em
cada uma: **Quebrar a linha sem esticar** ou **Quebrar a linha e esticar**. Quebras que o canto já
tenha ficam como estão.

**Título na folha.** O diálogo do título tem uma prévia e a opção de mostrar ou não o título, a
parte litúrgica, a ocasião e a referência. Em **Fonte, tamanho e cor**, ajuste o título, o
subtítulo, a referência e o modo; são os mesmos ajustes do painel **Aparência**. Os demais cabeçalhos ficam em **Outros dados**.

**Preservação.** Sem edições, a regravação mantém o arquivo como estava. Se uma
edição exigir reformatar, aparece um aviso antes de gravar.

**Gravação.** Peças novas, recuperadas ou do GregoBase pedem um nome na primeira
vez. Para partituras e projetos, a janela sugere a pasta **Notker** em Documentos
e cria a pasta se necessário. Você pode escolher outro destino. Se o arquivo mudou
fora do Notker depois de aberto, o app pergunta antes de
substituí-lo. Arquivos antigos em Windows-1252 são abertos e gravados em UTF-8,
também com aviso.

**Uma janela.** Abrir outro arquivo com o Notker em uso troca a peça na janela
existente, depois de confirmar o descarte de alterações não salvas.

<!-- só no repositório -->
**Instalação.** No macOS, abra o DMG para Apple Silicon ou Intel e arraste o Notker para Aplicativos.
No Windows, extraia o `.zip` baixado e abra o `.exe`; ele não precisa ser instalado. Para abrir partituras com
dois cliques, use “Abrir com”, do Windows, em um arquivo `.gabc` e escolha o Notker. No Linux, use o AppImage. A partir do código, `./tools/instalar-linux.sh` instala o app
e associa os arquivos `.gabc` e `.nabc`.
<!-- fim -->

## Notas e neumas

Ao selecionar uma nota, o painel lateral mostra as ferramentas de edição e
as divisões. Use **Todas as ferramentas** para acessar o restante ou pesquise
pelo nome. Para trocar uma barra, clique nela e escolha outra divisão na
paleta. A mesma barra continua marcada depois da troca, permitindo escolher outro tipo sem clicar novamente na pauta. `Ctrl+Z` desfaz a troca.

### Claves

Clique em uma clave escrita na partitura e use ↑ ou ↓ para mudar sua linha,
uma de cada vez. Também pode escolher a linha e trocar dó, fá ou a variante
com bemol no painel lateral. A mesma clave permanece selecionada e a troca
pode ser desfeita com Ctrl+Z. As claves repetidas automaticamente no começo
dos sistemas não são novas claves editáveis.

O Gregorio 6.2.0 aceita c1–c4, cb1–cb4, f1–f4 e fb1–fb4 no tetragrama:
a clave de fá na primeira linha é incomum, mas válida. Em uma pauta de
duas, três ou cinco linhas, vale a mesma regra, limitada à quantidade de
linhas indicada em staff-lines. As setas param no limite, sem dar a volta.
No código, uma grafia de clave fora da faixa é preservada para correção,
mas não é interpretada como música.


### Inserir

| Como | O que faz |
| --- | --- |
| Clicar numa forma da paleta e depois na pauta | Insere onde a prévia indicar. Para inserir sem substituir a seleção, use **Inserir notas** em Início, Notação ou na paleta do perfil iniciante. Clique em **Voltar a selecionar** para terminar. |
| Arrastar um item da paleta até a pauta | Aplica no ponto em que soltar. |
| `Insert` ou **Inserir → Nota depois da selecionada** | Acrescenta uma nota após a selecionada. |
| **Abrir melisma** (aba Início ou Texto) | Janela ampliada para compor um melisma, com as mesmas ferramentas da janela principal: paletas, NABC, aparência, borracha, teclado, atalhos e botão direito. Os comandos valem só para a sílaba aberta. |
| **Entrada por teclado** (`Ctrl+K`) | Escrever em GABC com a pauta à vista. |

Formas simples: Punctum, Virga, Inclinatum, Quilisma, Oriscus, Stropha,
Virga invertida, Scapus, Quadratum, Quilisma quadratum e Linea.

Os neumas maiores se formam ao inserir várias notas na mesma sílaba. O climacus
usa uma Virga seguida de Inclinata descendentes. Para trocar um neuma pronto por
outro, use **Editar → Ajustes avançados da nota…**, em **Trocar ou acrescentar notas**.

**Entrada por teclado.** Uma faixa acima da pauta mostra o código, com o cursor depois da nota
selecionada. Digite qualquer GABC: notas, formas, sinais, barras e letra. A pauta acompanha.

- `(` já abre e fecha os parênteses, e `)` passa por cima do que se fechou. Para a sílaba seguinte,
  digite `)ri(`.
- Clicar em uma nota leva o cursor até ela.
- Em **Dividido**, o cursor vai para o próprio painel do código.
- `Esc` sai. Se houver um erro, corrija-o ou use **Reverter**.

### Alterar

- **Altura:** arraste, ou `↑` e `↓`. `Esc` cancela o arrasto.
- **Forma:** selecione a nota, clique em **Mudar forma** na aba Notação e depois em outra forma da paleta. A forma atual fica marcada. **Neumas compostos** abre diretamente os modelos dos ajustes avançados.
- **Várias notas:** com um trecho selecionado, a forma, a mora, os episemas e as marcas valem para
  todas. Se alguma já tem o sinal, o primeiro clique o tira de todas; o seguinte o põe em todas. O
  botão direito sobre o trecho faz o mesmo.
- **Apagar:** `Delete`, ou a **Borracha**.
- **Borracha:** apaga só o elemento clicado, seja nota, episema, mora, barra, clave, acidente, quebra,
  letra, tradução, texto acima da pauta, comentário, neuma NABC, arco, título ou modo. O que será
  apagado fica destacado sob o ponteiro, e `Ctrl+Z` desfaz.
- **Retirar sinais da peça inteira:** na aba **Editar**, clique em **Retirar sinais**.
  Para retirar os sinais rítmicos, clique em **Como na edição Vaticana**, confira as outras
  opções e clique em **Aplicar**. O mesmo comando está no menu **Editar → Retirar sinais (episemas, ij., asteriscos)…**.
  As notas e as barras ficam, e `Ctrl+Z` desfaz. A janela abre com as últimas opções usadas, aqui ou
  na busca no GregoBase. Se a peça já não tem aqueles sinais, um aviso diz que nada mudou.

### Botão direito

O menu tem só o que se faz ali, sobre o elemento clicado. `Shift+F10` o abre pelo teclado.

| Sobre | O menu oferece |
| --- | --- |
| Nota ou trecho | **Mora**, **Episema H** e **Episema V**; letra, texto acima da pauta, tradução e comentário da sílaba; acrescentar nota, quebra de linha, dividir a sílaba, ajustes avançados e excluir. |
| Letra, tradução ou texto acima da pauta | Editar, cor e tamanho, apagar. |
| Neuma antigo | Editar a transcrição, ou apagar. |
| Barra, clave, acidente ou quebra | Remover. |

### Liquescência e marcas

Escolha uma nota e clique no sinal, na aba **Paletas**. Outro clique o tira.

| Seção | Sinais |
| --- | --- |
| **Liquescência** | Deminutus e auctus, na última nota do neuma; initio debilis, na primeira. Serve qualquer nota do neuma. |
| **Marcas da nota** | Mora dupla, cavum, linea cava, acentos, círculo e semicírculos (`r1`–`r5`). Valem para todas as notas selecionadas. |

### Ajustes avançados

**Editar → Ajustes avançados da nota…**, ou o botão direito em uma nota, abre uma janela com o que se usa
pouco. Ela mostra a nota atual, e cada mudança vale na hora.

| Seção | Opções |
| --- | --- |
| **Trocar ou acrescentar notas** | Trocar o neuma por outro, acrescentar notas ou aplicar um dos 19 modelos. |
| **Espaço até a próxima nota** | Fusão com a nota seguinte da mesma sílaba, ou o espaço até ela. |
| **Polifonia e arcos** | Segunda voz com puncta cava; arco, chave ou chave com acento, de comprimento fixo ou até outra nota. |
| **Gravura avançada** | Sinal coral (comum e NABC), linha suplementar fixa, custos na quebra de linha. |

O oriscus e o inclinatum têm também a **Orientação**.

## Sinais de pauta

Escolha na paleta (ou pela busca de ações, `Ctrl+Shift+P`) e clique na posição desejada:

- **Divisões:** mínima, menor, maior, final, vírgula e dominicanas 1, 2, 3 e 6;
- **Claves:** dó, fá e dó com bemol, na linha apontada;
- **Acidentes:** bemol, bequadro e sustenido;
- **Custos** manual e duas quebras de linha, entre sílabas: **Quebra esticada** e **Quebra sem esticar**.

`Shift` + clique numa divisão da paleta a insere após a nota atual. Para remover um sinal,
use o botão direito sobre ele ou a Borracha.

### Quebra de linha

| Tarefa | Como |
| --- | --- |
| Começar outra linha depois da sílaba | `Ctrl+Enter` ou **Inserir → Quebra de linha depois da sílaba**. A barra e o asterisco que seguem a sílaba ficam com ela. |
| Pôr a quebra com o mouse | Escolha o tipo no painel lateral e clique na sílaba. A quebra entra depois dela, ou antes, conforme **Quebra de linha ao clicar** nas **Configurações**. |
| Quebrar junto de uma barra | Clique na barra, na nota anterior ou na seguinte. A quebra fica sempre depois da barra, para a frase terminar com a divisão. |
| Desfazer a quebra | `Ctrl+Enter` de novo; clique no ↵ e `Delete`; ou a Borracha no ↵. |
| Escolher o tipo | No painel lateral, em **Claves e quebras**: **Quebra esticada** leva as notas até a margem; **Quebra sem esticar** deixa o resto da pauta em branco. Inserir um tipo onde há o outro faz a troca. |
| Forçar ou retirar o custos | **Editar → Ajustes avançados da nota…**, em **Gravura avançada**, **Custos na quebra de linha**. |

No GABC, são o `z` e o `Z` do Gregorio. `Ctrl+Enter` usa a esticada.

## Letra e anotações

| Tarefa | Como |
| --- | --- |
| Criar as sílabas de uma peça nova | Campo **Comece pela letra**. |
| Editar uma sílaba na pauta | Clique duplo nela, ou `F2`. |
| Editar várias | Vista **Texto** (`Ctrl+L`): a letra inteira em um texto só, em sílabas. A folha acompanha o que você escreve. Veja [Letra inteira](#letra-inteira). |
| Formatar | Negrito, itálico, elisão, cor, sublinhado e versalete. |
| Símbolos | ℣, ℟, Ⱥ, œ́, ǽ, † e ∗. Os três primeiros entram com ponto e têm cor própria; mude isso em **Configurações**. |
| Texto acima da pauta | Clique em **Vários textos acima da pauta** na aba Texto, aponte para o lugar e clique: o campo abre ali. Veja [Marcações acima da pauta](#marcações-acima-da-pauta). |
| Tradução | Vista **Texto**, **Inserir → Tradução da peça…**, ou clique duplo em uma tradução que já existe. Veja [Tradução](#tradução). |
| Área sem quebra | **Editar → Anotações da sílaba…** (`Ctrl+Shift+T`). |
| Dividir ou unir sílabas | **Editar → Dividir sílaba…** ou **Editar → Unir com a próxima sílaba**. |
| Comentários | **Inserir → Comentário na sílaba…**, ou **Comentário** na aba Texto. Aparecem como balões amarelos; dê um clique duplo em um para editar. A janela lista os outros comentários da peça. Não são impressos. |

### Marcações acima da pauta

Para *Schola*, *Todos* e outras indicações:

1. Clique em **Vários textos acima da pauta** na aba Texto. Sob o ponteiro aparece onde o texto vai começar.
2. Clique no lugar. Escreva e tecle `Enter`, ou escolha uma das sugestões, que incluem os textos já
   usados na peça.
3. Clique no próximo lugar. A cor e o tamanho do último texto se repetem. `Esc` termina.

Um clique em um texto que já existe o abre para mudar ou apagar. O texto é separado da letra: fonte,
tamanho e cor de todos ficam em **Aparência**, seção **Textos**.

Como no Gregorio, um texto longo passa por cima das notas seguintes sem afastá-las. Só há mais espaço
quando dois textos se cobririam. Perto da margem, o texto recua para caber.

### Cifras para acompanhamento

Selecione a nota onde o acorde começa e clique em **Cifra** na barra de
ferramentas (Início ou Texto). Digite o acorde e pressione `Enter`.
Para mudar de acorde durante um melisma, selecione outra nota da mesma
sílaba e repita o comando.
Um clique duplo em uma cifra existente abre o mesmo editor para mudar ou
apagar. Aceita, por exemplo, `Am`, `C#m7/G#`, `Bbmaj7`, `G7(b9)` e
`C6/9`. Os acidentes são normalizados para ♯ e ♭.

Cifras e rubricas podem coexistir e são editáveis separadamente. Em
**Aparência**, seção **Textos**, ajuste **Cor das cifras**, **Tamanho das cifras**
ou desative **Mostrar cifras** para imprimir sem os acordes.
Na vista moderna, as cifras acompanham a transposição, inclusive o baixo
de inversão; a edição altera o acorde original, não o acorde transposto.

A primeira nota usa a indicação da sílaba (`<alt>…</alt>`). Nas demais,
o Notker escreve `[alt:…]` antes da nota de destino. No exemplo, a primeira
cifra acompanha `g` e a segunda começa em `h`. Digite `G7(b9)` no editor.
O Notker acrescenta os escapes `$` nos parênteses da diretiva para que o
Gregorio leia a extensão inteira.

```gabc
(c4) A<alt>\NotkerCifra{C♯m7/G♯} Solo</alt>(g[alt:\NotkerCifra{G7$(♭9$)}]/h) be(i) (::)
```

A exportação LaTeX inclui `notker.sty`, necessário para compilar esse
GABC com GregorioTeX. Em um documento LaTeX próprio, copie o pacote e
carregue `\usepackage{notker}`. Para outros leitores GABC sem o pacote,
use **Arquivo → Exportar GABC sem macros de cifra…**: a cópia mantém os
acordes como texto acima da pauta, mas perde o reconhecimento semântico
de cifras. O original fica intacto; escolha um arquivo novo. O leitor
externo deve oferecer uma fonte com os acidentes musicais.

### Marcações do maestro

Para anotações de ensaio, separadas do texto e das notas da partitura, abra
**Marcações do maestro** na barra de ferramentas, nas abas Início e Estudo,
ou em **Exibir → Marcações do maestro**. Não é necessário converter a peça
em projeto: as marcas são guardadas em comentários reservados no cabeçalho
do GABC, sem alterar as notas ou a letra. Salve normalmente.

- **Circular nota**: escolha a cor e clique nas notas. **Circular seleção**
  circula as notas do intervalo selecionado.
- **Escrever texto**: digite o lembrete no painel e clique no lugar desejado.
- **Desenhar**: clique e arraste junto à pauta para traçar à mão livre.
- Escolha uma das cores ou uma cor personalizada. Na lista, selecione uma
  marca para editar seu texto ou cor com **Aplicar alterações**, mudar a
  nota de referência com **Mover para a nota selecionada** ou apagar com
  **Excluir marcação**. Ctrl+Z desfaz.
- **Mostrar marcações** controla a vista quadrada e moderna. Marque
  **Incluir marcações na impressão e exportação** para que apareçam no
  resultado final; por padrão, saem sem marcas. Esta escolha vale para
  a sessão, independentemente da visibilidade no editor.

As marcas acompanham suas notas quando a pauta muda de escala ou disposição,
inclusive na transposição. Se mudar a quantidade de notas por grupo, as marcas
da peça ficam ocultas e sinalizadas com **Revisar posição**. Selecione a
nota correta e recoloque a marca pelo painel. Alterações que conservam a
quantidade de notas por grupo podem ainda exigir revisão manual. Desenhos muito
longos não se dividem automaticamente entre pautas; prefira traços curtos.
Esc encerra a ferramenta ativa.

A impressão e o PDF nas duas vistas, além de SVG e PNG na vista quadrada,
podem incluir as marcas. LaTeX/Gregorio ignora esses comentários e não
desenha as marcações do maestro. O GABC exportado continua a guardá-las.

Se o código GABC estiver incorporado ao PDF, PNG ou SVG pelo Notker, a
reabertura recupera também as marcas, mesmo quando não aparecem na
partitura final. Para compartilhar uma versão sem essas informações,
desative a incorporação do código nas configurações de exportação e deixe
desmarcada a inclusão visual. Editores externos podem eliminar comentários
ou metadados; preserve o GABC original.

Projetos que já tinham a camada de marcações separada migram os dados para
o GABC de cada peça ao abrir e salvar. Projetos marcados usam a versão 2
do formato .notker; projetos antigos continuam sendo lidos.

### Capitular

A capitular é um elemento separado, embora no GABC continue a ser a primeira letra da sílaba. Selecione-a e use **Editar capitular** no painel lateral, ou clique duas vezes nela, para mudar a letra, a fonte, o tamanho, a cor e quantas pautas ela ocupa. **Tirar a capitular**
(`Delete`) devolve a letra à sílaba, sem mudar o texto. Vale só para a partitura aberta, que passa a
guardar o próprio estilo, e `Ctrl+Z` desfaz.

O botão direito abre o mesmo tipo de menu no título, no subtítulo, na referência e no modo.

### Letra inteira

Na vista **Texto**, a letra usa os mesmos sinais da tradução, logo abaixo: hífen dentro da palavra,
espaço entre palavras, `_` para uma nota sem letra e uma linha para cada frase. Escreva, corrija ou cole
o texto todo. Ele é gravado ao sair do campo, com `Ctrl+Enter` ou ao salvar o arquivo. Se houver mais
sílabas que lugares na pauta, nada é gravado, e um aviso diz quantas sobram.

A cor, o itálico e as outras formatações continuam nas sílabas, mas não aparecem no campo. Para mudá-las,
dê um clique duplo na sílaba, na pauta. Também é lá que se editam os textos sob as barras, como `*`.

#### Elisões (Gregorio 6.2.0)

No canto em vernáculo, escreva `a~o(g)` no GABC para unir as duas vogais numa
única sílaba cantada. Por padrão, o arco fica abaixo da letra. Em **Aparência →
Composição → Ligadura de elisão**, escolha o arco inferior, superior ou duplo.
A escolha afeta apenas o atalho `~`; as formas explícitas mantêm o desenho:

| Código GABC | Resultado |
| --- | --- |
| `a~o(g)` | Ligadura conforme a aparência |
| `a<sp>ut</sp>o(g)` | Arco inferior |
| `a<sp>ot</sp>o(g)` | Arco superior |
| `a<sp>dt</sp>o(g)` | Arcos superior e inferior |
| `a<sp>~</sp>o(g)` | Til matemático, não ligadura |
| `<e>a</e>be(g)` | Elisão tradicional em itálico menor, sem alinhar o neuma à vogal elidida |

Os botões de ligadura estão disponíveis ao editar uma sílaba na pauta.
Na letra inteira, use respectivamente `‿`, `⌣`, `⌢`, `⌢⌣` e `∼`;
nessa vista, `~` continua representando um espaço interno.
As ligaduras mantêm uma só sílaba e não alteram a quantidade de notas.
A configuração de aparência também acompanha a exportação LaTeX; para compilar
o GABC com as novas ligaduras, use Gregorio 6.2.0 ou versão posterior.

### Tradução

Na vista **Texto**, o campo traz a peça inteira em sílabas. Cada sílaba fica sob uma sílaba cantada, e
a folha mostra o resultado enquanto você escreve. O texto é gravado na peça ao sair do campo, com
`Ctrl+Enter` ou ao salvar o arquivo.

| Escreva | Para |
| --- | --- |
| `Se-nhor, pi-e-da-de` | separar as sílabas: hífen dentro da palavra, espaço entre palavras |
| `_` | deixar uma sílaba cantada sem tradução |
| `de~pi-` | pôr duas palavras sob a mesma sílaba |
| uma linha nova | começar a frase seguinte, depois da barra |

No Notker e no PDF dele, a pauta se alarga para a tradução caber. O LaTeX não faz isso: lá, uma
sílaba traduzida mais larga que a cantada pode encostar na seguinte.

### Cor e tamanho de um texto só

Selecione a letra de uma sílaba, uma tradução ou um texto acima da pauta (`Ctrl` + clique junta
vários). A faixa acima da folha mostra a cor e o tamanho, em pontos, e a seta volta ao estilo da
partitura. Os valores ficam no GABC, como `\color` e `\fontsize`, e valem também no LaTeX.

### Cores salvas

Todo botão de cor abre a mesma lista: **Livretos do Vaticano** (`#ec008c`, o magenta puro das
rubricas, 100% de magenta em CMYK), **GregorioTeX (gregoriocolor)** (`#e5352c`),
o vermelho do Notker e preto. Abaixo, escolha outra cor ou escreva o código dela; a estrela a
guarda em **Cores salvas**, neste computador.

Dividir exige duas notas. Sílabas com NABC não podem ser divididas nem unidas.

## Seleção e passagens

| Para selecionar | Gesto |
| --- | --- |
| Um elemento | Clique nele. |
| Vários de uma vez | Arraste a partir de um espaço vazio. Tudo o que o retângulo tocar entra. |
| Um a mais, ou um a menos | `Ctrl` + clique. |
| Tudo entre dois elementos | Clique no primeiro e `Shift` + clique no último. Entre duas sílabas, entra a letra; entre dois neumas, o NABC. |
| Mais uma área | `Ctrl` ou `Shift` + arrastar. |
| Um trecho de notas pelo teclado | `Shift+←/→`, ou `Ctrl+A` para todas. |

Tudo o que está selecionado ganha um contorno. `Esc` ou um clique no vazio desfaz a seleção.

- `Delete` apaga só o que está selecionado, de uma vez. Se houver mais de uma nota, ou notas com
  outros elementos, o Notker pede confirmação.
- As setas e os sinais da paleta valem para as notas da seleção, mesmo separadas.
- Copiar, recortar e duplicar valem para notas seguidas.

Com um trecho selecionado você pode copiar, recortar, colar, duplicar, transpor
um grau (`↑` `↓`), excluir ou ouvir.

- Sílabas completas levam letra, comentários e NABC.
- Trechos parciais levam só a música.
- Recortar e excluir um trecho só de notas conservam a letra, os sinais de pauta e o NABC no lugar.
- A área de transferência é interna ao Notker.

`Ctrl+Z` desfaz e `Ctrl+Shift+Z` refaz (até 100 alterações).

## Projetos

Em **Arquivo**, use **Novo projeto…** ou **Transformar em projeto** para começar com a
partitura aberta. Salve com a extensão `.notker`. Um projeto guarda o texto GABC
de cada canto, a ordem e as seções. Ao abrir um ZIP do Notker antigo, os subgrupos
viram caminhos como *Missa / Ordinário*. Escolha outro nome para guardar a conversão.
O projeto antigo conserva os dados de interpretação individuais e as pastas aninhadas.

Na árvore lateral, clique no canto para editar. Arraste pelo título para ordenar ou
mudar de seção. As seções dividem o projeto (por exemplo, *Próprio* e
*Ordinário*): crie com **Nova seção**. Com uma só, o painel mostra apenas os cantos. Use o lápis para renomear e o botão de duas folhas para duplicar.
**+ Canto** abre o menu de criação para a seção: **Começar do zero** (com o campo
de letra inicial), GregoBase, **Importar…** (GABC, NABC, GLY, outro projeto ou um
PDF, PNG ou SVG com GABC incorporado) ou um dos últimos arquivos abertos.
De um projeto escolhido, entram todos os cantos. Para **Copiar de um
PDF ou imagem** sem GABC, salve primeiro a partitura reconhecida e depois a
adicione pelos recentes. A árvore também oferece PDF da seção, PDF do projeto
e exportação dos cantos para uma pasta nova. A prévia permite mudar a ordem antes de imprimir.

## Código GABC

Em **Dividido** ou **Código**, o texto válido é aplicado após uma pausa de
400 ms, ou já com `Ctrl+Enter`. Clicar numa nota localiza o código, e o inverso.

- `Ctrl+Espaço` sugere cabeçalhos, marcas e diretivas. Depois de `|` em um grupo de notas,
  a lista NABC abre ao digitar. As setas mudam de neuma, `Enter` e `Tab` aceitam
  e `Esc` fecha. A tradição acompanha o campo do canto, inclusive na segunda camada.
- Passe o mouse no código para ver o nome da nota na clave em uso ou o desenho,
  o nome, o significado e a fonte do neuma. Nos compostos, confira as partes e os sinais.
- Use **Formatar** ou `Alt+Shift+F`. A formatação passa pelo histórico do editor.
- Com o gregorio-lsp, a margem sinaliza os diagnósticos. Clique na mensagem para
  selecionar o trecho. Sem o serviço, a validação local continua disponível.
- Ao abrir ou colar GABC com episemas ou moras, escolha se quer retirar os sinais.
  Uma partitura limpa ao abrir entra como rascunho.
- `Ctrl+F` localiza e `Ctrl+H` substitui; `.*` ativa expressões regulares e
  `Aa` ignora maiúsculas. Na vista **Dividido**, a pauta destaca as notas de todas
  as ocorrências enquanto a busca está aberta. Uma ocorrência na letra destaca
  as notas da sílaba. Os cabeçalhos ficam no código.
- Um erro mostra linha e coluna; a última pauta válida continua visível.
  **Reverter** descarta o rascunho.

## Notação antiga (NABC)

**Exibir → Neumas…** abre os catálogos por tradição. Experimente buscar por *climacus*
ou *torculus*. Escolha um neuma ou digite uma sequência NABC, dê um nome e clique
em **Salvar**. **Ocultar nas buscas** mantém a entrada acessível no catálogo. Para levar
os nomes e as sequências a outro computador, use **Exportar nomes…** e **Importar nomes…**.
O JSON importado atualiza as entradas de mesmo código e tradição.

São Galo e Laon, em até duas camadas editáveis na interface.

1. Abra a aba **NABC** do painel lateral.
2. Escolha a tradição e um neuma (há busca por nome ou código).
3. Clique na pauta para acrescentá-lo ao segmento.

Para mudar um neuma, clique nele com a aba **NABC** aberta, ou dê um clique duplo. Em **Editar**, há o catálogo completo, letras significativas,
pontos e o ajuste de alinhamento entre segmentos. Na pauta, arraste um neuma
antigo para ajustar altura e espaço. O canto inferior avisa quando um código não tem
desenho.

<!-- só no repositório -->
Exemplos: [duas camadas](../examples/edicao-06-nabc.gabc),
[alinhamento](../examples/edicao-07-nabc.gabc) e
[sinais](../examples/edicao-09-nabc.gabc).
<!-- fim -->

## Aparência

A aba Aparência oferece acesso direto às seções do painel. Também em **Exibir → Aparência…**, ou pelo ícone da paleta no painel lateral. Vale também para a exportação.

**Estilos.** No alto do painel, escolha um estilo pronto (**Padrão do Notker**, **Vermelho do
Gregorio**, **Livretos do Vaticano** ou **Leitura ampliada**) ou use **Salvar como novo…** para dar nome aos ajustes atuais.

| Onde o estilo fica | Efeito |
| --- | --- |
| Estilo geral | Vale para todas as peças e fica neste computador. Não altera o GABC. |
| **Guardar este estilo nesta partitura** | Os ajustes valem só para ela e vão no arquivo, no cabeçalho `notker-style`. Outros programas o ignoram. |

**Livretos do Vaticano** segue os libretos das celebrações papais: rubricas em magenta, modo em
maiúsculas e nenhuma capitular. A Crimson Pro substitui a Minion Pro, que não é livre.

**Tamanhos.** Os controles deslizantes cobrem a faixa usual. No campo ao lado, digite um valor menor ou
maior, de 25% a 400% do padrão (as margens vão de 0 a 300%).

Na prévia de impressão, abra **Estilo** para escolher um estilo ou ajustar os
mesmos controles de aparência do editor. As mudanças também valem ao voltar à partitura.
Ao imprimir várias peças juntas, todas usam o estilo da peça aberta.

As seções começam fechadas, e o painel lembra as que você deixou abertas.

![Painel de aparência](tutorial/aparencia.png)

| Seção | Ajustes |
| --- | --- |
| Título e subtítulo | Título, parte litúrgica, ocasião e referência, com fonte, tamanho e cor do título, do subtítulo e da referência. Cada campo é gravado ao sair dele. |
| Textos | Fonte, tamanho em pontos e cor da letra, da capitular, do modo e do texto acima da pauta; cor das rubricas e de ℣ ℟ Ⱥ. A lista de fontes tem busca e inclui as instaladas no sistema. |
| Pauta e notas | Greciliae, Gregorio ou Granapadano (e variantes OP); cores da pauta e das notas. |
| Notações antigas | Automática, uma linha acima ou abaixo, Triplex ou oculta; tamanho, cor e alinhamento de cada tradição. |
| Composição | Capitular, alinhamento da letra, última pauta, modo e o que mostrar. |
| Dimensões e espaços | Escala, margens, espessuras e espaçamentos. |

## Notação moderna

A vista **Moderna**, na barra ou no menu **Exibir**, transcreve a peça para a pauta de cinco linhas. Ela serve
a quem não lê a notação quadrada, como organistas e coros. Nada se edita nela, e o arquivo não muda.

| Controle | Efeito |
| --- | --- |
| **Clave** | Se a peça começa em clave de fá, a pauta moderna abre em fá. Você pode escolher clave de sol, sol com oitava abaixo ou fá. |
| **Transpor** | Até 12 semitons acima ou abaixo. A armadura, o som e o seletor **Tom** acompanham a mudança. |
| **Ictus** | Mostra ou esconde o tracinho vertical sob a nota. |
| **Imprimir…** e **Salvar PDF…** | Páginas A4. |

As notas não têm haste, porque o canto não tem figuras de duração. O dó da clave é o dó 5.

| Na pauta quadrada | Na moderna |
| --- | --- |
| Notas da mesma sílaba | Ligadura. As divisões mínimas não a interrompem; as outras, sim. |
| Mora | Ponto |
| Episema horizontal | Traço sobre a nota |
| Ictus | Tracinho vertical sob a nota |
| Cavum | Cabeça vazia |
| Três cavum seguidos na mesma altura, como `(hrhrhr)` | Nota de recitação: uma breve entre traços, com o texto recitado a partir dela |
| Liquescência e initio debilis | Cabeça pequena |
| Quilisma | Sinal ondulado acima da pauta |
| Barras | Mínima: traço no alto. Menor: meia barra. Maior: barra inteira. Final: barra dupla. |
| Neumas NABC e quebras de linha escritas | Não aparecem |

A letra, a tradução, o texto acima da pauta, a escala e as margens seguem a [Aparência](#aparência). As fontes
instaladas no sistema dão lugar à padrão. Clique em uma nota para encontrá-la depois na vista **Partitura**.
SVG, PNG e LaTeX, no menu **Arquivo**, continuam na notação quadrada.

## Impressão e exportação

Na aba **Início**, clique em **Exportar PDF** ou pressione `Ctrl+P`. O menu
**Arquivo → Imprimir ou exportar PDF…** abre a mesma prévia. Ajuste o papel,
as margens, o cabeçalho, o rodapé e a numeração. Use **Imprimir…** para abrir o
diálogo do sistema ou **Exportar PDF…** para salvar as páginas em PDF vetorial
com as fontes incorporadas. O exportador reduz as fontes estáticas compatíveis
aos glifos necessários (incluindo componentes) e comprime os dados quando
possível. Fontes não compatíveis ou que proíbem subconjuntos são mantidas
inteiras. As notas e letras continuam nítidas ao ampliar.

### Compor livretos e folhetos

Na vista Partitura ou Dividido, procure **Conteúdo entre pautas** nas abas
**Início** e **Texto**, ou use o menu **Inserir**. Escolha **Adicionar imagem**
ou **Adicionar texto** e clique em um dos intervalos destacados na partitura.
Selecione o arquivo local ou digite o texto no painel lateral e confirme a
inserção. O Notker reserva a altura necessária, sem dividir uma capitular que
ocupa várias pautas. Se não houver intervalo disponível, insira uma quebra de
linha ou ajuste a capitular.

Clique em um bloco da partitura para editar o texto, a largura da imagem ou
removê-lo pelo painel lateral. Use **Desfazer** e **Refazer** para voltar ou
repetir a alteração. A imagem é incorporada como JPEG e o texto e as notas
permanecem vetoriais no PDF. O tamanho máximo da imagem de entrada é 16 MB,
com redução a 2400 px no maior lado. A coleção mantém até 24 MiB de conteúdo
editorial.

A inserção transforma uma partitura avulsa em um projeto .notker; salve o
projeto para conservar o conteúdo. O GABC original não é alterado. Se a
estrutura musical mudar, revise os blocos antigos antes de imprimir; a
partitura sinaliza a necessidade de revisão e não os desloca silenciosamente.

Use **Arquivo → Compor livreto…** para definir papel, margens, ordem, quebras
de página e peças anexadas. O conteúdo salvo no projeto é carregado
automaticamente. Alterações editoriais feitas apenas nessa prévia valem para
a impressão atual; para guardá-las, edite o conteúdo na partitura. O conteúdo
editorial está na composição de PDF e impressão, não nas exportações de uma
partitura isolada em GABC, LaTeX, SVG ou PNG, nem na vista moderna.

#### Folheto em HTML e CSS (experimental)

Recurso experimental: o folheto é editado pelo código, sem edição visual, e o
formato ainda pode mudar. Guarde uma cópia do projeto.

Em um projeto, o painel lateral ganha a aba **Projeto**, com os cantos e
**Arquivos do projeto**. Abra
`index.html` (conteúdo e ordem) ou `style.css` (aparência); o menu de arquivo e a
busca também oferecem o comando **Folheto HTML e CSS (experimental)** quando há um projeto. A prévia ocupa o lugar da partitura e o código, o do
GABC; os botões de vista mostram os dois ou um deles. Clique em um canto para
voltar à partitura. A composição é feita somente pelo código; não há edição
visual dos blocos na prévia.

Cada canto entra com `<notker-chant ref="c1"></notker-chant>`, em que `c1` é o
ID fixo do canto: renomear ou mover não quebra a referência. Com o `index.html`
aberto, use o botão **Inserir no folheto** ao lado do canto para inseri-lo onde está o cursor. O menu **Inserir…**, no alto do editor do `index.html`, coloca no cursor um
canto, uma imagem ou uma quebra de página. Para uma imagem, use **Adicionar imagem…** (PNG ou JPEG
de até 4 MB) e cite o nome dela: `<img src="capa.png" alt="Capa">`. O código é
guardado no projeto enquanto você digita, com **Desfazer** e **Salvar** como no
restante do app. A prévia se atualiza quando a digitação para; com ela em dia,
use **Exportar PDF**. No Windows e no macOS, a prévia mostra o folheto corrido,
sem divisão de páginas: use **Imprimir / salvar PDF** e escolha no diálogo do
sistema o papel, as margens e, se quiser um arquivo, a opção de salvar em PDF.
Desative cabeçalhos e rodapés, se o diálogo os oferecer. Esse PDF não guarda o
GABC, e esse caminho ainda não foi testado nesses sistemas. A janela tem no máximo três colunas: painel lateral, centro e direita (código,
referência ou ajuda). Arraste as divisórias entre elas para mudar as larguras.

**Novo projeto…** pede onde salvar o arquivo, que passa a aparecer nos recentes.
Numa partitura avulsa, os comandos que dependem de um projeto ficam ocultos.
Um projeto com folheto não abre em versões anteriores do
Notker, portanto guarde uma cópia antes se precisar. O arquivo `.notker`
registra a versão do app que o gravou pela última vez; ao abrir um formato
mais novo, o Notker informa essa versão e pede a atualização.

São aceitos títulos, parágrafos, divisões, listas, tabelas, ênfases e os
atributos `class`, `id`, `style`, `lang`, `colspan` e `rowspan`. Ainda não há
múltiplas colunas, recursos externos, scripts nem texto
inserido no meio de um canto. Marcações do maestro não saem no folheto. Use
`break-before: page` para começar outra página.
Para exportar a peça ativa, abra a aba **Projeto** e procure o grupo **Exportar**.
Os mesmos formatos ficam no menu **Arquivo**.

| Exportação | Resultado |
| --- | --- |
| SVG | Vetorial, com as fontes incorporadas. |
| PNG | Imagem com 1840 pixels de largura. |
| PDF | Abre a prévia com a peça ativa. |
| LaTeX + GABC | Pasta com `main.tex`, `partitura.gabc` e `notker.sty` para o GregorioTeX. |

O PDF, o PNG e o SVG levam nos metadados o título e a versão do Notker. Em **Configurações**, você pode
acrescentar o nome de autor (independente do nome da saudação) e guardar a partitura editável, incluindo o GABC de origem. Com o GABC, **Abrir** recupera a partitura a partir do próprio
arquivo. Se ele reunir várias peças, o Notker pede uma pasta nova,
grava um GABC para cada uma e abre a primeira. Em outros programas, o GABC aparece como anexo do PDF.

O PDF salvo pelo diálogo de impressão do sistema não leva esses dados. Redes sociais e aplicativos de
mensagem costumam apagá-los das imagens, e regravar o arquivo em outro programa pode impedir a recuperação.

Para compilar a pasta LaTeX:

```sh
gregorio -o partitura.gtex partitura.gabc
lualatex main.tex
lualatex main.tex
```

## Ouvir

`Espaço` toca a partir da nota atual, ou só o trecho selecionado. O andamento
vai de 30 a 240 BPM. O som é sintetizado, serve para conferir a melodia e não
interpreta as nuances rítmicas do canto. Notas com mora duram o dobro. A reprodução funciona sem internet e não
toca as cifras escritas na partitura. Com **Ouvir a nota ao editar** ativado,
um clique em uma nota ou a navegação pelas setas laterais também toca a nota.

Em **Tom**, escolha a primeira nota da peça e a oitava. O número entre parênteses indica
quantos semitons a melodia sobe ou desce. Mesmo ao ouvir só um trecho, a referência
continua sendo a primeira nota da peça. A escolha também vale para a vista **Moderna**
e para as notas que você ouve ao editar. As claves de fá e de sol com 8 soam uma oitava
abaixo da clave de sol.

Para desfazer a transposição, escolha a nota marcada com *orig.* ou use **Ouvir → Voltar à altura original**.
Trocar de peça também zera a transposição. O arquivo GABC permanece como está.

Nas barras, o canto respira: meio tempo na menor e nas dominicanas, um na maior e dois na final.
A mínima e a vírgula não têm pausa.

## Proteção do trabalho

- Fechar, abrir ou criar uma peça com alterações pergunta se você quer salvar, descartar ou cancelar.
  Uma tradução ainda não aplicada também conta.
- Um GABC com erro não é salvo. O Notker avisa e mostra o erro.
- Clicar fora guarda a letra ou o texto escrito na pauta. Nas janelas de título,
  anotações e comentário, só fecha a janela se nada foi mudado.
- Há uma cópia de recuperação local; se o app for encerrado de forma
  inesperada, ele oferece recuperá-la. O arquivo original não é alterado.
- A recuperação não guarda o histórico de desfazer.

## Atualizações

O Notker consulta as versões estáveis publicadas no GitHub ao abrir e a cada
duas horas enquanto estiver em uso. Essa consulta ocorre em segundo plano,
não envia partituras e não impede o uso sem conexão. Se houver uma versão
mais recente, aparece um aviso acima da faixa de ferramentas. Escolha
**Ver atualização** para consultar as notas e abrir os downloads disponíveis
para seu sistema no navegador. No Windows, escolha entre o instalador e o
ZIP portátil quando ambos estiverem disponíveis. O Notker não substitui o
programa nem fecha a peça automaticamente.

Você pode fechar o aviso e consultar novamente em
**Ajuda → Verificar atualizações…**, mesmo com a consulta automática desligada.
Em **Configurações… → Geral**, desmarque **Verificar atualizações automaticamente**
se preferir fazer a consulta manualmente.

## Configurações

Em **Configurações…**, escolha o idioma da interface. Em **Exibir**, ative **Letras GABC na pauta**
para consultar as posições de cada linha e espaço durante a edição. A impressão sai sem a legenda.
A reprodução usa durações regulares; o andamento é ajustado em BPM.

**Editar → Configurações…** (`Ctrl+,`). A navegação separa **Geral**, **Edição e som**, **Exportação**, **Estilos**, **Atalhos** e **Memória do Notker**. As mudanças valem na hora e ficam neste computador.

| Opção | Efeito |
| --- | --- |
| **Como podemos chamar você?** | Nome ou apelido opcional da saudação na tela inicial. Não entra nos arquivos exportados. |
| **Tema** | **Automático** segue o sistema; **Pergaminho** é claro e **Vigília** é escuro. A folha continua branca. |
| **Quebra de linha ao clicar** | Depois ou antes da sílaba clicada. Perto de uma barra, a quebra fica sempre depois dela. |
| **Ponto depois de ℣, ℟ e Ⱥ** | Põe o ponto ao inserir o símbolo na letra. |
| **Cor de ℣, ℟ e Ⱥ** | Cor desses símbolos no estilo geral. |
| **Estilos** | Escolhe e ajusta o estilo geral; cria, renomeia e exclui os seus. |
| **Nome do autor** | Em Exportação, identifique o trabalho de edição e marque **Incluir meu nome nas partituras exportadas** para gravá-lo nos metadados de PDF, PNG e SVG. Não muda a autoria do canto no GABC. |
| **Pasta do Notker** | Em Geral, escolha a pasta sugerida ao salvar novas partituras e projetos. O padrão é Documentos/Notker; não move arquivos existentes. |
| **Guardar a partitura editável** | Em **Exportação**, escolha **Sim, guardar** para reabrir o PDF, PNG ou SVG no Notker e editar a partitura. O GABC e os comentários ficam acessíveis a quem receber o arquivo. Vem ligado para instalações novas; as preferências existentes são preservadas. |
| **Vista inicial** | Partitura, Dividido ou Código ao abrir o app. |
| **Começar com** | Tela inicial (padrão), partitura em branco ou **Retomar última sessão**, quando nenhum arquivo é aberto. |
| **Verificar atualizações automaticamente** | Consulta as versões estáveis em segundo plano. Pode ser desligada; a consulta manual continua disponível. |
| **Salvamento automático** | Em Geral, permite gravar revisões válidas de documentos já salvos após cinco segundos sem alterações. Vem desligado. |
| **Ouvir a nota ao editar** | Toca a nota selecionada, inserida ou movida, inclusive ao navegar pelas setas laterais. |
| **Andamento padrão, em BPM** | Andamento ao abrir o app. O campo ao lado do botão de tocar vale só para a sessão. |
| **Atalhos** | Pesquisa e configura os atalhos das ações do registro, mesmo quando indisponíveis na seleção atual. |
| **Memória do Notker** | **Apagar memória…** volta ao estado da primeira abertura: configurações, atalhos, estilos, cores, últimos arquivos e buscas, última sessão e cópia de recuperação. Se quiser, apaga também a base do GregoBase. As partituras não são alteradas. |

### Retomar o último trabalho

Em **Configurações → Geral → Começar com**, escolha **Retomar última sessão**.
Ao abrir o Notker novamente, ele reabre o documento salvo que estava em uso
(GABC ou projeto .notker), na peça, vista e zoom anteriores, e retoma a nota
ou intervalo selecionado quando ainda existem. Se o arquivo mudou fora do
Notker, o conteúdo lido é o que está no disco, sem gravar nada automaticamente.

Essa opção não salva a música por conta própria: alterações não salvas continuam
na cópia de recuperação, que tem prioridade sobre a reabertura automática.
Abrir um arquivo pelo sistema também tem prioridade. Se não houver um documento
salvo para retomar, o Notker mostra a tela inicial; se ele não puder ser aberto,
mostra um aviso. Voltar à tela inicial ou criar uma nova peça sem salvá-la
encerra a sessão do arquivo anterior.

### Salvamento automático

Ative **Salvamento automático** em **Configurações → Geral → Salvamento**.
O Notker grava as alterações válidas de um GABC ou projeto .notker que já tem
um arquivo de destino, após cinco segundos sem alterações e sem uma operação
ou diálogo pendente. Na barra do documento, **— Salvo automaticamente** confirma
a gravação; **— Editado** indica que há mudanças ainda não gravadas.
O histórico de desfazer e refazer continua disponível.

- Para uma partitura nova ou importada, use **Salvar** primeiro para escolher
  o destino.
- Um rascunho GABC com erros continua protegido pela cópia de recuperação
  local; o salvamento automático espera que o código seja corrigido. Campos de
  letra, tradução ou outros ajustes ainda não aplicados também não são gravados
  parcialmente.
- Se outro programa modificar, mover ou apagar o arquivo, ou se houver um
  erro de gravação ou aviso a confirmar, o Notker mostra **— Salvamento automático pausado**. O original não é recriado nem substituído automaticamente.
  Use **Salvar como** para outro arquivo ou **Salvar** para decidir
  explicitamente o que fazer. Uma gravação manual bem-sucedida reativa a opção
  para aquele documento.

Ao sair com alterações que ainda não foram gravadas, a confirmação de saída
continua funcionando. Desativar o salvamento automático não desativa a cópia
de recuperação de rascunhos.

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
| Quebra de linha depois da sílaba | `Ctrl+Enter` |
| Menu de contexto | `Shift+F10` |
| Selecionar tudo | `Ctrl+A` |
| Copiar, recortar, colar, duplicar | `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Ctrl+D` |
| Ouvir ou pausar | `Espaço` |
| Mão | `H` |
| Sair da ferramenta ou seleção | `Esc` |

Em **Editar → Configurações…**, aba **Atalhos**, pesquise qualquer comando
do registro por nome, menu ou sinônimo. Clique no campo e pressione a
combinação desejada; o botão ao lado remove o atalho. Conflitos são rejeitados.
Atalhos de uma única tecla não interferem na digitação de GABC ou de texto.
Esc continua a servir como saída de segurança; operações de edição nativa
de texto e autocompletar preservam suas teclas no contexto correspondente.
Arquivos recentes são entradas dinâmicas, não comandos configuráveis.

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
app registra cliques, teclas e a partitura, e avisa na barra de menus. Também
anota quanto demora cada comando de edição (`tempo`: resposta e redesenho, em ms).
<!-- fim -->

## Enviar sugestão ou problema

**Ajuda → Enviar sugestão ou problema** abre uma janela para escrever o relato. Você
escolhe se inclui os dados técnicos e a partitura (num projeto, só a peça aberta ou o
projeto inteiro, sem as imagens), confere em **Ver o que será
enviado** e usa **Abrir no e-mail**, que prepara a mensagem no seu programa de e-mail. Sem um
programa de e-mail, use **Copiar relato** e envie para giovanni.delchiaro@aiscgre.org.br. O Notker
não envia nada sozinho. Quando uma operação falha, o aviso fica na tela até ser fechado, e **Relatar**
abre a mesma janela.

Os dados técnicos levam a versão, o sistema, o tamanho da partitura e os últimos erros,
com a operação e a hora de cada um. O texto da música não entra, e o nome da pasta
pessoal é trocado por `~`; outros nomes de pastas e arquivos podem aparecer. Confira
antes de enviar. Se o app fechar sozinho, abra-o
de novo e envie o relato: a falha interna fica registrada.

## Limites

- A pauta é uma prévia de trabalho; neumas complexos e sinais especiais podem
  sair simplificados em relação ao GregorioTeX.
- Só as duas primeiras camadas NABC são desenhadas; as demais são preservadas.
- Diretivas TeX arbitrárias são mantidas no código, sem desenho.
