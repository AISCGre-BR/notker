# Notker

![Notker](ui/logo-completo.svg)

O Notker é um editor gráfico de canto gregoriano para Linux e Windows. Você escreve e
corrige a música direto na pauta, e o arquivo continua sendo GABC, o formato do
[Gregorio](https://gregorio-project.github.io/). O app não precisa de TeX nem do Gregorio instalado.

![Omnes qui in Christo aberto no Notker, com neumas de Laon acima da pauta e de São Galo abaixo da letra](docs/tutorial/tela.png)

*A partitura de exemplo do app: a comunhão [Omnes qui in Christo](examples/omnes-qui-in-christo.gabc),
com Laon acima da pauta e São Galo abaixo da letra.*

**[Tutorial](docs/tutorial.md)** · **[Manual](docs/manual.md)** · **[Desenvolvimento](docs/desenvolvimento.md)**

> **Versão 0.2.6**, para testes com usuários. Neumas complexos e sinais especiais
> podem sair simplificados em relação ao GregorioTeX. Veja os [limites](docs/manual.md#limites).

## O que ele faz

- **Edição na pauta:** arraste notas, insira neumas pela paleta ou pelo teclado e escreva a
  letra na própria partitura.
- **Pauta e código juntos:** na vista **Dividido**, mudar a pauta atualiza o GABC, e vice-versa.
- **Notação antiga (NABC):** São Galo e Laon em até duas linhas, com catálogo de neumas,
  letras significativas e ajuste de posição com o mouse.
- **Marcações e tradução:** clique acima da pauta para escrever *Schola* ou *Todos*, e ponha a tradução
  em sílabas sob a letra, com cor e tamanho próprios.
- **Copiar de um livro:** abra um PDF ou uma imagem ao lado da pauta.
- **GregoBase:** busque um canto e abra-o no editor. Depois da primeira busca, funciona sem conexão.
- **Reprodução:** ouça a peça ou só o trecho selecionado para conferir a melodia.
- **Impressão e exportação:** PDF vetorial, SVG, PNG e um projeto LaTeX para o GregorioTeX.
- **Cuidado com o arquivo:** sem edições, a regravação mantém o original como estava. Há cópia de
  recuperação e aviso antes de reformatar.

## Instalar

Baixe o arquivo para Windows ou Linux na
[página de versões](https://github.com/AISCGre-BR/notker/releases/latest). Ele não precisa ser
instalado. No Windows, extraia o `.zip` e abra o `Notker-Windows.exe`.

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
| Instalar no Linux para o usuário atual e associar `.gabc` e `.nabc` | `./tools/instalar-linux.sh` |
| Gerar os instaladores do sistema em uso (`.deb`, `.rpm` e AppImage, ou `.exe`) | `npm ci && npx tauri build` |

O macOS ainda não é gerado nem testado.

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

## Da imagem ao GABC

O [notker-omr](docs/omr.md) lê um PNG ou JPEG de canto gregoriano impresso em pauta de quatro
linhas e gera um rascunho para abrir e revisar no editor. Funciona localmente como
biblioteca Rust ou programa de terminal. O reconhecimento da letra é experimental.
Cada leitura cria também uma imagem de conferência: o original e, por cima, em vermelho, o que foi reconhecido.

```sh
cargo run --release -p notker-omr -- imagem.png -o canto.gabc
```

## Documentação

| Documento | Conteúdo |
| --- | --- |
| [Tutorial](docs/tutorial.md) | A primeira peça, passo a passo. |
| [Manual](docs/manual.md) | Cada função do editor, atalhos e limites. |
| [Referência detalhada](docs/referencia-do-editor.md) | Comportamento do editor em detalhe. |
| [Desenvolvimento](docs/desenvolvimento.md) | Compilação, arquitetura, biblioteca e testes. |
| [Renderização](docs/renderizacao.md) | Comparação dos caminhos de renderização. |
| [Checklist](docs/checklist.md) | O que está pronto, o que falta e os roteiros de teste por etapa. |
| [Teste com usuário](docs/roteiro-usuario.md) | Roteiro para sessões de teste. |
| [Exemplos](examples) | Partituras para experimentar, inclusive com NABC. |

## Contribuidores

- [Giovanni Del Chiaro](https://github.com/gigiodelchiaro)
- [Gabriel Bernardo](https://github.com/htbg), autor do [primeiro Notker](https://github.com/AISCGre-BR/notker-old) da AISCGre Brasil

## Licença

O Notker é distribuído sob a [GNU GPL, versão 3](LICENSE). As fontes incluídas
conservam as próprias licenças, em [public/fonts](public/fonts).

A partitura de exemplo, [Omnes qui in Christo](examples/omnes-qui-in-christo.gabc), vem da
documentação do Gregorio (GPL-3.0), transcrita por Andrew Hinkley e Jakub Jelínek,
e foi adaptada para seguir o Graduale Novum, com os neumas de São Galo e de Laon.
