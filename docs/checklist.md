# Checklist do Notker

O objetivo é editar canto gregoriano no modelo Rust, interpretar a notação
quadrada de acordo com o Gregorio e desenhar a pauta com as fontes Gregorio.
O Gregorio serve de referência nos testes. O editor funciona sem TeX ou Scribio.

A versão 0.2.0 foi a primeira para testes com usuários. As etapas anteriores
foram numeradas de 0.2 a 0.9 e mantêm esses nomes nos roteiros históricos.
Na versão 0.3.0 o editor continua usando GABC e oferece projetos
`.notker`. O GLY permanece experimental na biblioteca e no terminal.
Para escolher uma tarefa atual, consulte o [mapa de continuidade](continuidade.md).

Na etapa 0.9, o [estudo de sinais](../examples/edicao-09-nabc.gabc) e
o [roteiro da 0.9](testes-0.9.md) cobrem arrasto individual, edição de
letras e pontos, alinhamento por tradição e comparação Triplex simultânea.

Na 0.8, o [estudo avançado](../examples/edicao-08.gabc) e o
[roteiro da 0.8](testes-0.8.md) cobrem metadados, traduções, textos auxiliares,
gravura avançada, teclado, busca regex, autocompletar e recuperação local.

Na 0.7, o [estudo de alinhamento](../examples/edicao-07-nabc.gabc)
mostra como mover divisões e unir segmentos sem perder as transcrições.
O [roteiro da 0.7](testes-0.7.md) cobre o catálogo, as letras e a revisão
dos campos sem desenho.

Desde a 0.6, o editor desenha e permite editar as duas primeiras
camadas NABC por segmento. Veja o [roteiro da 0.6](testes-0.6.md) e o
[estudo de São Galo e Laon](../examples/edicao-06-nabc.gabc).

A prévia reúne várias peças e distribui pautas em folhas
A4, A5 ou personalizadas. O [roteiro da 0.5](testes-0.5.md) cobre a
paginação, a impressão e o PDF vetorial.

A seleção de notas e passagens acompanha o cursor nos dois
painéis. O [roteiro da 0.4](testes-0.4.md) cobre seleção, busca, substituição e
diagnósticos por linha e coluna.

A aba **Código** e o modo **Dividido** usam GABC. Essa é a
preferência do projeto também para as próximas versões. O formato `.notker`
organiza projetos com grupos e textos GABC; não substitui o modelo musical
nem a sintaxe GABC. O [roteiro da 0.3](testes-0.3.md) cobre a sincronização
e a gravura. Os [testes da 0.2](testes-0.2.md) continuam válidos para a pauta.

## 1. Leitura e edição

- [x] Abrir GABC e GLY na mesma representação musical.
- [x] Editar notas e sílabas, desfazer e refazer na interface Tauri.
- [x] Vincular comentários à música e mostrar o texto ao passar sobre o ícone.
- [x] Preservar campos NABC e avisar sobre limitações na gravação.
- [x] Salvar a peça como GABC ou GLY e coleções como GLY ou pasta de GABCs.

## 2. Glifos e elementos em Rust

[Glifos](../src/music/glyph.rs) e [elementos](../src/music/element.rs) são
resultados calculados. Por exemplo, em `ghgf` há um torculus e um punctum em
dois elementos. Em `hvGF`, a virga e as duas notas inclinadas formam dois
glifos de um único elemento.

- [x] Derivar glifos de eventos sem duplicar notas nem alterar o arquivo.
- [x] Agrupar glifos em elementos e distinguir separações internas de cortes.
- [x] Verificar notas repetidas, intervalos grandes, barras, claves e quebras.
- [x] Conferir novamente os agrupamentos após editar, desfazer e refazer.
- [x] Distinguir o ataque *initio debilis* (`-`) das terminações *deminutus* (`~`) e *auctus* (`<`, `>`).
- [x] Interpretar [fusões](../src/music/fusion.rs) explícitas (`@`) e automáticas (`@[...]`), preservando a escrita de origem.
- [x] Reconhecer *ancus*, *torculus liquescens*, *salicus*, *salicus flexus* e variantes com *quilisma* e *oriscus*.
- [x] Orientar o *oriscus* pela próxima altura diferente, inclusive em outra sílaba, e respeitar a direção explícita (`0` ou `1`).
- [ ] Conferir a orientação contextual dos *puncta inclinata* e o modo antigo de orientação do *oriscus*.
- [ ] Verificar fusões interrompidas por diretivas especiais e combinações de sinais ainda sem cobertura.

