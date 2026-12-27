# Mudanças

O que mudou para quem usa o Notker, da versão mais nova para a mais antiga.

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
