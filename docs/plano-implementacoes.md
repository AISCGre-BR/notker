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

**Última tarefa opcional antes da 1.0 (L24):** reformulação da composição
de livretos integrada ao projeto. Só iniciar após as demais prioridades
e se houver tempo suficiente para implementação e validação antes do
congelamento. Caso contrário, adiar integralmente para depois da 1.0,
sem atrasar a publicação nem comprometer a estabilidade.

### Pedidos de edição e saída antes da 1.0

Ordem definida pelo mantenedor em 31/12: L14 (PDF), L10a (Git local), L16
(soltar arquivos), antes de retomar L7a e L15. Registrar o aceite de cada
frente com exemplos locais autorizados, sem distribuir cópias de cantos de terceiros.

| ID | Dependência | Entrega e verificação |
| --- | --- | --- |
| [ ] L7a | L7, cifras por nota | Acrescentar **Tocar cifras** em Ouvir. Usar somente as cifras escritas, respeitar inversões, extensões, transposição, pausas e troca no meio de um melisma. Testar início no meio de uma seleção, parada e ausência de cifras. |
| [x] L14 | Exportador vetorial | Incorporar subconjuntos de fontes TrueType e CFF com os glifos compostos, preservando mapa Unicode, caracteres privados, licenças e GABC incorporado. Comparar tamanho, texto extraído e imagem das mesmas páginas com e sem subconjunto. |
| [ ] L15 | E1 | **Prioridade de estabilidade:** investigar o travamento relatado pelo mantenedor em laptop Ryzen 7 com 32 GB de RAM. Medir abertura, paginação, zoom, seleção, arrasto, digitação e exportação no desktop com peças curtas, longas e Triplex. Registrar mediana, p95, quadros perdidos, memória, CPU/GPU, tempo na thread da UI e na distribuição/atualização do SVG. Separar medição de otimização; avaliar paralelização e GPU conforme a subseção abaixo, mantendo precisão de clique, fontes e saída vetorial. |
| [ ] L16 | E2 | Implementado; aceite desktop pendente. Encaminhar arquivos externos pelo fluxo de abertura com confirmação de rascunhos. Conferir vários arquivos, cancelamento, tipos incompatíveis e arrastos internos no desktop. |

**Estado das mudanças menores.** Nova partitura oferece criação em branco,
GregoBase ou referência. O seletor nativo aceita PDF e imagens, o salvamento
sugere Documentos/Notker. A prévia de
impressão inclui Estilo. A troca de divisão usa o histórico do editor. O painel
filtra a seleção e a busca em código destaca as notas correspondentes. O
GregoBase filtra tipo e NABC e mostra a contagem de pautas. A elisão usa
itálico reduzido na pauta quadrada, na prévia e no SVG. Falta aceite desktop com mouse,
diálogo nativo, PDF de referência e impressão física.

**Medições locais anteriores a L14.** Na amostra de resumo, `pdffonts` mostrou fontes
incorporadas em subconjuntos no Gregorio/LuaLaTeX (58.245 bytes) e inteiras
no Notker (2.209.595 bytes). Antes de L14, o escritor de `ui/pdfFont.ts`
gravava o arquivo de fonte completo. Em 1.800 sílabas iguais, a reutilização de larguras por
distribuição reduziu as chamadas a `measureText` de 9.008 para 3 e manteve
45 pautas. O ensaio em Node usa larguras simuladas e não mede a GPU.

**Verificação desta rodada.** Passaram `npm run build`, `npm run test:drag`,
`npm run test:print`, `npm run test:advanced`, `npm run test:editor`,
`npm run test:render`, `npm run test:buscas`, `npm run test:toolbar`,
`npm run test:traducao`, `npm run test:docs`,
`cargo test --workspace --locked --offline` (234 passaram e 11 ignorados)
e `git diff --check`. Na primeira passagem, a compilação detectou uma chamada
errada da paleta e um comparador no caminho dos backups. O teste de arrasto
detectou atalhos de inserção ocultos e precisou acompanhar o novo diálogo.
Os testes também detectaram um seletor por posição, uma asserção SVG que
dependia da ordem dos atributos e uma menção a Documentos como controle da
interface. Todos passaram após correção. O Vite avisou sobre tamanho e
importação de módulos. O simulador avisou sobre a quantidade de ouvintes de
teclado. A verificação global de formatação Rust apontou diferenças existentes
e trechos novos. O teste no monitor virtual parou na criação do socket D-Bus
(`Operation not permitted`). Retomar a validação nativa em E1.

