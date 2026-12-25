# Renderização de canto gregoriano no Notker

**Decisão para o editor** — O Notker usa renderização própria com Greciliae.
O Rust interpreta os glifos e elementos e o Vue desenha a pauta em SVG.
A [pauta atual](pauta-greciliae.png) e o [checklist](checklist.md) registram o andamento.
A [aparência](../README.md#aparência-da-partitura) usa a entrelinha como unidade de medida. O editor exporta SVG vetorial, PNG e PDF rasterizado. O estudo abaixo descreve os protótipos anteriores à decisão.

**Recomendação do estudo original** — usar um motor próprio com Greciliae para editar a pauta e Gregorio + LuaLaTeX para a prévia de impressão e o PDF. O Scribio é a melhor alternativa se a prioridade imediata for visualizar repertório variado, sobretudo com NABC.

[Abrir a comparação visual e alternar a altura de uma nota](comparar.html)

## O que muda para quem edita

Considere a sílaba *stel* em *Ave maris stella*. Ela tem três notas em um torculus. O usuário precisa clicar na nota central, subi-la um grau e desfazer a edição. O comentário da sílaba precisa continuar no lugar certo. Na impressão, a seleção e os balões devem desaparecer.

| Critério | 1. Scribio | 2. Gregorio + LuaLaTeX | 3. Motor próprio com Greciliae |
| --- | --- | --- | --- |
| Caminho a partir do modelo Rust | No Augustinus, GABC temporário, interpretação em JavaScript e SVG | GABC temporário, Gregorio, GTeX e composição do PDF | Grupos e eventos do documento, distribuição na pauta e desenho em SVG |
| Clique no torculus | A interação pronta identifica a sílaba. É preciso calcular qual nota foi clicada | Os vínculos no PDF remetem ao GABC. É preciso relacioná-los ao modelo e definir as áreas de seleção | O desenho pode associar três regiões distintas ao mesmo glifo |
| Comentários | Sobrepor o ícone à sílaba correspondente e atualizar após cada redesenho | Manter os balões na interface e omiti-los do documento impresso | Usar as coordenadas do grupo que já contém o comentário |
| Gravura e paginação | O Augustinus separa as pautas para a impressão pelo navegador | Melhor opção para controlar a composição do documento final | A fonte fornece os desenhos. Cabe ao Notker calcular espaçamento, quebras e paginação |
| Notação adiastemática | Modos para São Galo e Laon | Suporte do GregorioTeX | O modelo preserva os campos NABC. O protótipo não os desenha |
| Instalação | Biblioteca JavaScript e fontes locais | Gregorio, LuaLaTeX, pacotes e fontes compatíveis | Fontes locais e código do Notker |
| Maior custo de manutenção | Manter a correspondência entre dois modelos e testar diferentes WebViews | Gerenciar versões, segurança, erros e tempo de compilação | Implementar e testar as regras de gravura e seleção musical |

## O mesmo trecho nas três opções

As capturas mostram as duas primeiras pautas de [Ave maris stella](../ui/ave-maris-stella.gabc), com as quebras explícitas do exemplo. Foi usada a mesma versão da música nos três ensaios, anterior ao acréscimo do comentário de respiração. As larguras são próximas. A tipografia e as dimensões físicas não foram igualadas.

### 1. Scribio com a rotina do Augustinus

![Primeiras pautas desenhadas pelo Scribio](scribio.png)

O Scribio já resolve boa parte da composição do canto e tem [suporte para NABC](../reference/scribio-main/src/lib/gregorio-chant/ChantContext.ts#L10). Nesta amostra, as sílabas de *atque* e *semper* ficaram separadas por espaços. O desenho da pauta na [versão examinada](../reference/scribio-main/src/lib/gregorio-chant-svg-renderer/containers/ChantLine.ts#L205) usa quatro linhas fixas. O Notker aceita de duas a cinco.

No Augustinus, `packages/frontend/src/render.ts` aguarda as fontes, corrige diferenças de linha de base, ajusta a largura do papel e cria o SVG. Em seguida, divide o SVG por pautas para evitar cortes na impressão. A integração mais curta no Notker seria repetir esse caminho com um GABC gerado em memória a partir da peça ativa. Isso vale igualmente para uma peça aberta de um GLY.

O [interpretador do Scribio](../reference/scribio-main/src/lib/gregorio-chant/structures/GregorioScore.ts#L106) produz suas próprias sílabas e segmentos. O [código de interação](../reference/scribio-main/src/lib/svg-utils/set_syllable_event.ts) trata a sílaba como alvo. Na peça inteira, contei 123 retângulos interativos para 187 notas. Para editar a nota central de *stel*, seria necessário acrescentar uma camada de seleção. Alimentar as estruturas internas da biblioteca diretamente evitaria uma leitura adicional de GABC, ao custo de depender dos detalhes dessas estruturas.

### 2. Gregorio + LuaLaTeX

![Primeiras pautas do PDF gerado por Gregorio e LuaLaTeX](gregorio.png)

Observe como a composição aproxima as sílabas de *atque*, *semper* e *alma* e reserva espaço antes da barra final. Esta é a referência mais útil para avaliar o acabamento da letra e da música.

O [modo de navegação do PDF](../reference/gregorio/gregorio-6.2.0/doc/Command_Index_User.tex#L211) permite voltar a posições do GABC. Se o arquivo for temporário, o Notker precisará relacionar cada posição à revisão que a gerou. Isso pode ajudar na conferência da impressão. A recompilação completa é lenta para acompanhar cada tecla.

Para uma futura exportação, faria sentido compilar sob demanda, em segundo plano, e mostrar ao usuário o próprio PDF que será salvo. A prévia precisaria indicar quando ficou desatualizada. Seria necessário desativar vínculos com caminhos locais no PDF distribuído e isolar a compilação de conteúdo externo. O ensaio usou o Gregorio separadamente e o LuaLaTeX com `-no-shell-escape`. Essa opção, sozinha, não isola o compilador.

### 3. Motor próprio com Greciliae

![Primeiras pautas do protótipo com glifos reais da Greciliae](greciliae.png)

O [editor atual](../ui/Sheet.vue) desenha símbolos simplificados. Neste ensaio independente, o Rust leu a peça e forneceu as notas, os intervalos, as sílabas e a [classificação dos neumas](../src/music/neume.rs). Um protótipo no WebKit escolheu os glifos da [Greciliae](../reference/gregorio/gregorio-6.2.0/fonts/fonts_README.md), posicionou os símbolos e criou uma área de seleção para cada nota. O espaçamento ainda é simples. Em *atque* e *semper*, por exemplo, aparecem hífens onde o Gregorio aproximou as sílabas.

**Teste da nota central de “stel”**

![Torculus de stel com a nota central um grau acima, em azul](greciliae-edicao.png)

O torculus original usa `TorculusOneOneNothing`. Ao subir a nota central de *h* para *i*, os dois intervalos mudam e o desenho passa a usar `TorculusTwoTwoNothing`. O clique alternou entre duas versões preparadas pelo Rust. A área central subiu 8,5 pixels e voltou à posição anterior ao restaurar a primeira versão.

O WebKit identificou o alvo esperado no centro de cada uma das 187 regiões, antes e depois da alteração. Um segundo trecho com punctum, pes, clivis, torculus e porrectus passou nas 11 posições. O teste verifica as regiões calculadas. Ainda falta verificar se elas acompanham todo o contorno visual, especialmente nas diagonais e nas notas sobrepostas.

O protótipo cobre a amostra, com quatro linhas, clave de dó, quebras explícitas e regras simplificadas para sinais. A sequência `ed_d.` exigiu tratar uma clivis seguida de punctum. Esse caso ilustra o custo da solução própria. A fonte contém os desenhos, mas o programa precisa decidir como agrupar as notas. Também faltam quebras automáticas, variantes menos comuns, NABC e paginação. As [condições de distribuição das fontes](../reference/gregorio/gregorio-6.2.0/COPYING.md) variam entre famílias.

## Medições locais

Linux, peça completa com 187 notas e oito pautas. Cada número representa o trabalho indicado na primeira coluna. **Os tempos não medem a mesma operação** e não permitem estimar a velocidade de um motor próprio completo.

| Trabalho medido | Primeira execução | Mediana das seguintes |
| --- | ---: | ---: |
| Scribio 2.2.22, interpretação do GABC e SVG pelo Augustinus | 313 ms | 157 ms em 5 repetições |
| Gregorio 6.1.0 e uma passagem do LuaLaTeX até o PDF | 23,69 s | 8,37 s em 3 repetições |
| Protótipo Greciliae, composição simplificada e SVG com os dados já preparados | 28 ms | 11 ms em 5 repetições |

Nos dois testes em WebKitGTK 4.1, a largura foi de 800 pixels, com fontes carregadas. A contagem terminou após ler as dimensões do resultado, antes de aguardar a pintura na tela. Nenhum teste incluiu a comunicação do Tauri. O protótipo começou com a projeção do modelo pronta. O caminho do Augustinus incluiu a análise do GABC e a divisão do SVG em pautas. O Scribio registrou diagnósticos de espaçamento no console. Não foi conferida a fidelidade de todos os sinais.

No teste de PDF, os processos foram iniciados a cada execução e reutilizaram o diretório de cache. O Gregorio sozinho levou entre 133 e 141 ms. A maior parte do tempo foi do LuaLaTeX. A versão instalada usada para o PDF era 6.1.0. O código de referência no repositório é 6.2.0.

## Decisão proposta

Para priorizar **edição nota a nota**, eu desenvolveria a opção 3 a partir da pauta existente. O modelo Rust continuaria responsável pela música. A saída visual teria os glifos e as regiões de seleção correspondentes. Assim, notas, sílabas e comentários usariam as mesmas posições ao mudar o zoom ou redistribuir a pauta.

Para **impressão**, usaria a opção 2 em uma ação separada de prévia e exportação. A principal desvantagem dessa combinação é que as quebras e o espaçamento do editor podem divergir do PDF. Se a página precisar ser idêntica à impressão, a prévia do PDF deve ser a referência para a conferência final.

Se a prioridade for **ler repertório mais amplo, inclusive NABC, antes de aprofundar a edição**, a opção 1 ganha vantagem. Antes de adotá-la, eu testaria a seleção dentro de um neuma composto e a correspondência com o modelo em arquivos reais. Manter dois motores interativos em paralelo aumentaria o número de regras e de correções duplicadas.
