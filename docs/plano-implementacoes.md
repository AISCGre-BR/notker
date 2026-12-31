# Plano de implementação do Notker

Base de planejamento em 30/12/2026, com as alterações locais sobre `f8ba533`.
A ordem abaixo é uma proposta de execução. Cada ID corresponde a uma entrega
revisável. A meta de lançamento da versão 1.0.0 é 6/01/2027; as demais
versões e datas permanecem em aberto.

## Janela de lançamento 1.0.0 — Laudis Canticum

O mantenedor fará testes com pessoas em 5/01/2027, terá o dia 6 para
correções de última hora e participará do Laudis Canticum de 7 a 10/01,
com apresentação na tarde do dia 10. A versão pública deve estar disponível
até o fim do dia 6, no horário de São Paulo. A prioridade imediata é
estabilidade, não a conclusão integral do plano de longo prazo.

| Data | Escopo e resultado esperado |
| --- | --- |
| 31/12–2/01 | Priorizar a detecção de atualização (L9a) para avisar os testadores. E1 e tarefa 6: registrar a bateria de testes, revisar consistência dos painéis e diálogos, criação, salvamento, histórico, seleção e exportação no desktop. Corrigir regressões bloqueantes (E2). Preparar e verificar o instalador Windows (L1); avaliar L2 e L3. |
| 3/01 | Continuar E2 e adiantamentos de E3: conferir instalação nova e migração, edição GABC/NABC, Triplex, projetos, impressão A4/A5 e importação de imagem/PDF. Se a estabilidade permitir, concluir L2/L3; caso contrário, mantê-los como roadmap público. Se houver tempo antes do congelamento, validar L6, implementar L7 e L10a em intervenções pequenas. Preparar a presença da comunidade (L4) sem publicar canais não autorizados. |
| 4/01 | Congelar funcionalidades. Preparar uma revisão identificável para o teste do dia 5, notas e checklist de publicação, testar os scripts e antecipar uma compilação de verificação nas plataformas de distribuição. Validar a landing page e os caminhos de download, sem publicar a versão final. |
| 5/01 | Sessões com usuários conforme o [roteiro](roteiro-usuario.md): registrar primeiro clique, dificuldades, defeitos reproduzíveis e o ambiente; classificar os achados antes de modificar a interface. |
| 6/01 | Corrigir apenas bloqueios e problemas importantes reproduzíveis. Executar regressões e concluir E3; preparar as versões consistentes e o release 1.0.0 após autorização do mantenedor. Iniciar os instaladores cedo, conferir os arquivos, publicar pela conta pessoal e verificar o download público. |
| 7–10/01 | Preservar a versão publicada; preparar a demonstração com arquivos locais, cópia dos instaladores e exemplos previamente testados. Na tarde do dia 10, apresentar a versão disponível ao público. |

### Critérios de lançamento

- [ ] E1 registrado; falhas bloqueantes de E2 corrigidas e E3 concluído, com
  limitações manuais e plataformas não verificadas explicitamente identificadas.
- [ ] Criar, abrir, editar, desfazer, salvar, reabrir e recuperar GABC e projetos
  sem perda de dados; editar código inválido sem perder o último estado válido.
- [ ] Conferir a descoberta das funções principais, inserção versus mudança de
  forma, NABC/Triplex, impressão e exportação; registrar as sessões do dia 5.
- [ ] Executar a bateria da tarefa 6, `cargo test --workspace --locked`, testes
  direcionados a todas as correções e `bash tests/release.sh`.
- [ ] Revisar notas e versões de Cargo, npm, Tauri e lockfiles; executar
  `bash tools/publicar-release.sh check` quando a versão estiver preparada.
- [ ] Confirmar que os artefatos Linux, Windows, macOS ARM e macOS Intel foram
  produzidos para a mesma revisão/tag; testar instalação e abertura em sistemas
  disponíveis e registrar os que não puderam ser testados. A distribuição
  da 1.0 inclui o instalador NSIS do Windows e o ZIP portátil (L1).
