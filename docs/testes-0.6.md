# Notker 0.6.0 — São Galo e Laon

Abra [edicao-06-nabc.gabc](../examples/edicao-06-nabc.gabc) no modo
**Dividido**. A melodia e as transcrições são exemplos didáticos. Para
reproduzir os testes, comece com os padrões de **Aparência**.

## Como ler a partitura

O exemplo usa `nabc-lines: 2;`. Em `ri(i|vi|un|j|ta|vi)` a sílaba
tem dois segmentos. Cada segmento começa com as notas quadradas e
recebe até dois campos NABC. A tabela mostra o alinhamento esperado.

| Segmento de “ri” | Nota quadrada | São Galo, entre a pauta e a letra | Laon, acima da pauta |
| --- | --- | --- | --- |
| 1 | `i` | `vi` | `un` |
| 2 | `j` | `ta` | `vi` |

O primeiro campo corresponde a São Galo por padrão. Em **Aparência →
Notações antigas**, mude **1º campo** para **Laon** se a fonte adotar a
ordem inversa. A preferência se aplica a todas as peças e não reordena o
GABC. Uma peça com uma única camada pode usar qualquer uma das tradições.

## Edição e alinhamento

1. Clique no segundo neuma vermelho de “ri”. Confira o segmento 2 e o
   código `ta`. Mude para o segmento 1 e confira o destaque na pauta.
2. Volte ao segmento 2 e selecione **Laon**. Use **Shift + clique** em
   `un` para substituir o campo. A prévia mostra o novo sinal. **Aplicar
   NABC** deve produzir `ri(i|vi|un|j|ta|un)`. Confira a letra, a altura das
   notas e os outros três campos. Desfaça e refaça.
3. Na paleta, um clique acrescenta um sinal ao campo. Também é possível
   digitar uma combinação, como `pe!vi/visu2` em São Galo. **Limpar** apaga
   o conteúdo do campo selecionado. Use **Aplicar NABC** para confirmar
   todos os campos alterados na sílaba em uma única operação.
4. Com o botão direito em uma nota de “Ký”, escolha **NABC → Ajustar
   alinhamento** e separe antes da segunda nota. A letra permanece inteira.
   O primeiro segmento conserva as transcrições e o novo começa vazio.
   O agrupamento da notação quadrada pode mudar na fronteira. Desfaça.
5. Abra [edicao-02-nabc.gabc](../examples/edicao-02-nabc.gabc). No segundo
   segmento de “ri”, acrescente `un` em Laon. O cabeçalho deve passar de
   uma para duas linhas. Confira `ri(i|vi||j|ta|un)`. O campo vazio antes
   de `j` evita que essa nota seja lida como NABC.
6. Abra uma peça sem NABC e use o botão direito em uma nota para iniciar
   a transcrição. O editor acrescenta o cabeçalho necessário. Se já houver
   campos sem declaração válida, corrija `nabc-lines` na aba **Código**.
7. Salve em GABC e GLY, reabra as duas cópias e confira os segmentos.
   O aviso de compatibilidade do GLY continua válido para leitores externos.

## Aparência e saída

- Em **Aparência → Notações antigas · NABC**, use **Automática** com
  o [Aleluia Dominus dixit](../tests/dominus-dixit/aleluia.gabc).
  São Galo deve aparecer acima da pauta. Em **Uma linha abaixo**, a mesma
  transcrição deve aparecer entre a pauta e a letra.
- Abra o estudo com as duas camadas. Em **Triplex**, troque a tradição
  superior e depois a inferior. Verifique que as posições se invertem,
  cada tradição mantém sua cor e o código continua igual.
- Selecione **Uma linha acima** e **Uma linha abaixo**. Em cada caso
  confira São Galo, Laon e a primeira tradição disponível. Em **Sem NABC**,
  confira que o espaço vertical é liberado. Feche e reabra o aplicativo
  para testar a persistência dos ajustes.
- Altere **Neumas NABC** e as cores de cada tradição. O zoom
  controla a tela e o tamanho em Aparência afeta também a impressão.
- Exporte SVG e PNG. Em **Ctrl+P**, confira o PDF vetorial em A5.
  Verifique as duas camadas perto das quebras de página.
- Experimente `zz`. O Notker representa um desenho indisponível por
  `?`, informa o código ao passar o ponteiro e avisa na prévia de
  impressão. O texto original permanece no arquivo. A composição de
  variantes, letras e sinais auxiliares é parcial. Campos após o segundo
  permanecem no código e não são desenhados.
- A exportação opcional **LaTeX + GABC** mantém os campos originais.
  O modelo usa as macros de duas vozes do GregorioTeX 6.2. No 6.1
  ele desenha a linha selecionada acima da pauta. Se houver duas,
  usa a superior. Em **Sem NABC**, as duas ficam ocultas. Use as fontes
  correspondentes à versão instalada do GregorioTeX.

## Verificação automática

Execute os comandos na raiz, com as dependências dos [testes de impressão](testes-0.5.md).

```sh
cargo test --workspace
npm run test:drag
npm run test:print
npm run test:visual -- --check-only
```

O teste de impressão gera `target/print/nabc.pdf` e confere a incorporação
das duas fontes. As métricas em `render/data/nabc-metrics.json` foram extraídas dos
TTF distribuídos com o editor. Só ao atualizar essas fontes, regenere o
mapa e os avisos de licença com `texlua tools/nabc-fonts.lua`.
