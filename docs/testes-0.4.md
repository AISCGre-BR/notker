# Notker 0.4.0 · Seleção entre pauta e GABC

Abra o editor com `cargo run`, escolha **Dividido** e abra
[Laboratório do editor](../examples/edicao-02.gabc). Use uma cópia para gravar.

1. **Pauta para código.** Na primeira linha, clique na segunda nota de
   `Ky(gh)`. O painel deve realçar apenas `h`. Com a seta direita, avance
   até `e(g.)` e confira que o ponto acompanha a nota. Volte com
   `Shift+←`. Confira a seleção de duas notas e o trecho `i)e(g.`.
2. **Código para pauta.** Em `Stel(g_h_g)`, coloque o cursor antes do
   `h` e depois antes do segundo `_`. Os dois locais devem apontar para a
   nota central. Selecione a palavra `Stel` no texto. As três notas da
   sílaba devem ficar realçadas. Alterne entre **Código**, **Partitura**
   e **Dividido** e confira se a passagem continua selecionada.
3. **Digitação.** Substitua o `h` de `Ky(gh)` por `i`. Após a pausa, a
   segunda nota deve subir. O cursor deve permanecer depois do `i`.
   Desfaça com `Ctrl+Z` e confira os dois painéis.
4. **Erros.** Digite `Ky(gh))`. Clique na mensagem de erro. A seleção
   deve cobrir somente o parêntese excedente. Use **Reverter** e confira
   que a edição incompleta não entrou no histórico.
5. **Busca.** Com `Ctrl+F`, procure `ri(`. Avance com `F3`, volte com
   `Shift+F3` e confira a nota selecionada. Com `Ctrl+H`, troque
   `ri(` por `rí(` em **Todas**. Feche a busca com `Esc`, aguarde
   a sincronização e desfaça. Uma única operação deve restaurar o texto.
6. **NABC.** Abra [Teste de alinhamento](../examples/edicao-02-nabc.gabc).
   Em `ri(i|vi|j|ta)`, clique antes de `j`. O rodapé deve indicar a
   quarta nota da peça. Ao clicar em `vi`, a seleção não deve mudar.
   Selecione `ri` para marcar apenas as notas `i` e `j`.
7. **Coleção.** Abra a [coleção GLY](../examples/edicao-03.gly). Alterne
   entre os dois cantos e confira se as seleções apontam para o GABC da
   peça atual. No segundo, edite uma nota. Salve a coleção em GLY e
   reabra. A rubrica e a sílaba pendente devem continuar no arquivo.

Os testes em `tests/gabc.rs` verificam as posições de origem. A projeção do
Rust alimenta o teste de interação em `npm run test:drag`. Para repetir os
testes de gravura e de edição gráfica, consulte os roteiros da
[0.3](testes-0.3.md) e da [0.2](testes-0.2.md).
