# Tutorial: sua primeira peça no Notker

Neste tutorial você vai escrever um *Kyrie* curto, ouvir, salvar e imprimir.
Leva poucos minutos e não exige conhecer GABC. Para consultar uma função
específica, veja o [manual](manual.md).

<!-- só no repositório -->
Para abrir o editor a partir do código-fonte, execute `cargo run` na raiz do
projeto. A instalação está no [README](../README.md).

No app, este texto está em **Ajuda → Tutorial**, ao lado da pauta.
<!-- fim -->

![Janela do Notker](tutorial/tela.png)

A janela tem, de cima para baixo: os menus e botões principais; as vistas
**Partitura**, **Dividido** e **Texto**; as categorias de ferramentas (Início, Editar, Notação, Texto, NABC, Aparência, Estudo e Projeto); o painel lateral à esquerda; a pauta ao centro; e o canto inferior, que indica a seleção. A aba de ferramentas Texto é diferente da vista Texto.

No perfil iniciante, os ícones da faixa têm nomes e o painel lateral começa aberto. Em **Exibir → Interface avançada**, os comandos continuam disponíveis, mas a faixa usa ícones e o painel recolhe. Volte pelo menu **Exibir → Interface iniciante**. A seta à direita das categorias recolhe ou expande a faixa.

Para retirar episemas e pontos mora, abra a aba **Editar**, clique em **Retirar sinais** e
escolha **Como na edição Vaticana**. Confira as opções e clique em **Aplicar**.
Na busca do GregoBase, essas opções já aparecem em **Retirar sinais ao abrir**.

> Prefere ver em vez de ler? **Ajuda → Tour pela janela** mostra cada parte em doze passos.

> Se você não lembrar onde fica um comando, clique na lupa **Buscar ações** e digite
> o que quer fazer.

## 1. Criar a partitura

Na primeira abertura, escolha as preferências iniciais, incluindo como quer ser chamado, nome do autor da edição (e se deve entrar nos metadados exportados), pasta do Notker e se deseja guardar a partitura editável dentro de PDFs e imagens exportados (marcado por padrão em novas instalações), e clique em **Começar a usar**. Se escolher a tela inicial, clique em **Nova partitura**; se escolher a partitura em branco, já estará no editor.
Para recomeçar em qualquer momento, use **Arquivo → Nova partitura** (`Ctrl+N`).

Acima da pauta aparece **Comece pela letra**. Digite:

```
Ky-ri-e e-le-i-son
```

O hífen separa sílabas e o espaço separa palavras. Clique em **Criar sílabas**.
Cada sílaba recebe uma nota (um *punctum*), que você ajustará a seguir.

## 2. Dar um título

Clique em **+ Título**, no alto da folha, ou use **Título e dados da peça**
(`Ctrl+Shift+M`). Escreva `Kyrie` em **Título** e, se quiser, `1` em **Modo**.
A prévia mostra como fica. Clique em **Aplicar**.

Para mudar depois, dê um clique duplo no próprio título.

## 3. Ajustar a melodia

Há duas maneiras de mudar a altura de uma nota:

- arraste a nota para cima ou para baixo;
- clique nela e use `↑` ou `↓`.

Ao passar o ponteiro, o canto inferior mostra a altura e a sílaba. Errou? Clique em **Desfazer**.

## 4. Acrescentar notas

1. Na aba **Início** ou **Notação**, clique em **Inserir notas**. O punctum está pronto para inserir; escolha outra forma na paleta se desejar.
2. Aponte para a pauta. A prévia verde mostra onde a nota vai entrar.
3. Clique. A ferramenta continua ativa; clique em **Voltar a selecionar** para terminar.

No perfil iniciante, a paleta indica se o próximo clique em uma forma altera a seleção. Para acrescentar outra nota mantendo a anterior, clique em **Inserir notas** na própria paleta.

Para trocar a forma de uma nota, clique nela, use **Mudar forma** na aba Notação e escolha a forma desejada, como **Virga**. Para aplicar um modelo, selecione uma nota e clique em **Neumas compostos**.

Para formar um neuma, clique várias notas na mesma sílaba. Elas se juntam
sozinhas em pes, clivis, torculus, porrectus ou scandicus, conforme as alturas.
Para um climacus, insira uma **Virga** e depois notas **Inclinatum** descendentes.

Para um melisma longo, selecione uma nota da sílaba. Na aba **Início**, clique em **Abrir melisma**
e vá clicando na pauta ampliada. As paletas e o botão direito funcionam como na
janela principal. Clique em **Concluir** ao terminar.

Quem prefere o teclado: selecione uma nota, pressione `Ctrl+K` e escreva em GABC. A pauta
acompanha, e `Esc` sai.

## 5. Ritmo e divisões

- Com uma nota selecionada, clique em **Mora**, **Episema H** ou **Episema V**.
- Para uma barra, escolha **Mínima**, **Menor**, **Maior** ou **Final** em
  **Divisões** e clique na pauta onde ela deve ficar.
- Para começar outra linha depois da sílaba selecionada, pressione `Ctrl+Enter`. Aparece um ↵
  no fim da pauta. O mesmo atalho desfaz a quebra, assim como clicar no ↵ e usar `Delete`.

## 6. Corrigir a letra

Dê um clique duplo em uma sílaba (ou pressione `F2`) e escreva na própria pauta. `Enter`
confirma, hífen passa à próxima sílaba da mesma palavra e espaço começa outra.

Para revisar a letra inteira de uma vez, abra a vista **Texto** (`Ctrl+L`). Ela reúne a letra, a tradução e o título.

Para marcar quem canta (*Schola*, *Todos*), na aba **Texto**, clique em **Vários textos acima da pauta** e depois no
lugar. Para traduzir, abra a vista **Texto** e escreva em sílabas: `Se-nhor, ten-de`. Cada uma
aparece sob a sua sílaba cantada.

## 7. Ouvir

Pressione `Espaço`, ou o botão ▶. Para ouvir só um trecho, selecione-o antes:
arraste um retângulo a partir de um espaço vazio, ou use `Shift` + clique.
Ao lado do botão de tocar, ajuste o andamento em BPM. Em **Tom**, escolha a primeira
nota da peça. A vista **Moderna** acompanha a mudança.
Se a peça tem cifras, use **Cifras** ao lado de **Reproduzir** para ligar
ou desligar o acompanhamento de órgão. A opção também está no menu **Ouvir**.

## 8. Ver o código (opcional)

Clique em **Dividido**. O GABC aparece ao lado da pauta, e as duas formas de
edição andam juntas: mude uma e a outra acompanha.

## 9. Salvar

Na aba **Início**, clique em **Salvar** (ou pressione `Ctrl+S`). Na primeira vez, escolha o nome; depois, o mesmo botão grava direto no arquivo. Para guardar com outro nome, use
**Arquivo → Salvar como…** (`Ctrl+Shift+S`).

![Menu Arquivo](tutorial/menu-arquivo.png)

## 10. Imprimir ou gerar PDF

Na aba **Início**, clique em **Exportar PDF** (ou pressione `Ctrl+P`). Escolha
o papel, ajuste a margem e clique em **Exportar PDF…** para salvar o PDF vetorial
ou em **Imprimir…** para imprimir. Clique em **Voltar** para fechar a prévia.

Pronto. O [manual](manual.md) cobre o restante: NABC, coleções, passagens,
exportação para LaTeX e o uso no terminal.
