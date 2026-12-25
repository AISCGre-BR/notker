# Notker 0.5.0 — Impressão e PDF vetorial

Abra a peça de exemplo com `cargo run`. Use **Ctrl+P** ou **Salvar → Impressão
e PDF vetorial**. A prévia usa as edições atuais e as configurações de
**Aparência**. Para ver o nome das peças, habilite o título nesse painel
antes de abrir a prévia.

## Paginação

1. Escolha A4 e anote o número de páginas. Troque para A5 e ajuste a margem
   para 12 mm. Confira a redistribuição das sílabas nas pautas. A altura
   física da pauta deve se manter, mesmo que a folha seja reduzida na tela.
2. Em **Personalizado**, use 165 × 120 mm e margem de 10 mm. Confira as
   páginas pelas setas. A clave reaparece no começo da pauta, e o título e
   a capitular aparecem apenas no início da peça.
3. Em **Quebras de página**, escolha a terceira pauta da primeira peça e
   clique em **Adicionar quebra**. Ela deve abrir uma folha. Remova a quebra
   pelo botão com o X. Com capitular de duas linhas, a segunda pauta não
   pode ser separada da primeira.
4. Informe uma margem de 70 mm em A5. A prévia deve explicar o problema e
   impedir a exportação. Corrija o valor e confira as páginas novamente.
5. Preencha o cabeçalho com “Cânticos · São Paulo” e o rodapé com
   “℣. Versículo e ℟. Resposta”. Confira os acentos, as rubricas e a
   numeração. Desative **Numerar páginas** e confira a última folha.

## Várias peças

1. Abra uma coleção GLY e selecione uma peça. A prévia começa só com ela.
   Use **Usar só a coleção aberta** para substituir a lista pela coleção.
2. Use **Adicionar GABC ou GLY** para anexar outras peças. Experimente
   [Ave Maria](../tests/visual/scores/9492.gabc). Mova e remova uma peça.
3. Compare a distribuição com e sem **Cada peça em nova página**. A opção
   economiza uma quebra quando a peça já começa numa folha nova.
4. A troca de largura, margem, ordem ou conteúdo da lista limpa as quebras
   manuais, pois os números de peça e pauta podem mudar. Alterar só a
   altura preserva as quebras.
5. Volte ao editor com **Esc**. Verifique a peça, a seleção e o histórico.
   A lista e as configurações de impressão duram enquanto a prévia está
   aberta. O GABC e o GLY não recebem dados de paginação.

## Saída

- Em **PDF vetorial**, salve o documento e amplie a 400%. Confira o desenho
  das notas, as linhas, os hífens, as cores e o texto selecionável. O PDF
  incorpora uma cópia de cada fonte utilizada e independe de TeX. Se faltar
  um caractere nas fontes de texto disponíveis, o editor avisa antes de salvar.
- Em **Imprimir**, escolha o mesmo papel no diálogo do sistema. Use escala
  de 100% e desative cabeçalhos e rodapés do sistema, se disponíveis.
  Compare as quebras com o PDF. É possível cancelar antes de enviar à impressora.
- Em **Código**, deixe um grupo com parêntese aberto e pressione **Ctrl+P**.
  Corrija o erro para abrir a prévia. O editor evita imprimir uma versão
  anterior enquanto existe um rascunho inválido.

## Testes automatizados

Com as dependências do aplicativo, Python 3 com Pillow, os utilitários do
Poppler e Ghostscript instalados, execute na raiz do projeto.

```sh
npm run test:print
npm run test:drag
npm run test:visual -- --check-only
```

O primeiro comando gera exemplos em `target/print/`, incluindo `A4.pdf`,
`A5.pdf` e `custom.pdf`. Valida a ordem dos grupos, as dimensões, as
quebras, as seis fontes gregorianas, as fontes de texto, a extração de
Unicode e a ausência de imagens no PDF vetorial. Também verifica a saída
contínua em imagem. O segundo monta o editor Vue sem janela e simula a
ponte com o sistema. O terceiro compara as sete partituras de referência
com os resultados anteriores. O diálogo da impressora requer teste manual.