### Pendências relatadas pelo mantenedor em 31/12 — usabilidade, gravura e áudio

L17–L19 receberam uma primeira implementação em 31/12; o aceite no
desktop ainda está pendente. Priorizar L15 e as correções de E2 que afetam a
estabilidade e os testes com usuários. A ordem entre as demais melhorias é
uma proposta, sujeita ao congelamento de funcionalidades e ao aceite desktop.

| ID | Dependência | Escopo e critério de aceite |
| --- | --- | --- |
| [ ] L17a | E2, boas-vindas | Implementado; aceite desktop pendente. Tornar o nome do autor acessível já no primeiro uso e perguntar claramente se o usuário deseja incluí-lo nas partituras. Distinguir o nome de saudação de autoria e da escolha de incluir autoria na saída. Preservar metadados existentes, permitir mudar/desmarcar a opção e não atribuir automaticamente a autoria de cantos de terceiros. |
| [ ] L17b | L17a | Implementado; aceite desktop pendente. Na tela de boas-vindas, deixar marcada por padrão a opção de guardar o código da partitura nas imagens e PDFs, explicando que isso permite reabri-los para editar. Permitir desmarcar e respeitar escolhas explícitas de usuários existentes; testar instalação nova, migração e reabertura de arquivos exportados. |
| [ ] L17c | L17a | Implementado; aceite desktop pendente. Incluir a escolha da pasta do Notker nas boas-vindas, com o rótulo “Pasta do Notker” e o destino padrão atual em Documentos/Notker. Confirmar a integração com os diálogos de gravação, cancelar sem alterar a pasta anterior e tratar pasta ausente/inacessível sem perder arquivos ou mover documentos existentes. |
| [ ] L18 | E2 | Oculto por flag, inclusive na reprodução; aceite desktop pendente. Ocultar a função experimental Interpretação rítmica da barra, menus e busca enquanto não estiver pronta, incluindo atalhos que possam ativá-la. Manter a reprodução normal e o código de interpretação para evolução posterior; não apagar preferências legadas. Voltar a expor a função somente após validação da interpretação. |
| [ ] L19a | E2 | Implementado para a troca do tipo; aceite desktop pendente. Ao trocar/editar uma barra de divisão, manter selecionada a mesma barra na partitura e no painel lateral, mesmo após receber uma nova revisão do modelo. Usar identidade/posição musical estável, testar edições consecutivas, desfazer/refazer e seleção quando o elemento deixa de existir. |
| [ ] L19b | L19a, tarefa 6 das barras | Encaminhamento contextual implementado para nota, NABC, controles e marcas; revisão dos demais alvos e aceite desktop pendentes. Tornar o painel lateral contextual ao elemento selecionado, tanto quanto possível mostrando primeiro somente as propriedades e ações relevantes. Clicar em uma nota/neuma quadrado abre seus controles; em neuma NABC abre o próprio neuma e sua família; em clave abre os controles de clave; em uma divisão abre os tipos de barra. Aplicar a mesma regra aos demais elementos selecionáveis. Reutilizar o painel e os comandos já existentes, sem um segundo menu concorrente; testar mudança de seleção, seleção múltipla, inserção versus edição, e preservação da navegação manual. |
| [ ] L20 | G1–G3 | Rever a renderização de elisão tomando Gregorio 6.2.0 como referência. A gravura atual já aplica itálico reduzido; confirmar se não reproduz corretamente a elisão pretendida, usando exercícios mínimos originais e comparação visual. Corrigir desenho, largura e alinhamento nos dois renderizadores e na prévia/PDF/SVG, mantendo o GABC e os índices de edição. |
| [ ] L21a | Editor de texto | Separar sílabas automaticamente na aba Texto, avaliando a integração com o programa do mantenedor identificado como gigiodelchiaro. Confirmar projeto/API, licença, idiomas suportados e funcionamento local antes de escolher a integração. Preservar acentos, elisões, separação manual, NABC e revisão/desfazer. |
| [ ] L21b | L21a | Avaliar duas alternativas para a criação musical a partir do texto: inserir uma nota inicial automaticamente por sílaba, **ou** mostrar sílabas ainda sem nota com espaço de edição ampliado (grande retângulo e nota pontilhados, como indicação provisória). Na segunda proposta, ao inserir a primeira nota, a sílaba volta à gravura normal. Não inventar notas reais para a prévia nem exportar as indicações de edição. Decidir entre as alternativas depois de testar a experiência de criação. |
| [ ] L22 | Player, licenças | Melhorar o timbre do player com uma voz simples que vocalize “oh”. Investigar uma voz do MuseScore ou alternativa open source, verificando a licença específica da amostra/banco de som, direitos de redistribuição, atribuição e compatibilidade com o Notker antes de incorporar qualquer áudio. O mantenedor se dispõe a gravar a própria voz, se necessário. Testar sustento, transposição, duração, pausas, latência e estabilidade da reprodução offline; manter fallback simples. |
| [ ] L23 | L22, roadmap futuro | Investigar síntese vocal com letra (sílabas reais, pronúncia latina e demais idiomas, melismas, duração e alturas). Não bloquear a 1.0 nem prometer um modelo ou tecnologia antes de avaliar licenças, qualidade, custo e funcionamento local. |

