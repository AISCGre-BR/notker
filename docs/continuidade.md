# Continuidade do desenvolvimento

Ponto de entrada para colaboradores e modelos de programação. As regras
permanentes estão no [AGENTS.md](../AGENTS.md); este documento indica onde
trabalhar sem precisar ler o repositório inteiro nem recapitular conversas.

## 1. Escolher o escopo

| Se o pedido envolve… | Comece por | Consulte também |
| --- | --- | --- |
| Modelo, GABC, GLY, conversão | [src/document.rs](../src/document.rs), [src/music.rs](../src/music.rs), [src/gabc.rs](../src/gabc.rs), [src/gly.rs](../src/gly.rs) | [Desenvolvimento](desenvolvimento.md), [checklist](checklist.md) |
| Histórico, edição, arquivos, projetos | [editor.rs](../src-tauri/src/editor.rs), [edit.rs](../src-tauri/src/edit.rs), [project.rs](../src-tauri/src/project.rs), [useDocument.ts](../ui/useDocument.ts) | [Desenvolvimento](desenvolvimento.md), [edição com mouse](edicao-com-mouse.md) |
| Pauta e gravura própria, exportação | [render/src](../render/src), [layout.ts](../ui/layout.ts), [Sheet.vue](../ui/Sheet.vue), [vectorPdf.ts](../ui/vectorPdf.ts) | [Renderização](renderizacao.md), [Desenvolvimento](desenvolvimento.md) |
| NABC, código, autocompletar, nomenclatura | [GabcEditor.vue](../ui/GabcEditor.vue), [gabcCompletion.ts](../ui/gabcCompletion.ts), [nabc.ts](../ui/nabc.ts), [NeumesDialog.vue](../ui/NeumesDialog.vue) | [Portabilidade do editor antigo](port-notker-old.md), [referência do editor](referencia-do-editor.md) |
| Menus, faixa, perfis e usabilidade | [App.vue](../ui/App.vue), [actions.ts](../ui/actions.ts), [toolbar.ts](../ui/toolbar.ts), [preferences.ts](../ui/preferences.ts) | [Plano de barras e perfis](plano-barras-e-perfis.md), [roteiro de usuário](roteiro-usuario.md) |
| Imagem/PDF sem GABC incorporado, reconhecimento óptico | [omr/src](../omr/src), [integração Tauri](../src-tauri/src/omr.rs), [ReferencePanel.vue](../ui/ReferencePanel.vue) | [OMR](omr.md) |
| Publicação, instalação, atualizações e ferramentas | [Cargo.toml](../Cargo.toml), [package.json](../package.json), [workflows](../.github/workflows), [updates.rs](../src-tauri/src/updates.rs), [useUpdates.ts](../ui/useUpdates.ts) | [Desenvolvimento](desenvolvimento.md), [plano L9](plano-implementacoes.md#novos-recursos-e-compromissos-para-a-apresentação), [CHANGELOG](../CHANGELOG.md) |

Leia apenas a linha correspondente ao pedido e siga os símbolos relevantes.
O mapa localiza os pontos de entrada, não substitui a leitura do código.

## 2. Localizar o próximo trabalho

O [plano de implementação](plano-implementacoes.md) reúne as cinco frentes, suas dependências e os critérios de aceite.

Não existe uma única fila que obrigue a terminar um módulo antes de começar
outro. A prioridade vem do pedido atual.

| Área | Fonte do estado e próximos passos |
| --- | --- |
| Landing page (`site/`) | [Roteiro e validação da página](landing-page.md#retomada-da-reformulação). Conferir a rolagem em dispositivos físicos e os pacotes públicos. |
| Barras e perfis | A seção Progresso de [plano-barras-e-perfis.md](plano-barras-e-perfis.md). Os itens manuais não devem ser marcados como concluídos por testes simulados. |
| Pendências relatadas em 31/12 | [Usabilidade, gravura e áudio](plano-implementacoes.md#pendências-relatadas-pelo-mantenedor-em-3112--usabilidade-gravura-e-áudio): L15 (atualização SVG por pauta, inicialização, seleção, diagramação incremental, índice espacial, patch IPC, projeções de edição de nota em threads auxiliares e janela de pautas, transformação de zoom provisório e superfícies SVG por pauta em Mão/Zoom implementados; GPU confirmada e navegação aceita provisoriamente pelo mantenedor; suavização temporal compartilhada da pinça/Ctrl+roda implementada e a validar na sessão física, demais otimizações adiadas), L17–L19 (boas-vindas, ocultação da interpretação rítmica, seleção de barras e painel contextual: implementação e testes simulados, incluindo movimentação de claves e substituição de sinais, aceite desktop pendente), L20 (elisões e ligaduras Gregorio 6.2.0 implementadas; regressões automáticas e comparação visual local, aceite desktop pendente), L22/L7a (adiadas: motor experimental isolado e oculto; player simples restaurado; retomar somente após validação auditiva e revisão da complexidade) e L23 (voz com letra, futuro); L21a/L21b retiradas das tarefas ativas e guardadas como rascunhos pós-1.0. L4/L5/L8 preservam o roadmap de comunidade e extensibilidade. |
| Cifras e reprodução | L7/L7a e L22 no [plano de implementação](plano-implementacoes.md); `src/chords.rs`, `src-tauri/src/lyrics.rs`, `ui/AbovePopover.vue`, `latex/notker.sty`. Conferir legibilidade em melismas densos, quebras de pauta, impressão e escuta no desktop. Diretivas por nota passam por `src-tauri/src/tools.rs`; reprodução estável em `ui/usePlayback.ts`; motor oculto em `ui/useExperimentalPlayback.ts`, `ui/playbackTimbres.ts` e `ui/playbackSamples.ts`; flags em `ui/preferences.ts` e licença em `ui/audio/NOTICE.txt`. |
| PDFs, Git local e soltar arquivos | L14, L10a e L16 no [plano de implementação](plano-implementacoes.md); `ui/fontSubset.ts`, `ui/pdfFont.ts`, `src-tauri/src/git.rs`, `ui/GitDialog.vue`, `src-tauri/src/files.rs` e `ui/useDocument.ts`. Conferir arrasto nativo e fallback, Git e exportação na janela desktop. |
| Livretos | Composição editorial: `ui/booklet.ts`, `ui/BookletPanel.vue`, `ui/Sheet.vue`, `ui/PrintPreview.vue`, `ui/pagination.ts`, `ui/vectorPdf.ts`, `src/document.rs`, `src-tauri/src/project.rs`. Conferir reabertura .notker v3, refluxo e edição por mouse. [L24 — reformulação dos livretos](plano-implementacoes.md#l24--reformulação-dos-livretos-integrada-ao-projeto): folheto HTML/CSS planejado em L24a–f. L24a implementada em `ui/folio.ts`, `ui/folioMarkup.ts`, `ui/FolioMusic.vue`, `ui/printGeometry.ts` e `tests/folio.mjs` (incluindo interrupções `notker-insert` por ocorrência com assinatura Rust); retomar em L24b: sem múltiplas colunas por enquanto; o ensaio WebKitGTK (`npm run test:folio:native`) passa no Linux. Metadados/GABC conferidos no PDF do WebKitGTK. Arquivos do folheto na barra Projeto: `ui/FolioWorkspace.vue`, `ui/useFolio.ts`, `ui/folioCompose.ts`, `src-tauri/src/folio_print.rs` (só Linux); verificar a janela no app. Ver o registro de 01/01 em L24b para as pendências. Investigar o erro de imagem em L24c. Última tarefa opcional antes da 1.0, adiar se faltar tempo. |
| Atalhos | `ui/shortcuts.ts`, `ui/ShortcutEditor.vue`, registro em `ui/App.vue`; testar preferências legadas, captura e campos de escrita. |
| Marcações do maestro | L6 no [plano de implementação](plano-implementacoes.md); `src/maestro.rs`, `src-tauri/src/maestro.rs`, `ui/MaestroPanel.vue`, `ui/MaestroInk.vue`, `render/src/modern.rs`. Validar gestos e exportações no desktop. |
| OMR | As seções de estado, corpus e próximos passos de [omr.md](omr.md). Faça uma intervenção mensurável por vez, sem iniciar novo modelo neural por padrão. |
| Interoperabilidade, gravura e editor | Itens abertos do [checklist.md](checklist.md), conferidos no código e nos testes atuais. Os roteiros numerados de 0.2 a 0.9 são históricos. |
| Usabilidade | [roteiro-usuario.md](roteiro-usuario.md) e [sugestoes.md](sugestoes.md). Diferencie observações anteriores de uma regressão atual. |

Quando surgir uma divergência entre textos, consulte o código e os testes,
depois corrija apenas a documentação relevante. Não trate os números dos
roteiros anteriores como versões de lançamento atuais.

## 3. Testes por área

Use dependências locais já instaladas. A tabela indica a verificação mínima
além de `git diff --check`. Para mudanças transversais, combine as linhas
correspondentes. Os comandos completos e opcionais ficam em
[desenvolvimento.md](desenvolvimento.md).

| Alteração | Testes direcionados |
| --- | --- |
| Modelo, GABC, GLY | `cargo test -p notker` |
| Edição/backend Tauri | `cargo test -p notker-desktop`; `npm run test:drag`; patch de projeção em `npm run test:performance` |
| Barra, menus, perfis, tour | `npm run test:toolbar`; `npm run test:drag`; `npm run test:docs` |
| Código, NABC e sugestões | `npm run test:editor`; `npm run test:nabc`; `npm run test:buscas` |
| Renderizador e gravura | `cargo test -p notker-render`; `npm run test:render` |
| Desempenho SVG, inicialização, diagramação e índice espacial | `npm run test:performance`; `npm run build` seguido de `npm run test:startup`; `npm run test:drag`; medições na janela desktop conforme L15 |
| Texto, tradução, interface | `npm run test:traducao`; `npm run test:drag`; `npm run test:docs` |
| Restauração de sessão, recuperação e salvamento automático | `cargo test -p notker --locked --offline`; `cargo test -p notker-desktop --locked --offline`; `npm run test:toolbar`; `npm run test:drag`; `npm run test:docs` |
| Detecção de atualizações | `cargo test -p notker-desktop --locked --offline updates::tests`; `npm run test:toolbar`; `npm run test:drag`; `npm run test:docs` |
| Marcações do maestro | `cargo test -p notker -p notker-desktop -p notker-render --locked --offline`; `npm run test:drag`; `npm run test:print`; `npm run test:docs` |
| Cifras e reprodução | `cargo test -p notker -p notker-desktop -p notker-render --locked --offline`; `npm run test:chords`; `npm run test:drag`; `npm run test:toolbar`; `npm run test:docs` |
| Exportação e impressão | `npm run test:print`; `npm run test:advanced` |
| Registro de erros e relato (`ui/errors.ts`, `ui/timing.ts`) | `npm run test:erros`; `npm run test:drag` |
| Protótipo de folheto HTML/CSS (L24) | `npm run test:folio`; `npm run test:print`; `npm run test:folio:native` (Linux com sessão gráfica, Python GI WebKitGTK 4.1 e Poppler); inspeção em `target/folio/` |
| OMR, reconhecimento quadrado | `cargo test -p notker-omr`; `npm run test:omr:square`; `npm run test:omr:square:advanced` |
| OMR, reconhecimento NABC | `cargo test -p notker-omr`; `npm run test:omr`; ensaios complementares em [omr.md](omr.md) |
| WebAssembly | `cargo check -p notker-wasm --target wasm32-unknown-unknown` (alvo instalado) |
| Documentação do usuário | `npm run test:docs` |

Para toda mudança Vue/TS, rode `npm run build`. Antes de uma entrega ampla,
use `cargo test --workspace --locked` e confira
[o fluxo de testes](../.github/workflows/testes.yml).
A comparação Triplex, testes visuais e referências externas podem depender
do Gregorio, LaTeX, Poppler, clones locais e de uma sessão gráfica; consulte
os pré-requisitos no documento de cada teste antes de executá-lo. Não instale
ou modifique o ambiente do usuário automaticamente.

Para testar a interface final em uma sessão gráfica Linux, gere o binário
com `cargo build --release` e execute
`npm run docs:imagens -- target/capturas-revisao`. Inspecione as imagens
antes de atualizar as do tutorial. O teste automatizado de arrasto é
simulado e não substitui a validação por mouse, legibilidade e usabilidade.

## 4. Modelo para dividir uma mudança

Use este formato em planos de trabalhos que não cabem em uma única intervenção.
Não crie um documento novo para uma correção pequena.

```md
### Tarefa ID — resultado observável

- Estado: pendente / em andamento / implementado / validado / bloqueado
- Dependências: nenhuma ou IDs concretos
- Escopo: comportamento e arquivos prováveis; localizar símbolos atuais antes de editar
- Fora do escopo: o que não deve mudar
- Critério de aceite: resultado verificável, incluindo regressões a evitar
- Verificação: comandos e testes manuais
- Resultado: preencher depois da execução com evidências e limitações
```

Uma tarefa pode estar implementada sem estar validada. Só marque o aceite
quando as verificações exigidas tiverem sido feitas; caso contrário,
identifique precisamente o que falta.

### Prompt curto para retomar

> Leia AGENTS.md e docs/continuidade.md. Consulte o plano do módulo solicitado
> e execute somente a primeira tarefa pendente aplicável. Confira o estado
> do Git, preserve as alterações locais, faça os testes direcionados e
> atualize o progresso desse plano. Informe o resultado e o próximo passo.
> Não publique nem altere versões.

### Registro de saída de uma tarefa

- Alterações e arquivos: o que mudou e por quê.
- Verificações: comando, resultado e falhas encontradas.
- Limitações: dependências, ambiente e validação manual que falta.
- Retomada: uma próxima ação concreta, sem reabrir tarefas concluídas.