- [ ] Conferir a landing page, a disponibilidade do download público e uma
  demonstração que funcione mesmo sem rede.
- [ ] Separar no README/site e na apresentação as funções disponíveis das
  planejadas, incluindo L2–L3 quando não concluídas e L4–L10. Não anunciar
  como entregue um recurso sem aceite, nem prometer datas ainda não definidas.

**Triagem para o dia 6:** bloquear a publicação em caso de perda/corrupção
de dados, falha de abertura ou salvamento, instalação quebrada, erros graves
de música/exportação ou impossibilidade de realizar um fluxo essencial.
Corrigir problemas importantes e reproduzíveis de descoberta e interação
quando a correção for pequena e verificável. Adiar ajustes cosméticos e
mudanças de maior risco. Se um bloqueio não puder ser resolvido a tempo,
informar o mantenedor e preservar a versão estável anterior para a apresentação,
em vez de publicar uma revisão sabidamente quebrada.

O GLY continua experimental; o OMR continua uma transcrição semiautomática
com revisão humana, sem promessas de precisão em livros inteiros. M1–M5,
OMR-1–OMR-8, G1–G5 e P1–P4 continuam no plano após o lançamento; antes dele,
só antecipar uma intervenção nesses módulos se ela resolver um bloqueio de
lançamento ou for necessária para comprová-lo. A referência para retomar
agora é E1 e a tarefa 6, não a abertura de uma nova frente de desenvolvimento.