**L15 — diagnóstico de desempenho e concorrência.** O relato do mantenedor
é de travamentos durante o uso, inclusive numa máquina com Ryzen 7 e 32 GB
de RAM. Ainda não há causa demonstrada nem medição nesse equipamento.
Antes de reformular a arquitetura:

1. Reproduzir o problema na aplicação desktop, registrar SO/WebView, versão,
   documento, gesto, quantidade de pautas/NABC, uso de CPU e memória, perfil
   por thread e tempo entre quadros; distinguir congelamento da UI de
   lentidão pontual. Comparar peças curtas, longas e Triplex.
2. Medir separadamente parsing/projeção Rust, comunicação Tauri/serialização,
   distribuição e medição de texto, reatividade Vue, desenho/atualização SVG
   e pintura da WebView. Verificar trabalho repetido por clique/arrasto,
   invalidação de caches e bloqueio da thread principal.
3. Inventariar a concorrência já existente. Avaliar multithreading básico:
   levar cálculos pesados e independentes para workers ou tarefas Rust fora
   da UI, separar distribuição/renderização da lógica de interação e aplicar
   resultados por revisão, cancelando ou descartando os obsoletos. Manter o
   modelo musical Rust como fonte de verdade e operações/histórico atômicos;
   não introduzir um segundo modelo que possa divergir. Distinguir cálculo
   paralelizável de operações DOM/fontes que dependem da thread de UI.
4. Avaliar aceleração por GPU apenas se o perfil indicar gargalo de desenho
   ou pintura. Comparar custo da WebView/SVG com alternativas incrementais
   (cache, atualização localizada, virtualização de pautas e, se necessário,
   composição acelerada), sem pressupor a necessidade de reescrever o editor
   ou trocar a saída vetorial. Conferir hit testing, zoom e seleção.
5. Corrigir primeiro o maior gargalo comprovado, medir antes/depois no mesmo
   ambiente e manter testes de integridade e interação. Aceite: eliminar os
   congelamentos reproduzíveis, manter resposta durante tarefas pesadas e
   registrar ganho de latência e memória sem regressão na gravura/salvamento.

Pontos de entrada confirmados: `ui/preferences.ts`, `ui/WelcomeScreen.vue`,
`ui/SettingsDialog.vue`, `ui/App.vue` (registro `play.rhythm`,
`selectBar`, `replaceDivision`, `createSyllables`, `pickedNabcTarget`),
`src-tauri/src/files.rs` (`score_folder`), `ui/TextPanel.vue`,
`ui/markup.ts`, `ui/layout.ts`, `ui/Sheet.vue`, `render/src/svg.rs`,
`ui/usePlayback.ts` (player atualmente baseado em osciladores).

