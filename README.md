# Notker

![Notker](ui/logo-completo.svg)

O Notker é um editor gráfico de canto gregoriano para Linux, Windows e macOS. Você escreve e
corrige a música direto na pauta, e o arquivo continua sendo GABC, o formato do
[Gregorio](https://gregorio-project.github.io/). O app não precisa de TeX nem do Gregorio instalado.

![Editor do Notker com a faixa de ferramentas no topo, a paleta de neumas à esquerda e a partitura de Omnes qui in Christo ao centro](docs/tutorial/tela.png)

*A partitura de exemplo do app: a comunhão [Omnes qui in Christo](examples/omnes-qui-in-christo.gabc),
com Laon acima da pauta e São Galo entre a pauta e a letra.*

**[Tutorial](docs/tutorial.md)** · **[Manual](docs/manual.md)** · **[Desenvolvimento](docs/desenvolvimento.md)**

> **Versão 0.3.1**, para testes com usuários. Neumas complexos e sinais especiais
> podem sair simplificados em relação ao GregorioTeX. Veja os [limites](docs/manual.md#limites).

## O que ele faz

- **Barras de ferramentas:** oito categorias, com perfis iniciante (ícones e nomes) e avançado
  (compacto). As mesmas ações continuam nos menus ou na busca de ações.
- **Edição na pauta:** arraste notas, insira neumas pela paleta ou pelo teclado e escreva a
  letra na própria partitura.
- **Pauta e código juntos:** na vista **Dividido**, mudar a pauta atualiza o GABC, e vice-versa.
- **Notação antiga (NABC):** São Galo e Laon em até duas linhas, com catálogo de neumas,
  letras significativas e ajuste de posição com o mouse.
- **Marcações e tradução:** clique acima da pauta para escrever *Schola* ou *Todos*, e ponha a tradução
  em sílabas sob a letra, com cor e tamanho próprios.
- **PDF e imagens:** abra o original ao lado da pauta. Sem GABC incorporado, o
  [reconhecimento óptico (beta)](docs/omr.md) gera um rascunho para revisão.
- **GregoBase:** busque um canto e abra-o no editor. Depois da primeira busca, funciona sem conexão.
- **Projetos:** organize os cantos em grupos num `.notker`, imprima o grupo ou o projeto
  e exporte todos os GABC para uma pasta.
- **Editor GABC:** complete neumas por código ou nome, veja as notas na clave ativa
  e formate o código. A interface oferece português, inglês e italiano.
- **Reprodução:** ouça a peça ou só o trecho selecionado para conferir a melodia.
- **Impressão e exportação:** PDF vetorial, SVG, PNG e um projeto LaTeX para o GregorioTeX.
- **Cuidado com o arquivo:** sem edições, a regravação mantém o original como estava. Há cópia de
  recuperação e aviso antes de reformatar.
- **Avisos de atualização:** consulta as versões estáveis públicas do Notker ao abrir e
  periodicamente em segundo plano. Se houver uma mais recente, mostra as novidades e
  os downloads apropriados ao sistema, sem alterar a partitura. Também funciona por
  Ajuda → Verificar atualizações; pode ser desativado nas configurações.

## Próximos recursos

O Notker está sendo preparado para a versão 1.0. Estes são os próximos objetivos
do projeto; os recursos abaixo ainda não estão todos disponíveis e não têm
datas de entrega definidas:

- **Marcações do maestro:** escrever lembretes, desenhar e circular notas em várias cores,
  nas notações quadrada e moderna, com opção de incluir ou ocultar na partitura final.
  Primeira implementação disponível no código, em validação para a 1.0; as marcas ficam no próprio GABC e são recuperáveis dos PDFs, PNGs e SVGs com código incorporado.
- **Cifras:** acordes para acompanhamento gravados no GABC, visíveis nas duas notações,
  com transposição na vista moderna e exportação LaTeX com `notker.sty`. Em validação para a 1.0.
- **Restauração de sessão:** retomar o último documento salvo, com peça, vista, zoom e seleção.
  Em validação para a 1.0.
- **Salvamento automático:** opção para gravar revisões válidas de arquivos já salvos
  após cinco segundos sem alterações, suspendendo em caso de conflito. Em validação para a 1.0.
- **Instalador Windows:** distribuição com instalador próprio e versão portátil como alternativa.
- **Instalação integrada de atualizações:** nas instalações compatíveis, baixar e atualizar pelo
  próprio Notker, sem perder o trabalho aberto. As versões portáteis continuam com o aviso e
  o download manual.
- **Comunidade:** fórum para dúvidas e sugestões, comunicados oficiais e um canal no YouTube
  com tutoriais sobre o Notker.
- **Extensões, macros, plugins e marketplace (pós-1.0):** ampliar o editor com recursos
  instaláveis e automações seguras, com um catálogo comunitário.
- **Integração com Git:** primeira etapa local, para consultar alterações e histórico de partituras;
  planejada para antes da 1.0, condicionada aos testes de estabilidade.
- **Colaboração (pós-1.0):** sincronização remota, revisão de contribuições e trabalho em equipe.

Enquanto os canais novos são preparados, use as [questões do GitHub](https://github.com/AISCGre-BR/notker/issues)
para relatar problemas ou sugerir melhorias. Acompanhe a evolução no [plano de implementação](docs/plano-implementacoes.md).

## Por que Notker?

O nome do editor homenageia **Notker Balbulus** (c. 840–912), monge e poeta da abadia
de São Galo (St. Gall). No prefácio do *Liber hymnorum*, sua coletânea de sequências,
Notker conta como começou a escrever versos para memorizar melodias longas. Essa
prática ajudou a desenvolver a sequência, gênero de canto litúrgico medieval.

A tradição atribui a Notker uma carta ao irmão Lantbert que explica as **letras
significativas** escritas junto aos neumas. Por exemplo, o *c* de *celeriter* pedia
rapidez e o *t* de *tenere* indicava que o cantor devia sustentar o som. O editor
permite registrar essas indicações na transcrição dos manuscritos de São Galo.

Leia a [carta a Lantbert em latim](https://data.mgh.de/databases/epp9/bin/epp_db_search.xql?id=MK12)
e o [relato de Notker sobre as sequências no catálogo da Biblioteca da Abadia de São Galo, em alemão](https://www.stiftsbezirk.ch/userdata/Stiftsbibliothek/Verlag%20am%20Klosterhof/PDFs/2010-musik-im-kloster-stgallen-978-3-906616-98-8-pdfa.pdf#page=33).

## Instalar

Baixe o arquivo para Windows, Linux ou macOS na
[página de versões](https://github.com/AISCGre-BR/notker/releases/latest). No Windows, use o instalador
quando disponível; na versão portátil, extraia o `.zip` e abra o `Notker-Windows.exe`.

Para compilar o código, instale o Rust 1.91 ou superior, o
Node.js 22.12 ou superior e os [pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/).
No Fedora, as bibliotecas do sistema são:

```sh
sudo dnf install gtk3-devel webkit2gtk4.1-devel dbus-devel
```

Na raiz do projeto, escolha um dos comandos:

| Para | Comando |
| --- | --- |
| Abrir o editor sem instalar | `cargo run` |
| Instalar no Linux para o usuário atual e associar `.gabc`, `.nabc` e `.notker` | `./tools/instalar-linux.sh` |
| Gerar os instaladores do sistema em uso (`.deb`, `.rpm` e AppImage, ou `.exe`) | `npm ci && npx tauri build` |

O fluxo de instaladores gera imagens de disco para Apple Silicon e Intel. No macOS,
abra o `.dmg` da sua arquitetura e arraste o Notker para Aplicativos.
No Windows, mantenha `gregorio-lsp.exe` na mesma pasta do Notker para receber os diagnósticos.

## Primeiros passos

1. Na tela inicial, clique em **Partitura de exemplo** para abrir a peça da imagem.
2. Arraste uma nota para mudar a altura. `Ctrl+Z` desfaz.
3. Clique em uma sílaba para editar a letra.
4. Pressione `Espaço` para ouvir.
5. Não achou um comando? `Ctrl+Shift+P` busca pelo nome.

O [tutorial](docs/tutorial.md) escreve um *Kyrie* do zero até a impressão. Ele e o manual também
estão no menu **Ajuda** do app.

## Terminal e biblioteca

O repositório também traz um renderizador independente, que gera SVG a partir de GABC e funciona
como programa de terminal, biblioteca Rust ou módulo WebAssembly:

```sh
cargo run -p notker-render -- canto.gabc -o canto.svg
```

Há ainda uma [biblioteca Rust](docs/desenvolvimento.md#modelo-musical-em-rust) para ler, editar e
gravar GABC. A conversão entre GABC e GLY existe só na biblioteca e no terminal, em caráter
experimental.

## Documentação

| Documento | Conteúdo |
| --- | --- |
| [Tutorial](docs/tutorial.md) | A primeira peça, passo a passo. |
| [Manual](docs/manual.md) | Cada função do editor, atalhos e limites. |
| [Referência detalhada](docs/referencia-do-editor.md) | Comportamento do editor em detalhe. |
| [Desenvolvimento](docs/desenvolvimento.md) | Compilação, arquitetura, biblioteca e testes. |
| [Continuidade](docs/continuidade.md) | Ponto de entrada para colaboradores, planos, testes por módulo e retomada de tarefas. |
| [Renderização](docs/renderizacao.md) | Comparação dos caminhos de renderização. |
| [Checklist](docs/checklist.md) | O que está pronto, o que falta e os roteiros de teste por etapa. |
| [Teste com usuário](docs/roteiro-usuario.md) | Roteiro para sessões de teste. |
| [Exemplos](examples) | Partituras para experimentar, inclusive com NABC. |

## Contribuidores

- [Giovanni Del Chiaro](https://github.com/gigiodelchiaro)
- [Gabriel Bernardo](https://github.com/htbg), autor do [primeiro Notker](https://github.com/AISCGre-BR/notker-old) da AISCGre Brasil
- [Laércio de Sousa](https://github.com/lbssousa), autor do [gregorio-lsp](https://github.com/AISCGre-BR/gregorio-lsp) da AISCGre Brasil

## Licença

O Notker é distribuído sob a [GNU GPL, versão 3](LICENSE). As fontes incluídas
conservam as próprias licenças, em [public/fonts](public/fonts).

A partitura de exemplo, [Omnes qui in Christo](examples/omnes-qui-in-christo.gabc), vem da
documentação do Gregorio (GPL-3.0), transcrita por Andrew Hinkley e Jakub Jelínek,
e foi adaptada para seguir o Graduale Novum, com os neumas de São Galo e de Laon.
