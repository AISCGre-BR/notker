# Mudanças

O que mudou para quem usa o Notker, da versão mais nova para a mais antiga.

## 0.3.3 (01/01/2027)

### Novidades

- **Histórico local com Git (consulta):** em uma partitura ou projeto salvo num repositório, veja histórico e diferenças em **Arquivo → Histórico e alterações (Git)**; na vista Código, a autoria da linha atual aparece sob o GABC. Nada é gravado no repositório.
- **Texto e imagem entre pautas:** componha livretos com blocos inseridos entre os sistemas, em **Conteúdo entre pautas**.
- **Folheto em HTML e CSS (experimental):** monte um folheto do projeto editando o código, com prévia e PDF. Não há edição visual; no Windows e no macOS a saída passa pelo diálogo de impressão do sistema e ainda não foi testada.
- **Elisões do Gregorio 6.2.0:** ligaduras sob, sobre ou dos dois lados das vogais.
- **Claves editáveis na pauta:** mude a linha e o tipo de uma clave escrita.
- **Arrastar e soltar:** solte uma partitura, PDF ou imagem na janela para abrir.
- **Relato de problemas:** opcionalmente anexe a partitura ou o projeto, e os dados técnicos passam a incluir os últimos erros.

### Melhorias

- **Fluidez:** a ferramenta Mão, o zoom no trackpad, a lupa e o passar do mouse sobre as notas engasgam muito menos em peças longas; editar uma nota redesenha menos pautas.
- **Nova partitura** oferece começar do zero, buscar no GregoBase ou usar um PDF ou imagem como referência; projetos passam a ter seções.
- **Painel lateral** mostra as ferramentas do elemento selecionado.
- **Atalhos:** qualquer comando pode receber um; a Mão passa a usar `H`.
- **GregoBase:** filtros por tipo e por NABC, com identificador e número de pautas.
- **Arquivos:** há uma pasta sugerida (**Documentos/Notker**), nome do autor separado da saudação e PDFs menores, só com os glifos usados.
- **Mensagens de erro** dizem a operação e o arquivo; diálogos funcionam melhor pelo teclado; mais textos traduzidos.

### Mudanças de comportamento

- A **Interpretação rítmica** da reprodução foi desativada por enquanto; as durações são regulares.
- A seta vertical aparece só sobre a nota, e a Mão não mostra mais o cursor de mão fechada.
- Projetos `.notker` com folheto não abrem em versões anteriores. Guarde uma cópia antes de experimentar.

## 0.3.2 (31/12/2026)

### Novidades

- **Cifras de acompanhamento:** escreva acordes por sílaba e em notas específicas de melismas. As cifras ficam no GABC, aparecem nas vistas quadrada e moderna, podem ser ocultadas e têm cor e tamanho próprios. A vista moderna permite transpor os acordes; a exportação LaTeX inclui `notker.sty`, e a cópia de GABC para Gregorio remove as diretivas do Notker.
- **Marcações do maestro:** acrescente lembretes, traços e círculos coloridos sobre a partitura. As marcações são guardadas no GABC e podem ser mostradas ou ocultadas na saída.
- **Sessão e recuperação:** opcionalmente retome o último documento e sua posição de trabalho. Cópias de recuperação e salvamento automático protegem revisões válidas e preservam rascunhos quando há erro ou conflito externo.
- **Atualizações:** consulte versões estáveis ao abrir o aplicativo ou manualmente em Ajuda; o aviso pode ser desativado nas configurações.

### Melhorias

- A distribuição e o fluxo de instaladores foram ajustados para Linux, Windows e macOS, com versão portátil para Windows e suporte ao instalador NSIS.
- A edição de cifras funciona por nota dentro de melismas, com desfazer/refazer e preservação de rubricas. O GABC usa uma marcação explícita para que as cifras não sejam confundidas com texto da letra.