Verificar L17–L19 e L21 conforme tarefa 6, `npm run test:toolbar`,
`npm run test:drag`, `npm run test:docs` e os testes de texto/edição
aplicáveis; L20 conforme G1–G3, `test:render` e `test:print`; L22–L23
com regressões da reprodução, teste auditivo e documentação de licenças.
L15 exige medições no desktop, não apenas testes simulados.

Fórum/comunicados oficiais, canal YouTube e extensões/plugins/marketplace
também permanecem registrados em L4, L5 e L8, respectivamente. L8 continua
expressamente para depois da 1.0.

**Implementação L17–L19 (31/12).** `FirstRun` e `SettingsDialog`
reutilizam `InitialPreferences`: nome para saudação, nome de edição separado
e consentimento para gravar nos metadados de PDF/PNG/SVG. As instalações
novas guardam o código por padrão; escolhas existentes e autoria legada
são preservadas. O seletor nativo de pasta tem Documentos/Notker como
padrão e altera somente o destino sugerido para novos GABC/projetos,
sem mover arquivos. A flag `rhythmicInterpretationReady` retira o comando
do registro, da faixa e do player; o motor e as preferências continuam
disponíveis para desenvolvimento. A troca de divisão recaptura a barra pelo
grupo/ordinal na revisão nova (outra seleção, mudança de peça e histórico
continuam soltando a barra). O clique simples encaminha à paleta relevante
ou ao editor NABC, mantendo a escolha de recolher o painel e o modo Texto;
**Todas as ferramentas** restitui o catálogo. As claves e acidentes mantêm
as ferramentas existentes de inserção; a substituição direta de outros
controles e a revisão dos alvos textuais não fazem parte desta entrega.
O diagnóstico de L15 continua pendente.

**Verificação L17–L19:** passaram `npm run build`, `npm run test:toolbar`,
`npm run test:drag`, `npm run test:docs`, `cargo test -p notker-desktop`
(107 passaram, 4 ignorados) e `git diff --check`. O teste da interface
simula os seletores nativos e verifica pasta padrão, escolha/cancelamento,
reset, destino enviado ao Rust, autoria com e sem consentimento, opções
de código, comando rítmico ausente, seleção contextual e duas trocas
consecutivas da mesma barra. O Rust verifica pasta ausente e histórico de
trocas. Uma asserção nova do teste de menu referenciou o auxiliar de texto
antes de inicializá-lo; a correção foi seguida de teste completo aprovado.
O Vite mantém o aviso de tamanho dos chunks, e o simulador mantém o aviso
de quantidade de ouvintes de teclado. Falta testar a aparência em janela
nativa, a escolha real de pasta e a edição com mouse no desktop.

### Hinos e múltiplas estrofes — pós-1.0

Por decisão do mantenedor em 31/12/2026, esta frente fica para depois da
1.0, sem prazo definido; nenhuma destas tarefas condiciona o lançamento.
As funcionalidades de edição de hinos em GABC já disponíveis devem continuar
funcionando. A tarefa L13 (classificar hinos completos ou incompletos no
GregoBase) foi cancelada pelo mantenedor: a contagem de pautas já oferece
uma indicação suficiente para sua escolha.