O fluxo de publicação pessoal está em
[Publicar uma versão](desenvolvimento.md#publicar-uma-versão). A compilação
e os anexos podem ser automatizados, mas não substituem o aceite do mantenedor.

### Novos recursos e compromissos para a apresentação

Pedidos do mantenedor para a 1.0: marcações do maestro, cifras, restauração
de sessão, salvamento automático, instalador Windows, detecção e instalação
de atualizações, fórum/comunicados, YouTube; extensões, macros, plugins e marketplace ficam explicitamente para depois da 1.0.
O escopo aceito em 31/12 inclui
preparar o que for seguro antes do congelamento e divulgar os demais como
planejamento; não confundir este registro com implementação concluída.

| ID | Prioridade para 1.0 | Estado e critério de aceite |
| --- | --- | --- |
| L1 | Entrega | Implementado no fluxo, validação Windows pendente. Gerar NSIS com o gregorio-lsp e licença, manter ZIP portátil e anexar os cinco pacotes dos quatro ambientes. Instalar por usuário, abrir GABC e `.notker` por associação, verificar diagnósticos, atualizar/desinstalar e abrir sem perder preferências. Conferir eventual aviso de assinatura/SmartScreen, sem afirmar que o instalador está assinado. |
| L2 | Implementado; aceite desktop pendente | Restauração de sessão. Aproveitar `ui/useDocument.ts` e `ui/recovery.ts` sem confundir recuperação de rascunho com reabertura de último arquivo limpo. Opção para retomar o último documento, peça/grupo ativo, vista, zoom e posição/seleção quando válidos. Respeitar abertura explícita pelo sistema e recuperação pendente; arquivo removido volta à tela inicial com aviso. Não sobrescrever alterações externas. |
| L3 | Implementado; aceite desktop pendente | Salvamento automático. Já existe cópia de recuperação local após alterações; opção de gravar o arquivo salvo após cinco segundos sem novas alterações, usando a mesma operação de gravação segura e verificação de conteúdo antes da substituição. Arquivos novos exigem primeiro salvamento explícito, rascunho GABC inválido fica recuperável sem sobrescrever o original, conflitos externos suspendem a gravação e falhas são visíveis. Testar reinício, cancelamento, arquivo removido e histórico de desfazer. |
| L4 | Preparação/roadmap | Fórum e comunicações oficiais: preferir GitHub Discussions para dúvidas, ideias e anúncios; manter Issues para defeitos e releases/changelog como registro de versões. Definir responsável e local oficial junto ao mantenedor; só vincular o fórum após sua criação/ativação e autorização. |
| L5 | Roadmap | Canal YouTube com tutoriais curtos, instalação, edição quadrada, NABC e projetos. Utilizar canal/identidade aprovados pelo mantenedor; não inventar URL nem publicar vídeos sem autorização. |
| L6 | Implementação inicial; aceite desktop pendente | Camada de texto, desenho e círculos, cores, lista, histórico, visibilidade e saída independentes. GABC avulso ou dentro do projeto armazena uma linha de comentário por marca; migração do mapa v2 anterior. PDF/PNG/SVG editáveis recuperam as marcas mesmo quando ocultas na saída; LaTeX/Gregorio ignora a camada visual. Acesso nas abas Início e Estudo pelo comando compartilhado. Validar gestos e saída no desktop; aprimorar a ancoragem fina e desenho entre pautas depois. |
| L7 | Cifras por nota implementadas; aceite parcial | Cifras manuais por sílaba e dentro de melismas, semântica explícita em `<alt>\NotkerCifra{...}</alt>`, rubrica preservada, fonte Pagella, acidentes, inversões e transposição moderna. Comando compartilhado, visibilidade, cor e tamanho independentes. Exportação LaTeX com `notker.sty` e cópia GABC sem macros. Sem harmonização automática. |
| L8 | Roadmap pós-1.0, sem prazo definido | Extensões, macros, plugins e marketplace. Começar por pontos de extensão documentados, manifestos/versionamento e dados declarativos (estilos, paletas, nomenclaturas e modelos) e macros com operações documentadas e desfazíveis; só depois propor extensões executáveis isoladas, permissões explícitas, compatibilidade, verificação de origem, instalação/desinstalação e catálogo comunitário. Não executar código de terceiros automaticamente nem expor documentos/credenciais sem consentimento. |
| L9 | Prioridade imediata: L9a implementado, aceite desktop pendente; L9b no roadmap | Verificar atualizações automaticamente, sem bloquear a abertura do app, e por comando compartilhado em Ajuda. Separar detecção/aviso (L9a) da instalação integrada (L9b), conforme os critérios abaixo. |
| L10 | L10a antes da 1.0, condicionado à estabilidade; L10b pós-1.0 | Integração Git local primeiro: detectar Git/repositório a partir do documento salvo, consultar estado, branch, histórico e diff do documento. Inicialização/commit local só se houver tempo e mediante comando explícito, sem incluir arquivos alheios ou sobrescrever trabalho. L10b: sincronização remota, credenciais, branches, conflitos, revisão de contribuições e colaboração. |

L2 e L3 usam o mesmo fluxo de documento e recuperação e devem ser feitos em
intervenções separadas; L3 depende da proteção de gravação/conflitos estar
validada. L6 e L7 dependem dos contratos do modelo/projeção (M3) e da gravura
nas duas vistas; começar por especificar persistência e semântica antes de
adicionar controles. L8 depende de M3–M5 e de um contrato estável de extensões;
toda implementação dessa frente fica para depois da 1.0, inclusive as macros.
Congelar funcionalidades até 4/01. L7 e L10a são desejáveis antes da 1.0,
mas não devem bloquear o lançamento nem comprometer o salvamento.

**L7 — opções e critérios para cifras:**

- Usar `<alt>…</alt>` na sílaba como caminho nativo; o Notker já desenha
  essa forma nas duas notações e exporta o GABC para Gregorio. Reutilizar
  sua operação e popover; não criar uma cópia independente da interação.
  Cifras não devem sobrescrever rubricas nem concatenar duas tags:
  ensaio local mostrou que Notker concatena dois textos e Gregorio mantém
  somente o último. Dentro de melismas, o Notker associa a diretiva
  `[alt:…]` à nota seguinte nas duas vistas, como o Gregorio.
  A primeira nota continua usando o ALT da sílaba.
- Cifra como texto nativo puro é o menor escopo, mas não permite distinguir
  com segurança uma rubrica "A" de um acorde A, nem ocultar/transpor somente
  cifras. Para identificação explícita, avaliar um comentário GABC marcado
  na mesma sílaba (sem duplicar o texto do acorde; verificar movimento e
  round-trip) ou metadado de classificação no modelo. Um ensaio com
  `<alt>C</alt>% notker:chord` antes da nota foi lido por ambos os programas;
  ainda não há contrato para essa classificação. Camada separada com conversão
  para ALT na exportação é alternativa mais trabalhosa, com perda semântica
  ao trocar arquivos se o marcador não for preservado.
- Outra opção é uma macro semântica explícita no próprio ALT, por exemplo
  `<alt>\NotkerCifra{Am7}</alt>`. Ensaio local com `\MinhaCifra{C}`,
  `\MinhaCifra{D}` em ALT e `<v>{\textbf{Ex}}</v>` no texto: Gregorio
  6.1.0 gerou a macro intacta e LuaLaTeX compilou com a definição correspondente.
  Não aninhar `<v>` dentro de ALT: o ensaio produziu erro de sintaxe.
  Comparar a dependência externa de um pacote com a portabilidade da opção
  dos comentários. Se escolher a macro, reconhecer apenas a sintaxe
  declarativa conhecida no renderizador Notker, sem interpretar TeX arbitrário.
- Normalizar entrada C# / Bb para C♯ / B♭ ou representação segura. Em Gregorio
  6.1.0, `<alt>C#m7</alt>` gera TeX com # cru e falha na compilação. Unicode
  compila, mas Latin Modern Roman omitiu os acidentes; no teste com TeX Gyre
  Pagella (já disponível no Notker), a saída PDF exibiu todos. SVG/PNG/PDF
  próprios devem usar fonte com cobertura de ♭ e ♯, sem depender de fonte
  externa. Tratar extensões com parênteses, acidentes e baixo de inversão;
  a diretiva por nota exige escapes, como em `G7$(♭9$)` no Gregorio.
  O editor os acrescenta ao gravar. Não aceitar TeX verbatim arbitrário como cifra.
- A transposição da vista moderna é uma projeção, não uma alteração permanente
  do GABC: transpor os acordes identificados na vista sem gravar duas fontes.
  Não transpor rubricas nem inferir acordes de uma melodia monofônica.
- Testar entrada, edição, desfazer, transposição, NABC/Triplex, coexistência
  com rubricas, ida/volta de GABC/.notker, PDF/SVG/PNG e compilação LaTeX
  com acidentes visíveis. Referência: [Text above notes](https://gregorio-project.github.io/gabc/details.html).

**L7 — compatibilidade LaTeX: `notker.sty`.**
Avaliar um pacote LaTeX independente, pequeno, distribuído junto com o Notker
e copiado para a pasta de exportação (ao lado de `main.tex` e
`partitura.gabc`), utilizável sem instalar o aplicativo. A primeira função
candidata é `\NotkerCifra{...}`, com conteúdo validado, suporte a acidentes,
estilo e fonte configuráveis e opção de ocultar cifras; o GABC continua
interpretável pelo Gregorio. Manter os comandos com prefixo Notker,
versionar seu contrato e não exigir a execução de código externo pelo
renderizador do aplicativo. O pacote deve ser autocontido no que oferece:
`\usepackage{notker}` é suficiente para carregar as macros, e estilos
que alterem GregorioTeX globalmente devem ser opt-in. O `main.tex` deve
continuar contendo as configurações específicas da peça. A escolha entre
ALT nativo com comentário ou macro deve considerar o fato de que a macro
exige o pacote quando o GABC é compilado fora do Notker; oferecer uma
exportação GABC nativa sem essa dependência, avisando se houver perda de
semântica. Se a macro for adotada para L7, incluir apenas o pacote mínimo
necessário antes da 1.0. Foi escolhida essa abordagem; a primeira implementação está em `latex/notker.sty`, com exportação alternativa sem macro e reconhecimento semântico central em `src/chords.rs`.

Depois, avaliar a extração incremental de macros já geradas em
`ui/latex.ts` (símbolos litúrgicos, fontes, estilos, opções NABC/Triplex),
com regressões visuais e compatibilidade com as versões do Gregorio
suportadas. Não pressupor renderização automática dos desenhos do maestro
em LaTeX; seria outra frente de gravura e testes de posicionamento.
Não confundir este pacote de interoperabilidade com plugins/macros
executáveis do editor (L8); não depende do marketplace. Uma eventual
distribuição independente por TeX Live/CTAN fica para etapa posterior,
após estabilizar interface, documentação e licença. Validar exportação
autocontida, compilação sem o aplicativo, cifras com acidentes, rubricas
e estilos personalizados.

**L10a — Git local:** começar com o executável Git instalado, detectado sem
alterar preferências/dependências. Expor um painel opcional e comandos por ID
estável. Resolver o diretório do arquivo salvo, limitar diff e log ao caminho
literal da partitura, usar `status --porcelain=v2 --branch -z`; não interpretar
a saída localizada nem montar comandos de shell. Estado de disco é separado
do rascunho e do desfazer; avisar antes de qualquer operação com documento
sujo. Git ausente, diretório sem repositório e repositório sem commits têm
estados explícitos. Se houver tempo para commit, exigir confirmação e arquivo
salvo, preservar o índice de outros arquivos e recusar conflitos; sem push,
pull, checkout, reset, inclusão em massa ou alteração de credenciais. Testar
em repositórios temporários (nomes com espaços/Unicode, staged/unstaged,
untracked, arquivo externo, conflitos e Git ausente). Nenhuma operação em
repositório do usuário durante o desenvolvimento. L10b depende da proteção
de gravação e conflitos externos.

**L9a — detecção e aviso:** comparar SemVer da versão em execução com a última
versão estável publicada oficialmente, ignorando rascunhos e pré-releases.
Consultar em segundo plano ao abrir, com intervalo para evitar consultas
repetitivas; permitir desativar a consulta automática e verificar manualmente
por Ajuda. Se houver atualização, mostrar versão, notas e ação de download
correspondente à plataforma; na versão portátil (inclusive AppImage usado como
portátil) a ação leva ao download, sem substituir o executável. A identificação
do modo de distribuição deve usar informação confiável da instalação/pacote,
não pressupor que todo `.exe` foi instalado. Em caso de dúvida, usar o aviso
com download manual. Não interromper a edição por falha de rede. Aceite:
testar versão igual, anterior, mais recente, pré-release, resposta inválida,
rede indisponível e seleção do pacote correto; uma consulta não deve enviar
conteúdo de documentos ou preferências pessoais. Traduzir novos textos em
PT/EN/IT e reutilizar o registro de ações.

Implementação: `src-tauri/src/updates.rs` consulta o endpoint de releases
estáveis do GitHub com o `ureq` existente, timeout e limite de resposta. Só
oferece arquivos oficiais publicados e não vazios da arquitetura em uso,
construindo os próprios links (não confia em URLs recebidas na resposta).
`ui/useUpdates.ts` consulta após a abertura/configuração inicial e a cada duas
horas, não repete uma consulta em andamento, e não usa o estado ocupado do
editor. O aviso na barra de menus não muda a altura da área musical; pode
ser fechado durante a sessão e reaparece para outra versão. O comando
`help.updates` abre a mesma janela com notas em texto simples e downloads.
No Windows, enquanto não houver identificação confiável da instalação,
mostrar as alternativas NSIS e ZIP disponíveis; nenhuma delas é executada
pelo Notker. A consulta automática fica ligada por padrão e é configurável.

**L9b — atualização integrada:** depende de L1 validado e L9a, além da
proteção de rascunhos e salvamento antes de reiniciar. Avaliar o
[updater oficial do Tauri 2](https://v2.tauri.app/plugin/updater/), compatibilidade
da versão do plugin com o Rust declarado no projeto e geração dos artefatos
assinados. Usar manifesto estático de atualizações no GitHub Releases (por
exemplo, `latest.json`), arquivos da mesma tag/commit e assinatura verificada
pela chave pública incorporada; guardar e fazer backup seguro da chave privada
fora do Git, configurando os segredos do CI com autorização do mantenedor.
Não confundir a assinatura do updater com assinatura de código do sistema.
Nas instalações Windows NSIS e macOS compatíveis, oferecer baixar a atualização
no aplicativo, mostrar progresso e permitir instalar/reiniciar com confirmação
após salvar ou preservar os rascunhos; instalar automaticamente sem confirmação
não é o padrão. Em Linux instalado via `.deb`/`.rpm`, respeitar o gerenciador de
pacotes; em modos não compatíveis, indicar o download manual. Validar uma
atualização real de uma versão para outra, recusa de assinatura inválida,
cancelamento, falhas de rede/permissão, ausência de downgrade e preservação de
preferências/documentos. Não ativar o plugin nem criar chaves antes dessa
verificação e da autorização de mudanças em dependências e distribuição.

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
| L1 / roadmap | 31/12/2026 · base 58098af com mudanças locais | Fluxo NSIS, ZIP portátil preservado, anexos e detecção de download atualizados; `bash tests/release.sh` passou (simulado, cinco anexos, compatibilidade com tag 0.x anterior e rejeição do NSIS ausente/ambíguo na 1.0); `npm run test:docs`, `node --check site/site.js`, validação YAML e `git diff --check` passaram. Roadmap registrado no README e vinculado no site. | Falta execução real no runner Windows, validação de instalação/atualização/desinstalação, diagnósticos e associações de arquivos; sem assinatura verificada. Não houve publicação, commit ou mudança de versão. L2/L3 ainda não implementados; L4–L8 permanecem no roadmap. |
| L9a | 31/12/2026 · base 58098af com mudanças locais | Aviso, consulta periódica/manual, configuração, notas e downloads implementados sem dependência nova. `cargo test -p notker-desktop --locked --offline updates::tests`: 3 passaram (a primeira compilação falhou por visibilidade de `Package`, corrigida); `cargo test -p notker-desktop --locked --offline`: 91 passaram, 4 ignorados. `npm run build`, `npm run test:toolbar`, `npm run test:drag`, `npm run test:docs` e `git diff --check` passaram. A montagem simulada cobre consulta concorrente, nova versão após duas horas, erro de rede, erro ao abrir navegador, opt-out, preferência e preservação do documento. Permanecem os avisos anteriores de tamanho/importação dos chunks do Vite e 11 ouvintes de teclado do teste de arrasto. | `curl` ao endpoint real falhou por DNS no ambiente (HTTP 000); D-Bus isolado falhou ao criar/bindar socket (`Operation not permitted`). Falta conferir visualmente o aviso na janela mínima, os três idiomas e a consulta/download reais numa instalação com rede. Para avisar os testadores, é necessário entregar-lhes um build que já contenha L9a; binários antigos não ganham o recurso retroativamente. L9b continua pendente e não houve mudança de versão ou publicação. |
| L2 | 31/12/2026 · base 58098af com mudanças locais | Opção **Retomar última sessão** em Geral, desativada por padrão. O backend informa o caminho apenas para uma revisão vinculada a arquivo salvo; a interface guarda peça, nota/intervalo, vista e zoom, sem copiar nem gravar música. Abertura explícita e recuperação precedem a retomada; caminho ausente ou fora dos recentes retorna à tela inicial com aviso; índices inválidos voltam à primeira peça/nota. A abertura automática usa o conteúdo atual do disco, sem propor limpeza rítmica. `npm run build`, `cargo test -p notker-desktop --locked --offline` (91 passaram, 4 ignorados), `npm run test:toolbar`, duas execuções de `npm run test:drag` (inclusive seleção em intervalo, mudança de caminho ao salvar, peça importada sem caminho, sessão inválida) e `npm run test:docs` passaram, assim como `git diff --check`. | Validação de reinício em desktop real pendente: Linux sem Xvfb disponível e `dbus-run-session -- true` falhou em ambiente isolado (sistema de arquivos somente leitura e socket não permitido, código 127). A posição restaurada é a seleção de notas, não a rolagem livre nem o cursor GABC. Permanecem avisos anteriores de chunks do Vite e ouvintes de teclado do teste simulado. L3 continua como próxima intervenção; não houve alteração de versão, commit ou publicação. |
| L3 / L8 | 31/12/2026 · base 58098af com mudanças locais | Salvamento automático opt-in em Geral: cinco segundos sem novas alterações, somente revisões válidas de arquivo já salvo, sem diálogos nem aplicação parcial de rascunho. A gravação atômica compartilhada compara caminho resolvido, data/tamanho e SHA-256 do conteúdo antes da substituição; suspende em conflitos, avisos ou falhas até gravação manual bem-sucedida ou troca de documento. Preserva a recuperação local e histórico. L8 (extensões, macros, plugins e marketplace) fica expressamente para depois da 1.0, sem prazo. `cargo test -p notker --locked --offline` passou (63 testes, 5 ignorados); `cargo test -p notker-desktop --locked --offline` passou duas vezes (94 testes, 4 ignorados; novos testes de arquivo ausente, avisos, conteúdo alterado com data/tamanho iguais, link simbólico redirecionado); `npm run build`, `npm run test:toolbar`, duas execuções de `npm run test:drag` e `npm run test:docs` passaram. A primeira verificação do manual atualizado acusou três rótulos divergentes da interface, corrigidos; `git diff --check` passou. | Falta teste real de desktop/reinício (sem Xvfb; `dbus-run-session -- true` falhou com código 127, sistema de arquivos somente leitura e socket não permitido), incluindo Windows, mensagens nos três idiomas e conflito com editor externo. A última verificação antes da substituição reduz a janela de corrida, não bloqueia outro processo que escreva exatamente nesse intervalo. Persistem os avisos anteriores de chunks do Vite e ouvintes de teclado do teste simulado. Não houve alteração de versão, commit ou publicação. |
| L6 | 31/12/2026 · base 58098af com mudanças locais | Primeira camada de marcações do maestro em ambas as notações: círculos, texto livre, desenho, cores, seleção, alteração, remoção, reancoragem e desfazer/refazer. A conversão explícita de GABC para projeto preserva a música; projetos marcados usam o formato v2, com leitura de v1 e proteção contra perda em leitores antigos. Saída independente da visibilidade, desligada por padrão; exportação GABC avisa sobre a perda da camada e LaTeX com marcas é recusado. `cargo test -p notker -p notker-render -p notker-desktop --locked --offline` passou (63 + 33 + 96 testes, 9 ignorados, mais 1 doctest); nova execução desktop após traduzir a confirmação passou (96, 4 ignorados). `npm run build`, `npm run test:drag` (inclusive gestos simulados de texto/desenho), `npm run test:print`, `npm run test:advanced`, `npm run test:toolbar`, `npm run test:docs` e `git diff --check` passaram. PDF quadrado de teste verificado por Poppler/Ghostscript e inspeção da página rasterizada. A primeira compilação após a integração acusou estreitamento de tipo TS na referência da nota e foi corrigida. | Aceite desktop real ainda pendente, incluindo gestos e PDF moderno marcado, nos três idiomas e Windows. Coordenadas relativas à nota não reacomodam desenhos entre pautas nem ampliam espaço vertical; marcas são ocultadas quando a assinatura de contagens por grupo muda e podem exigir revisão manual quando a assinatura permanece mas as notas mudam. A escolha de incluir na saída vale para a sessão; marcas não são incorporadas ao GABC editável de PDFs/imagens. Persistem avisos anteriores do Vite e do teste simulado. Não houve alteração da versão do aplicativo, commit ou publicação. |
| L6 (revisão) / L7 / L10a | 31/12/2026 · base 58098af com mudanças locais | Marcações agora ficam no próprio GABC (comentários reservados por marca), inclusive em documentos avulsos; migração de projetos v2 anteriores, desduplicação, sem mapa paralelo na gravação; botão compartilhado nas abas Início e Estudo. Exportações com origem incorporada recuperam marcas mesmo se não forem desenhadas; aviso no painel e manual. Testes `cargo test -p notker -p notker-render -p notker-desktop --locked --offline` (64 + 33 + 97, 9 ignorados e 1 doctest), `npm run build`, `npm run test:toolbar`, `npm run test:drag`, `npm run test:print`, `npm run test:docs` e `git diff --check` passaram. A primeira checagem do manual revisado acusou texto informativo em negrito tratado como rótulo; corrigido. Gregorio 6.1.0 gerou os mesmos comandos de gravura com e sem comentário de marcação (só o hash da peça mudou). Testes de cifra registrados em L7: `<alt>` nos dois renderizadores, diretiva por nota divergente, # cru falha em LuaLaTeX, Unicode com LM omite os acidentes, Pagella preserva todos, dois ALT na sílaba divergentes. O primeiro ensaio LuaLaTeX exigiu cache gravável e entrada explícita .gtex. L10a foi antecipado no planejamento sem iniciar integração ou alterar repositórios. | Falta validar a interação em janela desktop, incluindo barra em tamanho mínimo e reabertura de exportações reais na interface. Gregorio ignora, mas não desenha marcas. Ferramentas externas podem descartar comentários e metadados. A classificação, transposição e inserção especializada de cifras e a integração Git ainda não foram implementadas. Não houve alteração de versão do aplicativo, commit ou publicação. |
| L7 · cifras em melismas | 31/12/2026 · base 58098af com mudanças locais | Cifra usa o ALT da sílaba na primeira nota e a diretiva da nota de destino nas demais. Gregorio 6.1.0 recusou parênteses crus na diretiva e aceitou o escape `$`. `npm run test:chords` passou com projeção, ordem de texto e glifos, visibilidade, SVG, PDF, transposição, inversão e GregorioTeX. `cargo test -p notker -p notker-desktop -p notker-render --locked --offline` passou (68 + 99 + 35, 9 ignorados e 1 doctest), incluindo reabertura de projeto com melisma e NABC. Passaram `npm run build`, `cargo build --release --locked --offline -p notker-desktop`, `npm run test:render` (175 desenhos), `test:toolbar`, `test:traducao`, `test:print`, `test:advanced`, `test:docs` e `git diff --check`. `npm run test:drag` passou após substituir uma asserção sobre o valor ausente no DOM simulado pela verificação do botão de remoção. | Persistem avisos do Vite sobre tamanho e importações e do Node sobre 11 ouvintes de teclado. |
| L7 · desktop | 31/12/2026 · Linux, WebKitWebDriver | A primeira tentativa foi bloqueada no socket local. Com acesso ao WebDriver e perfil temporário a 850 × 560, o clique duplo revelou a captura da ferramenta Mão na moderna e o deslocamento da barra na quadrada. Após correção, o binário de produção passou por inclusão na segunda nota, desfazer/refazer, gravação GABC, edição por clique duplo na moderna e remoção na quadrada com rubrica preservada. | Conferir PNG, impressão física e legibilidade de cifras longas em melismas densos perto da quebra de pauta. |
