# Plano de implementação do Notker

Base de planejamento em 30/12/2026, com as alterações locais sobre `f8ba533`.
A ordem abaixo é uma proposta de execução. Cada ID corresponde a uma entrega
revisável. Versões e datas de lançamento ficam em aberto.

## Ordem de trabalho

1. **Preparar a interface para os testes com usuários**. Validar primeiro a descoberta dos comandos, a distinção entre inserir e mudar forma e a navegação em janela estreita. Estabilizar a interface com base nas observações antes de ampliar a personalização.
2. **Isolar responsabilidades** em uma primeira extração pequena do editor e testar os contratos de dados.
3. **Melhorar o OMR e a gravura** em ciclos independentes. Se faltarem fotos para OMR-1, avançar com OMR-2 ou G1.
4. **Personalizar a interface** depois da validação dos perfis atuais. Publicar um formato de intercâmbio só depois de testar migrações.

A ordem entre frentes indica prioridade. A coluna de dependências indica o que
precisa estar pronto para cada tarefa. Para retomar, escolha o primeiro ID
pendente aplicável ao pedido e confira os arquivos no estado atual do Git.
Use os [testes por módulo](continuidade.md) e registre o resultado junto à tarefa.
O progresso da tarefa 6 e de OMR-1 a OMR-4 fica nos respectivos planos.

## 1. Estabilização