| ID | Dependência | Entrega e verificação |
| --- | --- | --- |
| [ ] L11 | Editor e histórico | Permitir escolher um trecho que se repete nos hinos, numerar as estrofes e associar o texto digitado pelo usuário às sílabas. Sinalizar incompatibilidades antes de gravar. Preservar NABC, comentários e letra em GABC e projeto, com desfazer em uma ação. |
| [ ] L12 | L11 | Oferecer quatro apresentações das estrofes adicionais. Empilhar as letras sob a melodia, ocultar, mostrar como texto corrido ou expandir com a pauta repetida. Verificar reabertura, paginação e PDF, inclusive quando a última estrofe tem outra terminação. |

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
| L10 | L10a consulta implementada, aceite desktop pendente; L10b pós-1.0 | Integração Git local primeiro: detectar Git/repositório a partir do documento salvo, consultar estado, branch, histórico e diff do documento; autoria integrada à linha ativa do GABC. Inicialização/commit local só se houver tempo e mediante comando explícito, sem incluir arquivos alheios ou sobrescrever trabalho. L10b: sincronização remota, credenciais, branches, conflitos, revisão de contribuições e colaboração. |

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
literal da partitura; a consulta inicial usa `status --porcelain=v1` e branch
separada com `symbolic-ref`; não interpretar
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
| L6 (revisão) / L7 / L10a | 31/12/2026 · base 58098af com mudanças locais | Marcações agora ficam no próprio GABC (comentários reservados por marca), inclusive em documentos avulsos; migração de projetos v2 anteriores, desduplicação, sem mapa paralelo na gravação; botão compartilhado nas abas Início e Estudo. Exportações com origem incorporada recuperam marcas mesmo se não forem desenhadas; aviso no painel e manual. Testes `cargo test -p notker -p notker-render -p notker-desktop --locked --offline` (64 + 33 + 97, 9 ignorados e 1 doctest), `npm run build`, `npm run test:toolbar`, `npm run test:drag`, `npm run test:print`, `npm run test:docs` e `git diff --check` passaram. A primeira checagem do manual revisado acusou texto informativo em negrito tratado como rótulo; corrigido. Gregorio 6.1.0 gerou os mesmos comandos de gravura com e sem comentário de marcação (só o hash da peça mudou). Testes de cifra registrados em L7: `<alt>` nos dois renderizadores, diretiva por nota divergente, # cru falha em LuaLaTeX, Unicode com LM omite os acidentes, Pagella preserva todos, dois ALT na sílaba divergentes. O primeiro ensaio LuaLaTeX exigiu cache gravável e entrada explícita .gtex. L10a foi antecipado no planejamento sem iniciar integração ou alterar repositórios. | Falta validar a interação em janela desktop, incluindo barra em tamanho mínimo e reabertura de exportações reais na interface. Gregorio ignora, mas não desenha marcas. Ferramentas externas podem descartar comentários e metadados. A integração Git ainda não foi implementada. Não houve alteração de versão do aplicativo, commit ou publicação. |
| L7 · cifras em melismas | 31/12/2026 · base 58098af com mudanças locais | Cifra usa o ALT da sílaba na primeira nota e a diretiva da nota de destino nas demais. Gregorio 6.1.0 recusou parênteses crus na diretiva e aceitou o escape `$`. `npm run test:chords` passou com projeção, ordem de texto e glifos, visibilidade, SVG, PDF, transposição, inversão e GregorioTeX. `cargo test -p notker -p notker-desktop -p notker-render --locked --offline` passou (68 + 99 + 35, 9 ignorados e 1 doctest), incluindo reabertura de projeto com melisma e NABC. Passaram `npm run build`, `cargo build --release --locked --offline -p notker-desktop`, `npm run test:render` (175 desenhos), `test:toolbar`, `test:traducao`, `test:print`, `test:advanced`, `test:docs` e `git diff --check`. `npm run test:drag` passou após substituir uma asserção sobre o valor ausente no DOM simulado pela verificação do botão de remoção. | Persistem avisos do Vite sobre tamanho e importações e do Node sobre 11 ouvintes de teclado. |
| L7 · desktop | 31/12/2026 · Linux, WebKitWebDriver | A primeira tentativa foi bloqueada no socket local. Com acesso ao WebDriver e perfil temporário a 850 × 560, o clique duplo revelou a captura da ferramenta Mão na moderna e o deslocamento da barra na quadrada. Após correção, o binário de produção passou por inclusão na segunda nota, desfazer/refazer, gravação GABC, edição por clique duplo na moderna e remoção na quadrada com rubrica preservada. | Conferir PNG, impressão física e legibilidade de cifras longas em melismas densos perto da quebra de pauta. |
| L14 · PDF | 31/12/2026 · base 602685c com mudanças locais | Subconjuntos esparsos de fontes estáticas TrueType (incluindo dependências transitivas de glifos compostos) e CFF1 não CID-keyed (CharStrings, componentes StandardEncoding, sub-rotinas e offsets preservados), reconstrução SFNT/checksums, compressão Flate quando disponível, mapeamento original GID/CID e ToUnicode. `npm run test:print` compara com exportação anterior: criação 2.170.923 → 285.582 bytes, A4 2.238.040 → 354.312, Triplex 2.554.794 → 324.729; raster a 100 dpi e texto extraído idênticos, Poppler/Ghostscript sem erros. Amostra Triplex com anexo por `NOTKER_AMOSTRAS=... cargo test -p notker-desktop --locked --offline provenance::tests::samples_for_external_tools`, `pdfdetach`, `pdfinfo` e Ghostscript: dois anexos GABC, o primeiro comparado byte a byte ao original. `test:advanced`, `test:chords` e `test:nabc` passaram. | Mantém fonte integral para formatos não tratados, fontes variáveis, fontes que proíbem subconjuntos, CID-keyed e CFF Expert; o limite de redução depende da fonte e do suporte à CompressionStream na WebView. Não exige biblioteca ou executável externo durante a exportação. Falta confirmar leitores/fonte do sistema em plataformas adicionais. |
| L10a · Git | 31/12/2026 · base 602685c com mudanças locais | Comando `file.git` em Arquivo, Projeto e busca, diálogo PT/EN/IT. Consulta somente o caminho vinculado à revisão salva, via Git instalado, literal e sem shell; estado, branch/HEAD destacado, últimas 20 revisões e diffs do índice e do disco independentes. Limite de 256 KiB por consulta, desabilitado sem arquivo salvo. Teste em repositório temporário com nome contendo espaço/colchetes, outro arquivo alterado, branch sem commit, untracked, staged e unstaged, índice inalterado. Interface simulada verifica consulta, resultados, aviso de rascunho e bloqueio sem arquivo. Para aceite manual, foi criado localmente `git-demo/` (ignorado no Git principal), com quatro commits fictícios, branch revisao e exemplos de estado MM, limpo, ?? e !!. O exemplo visual Rust leu as quatro partituras sem erro; o aceite na janela continua pendente. | Sem inicialização, commit, alteração do índice, navegação entre revisões ou rede. Histórico do caminho atual (não segue renomeações); repositórios inacessíveis ou Git ausente têm estado explícito. Falta aceite real desktop e teste de Git ausente/conflitos na plataforma. |
| L16 · soltar arquivo | 31/12/2026 · base 602685c com mudanças locais | Tauri recebe caminho nativo Linux/macOS e usa o mesmo evento `incoming-file`, confirmação de rascunhos e abertura. Preserva arrastos internos; seleciona um arquivo de cada vez, rejeita pastas e tipos incompatíveis. WebView2 mantém DnD HTML5 via override Windows; fallback HTML File abre cópia editável, sem tentar escrever no original, limitado a 64 MiB. Também atende WebViews que entregarem só o File, priorizando o evento de caminho. `cargo test -p notker-desktop --locked --offline` 104 aprovados, 4 ignorados. `npm run test:drag` testa cancelamento, abertura, erro, cópia, Git e arrastos anteriores; `npm run build`, `test:toolbar`, `test:docs` e `git diff --check` passaram. A bateria final `cargo test --workspace --locked --offline` registrou 236 aprovados, 11 ignorados; a segunda regressão de arrasto verificou fallback sem caminho e prioridade nativa. | Primeira compilação do subconjunto apontou estreitamento TypeScript de CharStrings; corrigido. Teste de arrasto inicialmente acusou nome duplicado no script e depois múltiplas montagens simuladas ouvindo o mesmo drop; isolou-se a janela de teste. Avisos anteriores de Vite e ouvintes persistem. `dbus-run-session -- true` falhou com código 127 e bind de socket proibido; não foi possível confirmar o bug antigo com arrasto real do gerenciador de arquivos. Aceite nativo Linux/macOS/Windows e arrastos internos reais continuam pendentes em E1/E2. |

