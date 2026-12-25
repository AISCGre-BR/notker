# Notker 0.7.0 — Catálogo e alinhamento NABC

Abra [Allelúia · Estudo de alinhamento](../examples/edicao-07-nabc.gabc)
em **Dividido**. É um exercício didático de duas camadas. Em **Aparência**,
use **Triplex** com São Galo no primeiro campo e Laon no segundo.

## Mover uma divisão e unir segmentos

Clique no primeiro neuma de “Al” e abra **Ajustar alinhamento**.
O menu mostra os segmentos da sílaba, as alturas e os dois campos NABC.
O segmento selecionado forma um par com o seguinte. No último, o par
começa no penúltimo. Os números dos segmentos recomeçam a cada sílaba.

| Ação | GABC esperado na primeira sílaba |
| --- | --- |
| Abrir o estudo | `Al(gh\|pe-\|pe\|ij\|vi\|un)` |
| Escolher `g \| hij` e clicar em **Mover divisão** | `Al(g\|pe-\|pe\|hij\|vi\|un)` |
| Abrir o menu de novo e clicar em **Unir segmentos** | `Al(ghij\|pe-/vi\|pe/un)` |

1. Confira a ordem das quatro notas. O agrupamento dos neumas quadrados
   pode mudar quando se desloca ou remove a divisão.
2. Desfaça duas vezes e refaça duas vezes. Salve em GABC e GLY e reabra
   cada cópia. Confira também a segunda ocorrência de “Al”, que deve
   permanecer intacta.
3. Na sílaba unida, use **Ajustar alinhamento → Separar antes da nota 3**.
   As duas transcrições ficam inteiras no primeiro segmento. Para recuperar
   uma divisão anterior com os campos separados, use **Desfazer**.

A união combina cada tradição separadamente. Acrescenta uma barra `/`
entre duas transcrições preenchidas. Se uma estiver vazia, mantém a outra.
O editor recusa uma divisão que separe as vozes de uma sobreposição e
uma união que mude a leitura dos eventos ao reabrir o GABC. Para mais
de duas camadas, ajuste as divisões pela aba **Código**.

## Catálogo, letras e revisão

1. Reabra o original. Clique no neuma de São Galo em “le”. Abra
   **Catálogo**, escolha a família `cl` e procure `!pi`. Use **Shift + clique**
   em `cl!pi` para substituir o campo. Um clique comum acrescenta o sinal.
2. Em **Letras**, selecione `lsc` e a posição **1**, acima à esquerda.
   Confira `cl!pilsc1`. A posição central **5** só fica disponível quando
   a fonte contém o desenho correspondente. Em Laon também há letras
   tironianas, com o prefixo `lt`.
3. Use **Aplicar NABC**. Confira a mudança na pauta e no código. Desfaça.
   Aplique ou descarte as alterações da transcrição antes de mudar a divisão.
4. Na primeira sílaba, substitua `un` por `zz` em Laon. A prévia deve mostrar
   `?`. Aplique e oculte a notação antiga em **Aparência**. Clique em
   **1 campo sem desenho** no rodapé. O menu deve abrir no segundo segmento
   da sílaba e mostrar `zz` em Laon. Corrija para `un` e aplique.
5. Havendo vários campos sem desenho, feche o menu e clique de novo no
   aviso para passar ao próximo. O aviso considera as duas primeiras
   camadas, inclusive se estiverem ocultas. Ele indica a disponibilidade
   dos glifos e não avalia a exatidão paleográfica da transcrição.

## Testes automáticos

Use as [dependências de impressão](testes-0.5.md) e instale Gregorio,
LuaLaTeX e GregorioTeX com as fontes gregall e grelaon para os testes
de comparação.

```sh
cargo test --workspace
npm run test:drag
npm run test:nabc
npm run test:dominus
npm run test:print
npm run test:visual -- --check-only
```

O teste NABC confere os 490 desenhos de neumas de São Galo e os 495 de
Laon com as tabelas das fontes locais. Exercita 47 e 37 letras,
respectivamente, nas oito posições externas. Para o estudo, compara
as sequências de dez glifos de cada tradição no PDF do Notker e na saída
do GregorioTeX. Os PDFs ficam em `target/test-nabc/`. A comparação verifica
a identidade e a ordem dos glifos. A altura das pautas, a posição exata
dos sinais e o espaçamento podem diferir entre os programas.