## 3. Compatibilidade com o Gregorio

A [comparação](../tests/engraving.rs) com o Gregorio 6.2.0 passou em **2.624
trechos e sete partituras**. São 363 sequências de uma a cinco notas nas
alturas `f`, `g` e `h`, cada uma na forma simples e em seis variantes, mais
83 casos específicos. Em *Ego sum pastor*, os dois programas reconheceram
27 elementos musicais, 35 glifos e 58 notas.

O teste compara a estrutura por sílaba. A clave inicial fica fora da
comparação porque o Gregorio a registra na voz. A comparação não avalia
o desenho na página nem todos os sinais individuais.

```sh
cargo test -p notker
GREGORIO=/caminho/para/gregorio cargo test -p notker --test engraving -- --include-ignored
```

- [x] Comparar automaticamente limites de elementos, glifos e alturas por sílaba.
- [x] Comparar ataques, terminações, orientação do *oriscus* e formas como *quilisma* e *linea*.
- [x] Conferir [Ego sum pastor](../tests/visual/scores/556.gabc), o [Estudo de glifos](../examples/glifos.gabc) e cinco peças da distribuição do Gregorio.
- [x] Salvar o estudo em GABC e GLY, reabrir e comparar os eventos e agrupamentos.
- [ ] Comparar episemas, moras, orientações das notas inclinadas e vínculos NABC.
- [ ] Executar os testes com uma versão fixa do Gregorio na integração contínua.

## 4. Renderizador próprio

A [pauta de exemplo](tutorial/tela.png) usa a [Greciliae 6.1.0](../ui/fonts/greciliae.ttf).
O [mapeamento da fonte](../ui/greciliae.ts) cobre figuras simples e compostas.
Quando falta uma variante, o editor compõe a figura nota por nota. A
[prévia do estudo](estudo-glifos.png) mostra as liquescências e, na última
pauta, as fusões. A seleção das 72 notas do estudo foi
verificada no WebKit em 75%, 100% e 125% de zoom.

- [x] Incluir Greciliae com seus créditos e sua licença para uso local.
- [x] Usar os agrupamentos Rust na distribuição e no desenho em SVG.
- [x] Permitir selecionar uma nota dentro de um glifo composto.
- [x] Desenhar variantes liquescentes e figuras com *oriscus*, *quilisma* e *salicus*.
- [x] Escolher variantes de haste pela posição na pauta e usar formas sem haste em fusões compatíveis.
- [x] Calcular o *custos* nas mudanças de pauta e de clave e respeitar as indicações do GABC.
- [x] Posicionar moras, episemas verticais e horizontais e ligar episemas consecutivos.
- [x] Verificar sete partituras do GregoBase com o Gregorio e guardar imagens de referência do Notker.
- [x] Automatizar a verificação visual e o teste de seleção no repositório.
- [ ] Completar as variantes tipográficas e o posicionamento dos sinais.
- [x] Respeitar centros explícitos, ajustar vogais latinas e evitar colisões de texto entre grupos sem letra.
- [x] Renderizar traduções e texto auxiliar em pauta e PDF vetorial, incluindo centralização da tradução.
- [x] Respeitar áreas sem quebra e `<clear>`, desenhar sinais corais e linhas suplementares fixas, e aplicar fatores de espaço.
- [ ] Refinar hifens, quebras de pauta, colisões entre sinais e paginação.
- [ ] Completar gravura de linhas suplementares variáveis, slurs e outras diretivas TeX.
- [ ] Comparar a pauta com exemplos do Gregorio em vários níveis de zoom.
- [x] Implementar as camadas de São Galo e Laon com as fontes correspondentes.
- [x] Alinhar as transcrições por segmento e reservar espaço na pauta e na impressão.
- [x] Exportar as camadas em SVG, PNG e PDF vetorial.
- [x] Verificar os desenhos compostos das fontes NABC e comparar as duas tradições do estudo com o GregorioTeX.
- [x] Comparar São Galo e Laon simultaneamente nas duas disposições do Triplex e conferir glifos de *Veni Sancte Spiritus* e *Omnes qui*.
- [x] Centralizar cada tradição com ou sem as letras laterais e exportar a escolha para GregorioTeX 6.2.
- [ ] Conferir o posicionamento das variantes compostas NABC em manuscritos.