### Revisão solicitada em 31/12 — atalhos, autoria e composição de livretos

- **Atalhos — implementado, aceite desktop pendente.** O registro de ações
  alimenta configurações, busca e menus; captura teclas simples, combinações e
  funções; H ativa a Mão. Migra preferências antigas; ações indisponíveis
  continuam configuráveis, conflitos são rejeitados e entradas de arquivos
  recentes são excluídas por serem dinâmicas. O GABC e a edição nativa de texto
  conservam suas teclas contextuais. Ctrl+Shift+S guarda o formato atual,
  inclusive projeto. Teste de registro e simulação da configuração/execução,
  mão em campo de texto e usabilidade prévia.
- **L10a — autoria de linha implementada, aceite desktop pendente.** Git blame
  local com `--line-porcelain --contents -`, apenas o caminho do editor salvo,
  debounce e descarte de respostas antigas; linha sem commit indicada sem
  atribuição falsa. O painel integrado mostra autor, horário, hash e mensagem;
  diálogo de histórico inteiro continua disponível. Não se correlaciona GABC
  interno de .notker com as linhas do JSON. Teste real temporário verifica
  linha modificada, linha deslocada, autoria e índice intocado, e simulação
  do editor verifica exibição de autoria.
- **Composição de livreto — implementada, aceite desktop pendente.** Texto
  livre e JPEG local antes de uma pauta, apenas em intervalos existentes,
  com fronteira ancorada ao grupo musical, paginação sem sobreposição,
  texto selecionável e PDF vetorial para a música. .notker v3 guarda
  blocos por canto, com revisão atômica e assinatura estrutural; mover,
  duplicar e remover mantém a relação com o canto. Prévia pede revisão
  após mudança da música. Não é editor gráfico de páginas livres nem
  conteúdo de GABC, LaTeX, PNG/SVG isolados ou anexos de origem do PDF.
  A composição precisa ser guardada no projeto e depois o arquivo salvo.
  Teste A4/A5 extrai texto e JPEG com Poppler, valida com Ghostscript e
  confere ausência de sobreposição; teste Rust verifica conversão,
  reabertura, desfazer e movimentação. Teste simulado verifica a inclusão
  na prévia. Alvos manuais: seleção de imagem real, impressão, reabertura
  em Linux/Windows/macOS e legibilidade em diferentes capitulares.

