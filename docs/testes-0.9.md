# Notker 0.9.0 — Edição de neumas NABC e Triplex

Abra [o estudo de sinais](../examples/edicao-09-nabc.gabc) em **Dividido**.
Ele reutiliza a melodia do estudo da 0.7. Em **Aparência → Notações antigas
· NABC**, selecione **Triplex**, com São Galo no primeiro campo do GABC e
Laon acima da pauta.

## Mover um neuma

1. Na primeira sílaba, localize o campo de São Galo `vi/ta`. Arraste o
   primeiro sinal para cima. O rodapé mostra a nova transcrição. Solte para
   confirmar em uma só operação. Confira que a segunda figura, as notas
   quadradas e a transcrição de Laon continuam vinculadas ao mesmo segmento.
2. Use **Ctrl+Z** e **Ctrl+Y**. Inicie outro arrasto e pressione **Esc**.
   Uma prévia vermelha indica que a altura saiu do intervalo permitido.
   Soltar nessa situação cancela a operação.
3. Reabra o original e clique no primeiro sinal. O seletor deve mostrar
   **1 · vi**. Clique em **↑** uma vez para obter `vihg/ta`. Selecione
   **2 · ta** na lista ou na prévia e clique em **↓** para obter
   `vihg/tahe`. No menu, a pauta só muda com **Aplicar NABC**.
4. Em “le”, suba a ligadura `cl!pilsc1lst3` um grau. Confira
   `clhg!pihglsc1lst3`. As duas partes sobem juntas e conservam as letras.
   Salve em GABC e GLY e reabra cada cópia.

O movimento vertical usa as alturas NABC de `ha` a `hp`, sem `ho`.
A posição padrão é `hf`. O movimento horizontal usa a barra e o acento
grave para acrescentar espaço de um lado e compensar do outro. Por exemplo,
um passo à direita no primeiro sinal de `vi/ta` resulta em `/vita`. Um
arrasto permite até 16 passos horizontais em cada direção. Para ajustes
pequenos, use os botões no menu. As posições são relativas. A distribuição
das sílabas e a altura da faixa podem mudar para acomodar os sinais.

## Letras e pontos

- Em **Letras**, escolha uma das letras existentes para trocar sua posição
  ou usar **Remover sinal**. Para acrescentar outra, escolha **Novo**.
  Em Laon há também letras tironianas. A posição 5 requer um glifo próprio.
- Em **Pontos**, selecione **Antes · pp** ou **Depois · su**. A paleta
  filtra as combinações disponíveis para o neuma selecionado. No primeiro
  `vi`, escolha `pp2` e confira `vipp2/ta`. Selecione `pp2` e remova-o
  para retornar a `vi/ta`.
- Em **Aparência**, compare **Com letras** e **Corpo do neuma** em cada
  tradição. Observe `cl-lsm4` e `cllsmd4` no segundo sistema. A segunda
  opção desconsidera a largura das letras externas nas extremidades ao
  centralizar o campo. Letras incorporadas no próprio glifo permanecem
  inseparáveis no desenho.
- Inverta as tradições e confira o PDF. As preferências de alinhamento
  acompanham cada tradição e não alteram o GABC. No LaTeX, o Notker usa
  `\gresetnabcalignment` por voz no GregorioTeX 6.2. O 6.1 mantém a
  limitação de uma única tradição acima da pauta.

## Verificação automática

Use as [dependências de impressão](testes-0.5.md). A comparação com
GregorioTeX requer ainda LuaLaTeX, as fontes do Gregorio e o executável
indicado em `GREGORIO`.

```sh
cargo test --workspace --locked
npm run test:drag
npm run test:nabc
npm run test:triplex
GREGORIO=/caminho/para/gregorio npm run test:triplex -- --gregorio
```

O último comando exige o Gregorio 6.2 e usa os arquivos TeX e Lua de
`reference/gregorio/gregorio-6.2.0/tex`. Nesta máquina, a fonte quadrada
Greciliae instalada é a 6.1.0. Para reproduzir essa configuração, acrescente
`--greciliae-61` depois de `--gregorio`. Só nesse modo, uma cópia de teste
em `target/test-triplex/compat` trata a diferença de versão da Greciliae
como aviso. A instalação, as fontes e o módulo de NABC permanecem intactos.

| Entrada | Tradição | Campos | Glifos do Notker | Glifos do GregorioTeX 6.2 |
| --- | --- | ---: | ---: | ---: |
| [Veni Sancte Spiritus](../reference/gregorio/gregorio-6.2.0/doc/veni.gabc) | São Galo | 59 | 74 | 74 |
| [Omnes qui](../reference/gregorio/gregorio-6.2.0/doc/omnes.gabc) | Laon | 22 | 34 | 34 |
| Estudo da 0.9 | São Galo | 10 | 14 | 14 |
| Estudo da 0.9 | Laon | 10 | 13 | 14 |

As duas transcrições de Andrew Hinkley e Jakub Jelínek citam o *Graduale
Triplex* e trazem uma tradição cada. O estudo didático testa as duas
simultaneamente, em ambas as ordens. Em `trsun1lsa3lsa5`, o Notker usa o
desenho completo de Laon e o GregorioTeX combina `trsun1lsa5` e `lsa`.
O teste verifica essa diferença explicitamente.

Em `target/test-triplex/`, cada caso gera `notker.pdf` e, na comparação,
`main.pdf`. O teste confere os campos, a sequência de glifos e a ordem
vertical das duas tradições nas duas pautas do estudo. O Notker coloca a
faixa inferior abaixo da letra. No PDF de referência, ela fica entre a
pauta e a letra. A comparação não mede fidelidade aos manuscritos nem
igualdade de espaçamento entre os programas.
