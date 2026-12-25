# Modo interativo do Notker

O primeiro objetivo é conseguir corrigir uma melodia diretamente na pauta.
Para experimentar, abra [Estudo de glifos](../examples/glifos.gabc) e localize
o primeiro *torculus* na segunda pauta. A tarefa inicial é subir a nota do
meio, ouvir a passagem, desfazer a mudança e salvar a versão escolhida.

As caixas marcadas registram os recursos implementados e testes automatizados.
Para validar o comportamento na janela nativa, use o [roteiro de 30 testes](testes-0.2.md).

## 1. Selecionar e corrigir uma nota

- [x] Selecionar uma nota com um clique, inclusive dentro de um glifo composto.
- [x] Subir, descer, inserir e apagar notas pelos botões da barra de ferramentas.
- [x] Ouvir a melodia e usar os botões de desfazer e refazer.
- [x] Ao passar o ponteiro, destacar apenas a nota que receberá o clique. Mostrar sua altura, a sílaba e o nome da figura.
- [x] Ampliar a área de clique das notas pequenas. Quando duas áreas coincidirem, escolher o centro mais próximo entre as notas candidatas.
- [x] Distinguir um clique de um arrasto por uma pequena distância em pixels de tela. Um clique com leve movimento deve apenas selecionar.
- [x] Arrastar verticalmente para mudar a altura, um grau por linha ou espaço. Manter a posição na sequência, a sílaba e as marcas.
- [x] Durante o arrasto, mostrar a nova nota, as linhas suplementares e o reagrupamento previsto. Manter a pauta no lugar até soltar.
- [x] Indicar o limite da pauta e impedir alturas inválidas. Cancelar com o botão secundário, Esc ou perda da captura do ponteiro.
- [x] Ao soltar, aplicar uma única edição em Rust. Voltar à altura inicial ou cancelar deve deixar o documento e o histórico intactos.
- [x] Manter a nota correta selecionada após reagrupamento, mudança de linha, desfazer e refazer.

Durante o arrasto, o canto inferior da mesa mostra a altura, o glifo e a sílaba. A prévia
verde muda só a música dessa sílaba. Soltar em uma altura válida confirma
a mudança e toca a nota. Sair do limite de altura mostra um aviso em
vermelho na nota e cancela a edição se o botão for solto ali.

**Verificação.** Em `stel(g_h_g)`, arrastar o lá para si deve produzir
`stel(g_i_g)`. Os dois episemas continuam nas mesmas notas. Um único clique
em Desfazer recupera a sequência inicial.

## 2. Inserir música na pauta

- [x] Oferecer uma ferramenta de inserção com estado visível e um botão para voltar à seleção. Um clique comum em espaço vazio não deve inserir notas por acidente.
- [x] Mostrar uma nota provisória sob o ponteiro. A altura vem da posição vertical e o ponto de inserção vem da posição horizontal.
- [x] Destacar a sílaba de destino e indicar antes ou depois de qual nota a nova nota entrará, inclusive em um *pes* vertical.
- [x] Permitir inserir na primeira e na última posição, em uma sílaba sem notas e em uma peça vazia.
- [x] Após cada clique, selecionar a nota inserida e permitir continuar a entrada sem reabrir a paleta.
- [x] Tocar a altura da nova nota só depois de confirmar a inserção.
- [x] Mostrar onde uma divisão, clave ou quebra será inserida. Distinguir a fronteira entre grupos do interior de um grupo.

Em **Neumas simples**, clique na forma para começar. Na fronteira entre
sílabas, vence a posição de inserção mais próxima. Veja a sílaba sublinhada
e a indicação no canto inferior antes de clicar. Pressione `Esc` para sair ou
use `Shift` + clique na paleta para trocar a forma da nota selecionada.

**Verificação.** Inserir uma nota entre duas notas de “Ky” deve manter “ri”
na posição seguinte. Após desfazer, a letra e os campos NABC devem ser idênticos
aos originais.

## 3. Editar figuras e sinais

- [x] Aplicar formas, neumas simples, mora, episemas e divisões pelas paletas. Os neumas compostos se formam pela união das notas e podem ser trocados no menu **Neuma**.
- [x] Dar acesso pelo menu de contexto à nota, ao glifo e à sílaba sob o ponteiro. Mostrar o alcance da ação na pauta antes de aplicá-la.
- [x] Oferecer ações distintas para trocar uma forma, substituir uma figura e acrescentar notas. Mostrar quantas notas serão afetadas.
- [x] Oferecer *initio debilis*, *deminutus* e as duas direções de *auctus*. Mostrar em qual extremidade a marca se aplica.
- [x] Permitir definir ou liberar a orientação do *oriscus* e das notas inclinadas. Diferenciar o valor automático de uma escolha manual.
- [x] Selecionar a fronteira entre notas para fundir, separar ou restaurar o agrupamento automático. Mostrar a diferença entre `!`, `/` e `@`.
- [x] Permitir arrastar um item da paleta até um destino válido, com a mesma operação disponível por clique. Cancelar ao soltar fora da pauta.
- [x] Desativar opções incompatíveis ou explicar a rejeição sem alterar a música.