## 5. Modo interativo

O [checklist de edição com o mouse](edicao-com-mouse.md) inclui exemplos de
verificação e as regras de preservação da música.

- [x] Selecionar por clique e editar pelos controles da interface.
- [x] Destacar a nota sob o ponteiro e permitir arrastar, cancelar e desfazer.
- [x] Inserir notas com prévia da altura, posição e sílaba de destino e ouvir a nota inserida.
- [x] Editar figuras, fusões, sinais, letras e comentários diretamente na pauta.
- [x] Selecionar passagens entre pautas, copiar, recortar, colar, duplicar, ouvir e transpor.
- [x] Editar campos NABC com paleta, prévia, escolha de tradição e histórico.
- [x] Separar o alinhamento dentro de uma sílaba e preservar os campos em GABC e GLY.
- [x] Pesquisar variantes, posicionar letras e localizar campos sem desenho.
- [x] Mover a divisão e unir segmentos NABC com histórico e reabertura em GABC e GLY.
- [x] Arrastar um neuma NABC individual e editar suas letras significativas, tironianas e pontos auxiliares.
- [x] Editar cabeçalhos, traduções, textos auxiliares e sinais avançados na interface.
- [x] Inserir sequencialmente notas pelas posições GABC e configurar oito atalhos.
- [ ] Verificar o roteiro avançado na janela Tauri em diferentes plataformas.

A validação das barras e perfis tem seu próprio [plano de trabalho](plano-barras-e-perfis.md).

## 6. Código e interoperabilidade

- [x] Editar GABC em Código e Dividido com o mesmo histórico da pauta.
- [x] Manter a última pauta válida enquanto o GABC tem erro e permitir reverter o rascunho.
- [x] Editar uma peça de cada vez em uma coleção GLY.
- [x] Sincronizar a seleção de notas, sílabas e passagens com o texto GABC.
- [x] Apontar a linha e a coluna dos erros estruturais e permitir ir à origem.
- [x] Localizar e substituir texto literal ou regex na peça atual.
- [x] Salvar no arquivo aberto, avisar se ele mudou fora do Notker e listar os recentes.
- [x] Sugerir sintaxe GABC no editor e recuperar documento/rascunho do armazenamento local após interrupção.
- [ ] Mostrar quais informações não cabem em GABC ou GLY antes de gravar.
- [x] Exportar SVG, PNG, PDF contínuo e LaTeX com GABC.
- [x] Paginar em A4, A5 e papel personalizado com margens em milímetros.
- [x] Respeitar quebras automáticas e manuais, títulos e capitulares de duas linhas.
- [x] Reunir e ordenar peças GABC e GLY para impressão.
- [x] Exibir prévia com cabeçalho, rodapé e numeração opcionais.
- [x] Imprimir e exportar PDF vetorial multipágina com fontes incorporadas.
- [x] Gravar metadados nos arquivos exportados (PDF contínuo e vetorial, PNG e SVG):
  - [x] título da peça e “Gerado com Notker”, com a versão;
  - [x] autor (o usuário), só quando ele informar o nome;
  - [x] GABC de origem, opcional, para preservar os dados: anexo no PDF, bloco `iTXt` no PNG e `<metadata>` no SVG;
  - [x] recuperar a partitura ao abrir no Notker um arquivo exportado com o GABC.

Um relatório local, fora do repositório, documenta a discussão anterior à decisão da 0.3.
