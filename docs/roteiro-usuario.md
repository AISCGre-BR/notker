# Teste com usuário

## Para quem organiza

Grave a sessão (use um arquivo novo para cada pessoa):

```sh
mkdir -p sessoes
NOTKER_SESSAO="$PWD/sessoes/pessoa-1.jsonl" cargo run
```

A barra de menus mostra **● Gravando teste**. O arquivo recebe cliques, arrastos,
teclas, avisos, erros e o GABC depois de cada mudança. Ele contém tudo o que
for digitado no app: avise a pessoa antes. Não grava tela nem voz.

Para ver a tela e ouvir os comentários, grave junto com o gravador do sistema
(no GNOME, `Ctrl+Shift+Alt+R`). Peça que a pessoa pense em voz alta.

Não ajude durante as tarefas. Use o perfil iniciante e peça que navegue com o mouse, usando o teclado só para digitar conteúdo e buscas. Anote primeiro clique, tempo, resultado e se precisou de ajuda. Repita as tarefas de descoberta no perfil avançado, se houver tempo.

### Observações do avaliador

Entregue ao participante apenas a próxima seção. Na primeira tentativa,
registre o caminho escolhido sem mostrar os comandos e anote se ele já viu o tour.
Para comparar os perfis, registre a ordem de uso. A segunda tentativa já
se beneficia do aprendizado na primeira.

| Tarefa | Primeiro clique e caminho | Tempo | Concluiu sem ajuda? | O que esperava que acontecesse? |
| --- | --- | --- | --- | --- |
| Criar as sílabas | | | | |
| Inserir após selecionar | | | | |
| Mudar uma forma | | | | |
| Salvar e reabrir | | | | |
| Exportar PDF | | | | |

Na tarefa 4a, confira se a nota original permanece e a contagem aumenta em
uma. Na tarefa 13, a mudança para virga deve preservar a contagem. Em janela
estreita, observe se a pessoa encontra os comandos fora da área visível.
Registre idioma, perfil, tamanho da janela e tema junto das observações.

## Para a pessoa que testa

Faça na ordem. Não existe resposta errada: se algo for difícil, o problema é do
programa. Diga em voz alta o que você está tentando fazer. Se desistir de uma
tarefa, diga "pulei" e siga.

1. Abra um arquivo `.gabc` com dois cliques e toque a melodia.
2. Suba uma nota e depois desfaça.
3. Troque a letra de uma sílaba.
4. Comece uma peça nova e escreva `Ky-ri-e` com uma nota em cada sílaba.
   - 4a. Selecione a primeira nota e acrescente outra logo depois dela, mantendo a primeira.
5. Coloque pelo menos 19 notas na sílaba `Ky`.
6. Ponha uma barra no meio da peça e outra no final.
7. Selecione a barra do meio e apague.
8. Apague três notas, uma de cada vez.
9. Copie um trecho e cole no fim.
10. Salve a peça, feche o programa e abra o arquivo de novo.
11. Exporte um PDF.
12. Abra esse PDF ao lado da pauta e copie o primeiro trecho em uma peça nova.
13. Transforme uma nota em virga e depois faça um torculus a partir de um modelo.
14. Encontre um neuma no catálogo NABC e configure a disposição Triplex.
15. Alterne o perfil da interface e recolha a faixa de ferramentas.
16. Reúna dois cantos em um projeto e gere um PDF.

## Perguntas no final

- O que foi mais difícil?
- O que você esperava que acontecesse e não aconteceu?
- O que faltou para usar no seu trabalho?
