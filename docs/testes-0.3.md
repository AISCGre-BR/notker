# Verificação manual do Notker 0.3.0

Execute `cargo run` e abra [Laboratório de código e gravura](../examples/edicao-03.gabc).
Use uma cópia para os testes de gravação.

1. Em **Dividido**, troque `Ky(g_h_g)` por `Ky(g_i_g)`. Faça uma pausa curta.
   A nota central sobe um grau e o painel indica **Sincronizado**.
2. Selecione a mesma nota na pauta e abaixe-a. O texto deve voltar a
   `Ky(g_h_g)`. Desfaça e refaça a alteração. Confira os dois painéis.
3. Apague o último parêntese da peça e pressione `Ctrl+Enter`. A pauta deve
   permanecer intacta. Clique no erro para selecionar a linha. Alterne entre
   **Código** e **Dividido** e confira se o rascunho continua lá. Use
   **Reverter** e confirme que só a edição incompleta desapareceu.
4. Cole várias sílabas, faça uma correção imediata e pressione `Ctrl+S`.
   Salve em GABC, reabra e confira a última correção. Repita com a
   [peça com NABC](../examples/edicao-02-nabc.gabc) e confira os campos após `|`.
5. Abra a [coleção GLY](../examples/edicao-03.gly). No segundo canto,
   troque `A(h)` por `A(i.)`. Passe ao primeiro canto e volte. Salve em GLY
   e reabra. Confira a nota alterada e o primeiro canto intacto. No arquivo
   GLY, confira também a rubrica e a sílaba sem música `sobra` que o painel
   GABC omite.
6. Volte ao laboratório. O primeiro *custos* antecipa `g` da clave de fá
   na clave de dó anterior. A segunda quebra, `z-`, omite o *custos*. Na
   última pauta, `h+` deve aparecer uma só vez antes da clave de fá.
7. Observe o episema em `ghg___`, as duas moras em `hi..` e o sinal acima
   de `h'1`. Compare em 75%, 100% e 125% e confira o SVG exportado.

Para repetir os testes automáticos de interação, execute `npm run test:drag`.
Para comparar as sete partituras com o Gregorio, execute `npm run test:visual`
e abra `target/visual/index.html`.