Para baixar os instaladores, consulte a [página de versões](https://github.com/AISCGre-BR/notker/releases/latest). Esta versão reúne também as novidades da [0.3.1](v0.3.1.md) e da [0.3.0](v0.3.0.md).

## 0.3.1 (30/12/2026)

### Novidades

- **Nova interface:** oito abas de ferramentas — Início, Editar, Notação, Texto, NABC, Aparência,
  Estudo e Projeto — com os mesmos comandos dos menus e da busca. A faixa é recolhível.
- **Perfis iniciante e avançado:** comandos com nomes e orientações ou ferramentas compactas.
  A escolha fica guardada e não limita os recursos disponíveis.
- **Primeiro uso:** escolha idioma, nome de tratamento, perfil, tema, vista, tela inicial, som e
  se deseja guardar uma cópia editável da partitura nos PDFs e imagens exportados.
- **Boas-vindas:** nova organização para criar, abrir ou buscar partituras, lista compacta de recentes
  e acesso ao exemplo, tutorial, manual e tour.
- **Configurações:** navegação por Geral, Edição e som, Exportação, Estilos, Atalhos e Memória do Notker.
  O nome de tratamento fica apenas na interface, separado do autor dos arquivos.
- **Impressão e PDF:** acesso pela aba Início ou Projeto à mesma prévia paginada e exportação do PDF
  vetorial com fontes incorporadas.

### Melhorias e correções

- A interface distingue a inserção da mudança de forma; ações indisponíveis explicam o requisito
  para ativá-las, sem editar uma nota que não está selecionada.
- Uma nova peça no perfil iniciante abre na pauta, com foco na letra inicial. Rascunhos são protegidos
  e validados antes de salvar, imprimir ou exportar.
- Tour, tutorial e manual acompanham a organização das ferramentas; traduções da interface em
  português, inglês e italiano.

## 0.3.0 (29/12/2026)

### Novidades

- **Editor de código:** depois de `|`, as sugestões NABC aparecem ao digitar ou com
  `Ctrl+Espaço`. Cada opção mostra desenho, código e nome na tradição do campo.
  Passe o mouse nas notas para ver a altura na clave atual e nos neumas para consultar
  significado, partes, letras significativas e fonte. **Formatar** organiza o GABC.
  O gregorio-lsp indica erros e avisos na margem.
- **Neumas:** busque por código ou nome, inclusive com grafia aproximada, consulte os nomes
  de Cardine e salve nomes para neumas ou sequências. O catálogo importa e exporta nomes
  em JSON e permite ocultar resultados.
- **Projetos:** reúna cantos em grupos, arraste, duplique, renomeie e salve em `.notker`.
  Gere PDF de um grupo ou do projeto e exporte todos os GABC em uma pasta.
- **Estudo:** ative as letras GABC nas linhas e espaços da pauta ou a interpretação rítmica
  do Tuotilo. As duas opções começam desligadas.
- **Importação e colagem:** escolha se quer retirar episemas e moras do GABC.
- **Interface e distribuição:** seleção de português, inglês e italiano nas opções da interface.
  O fluxo de instalação inclui imagens de disco para macOS Apple Silicon e Intel.

- **Vista Moderna:** mostra a peça na pauta de cinco linhas, em clave de sol, sol com oitava abaixo ou fá,
  para quem não lê a notação quadrada. As notas não têm haste, e uma ligadura reúne as de cada sílaba.
  Dá para transpor, imprimir e salvar em PDF. A partitura não muda. Três cavum seguidos, como `(hrhrhr)`,
  viram uma nota de recitação.
- **Últimas buscas no GregoBase:** ao abrir a busca, as oito mais recentes ficam à mão. Um clique repete a
  busca, com o modo escolhido.
- **Reconhecimento óptico (OMR, beta):** abra um PDF ou imagem sem GABC incorporado para gerar um
  rascunho editável da notação quadrada e do texto, com revisão ao lado do original. O NABC automático
  é experimental no terminal.
- **Metadados na exportação:** o PDF, o PNG e o SVG guardam o título e a versão do Notker e, se você quiser,
  o seu nome e o GABC de origem. Um arquivo exportado com o GABC pode ser aberto no Notker para recuperar a
  partitura. As duas opções ficam em **Configurações**.

### Melhorias

- **NABC inferior:** os neumas de baixo ficam entre a pauta e a letra, como no *Graduale Triplex*, e não mais
  abaixo do texto.
- **Últimos arquivos abertos:** a lista agora tem esse título na tela inicial e no menu **Arquivo**.

## 0.2.6 (28/12/2026)

### Melhorias

- **Referência e impressão na barra:** um botão abre o PDF ou a imagem ao lado da pauta, e outro
  imprime ou gera o PDF. Na tela inicial, **Copiar de um PDF ou imagem** começa uma partitura com a
  referência aberta. Escondê-la não fecha mais o arquivo.
- **Mão na referência:** arraste para mover o PDF ou a imagem. A pinça e `Ctrl` + roda ampliam no ponto em
  que está o ponteiro.
- **Liquescência na paleta:** deminutus, auctus e initio debilis, ao lado dos sinais rítmicos. As marcas
  da nota (mora dupla, cavum, acentos) também ficam ali.
- **Sem a aba Seleção:** o painel tem três abas. A edição dos neumas antigos fica na aba **NABC**; dividir
  sílaba, no menu **Editar** e no botão direito; e o que se usa pouco, em **Ajustes avançados da nota…**.
- **Busca de ações mais completa:** encontra também a borracha, a mora, os episemas, a liquescência e
  **Abrir sílaba**, e aceita sinônimos, como "apagar" ou "livro". O que não vale no momento aparece apagado.
- **Voltar à tela inicial:** em **Arquivo → Tela inicial**, ou com um clique no logo. Se houver mudanças, o
  Notker oferece salvar antes.
- **Apagar a memória do Notker:** em **Configurações → Geral**, volta ao estado da primeira abertura, com o
  convite para o tour. As partituras não são alteradas.
- **Tela inicial** com o logo do Notker.
- **Vista Texto:** o ícone agora é um T.
- **Windows:** o download agora é um `.zip`. Extraia-o e abra o `Notker-Windows.exe`.

## 0.2.5 (28/12/2026)

### Melhorias

- **Salvar ao sair:** ao fechar ou trocar de peça, o aviso agora oferece **Salvar**, além de
  **Descartar** e **Cancelar**.
- **Descartar a cópia de recuperação** pede confirmação.
- **Clique fora:** guarda a letra escrita na pauta. As janelas de título, anotações e comentário não
  fecham mais com mudanças por aplicar.
- **Relatos por e-mail:** **Ajuda → Enviar sugestão ou problema** abre a mensagem pronta no seu
  programa de e-mail.
- **Busca no GregoBase:** filtra por modo e procura também pelo nome do livro.
- **Reprodução com respiração:** meio tempo na barra menor e nas dominicanas, um na maior e dois na
  final.
- **Vista Texto:** a letra, a tradução e o título ficam juntos, ao lado da pauta, e são gravados ao sair
  do campo. A letra inteira é um texto só, em sílabas, como a tradução. Substitui a janela da letra, a
  faixa da tradução e os três botões da barra.
- **Barra mais curta:** saíram Código e Inspecionar, que ficam no menu **Exibir**, e os botões de adicionar,
  subir, descer e excluir notas, que estão nos menus, no teclado e no botão direito. As ferramentas
  passaram para o fim da barra.
- **Zoom:** o valor escolhido fica ao abrir ou recolher o painel e ao trocar de vista.
- **Mudar a forma da nota:** clique na nota e depois em outra forma da paleta. Antes era preciso `Shift`,
  que agora serve para inserir com uma nota selecionada. `Esc` antes do clique também insere.
- **`Shift` + clique em uma divisão da paleta** a põe depois da nota atual.
- **Título e dados da peça:** abrir a janela não marca mais **Mostrar título**. A caixa
  se marca quando você escreve um título.

### Correções

- `Ctrl+S` e os outros atalhos de arquivo não funcionavam com o foco em um campo, uma lista ou um
  controle deslizante. `Ctrl+Z` agora vale também nas listas, caixas e controles deslizantes.
- Salvar com um erro no GABC não fazia nada nem avisava. Agora o aviso mostra o erro.
- A tradução em andamento se perdia ao salvar uma peça nova ou abrir outra.
- Tirar a capitular mudava todas as partituras. Agora muda só a que está aberta, e `Ctrl+Z` desfaz.
- A confirmação para excluir notas separadas mostrava só a sílaba da última.
- **Quebra de linha aqui**, no botão direito, podia agir sobre outra sílaba e não dizia quando ia
  desfazer a quebra.
- Salvar com um ponto no nome, como em "Kyrie VIII. De Angelis", dava erro.
- Um campo apagado em **Título e dados da peça** ficava vazio no arquivo. Agora sai dele.

### O que muda para quem já usa

- Na paleta, clicar em uma forma com uma nota selecionada muda a nota, em vez de começar a inserir.
- `Ctrl+L` abre a vista **Texto**, e não mais uma janela.
- **Código** e **Inspecionar** saíram da barra: abra-os pelo menu **Exibir**.

## 0.2.4 (26/12/2026)

### Novidades

- **Capitular como elemento próprio:** clique nela para mudar a letra, a fonte, o tamanho, a cor e
  quantas pautas ocupa. No GABC, ela continua a ser a primeira letra da sílaba.
- **Estilo "Livretos do Vaticano":** rubricas em magenta, modo em maiúsculas e nenhuma capitular, como
  nos libretos das celebrações papais.
- **Crimson Pro:** nova fonte de texto, no lugar da Minion Pro, que não é livre.
- **Tamanhos além do controle deslizante:** no campo ao lado, digite de 25% a 400% do padrão. As margens
  vão de 0 a 300%.

### Melhorias

- **Botão direito:** título, subtítulo, referência, modo e capitular abrem o mesmo tipo de menu, com
  fonte, tamanho e cor. O menu da letra e dos outros textos ganhou um atalho para **Aparência**.
- **Retirar sinais:** as opções ficam guardadas e são as mesmas na busca do GregoBase e no menu
  **Editar**.
- **Windows:** o Notker passa a ser um executável avulso, que não precisa ser instalado.

### Correções

- Depois de mudar o zoom, o lugar certo de clicar podia ficar abaixo do que a folha mostrava.
- Um texto longo acima da pauta afastava as notas. Agora passa por cima delas, como no Gregorio; só há
  mais espaço quando dois textos se cobririam. Perto da margem, o texto recua para caber.
- **Retirar sinais** mostrava um erro quando a peça já não tinha os sinais escolhidos. Agora a janela
  fecha e avisa que nada mudou.

### O que muda para quem já usa

- Peças com textos longos acima da pauta podem ficar com outro espaçamento e outras quebras de linha.
- Apagar a capitular devolve a letra à sílaba, em vez de apagar a letra da sílaba. `Ctrl+Z` não desfaz
  isso: use **Aparência → Composição → Capitular**.
- Versões anteriores ignoram os tamanhos fora da faixa antiga e a Crimson Pro, e usam o padrão no lugar.

## 0.2.3 (26/12/2026)

### Novidades

- **Texto acima da pauta com um clique:** escolha a ferramenta na barra, clique no lugar e escreva, ou
  use uma sugestão, como *Schola* ou *Todos*.
- **Tradução em sílabas:** escreva `Se-nhor, ten-de`, e cada sílaba fica sob a sua sílaba cantada. A
  folha mostra o resultado enquanto você escreve.
- **Cor e tamanho de um texto só:** para letra, tradução e texto acima da pauta, também no LaTeX.
- **Cores prontas e salvas:** o magenta dos livretos do Vaticano, o `gregoriocolor` do GregorioTeX e as
  que você guardar com a estrela.
- **Seleção de qualquer elemento:** com clique, retângulo, `Ctrl` + clique ou `Shift` + clique.
- **Mão e Zoom:** ferramentas para mover e ampliar a folha sem alterar a peça.

### Melhorias

- **Botão direito mais curto:** só o que se faz naquele ponto. As demais opções ficam na aba
  **Seleção** do painel lateral, que acompanha a nota escolhida.
- **Entrada por teclado:** aceita qualquer GABC, com formas, sinais, barras e letra, e a pauta acompanha.
- **Sinais em várias notas:** a forma, a mora, os episemas e as marcas valem para todo o trecho
  selecionado.
- **Quebra de linha ao clicar:** entra depois ou antes da sílaba, conforme as **Configurações**. Junto
  de uma barra, fica sempre depois dela.
- **Trackpad:** no Linux, a pinça amplia a partitura, e não mais a janela inteira.

### Correções

- Depois de algum tempo de uso, alguns cliques na partitura não respondiam.

### O que muda para quem já usa

- Um clique seleciona o elemento, e o clique duplo abre o editor dele. Antes, bastava um clique na
  letra ou no título.
- A tradução é escrita em sílabas. As que já estão nas peças ficam como estavam até serem mudadas.
- No LaTeX, uma sílaba traduzida mais larga que a cantada pode encostar na seguinte.
