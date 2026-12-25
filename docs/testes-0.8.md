# Notker 0.8.0 — GABC avançado e edição interativa

Abra [o estudo](../examples/edicao-08.gabc) em **Dividido**. Ele reutiliza
a sequência musical do laboratório da 0.3, com anotações e diretivas novas.
A pauta continua sendo composta pelo Notker, sem chamar o Gregorio ou TeX.

## Cabeçalhos e anotações

1. Clique em **Metadados**. Altere `name`, `mode`, `author` ou
   `transcriber` e aplique. Confira o cabeçalho de Código e desfaça/refaça.
   Outros cabeçalhos de uma linha podem ser acrescentados pelo nome GABC.
   Os campos repetidos conservam as primeiras ocorrências; a edição gráfica
   altera a última. Campos estruturais (`staff-lines`, `nabc-lines`) e
   valores multilinha permanecem na aba Código.
2. Clique com o botão direito sobre a sílaba de «Ky», abra **Sílaba →
   Tradução e texto auxiliar**. Modifique «Senhor» e «Solo». A tradução
   fica abaixo da letra; o texto auxiliar, acima da pauta e das camadas NABC.
   A forma GABC é `Ky<alt>Solo</alt>[Senhor]`.
3. Na sílaba «e», a marca `[/]` encerra a centralização da tradução.
   As caixas de área sem quebra geram `<nlba>` e `</nlba>`. Reduza a
   largura do papel na prévia de impressão para testar a quebra automática.
   Quebras explícitas continuam tendo precedência.
4. Para anotações múltiplas ou com formatação TeX, use Código. O editor
   gráfico trabalha com texto simples; não interpreta comandos TeX.
   As elisões `<e>…</e>` são exibidas em itálico, e `<clear>`
   separa o texto da música anterior.

## Gravura avançada

No botão direito → **Nota → Gravura avançada**:

| Controle | GABC | Efeito |
| --- | --- | --- |
| Sinal coral | `[cs:t]` | Letra junto à nota. |
| Sinal coral NABC | `[cn:vi]` | Glifo da fonte gregall junto à nota. |
| Linha suplementar fixa | `[oll:0;2mm]`, `[ull:0;2mm]` | Linha superior/inferior com extensão em mm. |
| Espaço depois da nota | `/`, `//`, `/0`, `/!`, `!`, espaço | Espaço entre notas/neumas. |
| Fator personalizado | `/[2]`, `/[-0.5]` | Espaço relativo, inclusive negativo. |

Aplique, remova e desfaça cada diretiva separadamente. A operação altera
apenas a nota selecionada e preserva as demais marcas e os campos NABC.
Fatores do controle estão limitados a −10…10; linhas fixas, a 0…30 mm.
Diretivas compostas ou em outros formatos de medida são conservadas no
código, mas nem todas têm gravura ou edição gráfica.

No menu de inserção de sinais, há seis quebras: `z`, `z+`, `z-`,
`Z`, `Z+`, `Z-` (justificada/irregular, custos automático/forçado/oculto).
A quebra precisa ficar entre sílabas. O estudo usa `Z-` na primeira pauta.

## Teclado, código e recuperação

- **Teclado** ou Ctrl+K: selecione uma nota de referência e digite as
  letras de posição GABC permitidas pela quantidade de linhas da pauta.
  A nota entra após a seleção e passa a ser a nova seleção. Escolha a
  forma no seletor. Esc encerra o modo.
- **Salvar → Configurar atalhos**: clique num campo e pressione uma
  combinação Ctrl/Alt + letra. Há oito ações configuráveis; conflitos com
  outros atalhos do editor são recusados. As alterações são locais.
- Código: pressione Ctrl+Espaço para sugestões segundo o contexto
  (cabeçalho, texto ou música). Enter/Tab aplica; Esc fecha a lista.
- Ctrl+F/H: use `.*` para regex ou `Aa` para ignorar maiúsculas e
  minúsculas. A busca literal continua sendo o padrão. Em regex,
  substituições aceitam grupos de captura como `$1` e ocorrências de
  largura zero. Expressões inválidas não são executadas.
- Após aproximadamente 700 ms de inatividade, o Notker guarda uma
  cópia de recuperação no armazenamento local do aplicativo: o documento
  inteiro (GABC/GLY), peça ativa e, se houver, rascunho GABC ainda inválido.
  O original não é sobrescrito. Ao reiniciar após encerramento inesperado,
  escolha recuperar ou descartar. Uma cópia recuperada é marcada como não
  salva. A recuperação não preserva a pilha de desfazer/refazer e é
  recusada se a reabertura perder dados; nesses casos use Salvar como.

## Testes

```sh
cargo test --workspace --locked
npm run test:advanced
npm run test:drag
npm run test:visual
npm run test:summary
npm run test:print
npm run test:nabc
npm run test:dominus
```

O teste avançado confirma as alturas inalteradas em relação à 0.3,
a posição e centralização das anotações, as diretivas, a navegação por
regex, autocompletar e atalhos. Usa o componente Vue de impressão e
gera `target/test-advanced/notker.pdf` e
`target/test-advanced/gregorio.pdf` com as duas engines; o Gregorio
reconhece as diretivas e o Poppler extrai os textos das duas saídas.
O Ghostscript verifica os PDFs. A comparação é de funcionalidades e
não uma equivalência pixel a pixel. As referências 1976 e 650 do teste
visual foram revisadas devido à nova interpretação de `<clear>`.

O teste de gestos monta a interface Vue com projeção Rust e ponte Tauri
simulada. Para a verificação na janela nativa, abra o aplicativo com
`cargo run` e percorra o roteiro acima. Sinais corais, linhas
suplementares fixas e fatores de espaços têm posicionamento próprio
aproximado, não as métricas idênticas do Gregorio. Linhas suplementares
de extensão variável, slurs especiais e diretivas TeX arbitrárias
continuam preservados em Código, sem garantia de gravura.

Para exportar via LaTeX, o sinal `[cn:…]` usa a fonte gregall mesmo
sem uma camada NABC. No GregorioTeX 6.1, que oferece somente uma
fonte NABC por vez, a combinação de sinal de São Galo com uma camada
visível exclusivamente de Laon pode não corresponder à prévia;
a seleção separada de fontes requer GregorioTeX 6.2.