- **Composição diretamente na partitura — implementada, aceite desktop
  pendente.** As ações compartilhadas `booklet.text` e `booklet.image`
  aparecem nas abas Início e Texto e no menu Inserir. A ferramenta destaca
  apenas as fronteiras de sistemas compatíveis com a capitular; clicar
  escolhe o intervalo e o painel lateral permite inserir, selecionar,
  redimensionar, editar e remover conteúdo. As alterações persistentes usam
  a mesma revisão atômica `project_booklet` (inclusive a conversão para
  .notker); o GABC permanece intacto. A prévia carrega os blocos da revisão
  atual, conservando a edição temporária própria da impressão, mas sem um
  segundo comando de persistência. A composição incompatível é sinalizada
  e pode ser removida pelo painel; a notação moderna e as saídas isoladas
  permanecem fora do escopo.

Verificação desta revisão: `cargo test -p notker -p notker-desktop --locked --offline`
(173 aprovados, 9 ignorados), `npm run build`, `test:toolbar`, `test:drag`,
`test:docs`, `test:print`, `test:advanced`, `test:editor`, `test:buscas`,
`test:traducao`, `test:nabc` e `git diff --check` passaram. As primeiras
verificações encontraram o parâmetro de fronteira não encaminhado a
`distribute`, um `Event.target` não gravável no teste de teclado e a chave
de tradução curta de Salvar como ausente; foram corrigidos e os testes
reexecutados. Uma compilação concorrente com o build do backend removeu
arquivos de `dist/`; a recompilação sequencial passou. Permanecem avisos do
Vite sobre tamanho de chunks e de ouvintes na simulação de múltiplas janelas.
Não houve teste visual em sessão desktop nesta revisão, nem commit, versão
do aplicativo ou publicação.