**Verificação.** Na última pauta do estudo, comparar `ghg`, `g@hg` e
`@[ghg]`. O músico deve conseguir selecionar as três notas de cada exemplo
e distinguir uma fusão explícita de uma automática.

## 4. Letra, comentários e notações antigas

- [x] Clicar na sílaba para editar o texto e passar o ponteiro sobre um comentário para lê-lo.
- [x] Editar a letra pelo menu Texto, avançar e voltar entre sílabas, distribuir um trecho, confirmar ou cancelar em conjunto.
- [x] Editar a letra diretamente sob a pauta.
- [x] Selecionar uma sílaba e destacar todas as notas associadas. Permitir dividir ou unir sílabas com prévia do alinhamento resultante.
- [x] Adicionar, alterar e remover comentários pelo menu da pauta. Mostrar o alvo da anotação antes de confirmar.
- [x] Ao editar uma passagem com NABC, preservar a transcrição e indicar vínculos que precisam de revisão.
- [x] Escolher São Galo ou Laon, filtrar o catálogo e ajustar o alinhamento de cada sílaba.

## 5. Navegar e selecionar passagens

- [x] Usar os controles de zoom, ajustar à largura ou usar Ctrl com a roda.
- [x] Ancorar o zoom no ponto sob o ponteiro e oferecer uma ferramenta para mover a página sem editar notas.
- [x] Selecionar uma passagem por arrasto a partir de uma margem ou espaço livre, sem conflito com o arrasto vertical de notas.
- [x] Estender a seleção entre pautas com rolagem automática junto às bordas.
- [x] Ouvir, copiar, duplicar e transpor a passagem. Mostrar o destino e preservar vínculos com a letra e as anotações.
- [x] Apresentar o conteúdo afetado antes de excluir um trecho com letra, comentários ou NABC.

## 6. Testes de interação

O comando `npm run test:drag` executa os [testes simulados no Vue](../tests/drag.mjs).
A captura nativa e a saída de som também devem ser conferidas no WebKit.

- [x] Testar o clique no centro e o realce próximo à borda direita de cada nota do estudo em 75%, 100% e 125%. Incluir duas notas na mesma coluna e terminações diminutas.
- [x] Simular cancelamento, perda de captura e de foco, respostas fora de ordem e retorno à altura inicial.
- [x] Conferir a prévia de uma linha suplementar e a reprodução de um único som ao confirmar.
- [ ] Conferir a posição do ponteiro com rolagem, painel lateral, vista dividida e escalas de tela diferentes.
- [ ] Testar saída da janela, perda de foco, arrasto cancelado, clique duplo e soltura sobre outra pauta.
- [x] Testar que a prévia não modifica a revisão e que só a confirmação envia uma edição.
- [x] Simular a inserção de uma virga no meio do *pes* de “Ky” e conferir posição, seleção e um único som após confirmar.
- [x] Verificar que só a clave escrita oferece remoção e que uma mudança de clave na quebra automática aparece uma única vez.
- [x] Testar em Rust a leitura dos dois exemplos da versão 0.2, a edição, o histórico e a reabertura em GABC e GLY. Comparar alturas, glifos, letra, comentários e NABC.
- [ ] Repetir a gravação e a reabertura pelos diálogos nativos nos itens 26 a 28 do roteiro.
- [ ] Verificar foco visível, operações equivalentes por teclado e realce que continue legível sem depender apenas de cor.

## Regras da versão 0.2

- A clave altera o som das notas seguintes e preserva as posições na pauta.
- Ao substituir um glifo, a primeira altura serve de referência. Os sinais rítmicos acompanham as notas mantidas por ordem e a terminação acompanha a última. O menu avisa sobre a remoção das marcas excedentes.
- A divisão de uma sílaba mantém os comentários na primeira parte. A união reúne os comentários. A divisão exige uma fronteira entre notas de um segmento sem diretivas. Ambas recusam grupos com NABC.
- A seleção usa a ordem das notas. Copiar grupos inteiros preserva letra, comentários e NABC. Fronteiras parciais copiam só música. Recortar e excluir mantêm a letra e as anotações na origem.
- O uso de `!` força uma separação sem espaço, `/` separa com espaço e `@` solicita fusão. Automático remove o separador manual entre notas vizinhas do mesmo segmento.