**Começar pela [tarefa 6 das barras e perfis](plano-barras-e-perfis.md#tarefa-6--tour-documentação-e-validação-final).**
Aplicar a matriz de três tamanhos, dois perfis, dois temas e três idiomas.
Registrar o ambiente, o resultado e uma captura por falha. Usar um perfil
temporário. Conferir os extremos das abas, o tour, menus e dicas na janela
mínima. Executar o [roteiro com iniciantes](roteiro-usuario.md) separadamente.
Se a automação gráfica estiver bloqueada, registrar o bloqueio e seguir com
as verificações que independem dela.

| ID | Depende de | Trabalho e aceite |
| --- | --- | --- |
| [ ] E1 | Nenhuma | Registrar resultados de referência da bateria da tarefa 6 e de `cargo test --workspace --locked`. Separar falhas prévias, testes ignorados e pré-requisitos ausentes. |
| [ ] E2 | Falha reproduzível em E1 ou na tarefa 6 | Corrigir uma regressão por vez. Priorizar perda de dados, comandos inacessíveis e execução duplicada. Reproduzir antes, testar depois e repetir na configuração onde ocorreu. |
| [ ] E3 | E1, tarefa 6 e correções bloqueantes de E2 | Revisar o conjunto final em instalação nova e com preferências migradas. Salvar, reabrir, desfazer e exportar um projeto de dois cantos. Registrar pendências, gravidade e recomendação de lançamento. |

**Saída esperada** — uma revisão identificável, com testes repetíveis e
resultados manuais registrados. A publicação é uma decisão separada.

## 2. Manutenibilidade e contratos

Começar por uma área de baixo acoplamento de [App.vue](../ui/App.vue).
Evitar misturar uma extração mecânica com uma mudança de comportamento.

| ID | Depende de | Trabalho e aceite |
| --- | --- | --- |
| [ ] M1 | E1 | Cobrir `magnify`, `zoomBy`, `resetZoom` e `fit` com casos de limites, ajuste à largura e preservação do zoom manual. Registrar o comportamento atual antes da extração. |
| [ ] M2 | M1 | Extrair os cálculos puros de zoom e depois o estado reativo que puder ficar isolado. Manter as referências DOM na camada que as utiliza. Repetir os casos de M1 e o arrasto em três níveis de zoom. |
| [ ] M3 | E1 | Comparar `View` de [editor.rs](../src-tauri/src/editor.rs) e a projeção de [projection.rs](../render/src/projection.rs) com [model.ts](../ui/model.ts) e [useDocument.ts](../ui/useDocument.ts). Gerar amostras pelo Rust e verificar no TS nomes, tipos, valores nulos e índices de nota em documento simples e projeto. Provar que uma divergência deliberada falha no teste. |
| [ ] M4 | M3 | Extrair uma família de comandos por vez, começando pelas ações de exibição. Preservar IDs, tradução, atalhos, estado reativo e bloqueios. Menu, busca e faixa devem executar a mesma ação uma única vez. |
| [ ] M5 | M2 e M4 | Incluir os novos testes isolados e de contrato no fluxo de CI. Verificar que módulos independentes continuam compilando sem Tauri e que a UI continua usando o registro compartilhado de ações. |

**Verificação** — `npm run build`, `npm run test:toolbar`, `npm run test:drag`,
`npm run test:docs` e, para contratos, `cargo test -p notker-desktop`.
A redução de duplicação entre motores é tratada em G5.

## 3. OMR e livros

Seguir [OMR-1 a OMR-4](omr.md#próximos-passos) para avaliação independente,
traços finos, NABC e revisão de hipóteses incertas. Comparar os mesmos casos
antes e depois. Manter resultados de imagens sintéticas e de livros separados.

O [leitor atual](../ui/reference.ts) já percorre páginas de PDF, aceita
interrupção e associa avisos e sobreposições ao número original. Ele acumula
textos e sobreposições em memória. A extensão para livros começa nesse ponto.

| ID | Depende de | Trabalho e aceite |
| --- | --- | --- |
| [ ] OMR-5 | Nenhuma | Testar em [useDocument.ts](../ui/useDocument.ts) um PDF com página intermediária ilegível, um cancelamento e uma página sem música. Registrar página de origem, estado e avisos de cada resultado. Conferir se cada sobreposição continua ligada à página correta. |
| [ ] OMR-6 | OMR-5 | Processar por página e carregar sobreposições sob demanda. Medir tempo e pico de memória no mesmo equipamento com conjuntos crescentes de páginas. Demonstrar limite para as imagens mantidas simultaneamente e liberar recursos ao fechar ou cancelar. |
| [ ] OMR-7 | OMR-6 | Salvar progresso local com identificação da fonte e configuração utilizada. Interromper, reabrir e repetir somente páginas faltantes ou escolhidas. Impedir mistura de fontes, duplicação de páginas e perda de correções manuais. |
| [ ] OMR-8 | OMR-7 e OMR-4 | Propor junções entre páginas e separações entre cantos com revisão humana. Testar um canto em duas páginas e dois cantos na mesma página. Conferir ordem, sílabas, claves e NABC após salvar e reabrir o projeto. |

**Verificação** — testes do OMR, `npm run test:drag` e testes de integração
com entradas controladas. Para avaliar livros reais, usar as referências de
OMR-1. Registrar erros por página, tempo de revisão, páginas repetidas e
consumo de memória. A retomada precisa preservar os originais.

## 4. Renderizador e exportação

| ID | Depende de | Trabalho e aceite |
| --- | --- | --- |
| [ ] G1 | Nenhuma | Ampliar [tests/render.mjs](../tests/render.mjs) com casos mínimos de texto longo, melisma, mudança de clave e Triplex nas duas ordens. Registrar divergências entre editor, CLI e WASM antes de corrigir. |
| [ ] G2 | G1 | Corrigir uma classe de colisão ou quebra por vez em [layout.ts](../ui/layout.ts) e [layout.rs](../render/src/layout.rs). Conferir larguras diferentes, hífens, margens e quebras explícitas, incluindo impressão A4 e A5. |
| [ ] G3 | G1 | Escolher uma variante tipográfica ou sinal pendente no [checklist](checklist.md). Confrontar a figura com o Gregorio e verificar que cada nota continua selecionável no zoom testado. |
| [ ] G4 | G1 | Verificar variantes compostas em [nabc.ts](../ui/nabc.ts) e [nabc.rs](../render/src/nabc.rs). Cobrir letras laterais, alturas relativas e troca de tradição acima/abaixo. Conferir SVG e PDF sem cortes nem sobreposição com a letra. |
| [ ] G5 | G2 a G4 e M3 | Identificar uma regra duplicada e testar uma fonte comum de dados ou cálculo. Comparar desenho, índices de edição e latência antes/depois. Manter o renderizador independente e verificar a saída WASM. |

**Verificação** — `cargo test -p notker-render`, `npm run test:render`
(requer o alvo `wasm32-unknown-unknown`), `npm run test:print` e
`npm run test:nabc`. Com os pré-requisitos, usar `npm run test:visual`
e `npm run test:triplex`. Inspecionar as diferenças antes de atualizar
imagens de referência. A comparação com o Gregorio e a equivalência entre
os motores respondem a perguntas diferentes.

## 5. Personalização da interface

Manter os padrões Iniciante e Avançado. Usar [toolbar.ts](../ui/toolbar.ts)
para composição, [preferences.ts](../ui/preferences.ts) para persistência e
[ContextToolbar.vue](../ui/ContextToolbar.vue) para apresentação.

| ID | Depende de | Trabalho e aceite |
| --- | --- | --- |
| [ ] P1 | E3 | Fixar e remover comandos em Início por perfil, com restauração do padrão. Persistir somente IDs estáveis permitidos. Verificar duplicatas, IDs removidos e reinício. |
| [ ] P2 | P1 | Reordenar comandos e criar abas com opções de mover por mouse e teclado. Testar cancelar, confirmar, restaurar e alcançar o último botão em janela mínima. |
| [ ] P3 | P2 | Duplicar, renomear, selecionar e excluir perfis pessoais. Preservar os dois padrões, migrar preferências antigas e oferecer retorno ao padrão ao excluir o perfil ativo. |
| [ ] P4 | P3 | Definir JSON versionado de intercâmbio com validação e prévia. Testar ida e volta, IDs desconhecidos, renomeados ou repetidos, arquivo inválido e versão futura. Falha ou cancelamento mantém a configuração anterior. |

**Verificação** — `npm run build`, `npm run test:toolbar`, `npm run test:drag`
e `npm run test:docs`. Em cada etapa conferir os três idiomas, a permanência
de menus e busca e a integridade do GABC, do histórico e da seleção. Excluir
dos perfis exportados caminhos recentes, dados de autoria e código executável.

## Registro de execução

Em cada entrega, substituir o marcador da linha por `[x]` somente após o
aceite. Para um bloqueio, manter o marcador aberto e registrar a condição
para retomar. Para os planos vinculados, registrar o resultado no plano de origem.

| ID | Data e revisão | Evidência e resultado | Limitação ou próxima ação |
| --- | --- | --- | --- |
| Planejamento | 30/12/2026 · base f8ba533 com mudanças locais | Escopo e dependências mapeados | Começar por E1 e pela validação desktop da tarefa 6. |