Verificação da composição no editor: `npm run build`,
`npm run test:toolbar`, `npm run test:drag` (inclusão de texto e imagem,
seleção, largura, remoção e carregamento da composição na prévia),
`npm run test:print` (incluindo fronteiras, índices de edição, ausência
de sobreposição e capitular no editor; PDF A4/A5 com Poppler/Ghostscript),
`npm run test:advanced`, `npm run test:traducao`, `npm run test:docs`
e `git diff --check` passaram. `cargo test -p notker -p notker-desktop
--locked --offline` passou (173 testes, 9 ignorados). A primeira
verificação de barras encontrou dois comandos com o mesmo ícone na aba
Texto; a troca por AlignLeft preserva a distinção de ícones. A primeira
verificação da documentação encontrou referências ao comando de guardar
da prévia, removido nesta revisão; o manual foi atualizado. Ambas foram
reexecutadas com sucesso. Permanecem os avisos anteriores sobre chunks
do Vite e ouvintes na simulação. Ainda é necessário verificar a seleção
do arquivo, os gestos, a legibilidade e a impressão na janela desktop
real; não houve publicação nem alteração de versão.


### L24 — Reformulação dos livretos integrada ao projeto

**Pendente; última prioridade opcional antes da 1.0.** Decisão do mantenedor
em 31/12/2026: se não houver tempo hábil, deixar para depois da 1.0.
O mantenedor relatou «loading error» ao inserir uma imagem na composição
atual. Não corrigir isoladamente neste momento, pois a arquitetura poderá
ser substituída. O erro não foi investigado nem reproduzido nesta intervenção.

O objetivo é tratar o livreto como um documento que contém partituras,
textos e imagens, em vez de apenas associar blocos editoriais às pautas
de cada canto. A proposta a avaliar é:

- **HTML + CSS como formato principal**, favorecendo liberdade tipográfica
  e de diagramação; Markdown como opção simplificada de autoria, não como
  limitação estrutural. Comparar alternativas antes de fixar o formato.
- Integrar ao projeto um documento editorial (por exemplo, `index.html`),
  estilos, imagens e referências estáveis aos cantos GABC independentes.
  O modelo musical Rust continua sendo a fonte de verdade da música; SVG
  é uma projeção, não uma segunda partitura editável.
- Proporcionar edição visual de elementos estruturados (texto, imagens,
  rubricas, partituras, colunas, quebras) e edição direta do código para
  personalização avançada. Não exigir que o editor visual manipule qualquer
  HTML/CSS arbitrário na primeira entrega.
- Separar a escolha do formato de autoria da escolha do motor de
  diagramação. A conversão Markdown → HTML não elimina diferenças entre
  os WebViews nativos de Linux, Windows e macOS. Investigar primeiro
  motores de composição HTML/CSS voltados à impressão: WeasyPrint,
  Vivliostyle, Paged.js, Chromium Headless ou outras alternativas
  pertinentes, comparando licenças, empacotamento, consistência,
  desempenho, manutenção e funcionamento offline. Nenhum motor foi
  escolhido ainda.
- Avaliar paginação A4/A5, distribuição de sistemas em várias páginas,
  capitulares, NABC, colunas, cabeçalhos, rodapés, imagens, fontes
  personalizadas/subconjuntos, SVG vetorial, GABC incorporado em PDF e
  equivalência entre prévia e impressão. Comparar as mesmas amostras
  nos três sistemas operacionais com versões e fontes controladas.
- Bloquear JavaScript arbitrário nos documentos de projeto, isolar a
  renderização das permissões Tauri/IPC, sanitizar HTML/SVG e limitar o
  acesso a recursos locais permitidos; bloquear recursos remotos por
  padrão. Extensões executáveis ficam fora deste escopo.
- Preservar a abertura dos projetos existentes, a composição v3 até haver
  migração segura, histórico, salvamento e exportações. Não alterar o
  formato .notker nem acrescentar dependências antes de demonstrar a
  necessidade e viabilidade.

**Ordem e aceite:** protótipo independente com amostras originais;
comparação de motores; decisão de arquitetura; implementação incremental;
regressões de edição, reabertura, paginação, exportação e validação desktop.
Se a investigação ou a implementação ameaçar o congelamento ou a
publicação, adiar toda a frente L24 para depois da 1.0.

Registro: somente planejamento atualizado; não houve mudança de código,
correção da imagem ou decisão definitiva sobre o motor.
