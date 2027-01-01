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
(soltar arquivos), antes de retomar L15. L7a foi adiada em 01/01. Registrar o aceite de cada
frente com exemplos locais autorizados, sem distribuir cópias de cantos de terceiros.

| ID | Dependência | Entrega e verificação |
| --- | --- | --- |
| [ ] L7a | L7, cifras por nota | Implementado, mas adiado e oculto (01/01). Preservar **Tocar cifras**, volume e motor experimental no código; reativar somente após validação auditiva. Usar somente as cifras escritas, respeitar inversões, extensões, transposição, pausas e troca no meio de um melisma. Testar início no meio de uma seleção, parada e ausência de cifras. |
| [x] L14 | Exportador vetorial | Incorporar subconjuntos de fontes TrueType e CFF com os glifos compostos, preservando mapa Unicode, caracteres privados, licenças e GABC incorporado. Comparar tamanho, texto extraído e imagem das mesmas páginas com e sem subconjunto. |
| [ ] L15 | E1 | **Prioridade de estabilidade:** gargalos de atualização Vue, inicialização e seleção corrigidos e medidos em ensaios locais; ainda investigar o travamento relatado pelo mantenedor em laptop Ryzen 7 com 32 GB de RAM. Medir abertura, paginação, zoom, seleção, arrasto, digitação e exportação no desktop com peças curtas, longas e Triplex. Registrar mediana, p95, quadros perdidos, memória, CPU/GPU, tempo na thread da UI e na distribuição/atualização do SVG. Separar medição de otimização; avaliar paralelização e GPU conforme a subseção abaixo, mantendo precisão de clique, fontes e saída vetorial. |
| [ ] L16 | E2 | Implementado; aceite desktop pendente. Encaminhar arquivos externos pelo fluxo de abertura com confirmação de rascunhos. Conferir vários arquivos, cancelamento, tipos incompatíveis e arrastos internos no desktop. |

**Estado das mudanças menores.** Nova partitura oferece criação em branco,
GregoBase ou referência. O seletor nativo aceita PDF e imagens, o salvamento
sugere Documentos/Notker. A prévia de
impressão inclui Estilo. A troca de divisão usa o histórico do editor. O painel
filtra a seleção e a busca em código destaca as notas correspondentes. O
GregoBase filtra tipo e NABC e mostra a contagem de pautas. A elisão tradicional
usa itálico reduzido e exclui as vogais elididas do centro cantado; a sintaxe
de ligaduras do Gregorio 6.2.0 também é renderizada (L20). Falta aceite desktop com mouse,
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
| [ ] L19b | L19a, tarefa 6 das barras | Encaminhamento contextual implementado também para textos, sinais escritos, capitular e marcas anexas; conclusão da revisão funcional, com aceite desktop pendente. Tornar o painel lateral contextual ao elemento selecionado, tanto quanto possível mostrando primeiro somente as propriedades e ações relevantes. Clicar em uma nota/neuma quadrado abre seus controles; em neuma NABC abre o próprio neuma e sua família; em clave abre os controles de clave; em uma divisão abre os tipos de barra. Aplicar a mesma regra aos demais elementos selecionáveis. Reutilizar o painel e os comandos já existentes, sem um segundo menu concorrente; testar mudança de seleção, seleção múltipla, inserção versus edição, e preservação da navegação manual. |
| [ ] L20 | G1–G3 | Implementado (01/01); aceite desktop pendente. Suporte a `~`, `<sp>ut</sp>`, `<sp>ot</sp>`, `<sp>dt</sp>`, til matemático e escolha do tipo de ligadura. Corrigidos largura e alinhamento de `<e>…</e>`, com exercício original comparado aos dois renderizadores, WASM e PDF. Preservados GABC e índices musicais. |
| [ ] L22 | Player, licenças | Implementado, mas adiado e oculto (01/01). Player simples restaurado, com audição por seleção. Motor experimental com duas gravações de vogal “o” do VocalSet (CC BY 4.0), órgão flautado, volume ajustável, legato e repercussão preservado em módulo separado e testável. Não bloquear a 1.0. Conferir naturalidade da vogal, equilíbrio, latência e estabilidade na janela real. |
| [ ] L23 | L22, roadmap futuro | Investigar síntese vocal com letra (sílabas reais, pronúncia latina e demais idiomas, melismas, duração e alturas). Não bloquear a 1.0 nem prometer um modelo ou tecnologia antes de avaliar licenças, qualidade, custo e funcionamento local. |

**L19b — revisão contextual e claves (01/01).** A seleção de um sinal
escrito permite sua substituição no lugar, mantendo grupo e ordinal após
a nova revisão. As setas ↑/↓ e a escolha da linha no painel movem a clave,
sem alterar as posições gráficas das notas; os limites da pauta são
validados no Rust. O Gregorio 6.2.0 local aceita dó e fá com ou sem bemol
em todas as linhas existentes, incluindo f1; rejeita f5 em quatro linhas,
c0 e c6. A grafia inválida é preservada como evento opaco, sem produzir
uma nota espúria. A posição do bemol de fá segue o si superior nas linhas
1–2 e o inferior nas demais, com reserva vertical comum aos renderizadores.
O painel usa os mesmos comandos registrados para textos, cifras, comentários,
marcas anexas e capitular; esta passa a selecionar no clique simples e abre
o editor existente pela ação contextual ou clique duplo. Quebras e acidentes
são substituídos sem ativar outra ferramenta, custos permitem escolher outra
forma. Acesso aos demais símbolos continua explícito por Todas as ferramentas.
A revisão não altera o formato de arquivo nem a arquitetura dos diálogos.

Verificação L19b: a matriz do Gregorio 6.2.0 em target/ testou claves
com e sem bemol nas linhas 1–5 em pautas de 2–5 linhas; o compilador
confirmou f1/fb1 e recusou c0/c6/f5 na pauta padrão. Os novos testes
Rust cobrem a matriz, a grafia opaca, substituições sucessivas, validade,
histórico e preservação NABC. A regressão simulada em tests/drag.mjs
cobre setas, limites, seletor de linha, troca de tipo, clave interna,
acidente, quebra, seleção de texto e capitular. Passaram
`cargo test --workspace --locked --offline` (249 aprovados, incluindo
doctest; 12 ignorados), `npm run build`, `test:toolbar`, `test:docs`,
`test:traducao`, `test:editor`, `test:drag`, `test:render` (189 desenhos,
33482 primitivas, também WASM), `test:print`, `test:buscas`, `test:nabc`,
`test:advanced` e `git diff --check`. O build otimizado
`cargo build --release -p notker-desktop --locked --offline` passou
(44,31 s), atualizando target/release/notker-desktop. Permanecem os avisos
de chunks do Vite e de ouvintes do simulador. A sessão virtual isolada
continua indisponível (`dbus-run-session -- true`: diretório somente
leitura e bind do socket proibido); aceites visuais/manuais de L19 e da
tarefa 6 ainda pendentes. Não houve alteração de versão, commit ou publicação.

**L20 — elisões e ligaduras (01/01).** A versão 6.2.0 do Gregorio introduziu
`~` e os três símbolos explícitos, não substituiu a elisão latina `<e>`.
O exercício original em `tests/elisoes.gabc` confirma a diferença entre o
atalho (caractere separador na procura da vogal) e os símbolos explícitos
(ignorados nessa procura). Os arcos são vetores em ambos os renderizadores,
também na pauta moderna, com avanço de 0,2 em e largura de 0,7 em
inspirados nas dimensões do Gregorio; a geometria é própria, não idêntica ao
glifo matemático do TeX. O estilo `lyricTie` segue o armazenamento de
aparência e a exportação LaTeX. A letra inteira preserva o `~` de espaço
já usado na interface e distingue as ligaduras por símbolos.
A comparação visual usou o executável 6.2.0 em `target/` e as macros
locais da mesma versão; as fontes musicais instaladas são 6.1.0, portanto
o aviso de versão foi permitido apenas numa cópia temporária das macros.
O teste não modifica TeX Live nem as referências. Passaram
`cargo test -p notker -p notker-render --locked --offline`,
`npm run test:render` (182 desenhos, 33.080 primitivas, também em WASM),
`npm run test:print`, `npm run test:editor`, `npm run test:traducao`,
`npm run test:drag`, `npm run test:performance` (250 comparações de
diagramação incremental), `npm run test:docs`, `npm run build` e
`git diff --check`. Os PDFs temporários estão em `target/elisoes/` (referência)
e `target/print/elisoes-undertie.pdf`/`elisoes-doubletie.pdf` (Notker).
A primeira tentativa de LuaLaTeX falhou pelo cache sem permissão de
escrita; a segunda detectou a diferença na versão das fontes, resolvida
somente no ambiente de teste temporário descrito acima. A aceitação na
janela desktop, com mouse e impressão física, permanece pendente.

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

**L15 — primeiro diagnóstico e otimização localizada (31/12, base
`fff465d`).** Estado: implementado e verificado em simulação; aceite desktop
pendente. Em `ui/Sheet.vue`, cada alteração do destaque de nota reconstruía
os VNodes de todas as pautas. A projeção já distribuída agora é indexada
por nota, grupo e transcrição; `v-memo` preserva as pautas não afetadas
pela seleção, pelo ponteiro ou pelas prévias de gestos. O estilo, idioma,
revisão, modo e mudanças globais continuam invalidando as pautas conforme
necessário. Não altera modelo musical, histórico, geometria ou saída
vetorial. `App.vue` não passa uma nova lista vazia de marcas a cada
atualização quando a camada do maestro está oculta.

Ensaio reproduzível: `npm run test:performance` gera três GABC sintéticos
originais em `target/performance/`, projeta-os com Rust e mede a montagem
e 45 atualizações de ponteiro e de seleção da mesma folha Vue, com DOM e
canvas simulados, após aquecimento. Fedora 45, Ryzen 7 5825U, 16 CPUs
lógicas, 30 GiB de RAM reportados pelo sistema, Node 22.23.4,
WebKitGTK instalado 2.54.5 (não utilizado pelo ensaio). Valores em ms,
mediana / p95, antes e última execução depois:

| Exercício | Notas / pautas | Ponteiro antes → depois | Seleção antes → depois |
| --- | --- | --- | --- |
| Curto | 48 / 1 | 1,70 / 3,34 → 1,85 / 4,23 | 1,65 / 2,95 → 1,87 / 3,42 |
| Longo | 1.200 / 18 | 48,88 / 54,10 → 2,78 / 6,67 | 47,06 / 55,49 → 2,52 / 6,99 |
| Triplex | 1.200 / 21 | 49,49 / 61,94 → 5,50 / 8,87 | 41,56 / 47,39 → 3,12 / 9,76 |

A montagem inicial variou (curto 58,65 → 62,34 ms; longo 170,92 →
201,17 ms; Triplex 208,08 → 255,31 ms); não há ganho demonstrado nessa
etapa. Os números são ilustrativos da camada Vue, não latência de tela,
FPS, tempo de IPC, pintura WebKit, GPU ou memória do aplicativo. A primeira
execução após a alteração também mostrou ganho no ponteiro/seleção das
peças longas (medianas 2,47/2,56 e 3,56/2,53 ms). O teste verifica
destaques em pautas distintas, seleção múltipla, intervalo, busca, zoom,
modo de exportação sem alvos de edição e que uma interação local não
atualize mais de duas pautas. Não impõe limite de tempo dependente de
hardware.

Verificação: passaram `npm run build`, `npm run test:performance`,
`npm run test:drag`, `npm run test:print`, `npm run test:render`
(175 desenhos e 32.493 primitivas, também em WASM), `npm run test:toolbar`,
`npm run test:docs` e `git diff --check`. No preparo, a chamada Node
síncrona a cargo retornou EPERM apesar de produzir a projeção; a chamada
assíncrona passou. O primeiro teste de inspeção tentou montar um Teleport
e medir CTM não simulados; foi substituído por verificação de entrada e
saída do modo de exportação, com a inspeção exercitada no teste existente
de arrasto. Avisos prévios sobre chunks do Vite e ouvintes de teclado
permanecem. `dbus-run-session -- true` falhou por diretório somente
leitura e bind de socket proibido; não houve captura de perfil nativo.

**L15 — segunda intervenção, inicialização e seleção (31/12).**
Estado: implementado e verificado no build e nos testes simulados;
aceite desktop permanece pendente.

- O build carregava as 15 fontes autocontidas como Base64 no módulo
  inicial, além dos recursos usados pela WebView. Em `ui/fontData.ts`,
  cada fonte passa a ser um módulo local importado sob demanda, com
  cache e deduplicação de requisições concorrentes. SVG/PNG aguardam
  somente as fontes do estilo e das camadas presentes; PDF identifica
  famílias dos textos e carrega também os dois fallbacks. Preserva a
  incorporação vetorial, os subconjuntos, fontes do sistema e o Junicode
  de fallback. A consulta de disponibilidade não carrega fontes nem pede
  ao Rust as que já são distribuídas. Não há rede externa, mudança de
  CSP, dependência ou formato.
- `withoutAttached` em `ui/selection.ts` repetia busca linear em todas
  as chaves para cada sinal, e `between` repetia a busca dos grupos para
  cada nota. Constrói-se um Set/Map por operação quando necessário;
  preservam-se ordem, seleção mista, camadas NABC, índices, sinais órfãos
  e comportamento da borracha. `useMarquee.ts` evita recalcular o
  retângulo quando não mudou e compara a seleção diretamente, sem
  concatenar todas as chaves a cada movimento.

Antes/depois do build de produção: JavaScript inicial de 13.466.828 para
1.032.596 bytes (redução de 92,3%; gzip de 3.339.105 para
295.479 bytes). `npm run test:startup` verifica ausência de Base64 de
fontes nos scripts iniciais e a existência de todos os 15 módulos locais.
O tamanho total do `dist/` permanece próximo de 26,4 MB; a alteração
reduz o carregamento inicial, não o tamanho dos instaladores. A
primeira exportação passa a carregar seus módulos; não foi medido o
tempo de abertura da janela ou da primeira exportação nativa.

`npm run test:performance` também executa `tests/selection-performance.mjs`.
Ensaio sintético isolado da seleção, com quatro marcas por nota, nove
amostras após aquecimento. Mediana / máximo em ms:

| Notas / chaves | Filtrar sinais anexos antes → depois | Intervalo misto antes → depois |
| --- | --- | --- |
| 1.200 / 6.000 | 12,22 / 15,47 → 3,65 / 5,42 | 8,97 / 10,86 → 3,60 / 4,24 |
| 6.000 / 30.000 | 183,92 / 188,24 → 13,12 / 15,89 | 166,95 / 177,14 → 13,13 / 15,29 |

São tempos dos algoritmos em Node, não da captura do ponteiro ou do DOM
real. Variam com carga da CPU. O teste verifica resultado e ordem,
seleções de tipo misto, camadas NABC, duplicatas, marcas sem nota,
seleção inválida e limita estruturalmente as leituras das listas,
sem limite absoluto de tempo dependente de hardware. A coleta inicial
de retângulos SVG com `getBoundingClientRect` continua pendente de
medição real.

Verificação: passaram `npm run build`, `npm run test:startup`,
`npm run test:performance`, `npm run test:traducao`, `npm run test:drag`,
`npm run test:print`, `npm run test:chords`, `npm run test:render`
(175 desenhos e 32.493 primitivas, também em WASM),
`npm run test:advanced`, `npm run test:toolbar`, `npm run test:docs`
e `git diff --check`.
Os avisos anteriores sobre chunks e ouvintes de teclado permanecem.
O teste de impressão verifica também o carregamento seletivo, o cache,
requisições simultâneas de fonte e a atribuição de uma fonte do sistema.
A tentativa de sessão D-Bus voltou a falhar por restrições de diretório
e socket, impedindo a medição da janela desktop neste ambiente.

**L15 — terceira intervenção, diagramação incremental (31/12).**
Estado: três etapas implementadas e verificadas no build, na diagramação
integral e na integração simulada; aceite desktop pendente.

- Cache de geometria por grupo, limitado à última revisão de cada folha.
  Os moldes não recebem a justificação, o posicionamento vertical nem o
  custos. Compara-se o conteúdo projetado pelo Rust, incluindo índices,
  e reatam-se os símbolos à revisão atual. Mudanças de gravura, papel,
  modo de inserção, tradição NABC e fontes invalidam o contexto. A detecção
  de tradição reutiliza a validade dos códigos nas tabelas estáticas.
- `append` separa a posição vertical absoluta da geometria interna de
  cada sistema, inclusive quando uma edição muda a altura de uma pauta.
  A progressão vertical preserva a ordem das operações numéricas.
- Checkpoints de pauta fora da capitular registram a clave, as marcas
  de texto abertas e o arco pendente. Retoma-se o prefixo antes das
  dependências de antecipação (dois grupos e regiões de quebra protegida).
  O sufixo só é reaproveitado se a fronteira, o estado e toda a entrada
  restante coincidirem, inclusive as restrições de quebra. Uma mudança
  de índices por inserção/exclusão pode impedir a convergência. O custos
  é recalculado para trás sobre todas as pautas da revisão atual.

O fluxo sem cache continua disponível para impressão/exportação e para
servir de oráculo. `tests/layout-performance.mjs` compara exatamente 250
resultados completos (incluindo coordenadas, quebras, justificação,
tradução, capital, arcos, claves, custos e comentários), além de conferir
identidade de notas e controles da revisão atual. Inclui inserção, exclusão,
desfazer/refazer, mudança de fonte/papel e regiões protegidas. As duas
peças grandes são exercícios originais projetados pelo Rust; os casos
menores são os exemplos e fixtures de regressão existentes.

Ensaio de cálculo em Node, canvas simulado, mediana de 12 amostras após
três de aquecimento (mesma implementação, sem cache / com cache):

| Notação (1.200 notas) | Edição local (ms) | Refluxo até o final (ms) | Pautas recalculadas na edição local |
| --- | --- | --- | --- |
| Quadrada | 7,26 → 3,13 | 7,36 → 3,98 | 1 de 18 |
| Triplex | 12,26 → 3,65 | 12,50 → 4,63 | 2 de 21 |

Na edição de largura sem convergência, 11 de 19 pautas quadradas e 12 de
21 pautas Triplex foram redistribuídas no último ensaio, mas só um grupo
precisou ter sua geometria reconstruída em cada caso. A comparação é
de cálculo, não de tempo de tela: ainda há uma leitura linear da projeção,
religação dos símbolos e cálculo do custos. A interface já tinha o SVG em
grupos traduzidos por pauta, mas seus VNodes ainda são invalidados na troca
de revisão, preservando os handlers de edição atuais. Não houve mudança
de contrato IPC, virtualização, GPU ou paralelismo. A ocupação de memória
do cache e a latência na WebView precisam de perfil real.

`tests/performance.mjs` agora também substitui a projeção inteira da folha
Vue em 12 edições/desfazeres alternados, verificando coordenadas, seleção
e alvos de edição após cada revisão. Mediana / p95 de 10 amostras após
duas de aquecimento: 38,95 / 52,07 ms (quadrada), 55,55 / 65,69 ms
(Triplex), incluindo a atualização dos VNodes e DOM simulado. Uma
execução do bundle anterior mediu 61,27 / 96,10 e 99,43 / 135,31 ms,
mas a montagem e o hover também variaram substancialmente entre as
execuções; esses números não isolam o efeito da otimização nem medem
pintura nativa. A comparação isolada da diagramação acima é mais adequada.

Verificação: passaram `npm run build`, `npm run test:startup`,
`npm run test:performance` (incluindo as 250 comparações integrais),
`npm run test:drag`, `npm run test:render` (175 desenhos, 32.493 primitivas,
também WASM), `npm run test:print`, `npm run test:advanced`,
`npm run test:chords`, `npm run test:nabc`, `npm run test:traducao`,
`npm run test:docs` e `git diff --check`. O ensaio de revisões Vue foi
executado novamente após estender a quantidade de amostras. Mantêm-se
os avisos de chunks do Vite e de ouvintes do Node. Não foi possível
iniciar sessão gráfica: `dbus-run-session -- true` falhou novamente
por diretório somente leitura e socket proibido.

**L15 — quarta intervenção, SVG, IPC e índice espacial (31/12).**
Estado: implementado e verificado no build, testes Rust e integração
simulada; aceite desktop pendente.

- `layout.ts` atribui identidade visual leve às pautas de checkpoint
  reaproveitadas, apenas quando os custos internos/finais e comentários
  permanecem iguais. `Sheet.vue` usa essa identidade, altura absoluta,
  gravura e estados de interação no `v-memo`, sem invalidar todo o SVG
  só porque chegou uma nova projeção ou uma lista de marcas idêntica.
  Uma pauta deslocada verticalmente ainda precisa atualizar seus VNodes.
  Os callbacks de barras/quebras resolvem grupo e ordinal para o símbolo
  da revisão atual; os gestos de NABC resolvem o campo atual por segmento
  e camada. Índices de controles e marcas do maestro evitam buscas repetidas.
- `edit_note` pode receber `baseRevision` e devolver um intervalo de grupos
  projetados (`patch`) com revisão e peça, preservando os metadados de View.
  O Rust compara as projeções reais, não supõe que só uma nota mudou.
  O histórico e o modelo musical não mudam. Uma base obsoleta é recusada
  sem editar e recebe a projeção integral; uma mudança fora dos grupos
  ou um intervalo quase integral numa peça só também usa a resposta integral.
  `pagePatch.ts` valida e aplica o intervalo à projeção derivada em memória;
  falha de encaixe pede `editor_view` integral. Clientes sem base e os
  demais comandos continuam usando View integral. Não há mudança de formato
  de arquivo. Neste estágio ainda se calculam a projeção anterior da peça
  e o View novo no Rust: a redução medida é de bytes transmitidos, não
  de CPU nativa ou latência total de IPC.
- `spatial.ts` indexa intervalos verticais sobrepostos mantendo a ordem
  original da partitura. `useNoteDrag.ts` consulta as pautas candidatas
  pela geometria e conserva as tolerâncias/empates anteriores; o índice
  é descartável com a folha e independe do zoom. `useMarquee.ts` constrói
  um índice das caixas no início de cada gesto e consulta só as candidatas
  do retângulo. Quando ele abrange toda a altura, usa a lista original.
  Ainda é necessário medir as caixas iniciais do DOM em sessão gráfica.

Medições em exercícios originais e projeções simuladas:

| Operação | Antes | Depois |
| --- | --- | --- |
| Edição local, quadrada, 1.200 notas (mediana Vue/DOM simulado) | 38,95 ms | 30,90 ms |
| Edição local, Triplex, 1.200 notas (mediana Vue/DOM simulado) | 55,55 ms | 34,98 ms |
| IPC edição de altura, 1.200 notas (JSON Rust) | 515.316 bytes | 1.119 bytes |
| IPC inserção no meio (renumeração de notas) | 515.716 bytes | 258.382 bytes |
| Consulta local, 30.001 caixas (mediana de 9 rodadas, 200 consultas por rodada) | 0,2931 ms | 0,0144 ms |

As medidas Vue são de execuções separadas, sensíveis à carga da máquina;
uma revisão idêntica de 18/21 pautas não atualizou atributos de nenhuma
pauta. O índice foi comparado com busca linear, incluindo limites de zoom,
empates, caixas que se sobrepõem e um retângulo integral. O custo da
construção do índice e da medição DOM não entra no tempo de consulta.
Ainda não foram medidos pintura, GPU, memória e IPC na WebView nativa.

Verificação: passaram `npm run build`, `npm run test:startup`,
`cargo test -p notker-desktop --locked --offline`, `npm run test:performance`,
`npm run test:drag` (inclusive edição com patch na criação de peça),
`npm run test:render` (175 desenhos, 32.493 primitivas, também WASM),
`npm run test:print`, `npm run test:advanced` e `npm run test:docs`.
Depois da bateria, testes direcionados adicionais de patch em coleção,
fallback por metadados, callback de barra após nova projeção e prévia NABC
em pauta reaproveitada passaram. A sessão D-Bus continua bloqueada por
diretório somente leitura e socket proibido. Os avisos prévios do Vite
e Node não foram ocultados.

**L15 — quinta intervenção, concorrência na edição (31/12).**
Estado: implementado; verificado em Rust e integração simulada, aceite
desktop pendente. Sem dependências, formatos ou versões novos.

- `edit_note` e `preview_step` passaram para o runtime assíncrono do
  Tauri com `spawn_blocking`. A edição ainda valida e publica atomicamente
  sob o mutex do editor. A resposta captura as duas revisões imutáveis
  compartilhadas (`Arc`), número de revisão e estados de histórico; termina
  a projeção fora do mutex. A prévia de arrasto continua somente leitura.
- A resposta compacta não projeta mais as outras peças da coleção.
  `PagePatch::between` compara a peça antes/depois inteira, incluindo
  contexto de glifos, alturas e renumeração. Preserva os retornos integrais
  para metadados diferentes, base obsoleta, cliente sem base ou intervalo
  quase integral em peça única; neste último caso reaproveita a página
  nova já calculada. A projeção completa dos demais comandos não mudou.
- Com pelo menos 512 grupos na peça e mais de um núcleo disponível,
  calcula as projeções antiga e nova em paralelo (duas threads no máximo
  por edição, com retorno serial se não puder criar a segunda).
  Peças pequenas fazem os dois cálculos na mesma thread auxiliar. O limiar
  inicial é heurístico; a medição abaixo mostra que, em peças pequenas, o
  custo de criar a thread pode superar o benefício.
- `useNoteDrag.ts` limita a uma prévia pendente por folha; durante a
  chamada, não dispara outras para posições intermediárias. A última
  altura solicitada é projetada quando a chamada termina; resultados
  obsoletos são descartados. Esc, cancelamento e mudança de documento
  não disparam a prévia que aguardava. Reutiliza a cache do gesto.
- `maestro_views` não calcula assinatura nem contagem de notas em peças
  sem marcações. O estado das marcações e blocos editoriais continua
  incluído a partir da revisão capturada.

Ensaio Rust `cargo test --release -p notker-desktop --locked --offline
projection_pair_benchmark -- --ignored --nocapture`: mediana de nove
rodadas de cinco operações com exercícios originais em projetos válidos.
O caminho anterior é reproduzido projetando a peça antiga e todo o
documento novo; a comparação é exclusivamente da construção/descarte
dessas projeções, sem edição, serialização, IPC, pintura nem latência
total. As projeções seriais e paralelas foram comparadas por igualdade.

| Projeto | Antes (integral) | Só a peça, serial | Só a peça, paralelo |
| --- | ---: | ---: | ---: |
| 128 notas | 0,129 ms | 0,118 ms | 0,185 ms |
| 1.200 notas | 1,879 ms | 1,811 ms | 1,306 ms |
| 4.800 notas | 9,272 ms | 8,607 ms | 5,896 ms |
| 12 peças × 1.200 notas | 14,620 ms | 0,912 ms | 0,830 ms |

O ganho da coleção se deve principalmente à eliminação do trabalho, não
ao multithreading. O ensaio foi repetido também em debug; as duas
execuções release confirmam a direção dos resultados, com variação
de carga. Não se trata de ganho de FPS nem de tempo total por clique.

Verificação: passaram os testes de `notker`, `notker-desktop` (110
passaram, 5 ignorados, incluindo o benchmark executado separadamente) e
`notker-render` com `--locked --offline`, `npm run build`,
`npm run test:startup`, `npm run test:performance` (250 comparações
integrais), `npm run test:drag`, `npm run test:render` (175 desenhos,
32.493 primitivas, também em WASM) e `npm run test:docs`. Testes de regressão
comparam o patch reconstruído com a projeção integral, verificam a
resposta capturada mesmo depois de desfazer, falhas atômicas,
metadados e o coalescimento de prévias. A tentativa de nova sessão
D-Bus continua bloqueada por diretório somente leitura e socket proibido.
Os avisos do Vite e Node permanecem.

**L15 — sexta intervenção, navegação com Mão/Zoom e trackpad (31/12).**
O mantenedor informou que a seleção melhorou, mas ainda sente lentidão
ao mover rapidamente a folha e ampliar/reduzir com o trackpad. Por isso
esta intervenção precede o Web Worker de diagramação: mover e ampliar
não deveriam redistribuir a música; o custo está no caminho de vista,
DOM/SVG, eventos e pintura. Não se afirma que esse seja o único gargalo
sem medir a janela real.

- `viewportRows.ts` mantém uma janela de pautas do SVG, calculada pela
  matriz atual e pela altura do contêiner rolável, com margem extra e
  histerese. O scroll e o redimensionamento agendam no máximo uma
  consulta por quadro. `Sheet.vue` usa os índices absolutos das pautas
  e mantém a pauta de seleção atual mesmo distante da janela para
  preservar o acompanhamento por `scrollIntoView`. A distribuição,
  altura da folha, cabeçalhos e capitular continuam integrais.
  A janela só vale para Mão/Zoom em peças com mais de seis pautas;
  seleção/edição, inspeção, impressão/exportação, livretos com blocos
  e marcações livres do maestro usam o SVG integral. Se não houver
  viewport ou matriz válidos, também usa o SVG integral.
- `viewTools.ts` agrupa os movimentos de mão por `requestAnimationFrame`,
  usa a última posição absoluta do ponteiro e aplica o último
  deslocamento antes de liberar a captura. Não perde o soltar entre quadros.
- Na vista Mão/Zoom da partitura quadrada/NABC, a pinça (inclusive
  Ctrl+roda) atualiza somente uma variável CSS para a largura do SVG,
  mantém a âncora no ponteiro e atualiza o viewport. Ao fim do gesto,
  confirma o zoom no estado Vue e retira a variável, sem uma mudança
  visual de tamanho. O percentual mostrado também é confirmado ao fim;
  outras superfícies e a edição conservam o zoom reativo. Troca de modo,
  documento/superfície, clique e perda de foco concluem o gesto.
  O GTK passa a enviar fim/cancelamento da pinça além de início e escala;
  a roda confirma após 180 ms sem eventos. Não muda a escala musical
  nem o arquivo. Ainda há layout/pintura do SVG ao alterar largura:
  a redução de nós e a retirada da atualização Vue de cada quadro
  não são uma promessa de aceleração por GPU.

Ensaio de Vue/DOM simulado (1.200 notas, viewport de 470 px, zoom inicial
125% e final 250%; inclui nós de texto/comentário do renderizador de teste):

| Peça | SVG integral | Vista inicial Mão | Em zoom maior |
| --- | ---: | ---: | ---: |
| Quadrada, 18 pautas | 52.009 nós | 20.542 nós, 7 pautas | 11.707 nós |
| Triplex, 21 pautas | 62.872 nós | 18.651 nós, 6 pautas | 9.228 nós |

O ensaio saltou entre o começo, meio e fim, confirmou todas as pautas
visíveis, seleção preservada fora da janela, exportação integral e
restauração exata das posições/chaves editáveis. O teste isolado compara
500 vistas com alturas variáveis e comprova que 120 movimentos antes de
um quadro resultam em uma rolagem, com a posição final exata ao soltar.
O zoom provisório mantém a âncora com arredondamento de até um pixel e
é confirmado ao voltar à seleção. Ainda não se mediram FPS, quadros
perdidos nem memória da WebView; D-Bus segue bloqueado no ambiente.

Verificação: `cargo test -p notker-desktop --locked --offline` (110
passaram, 5 ignorados), `npm run build`, `npm run test:startup`,
`npm run test:drag`, `npm run test:performance` (250 comparações
de diagramação, janela de navegação e índices), teste espacial estendido
`node tests/spatial-performance.mjs`, `npm run test:render` (175 desenhos
e 32.493 primitivas, também WASM), `npm run test:print`,
`npm run test:docs` e `git diff --check`. A pinça GTK compilou, mas
não foi exercitada no ambiente gráfico nativo. Mantêm-se os avisos
preexistentes do Vite e Node.

**L15 — sétima intervenção, composição gráfica em Mão/Zoom (31/12).**
Estado: implementado, verificado em simulação e aceito provisoriamente
pelo mantenedor na sessão desktop (melhora perceptível; sem medição de FPS).
O mantenedor mediu a GPU na sessão física, com AMD Barcelo/amdgpu e
WebKitGTK 2.54.5 (política padrão `ALWAYS`; o Notker não a desativa).
Os contadores DRM `drm-engine-gfx` dos processos Notker e WebKit
registraram juntos 106,131 ms em 5 s de repouso e 1.257,214 ms em 15 s
de pan/pinça (21,23 e 83,81 ms/s, respectivamente). Isso confirma
atividade da GPU, não representa utilização global nem permite descartar
picos ou identificar o custo de CPU de cada quadro. O diagnóstico local
somente leitura foi executado pelo mantenedor fora do sandbox. Após
relatar melhora mas ainda alguma lentidão, pediu prosseguir nesta frente.

- A folha principal ganhou uma moldura HTML (`App.vue`, `style.css`).
  `viewTools.ts` muda durante a pinça suas dimensões físicas, necessárias
  para a rolagem, e uma escala de transformação; a largura, altura e
  viewBox do SVG conservam a resolução anterior até a confirmação.
  A moldura recorta o overflow da caixa original durante a redução,
  conserva a âncora do ponteiro e libera a transformação no mesmo ciclo
  da confirmação reativa. Não aplica transformação permanente ou
  `will-change` à folha integral.
- Em Mão/Zoom da folha quadrada/NABC longa, quando a janela virtual é válida,
  `Sheet.vue` divide as pautas em SVGs irmãos, com viewBoxes deslocados,
  largura e escala iguais à folha, sem recalcular a música. Um SVG de
  cabeçalho permanece na origem. A posição de cada bloco é escalada
  junto com a transformação, e os blocos recebem dica de composição
  apenas durante o gesto. Pautas adjacentes permanecem montadas pela
  margem existente; `v-memo` mantém as superfícies retidas na rolagem.
  Não há cópias de glifos, rasterização manual ou cache de bitmaps
  persistente. A WebView decide o cache e a composição efetivos.
- A divisão não se aplica a peças de até seis pautas, seleção de
  elementos não-nota/quebras, inspeção, livretos com blocos,
  marcações livres do maestro, ferramentas de edição e saída
  vetorial; conserva a superfície convencional nesses casos.
  As coordenadas absolutas, índices e a pauta selecionada são preservados.
  Ao sair da navegação, a edição usa o SVG integral. O viewport da
  folha principal lê a caixa da moldura, inclusive se a matriz SVG
  não refletir a transformação CSS, e atualiza sua janela no mesmo
  quadro do zoom direto.

Ensaio simulado com 1.200 notas, viewport de 470 px e zoom de 250%,
comparando a altura do viewBox integral com a maior superfície SVG
montada (mesma largura e escala; não é uso de VRAM nem tempo de pintura):

| Peça | Altura integral | Maior bloco | Superfícies iniciais |
| --- | ---: | ---: | ---: |
| Quadrada (18 pautas) | 13.673,91 | 1.479,76 (10,8%) | 5 |
| Triplex (21 pautas) | 21.476,09 | 1.753,86 (8,2%) | 4 |

Durante saltos de rolagem, respectivamente 18 e 12 ocorrências de pautas
retidas preservaram identidade DOM sem atualizar atributos. As posições
musicais foram comparadas exatamente; o teste exercita afastamento rápido
sem alterar o zoom Vue, exportação integral e retorno à edição.
`test:drag` testa ampliação e redução com dimensões do SVG fixas,
âncora e confirmação/limpeza da transformação. Os testes são simulados;
não garantem que as superfícies sejam promovidas, nem medem FPS/latência
ou qualidade visual no WebKit nativo. A WebView da sessão gráfica não é
acessível pelo sandbox (sem dispositivos /dev/dri e sem acesso aos
processos desktop). O mantenedor retestou e relatou melhora substancial
na navegação. A suspeita para o pequeno resíduo de irregularidade na
pinça é a amostragem/coalescência dos eventos, e não mais a pintura;
essa hipótese ainda não foi medida. Considerou o resultado suficiente
por ora; adiar novas otimizações nesta frente.

Verificação: `npm run build`, `npm run test:startup` (1.046.429 bytes
iniciais, gzip 300.816, 15 módulos de fonte sob demanda),
`npm run test:performance` (250 comparações de diagramação e testes de
janela/superfícies), `npm run test:drag`, `npm run test:render` (175
desenhos, 32.493 primitivas, também WASM), `npm run test:print`,
`npm run test:docs`, `git diff --check` e
`cargo build --release --locked --offline -p notker-desktop` (32,42 s).
Binário local atualizado em `target/release/notker-desktop`; fechar a
instância anterior antes de testar. Os avisos preexistentes do Vite e Node
permanecem.

**L15 — oitava intervenção, suavização temporal da pinça e Ctrl+roda
(31/12).** Estado: implementado, testado em simulação; aceite desktop
pendente. Após aceitar provisoriamente o ganho da composição gráfica,
o mantenedor pediu suavizar a entrada de zoom, mesmo que a amostragem
do trackpad seja baixa, usando o mesmo mecanismo para Ctrl+roda.

- `ui/viewTools.ts` separa o alvo acumulado da entrada, o valor
  filtrado contínuo e o valor efetivamente aplicado pela superfície.
  O filtro exponencial em log(zoom) usa a constante de tempo de 24 ms
  e o tempo decorrido do `requestAnimationFrame`, não um passo fixo
  por evento/quadro. Converge exatamente ao alvo quando a diferença
  relativa fica abaixo de aproximadamente 0,05%; não prevê movimento
  futuro nem aumenta a frequência física de amostragem.
- A pinça GTK continua fornecendo escala desde o início; Ctrl+roda
  acumula todos os deltas no alvo não arredondado. Limita o alvo
  antes do filtro (folha 30–400%, sílaba 100–500%, referência 50–400%),
  permitindo inverter o sentido sem acumular excesso nos limites.
  No caminho Mão/Zoom da folha principal conserva a transformação
  gráfica provisória e o ponto sob o ponteiro; demais superfícies
  continuam no caminho reativo existente. Nenhuma mudança no
  renderizador musical, no GABC ou nas dependências.
- A animação agenda no máximo um quadro; continua entre as amostras
  até atingir o valor desejado e então deixa de solicitar quadros.
  O fim natural GTK ou 180 ms de silêncio da roda confirma após
  convergir. Clique, troca de ferramenta/superfície, rolagem ordinária
  e comandos de zoom liquidam o alvo imediatamente para não cruzar
  gestos. Desmontagem cancela sem confirmar valores em outra superfície.
  A referência e a janela da sílaba também respeitam os limites
  próprios e não deixam a animação anterior sobrescrever zoom explícito.
- O ensaio isolado em `tests/spatial-performance.mjs` compara a
  escala após o mesmo tempo a 60, 120 e 144 Hz, em ampliação e redução,
  comprova convergência exata sem ultrapassar o alvo e simetria
  multiplicativa. `tests/drag.mjs` simula uma amostra da roda gerando
  vários quadros, ambos os caminhos normal e provisório, âncora
  preservada, várias amostras GTK no mesmo quadro, fim natural sem
  salto, redução, troca para seleção, pausa da roda, limite/inversão
  e cancelamento da fila ao confirmar. A primeira execução acusou
  uma expectativa errada de 90% no indicador: o alvo de 90,5% é
  exibido como 91%. Ajustada a asserção, os testes passaram.
  Não é uma medição de FPS, jitter de hardware ou latência na WebView.
  A suavização é um compromisso de resposta temporal, não uma
  correção comprovada da taxa de amostragem do dispositivo.

Verificação: `npm run build`, `npm run test:startup` (1.047.232 bytes
iniciais, gzip 301.193, 15 módulos de fonte sob demanda),
`npm run test:drag`, `npm run test:performance` (250 comparações de
diagramação e ensaios da vista), ensaio isolado
`node tests/spatial-performance.mjs`, `npm run test:docs`,
`git diff --check` e
`cargo build --release --locked --offline -p notker-desktop` (38,84 s).
Avisos preexistentes do Vite e Node permanecem. Repetir a pinça e Ctrl+roda
no binário desktop atualizado (`target/release/notker-desktop`); ajustar
a constante de tempo somente conforme percepção e medições.

**Retomada de L15 (demais otimizações adiadas a pedido do mantenedor):**
se persistir irregularidade, medir a cadência e latência dos eventos de
pinça do GTK (`src-tauri/src/pinch.rs`) até a aplicação da escala via
`requestAnimationFrame` (`ui/viewTools.ts`), comparando intervalos dos
eventos, quadros e coalescência. Não confundir baixa frequência de entrada
com atraso de renderização. Repetir a interação com peças curtas e longas
em janela desktop real, confrontar latência de entrada, quadros e CPU/memória
por thread com o ensaio; verificar abertura, zoom, arrasto, código,
exportação, patches de edição de nota e respostas integrais pelo IPC.
O Notker mantém o SVG completo na edição/exportação e uma janela de pautas
com superfícies SVG por pauta em Mão/Zoom quando aplicável; a diagramação retoma checkpoints quando possível,
e uma alteração global ou quebra sem convergência pode exigir refluxo
até o fim da peça.
O Rust já usa tarefas bloqueantes assíncronas para OMR, rede, diagnósticos
e edição/prévia de notas; demais operações de edição e projeção integral
não foram deslocadas nesta intervenção. A diagramação Vue ainda é
síncrona, mede fontes pelo canvas e depende da identidade dos símbolos
atuais. Avaliar Web Worker para cálculo de geometria/distribuição com
métricas de fontes equivalentes, descarte por revisão e fallback;
se a navegação em Mão/Zoom ainda for lenta, medir composição/pintura da
WebView e thread da UI durante pan/pinça, confirmar a transformação em
camadas e avaliar cache gráfico persistente ou renderizador acelerado
somente se o perfil justificar.
Na edição, avaliar medição de caixas e virtualização apenas com seleção
e exportação integral preservadas.
Não introduzir GPU/workers para o gargalo de VNodes já corrigido.

Pontos de entrada confirmados: `ui/preferences.ts`, `ui/WelcomeScreen.vue`,
`ui/SettingsDialog.vue`, `ui/App.vue` (registro `play.rhythm`,
`selectBar`, `replaceDivision`, `createSyllables`, `pickedNabcTarget`),
`src-tauri/src/files.rs` (`score_folder`), `ui/TextPanel.vue`,
`ui/markup.ts`, `ui/layout.ts`, `ui/Sheet.vue`, `render/src/svg.rs`,
`ui/usePlayback.ts` (player Web Audio) e `ui/playbackTimbres.ts` (síntese dos timbres).

Verificar L17–L19 conforme tarefa 6, `npm run test:toolbar`,
`npm run test:drag`, `npm run test:docs` e os testes de texto/edição
aplicáveis; L20 conforme G1–G3, `test:render` e `test:print`; L22–L23
com regressões da reprodução, teste auditivo e documentação de licenças.
L15 exige medições no desktop, não apenas testes simulados.

Fórum/comunicados oficiais, canal YouTube e extensões/plugins/marketplace
também permanecem registrados em L4, L5 e L8, respectivamente. L8 continua
expressamente para depois da 1.0.

**Implementação L7a/L22 (31/12).** O modelo calcula a realização das cifras
em `src/chords.rs` e a envia junto da projeção existente
(`render/src/projection.rs`), não por uma segunda leitura GABC em TypeScript.
O player mantém o acorde escrito até nova cifra; um símbolo não interpretável
interrompe o acompanhamento sem gerar harmonias fictícias. A opção
**Tocar cifras** é compartilhada entre menu, aba Estudo e busca de comandos,
desativada por padrão e preservada nas preferências. O registro de órgão usa
sustento entre notas, libera nas pausas e é silenciado ao parar, editar ou
desativar o acompanhamento; a voz /o/ tem ataque, sustentação, soltura e vibrato
discreto. Ambas acompanham a transposição do player. Os timbres são síntese
original local (GPL-3.0-only do projeto), sem amostras/SoundFonts de terceiros.
Fallback: seno para a voz e triângulo para órgão, em WebViews sem suporte
à onda personalizada. L23 permanece fora do escopo (não há síntese de letra).
Verificações concluídas: `NOTKER_INTERFACE_PRONTA=1 cargo test -p notker -p notker-desktop -p notker-render --locked --offline` (216 passaram, 10 ignorados);
`npm run build`, `npm run test:chords`, `npm run test:drag`,
`npm run test:toolbar`, `npm run test:traducao`, `npm run test:editor`,
`npm run test:docs` e `git diff --check` passaram. O ensaio de áudio
usa projeção Rust de exercício original e relógio Web Audio simulado;
confere cifras de sílaba/nota, retomada, inversão, extensões, transposição,
mora, pausa, sustentação, desligamento, ausência de cifras e fallback.
Na preparação dos testes, corrigidos um símbolo de teste fora da sintaxe
existente (`CmMaj7` → `Cmmaj7`), uma colisão de nomes JavaScript e a ordem
dos arquivos de teste que deslocava a referência NABC. A compilação continua
com aviso de chunks grandes; o ensaio de arrasto emite aviso de muitos
listeners de teclado do ambiente simulado. Nenhuma falha no resultado final.
Retomada: testar ouvido, equilíbrio entre voz/órgão, latência e pausas no
WebKit/WebView2 real, inclusive com a rede desligada, antes de aceitar L7a/L22.

**Retorno do mantenedor L7a/L22 (31/12).** A ausência inicial de órgão
foi explicada pela opção de acompanhamento desmarcada; após ligar, o
mantenedor relatou registro muito grave e pediu exatamente uma oitava acima
da realização anterior. A opção agora aparece junto de Reproduzir e é
habilitada por padrão nas novas preferências; preferências explícitas
salvas (inclusive false) continuam válidas. O órgão sobe 12 semitons
independentemente do tom, mantendo inversões e extensões. A melodia
permanece na altura escolhida.

Substituídos os timbres principais por seis amostras isoladas (C3, C4, C5)
de Voice Oohs e Church Organ do FluidR3, via MIDI.js Soundfonts. A fonte
original é MIT; os MP3 pré-renderizados são CC BY 3.0. Créditos e condições
em `ui/audio/NOTICE.txt`, também disponíveis em Sobre o Notker.
Os WAV mono foram normalizados e receberam crossfade no loop; a síntese
anterior é o fallback. O acesso direto ao pacote Debian falhou por DNS
restrito; as amostras licenciadas foram obtidas pelo repositório público
MIDI.js Soundfonts, sem instalar bibliotecas. O script de preparação
permite reproduzir esse processamento. As seis amostras somam cerca de
432 KiB e ficam num módulo local sob demanda, sem modificar o CSP.
Verificações: `npm run build`, `npm run test:startup`,
`npm run test:drag`, `npm run test:toolbar`, `npm run test:editor`,
`npm run test:docs`, `npm run test:traducao` e `git diff --check`
passaram. O relógio Web Audio simulado conferiu leitura dos seis WAV,
níveis RMS do sustento (aprox. 0,205–0,230), fontes com loop, cache de
decodificação, transposição do órgão de +12 semitons separada da voz,
intervalos, parada e fallback. O JS inicial não contém as amostras.
Persistem os avisos de chunks do Vite e listeners do teste de arrasto.
Retomada: ouvir ambos os timbres no desktop do mantenedor, confirmar
equilíbrio, registro da cifra e sustento de notas longas.

**Segundo retorno do mantenedor L22 (31/12).** O Church Organ com vários
registros encobria a melodia e o Voice Oohs do FluidR3 não soava como a vogal
pretendida. O banco aberto MS Basic 2.0 do MuseScore ainda utiliza FluidR3
nos presets sem nova atribuição; Voice Oohs é um deles. Substituímos as
seis amostras por três recortes de notas sustentadas de um único cantor
do VocalSet 1.2 (m4, vogal /o/, CC BY 4.0), com afinação medida e sustento
em loop. O arquivo fonte, blob, licença e processamento constam em
`ui/audio/NOTICE.txt` e `tools/preparar-amostras.py`. O órgão agora usa um
único registro flautado sintetizado, quase senoidal, com ganho total
0,075 dividido pela quantidade de notas. Conserva-se exatamente o
deslocamento de +12 semitons, sem alterar a melodia nem o GABC. As três
amostras somam aproximadamente 179 KiB e continuam offline/sob demanda.
`npm run build`, `npm run test:startup`, `npm run test:drag`,
`npm run test:editor`, `npm run test:docs` e `git diff --check` passaram; permanecem o aviso
de chunks do Vite e de listeners no teste de arrasto. O teste de áudio
simulado verifica os WAV, afinação aproximada, RMS, loop, cache, órgão
sintetizado, harmônicos fracos, ganho do acorde e transposição. Retomada:
escuta na janela desktop para confirmar a vogal e o equilíbrio real.

**Terceiro retorno do mantenedor L22/gravura (31/12).** Seleção explícita
de nota por clique ou setas laterais reutiliza a audição de edição e
respeita a preferência existente; barras, abertura de documento e avanço
automático não disparam som adicional. Início assíncrono de audição
obsoleta é invalidado nas novas ações. A voz mistura amostras adjacentes
em uma faixa estreita em torno da fronteira de mudança de gravação
(inclusive fá3–sol3), com pesos de potência constante e afinação comum.
O órgão sobe de 0,075 para 0,09 (+20%); o slider junto de Cifras controla
seu próprio barramento de ganho, de 0 a 200%, ajustando acordes já
sustentados, com persistência e sem mudar a altura. A leitura contextual
do GABC/GLY limita as alturas pelo número de linhas declarado; em quatro
linhas, `(nopq)` não produz notas. Os tokens inválidos continuam no
código; o mapa de posições e a projeção usam os mesmos índices válidos.
Pautas de cinco linhas continuam a aceitar `n` e `p`.
Testes: Rust de notker, render e desktop (`--locked --offline`);
regressão da projeção (primeira tentativa falhou porque a posição era
`char`, não string; corrigida e passou); `test:render` (175 desenhos,
32493 primitivas, incluindo WASM), `test:chords`, `test:editor`,
`test:toolbar`, `test:traducao`, `test:docs`, `test:startup`,
`test:drag` (repetido após o ajuste final), build e `git diff --check`
passaram. Avisos preexistentes do Vite e de listeners no teste de arrasto
permanecem. O check global do rustfmt apontou formatação preexistente
em módulos fora do escopo, sem reformatação global. Retomada:
confirmar auditivamente a transição e o novo equilíbrio no desktop,
inclusive o slider com um acorde em execução.

**Quarto retorno do mantenedor L22 (31/12).** A transição vocal ainda
parecia brusca. As três gravações e a mistura foram substituídas por
uma única amostra existente (dó central, 263,211 Hz; raiz +0,104
semitom). O buffer de 65 KiB do VocalSet é transposto em todas as alturas,
sem troca de gravação; as outras amostras foram guardadas em `target/`
e excluídas do bundle. A voz principal mantém a fonte e o envelope ativos
até uma barra com pausa ou o fim da seleção, com ajuste de altura em
até 12 ms e uma queda breve de ganho de 20% nas notas repetidas.
A soltura de até 85 ms, as pausas, o ritmo, as sobreposições, a audição
isolada e o órgão (inclusive volume e oitava) são preservados. A síntese
de fallback também usa fonte contínua. Há limite de segurança caso a
UI deixe de avançar. Ensaios de Web Audio simulado confirmam uma única
decodificação por contexto, mesma fonte em fá3–sol3, afinação, articulação
sem silêncio, pausa real, fim de trecho, sobreposições e cifras.
`npm run build`, `npm run test:drag`, `npm run test:startup`,
`npm run test:editor`, `npm run test:toolbar`, `npm run test:docs`
e `git diff --check` passaram; o script de preparação reproduziu o WAV
byte a byte. Permanecem os avisos conhecidos de chunks e listeners.
O módulo de áudio sob demanda tem 88,38 kB (66,40 kB gzip). Retomada:
escuta real pelo mantenedor, particularmente saltos e notas extremas
(transpor uma única gravação altera também suas formantes).

**Quinto retorno do mantenedor L22 (31/12).** O legato deve se aplicar
somente a notas consecutivas de alturas diferentes; em notas iguais há
repercussão audível. O envelope agora solta até zero nos últimos 28 ms
(no máximo, proporcional à duração) da primeira nota e reataca em até
32 ms no pulso seguinte, sem inserir pausa nem mudar a fonte. Em alturas
diferentes, a rampa de pitch de até 12 ms mantém o envelope ligado.
Como baixar o C4 artificialmente deteriorou o grave, foi recuperado o
C3 original do mesmo cantor (132,305 Hz, raiz −11,804). A seleção de
C3/C4 é feita no início de uma frase/trecho, considerando seus extremos
e penalizando a transposição que escurece o timbre para baixo; não há
troca de buffer entre notas ligadas nem na repercussão. Na audição
isolada escolhe-se o registro pela altura. Em frases de tessitura
muito ampla, a única gravação mantida até a respiração ainda exige
transposição e pode alterar as formantes. O órgão e os controles não
mudaram. Os ensaios confirmam escolha C3 para o trecho fá3–sol3–lá3,
reataque no pulso exato e troca para C4 só depois da barra com pausa.
`npm run build`, `npm run test:drag`, `npm run test:startup`,
`npm run test:editor`, `npm run test:toolbar`, `npm run test:docs`
e `git diff --check` passaram; recortes C3/C4 reproduzidos byte a byte
pelo script. O módulo de áudio segue sob demanda (169,53 kB; 127,28
kB gzip). Avisos conhecidos de chunks e listeners permanecem.
Retomada: escuta do grave, da repercussão e do legato no desktop.

**Decisão do mantenedor (01/01/2027) — L7a, L18 e L22.** Restaurar
a reprodução simples anterior a `b82110b`: melodia por oscilador,
audição na inserção e mudança de altura, mora, pausas, andamento e
transposição. Isolar o motor novo em `ui/useExperimentalPlayback.ts`;
`enhancedPlaybackReady = false` e `rhythmicInterpretationReady = false`
impedem a ativação pela interface (incluindo menus, busca, barra e atalhos).
O slider do órgão e a audição ao selecionar notas ficam ocultos/inativos;
preferências, código, amostras licenciadas e testes do motor experimental
são preservados. O build estável não leva as amostras WAV. A cifra escrita
continua sendo recurso de notação e exportação, e a correção das alturas
fora da pauta permanece. Não há prazo obrigatório para habilitar o novo
player nem a interpretação rítmica antes da 1.0. Retomar em desenvolvimento,
com escuta real e revisão da complexidade, antes de habilitar as flags.

**Verificação (01/01):** passaram `npm run build`, `npm run test:startup`
(0 módulos de amostras, 15 módulos de fontes sob demanda),
`npm run test:drag`, `npm run test:toolbar`, `npm run test:editor`,
`npm run test:traducao`, `npm run test:chords`, `npm run test:docs`,
`cargo test -p notker -p notker-desktop -p notker-render --locked --offline`
(218 passaram, 10 ignorados) e `git diff --check`. O teste de interface
confere que preferências e atalhos legados não ativam cifras nem interpretação,
que os controles não aparecem e que seleção e navegação são silenciosas;
o motor novo continua sendo testado diretamente, incluindo as amostras.
A primeira execução de `test:docs` acusou o comando de cifras ainda citado
no manual, e a de `test:drag` falhou no seletor da busca (classe composta).
Ambas passaram após correção. Permanecem os avisos conhecidos de tamanho
dos chunks e de ouvintes de teclado simulados. Escuta e inspeção da janela
desktop real continuam pendentes. Nenhuma versão, publicação ou commit
foi alterado.

**Complemento do mantenedor (01/01):** manter a audição ao selecionar
notas, por clique ou setas laterais, com o oscilador simples e respeitando
a preferência de audição na edição. Ela deixa de depender da flag do
motor experimental. As demais funções continuam ocultas.
Passaram `npm run build`, `npm run test:startup` (sem amostras),
`npm run test:drag` (altura correta ao clicar e navegar, silêncio com
a preferência desmarcada), `npm run test:toolbar`, `npm run test:traducao`,
`npm run test:docs` e `git diff --check`. Permanecem os avisos conhecidos
do Vite e do simulador; escuta em janela desktop real pendente.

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
O diagnóstico nativo de L15 continua pendente; ver o ensaio parcial registrado abaixo.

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

### Rascunhos de edição de texto — pós-1.0

Por decisão do mantenedor em 31/12/2026, L21a e L21b foram retiradas da
lista de tarefas ativas. São ideias a reconsiderar depois da versão 1.0,
sem compromisso de implementação ou prazo:

- **Silabificação automática na aba Texto**: avaliar o programa do mantenedor,
  sua API, licença, idiomas e funcionamento local; preservar acentos, elisões,
  separação manual, NABC e histórico.
- **Criação musical a partir de texto**: explorar uma nota inicial por sílaba
  ou indicações provisórias de edição para sílabas sem notas, sem exportar
  os indicadores. A experiência e a alternativa ficam por decidir.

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

**Iniciada em 01/01/2027 por L24a.** Última tarefa opcional
antes da 1.0, conforme decisão de 31/12. Se não couber implementação e
validação antes do congelamento de 04/01, adiar a frente inteira. Começar
por L24a, sem alterar o formato público, as dependências ou os instaladores.

#### Fluxo para quem compõe

Em **Arquivo → Compor livreto…** (`project.booklet`), criar um folheto em
branco ou com os cantos na ordem atual do projeto. Se já existir, abri-lo.
Manter a impressão simples acessível sem criar folheto. Para um GABC avulso,
explicar e oferecer a conversão ao confirmar a criação. Cancelar conserva
o arquivo e a revisão originais.

Exemplo de aceite: montar uma capa, inserir uma rubrica, um canto, uma
oração e repetir o mesmo canto no fim. Abrir a partitura
pela ocorrência, corrigir uma nota uma vez e voltar à mesma posição do
folheto. As duas ocorrências refletem a correção. Mover o canto para outro
grupo não muda a ordem das páginas. Salvar, copiar só o `.notker` para
outra máquina e obter o mesmo folheto sem rede.

- **Visual** permite selecionar, inserir, mover, duplicar e remover títulos,
  parágrafos, rubricas, imagens, cantos e quebras. Um único painel
  contextual edita o item selecionado. Remover uma ocorrência conserva o canto.
- **Código** abre `index.html` e `style.css` com prévia, indicação de linha
  e coluna e seleção correspondente. Uma alteração visual edita apenas o
  trecho afetado da fonte. Preservar comentários, classes, CSS e espaços
  alheios. Elementos aceitos sem controle visual ficam editáveis pelo código.
- **Prévia e saída** usam a mesma composição paginada. A prévia indica
  quando está desatualizada. Impedir a saída de uma versão antiga em caso
  de erro, com ação para localizar o problema.

#### Contrato proposto para o protótipo

Um folheto por projeto. HTML define conteúdo e ordem. CSS define apresentação,
inclusive papel e margens. Os controles de página alteram as mesmas regras
`@page` do código. Começar com uma folha de estilo padrão editável. Exemplo
de corpo de `index.html` e trecho de `style.css`:

```html
<h1>Celebração</h1>
<img src="assets/capa" alt="Ilustração da capa">
<p class="rubrica">Todos se levantam.</p>
<notker-chant ref="c1"></notker-chant>
<section class="oracao"><p>Texto da oração…</p></section>
<notker-chant ref="c1"></notker-chant>
```

```css
@page { size: A5; margin: 14mm 12mm; }
.rubrica { color: #a42028; break-after: avoid; }
.oracao { text-align: justify; }
.nova-pagina { break-before: page; }
```

| Dado | Proposta a validar em L24a–b |
| --- | --- |
| Arquivo | Manter o JSON único. `index.html`, `style.css` e `assets/` são nomes internos. Propor `ProjectFile.folio` com `html`, `css`, `assets` e os ajustes de gravura necessários para reproduzir a saída. Sem pasta auxiliar ou ZIP. |
| Identidade | Em projetos com folheto, cada entrada de `ProjectGroup.chants` recebe um ID persistente, único no projeto e independente de nome, conteúdo e posição. Prototipar `chantIds` alinhado a `chants`, validado e manipulado junto com ele em Rust. |
| Ocorrência | `ref` aponta para o ID. Permitir repetições e omissões. Renomear e mover conservam o ID. Adicionar, importar e duplicar canto ou grupo geram IDs novos sem inserir ocorrências automaticamente. Antes de excluir um canto usado, listar os usos e oferecer cancelar ou excluir com as ocorrências em uma só revisão. |
| Recursos | Resolver `assets/<id>` no próprio projeto. Guardar uma vez os bytes codificados, tipo validado, dimensões e nome de exibição. Reutilizar a imagem por ID. Bloquear exclusão de recurso em uso. Começar com JPEG e PNG e fontes distribuídas com o app. |
| Música | A revisão Rust fornece cada partitura. Guardar o GABC apenas em `chants`. Gerar SVG por sistema sob demanda. Não salvar SVG, PDF, árvore visual ou páginas calculadas no projeto. |

**Interrupções editoriais dentro do canto (decisão de 01/01).** Cada
ocorrência pode definir suas próprias pausas antes de grupos musicais,
independentemente da ordem dos cantos no projeto:

```html
<notker-chant ref="c1" basis="c80fc6ec502d810e">
  <notker-insert before="40">
    <p class="rubrica">Todos se ajoelham.</p>
    <p style="text-align:center">Oração…</p>
  </notker-insert>
</notker-chant>
```

Os atributos `basis` e `before` são preenchidos pela edição visual a
partir da revisão Rust e do índice do grupo escolhido. O HTML e o CSS
são conteúdo editorial da ocorrência, inclusive classes do
`style.css` e estilos em elementos. As inserções saem do SVG e participam
do fluxo normal de texto, tabelas e imagens do compositor. Várias inserções
podem compartilhar a mesma fronteira, respeitando a ordem da fonte. O GABC
permanece intacto e outras ocorrências não herdam as interrupções. Reusar
`booklet_basis` até haver identificadores musicais estáveis: alterações
de altura mantêm a âncora, mudanças na assinatura exigem revisão explícita
da posição (não atualizar a assinatura automaticamente). A assinatura
não distingue estruturas musicais idênticas. Recusar fronteiras dentro
das pautas abrangidas pela capitular ou que a gravura não consiga respeitar.
Para conteúdo anterior ao primeiro sistema ou posterior ao último, usar
HTML ao redor da ocorrência.

**Compatibilidade.** A escrita de `ProjectFile` seleciona a versão e
serializa campos explicitamente. Propor v4 só ao confirmar a criação do
folheto, para impedir que leitores antigos descartem novos dados. Manter
leitura e escrita atuais de v1–v3 sem promoção automática. Ao adotar v4,
oferecer salvar uma cópia e impedir que o salvamento automático sobrescreva
o original antes da escolha. Preservar marcações e blocos v3 no canto.
Na primeira entrega, cada ocorrência inclui esses blocos nas fronteiras
`basis`/`before` já existentes, inclusive ao repetir o canto. Editá-los
pelo painel atual. Se a âncora estiver inválida, pedir revisão antes da
saída. Não converter esses blocos também em parágrafos HTML.

**Limites da primeira entrega.** Definir e documentar o subconjunto aceito
de HTML e CSS no protótipo, incluindo tipografia, cores, espaçamento, imagens,
quebras, cabeçalho, rodapé e numeração. Múltiplas colunas ficam fora por
enquanto (decisão de 01/01): o WebKit não as imprime. Apontar construções não
suportadas sem apagar a fonte. Deixar para depois Markdown como importação
opcional, múltiplos folhetos, fontes externas ao pacote, exportação de site,
imposição para dobra e edição visual irrestrita. JavaScript de projeto e
extensões executáveis ficam excluídos.

#### Etapas e aceite

L24a foi implementada. As etapas L24b–f permanecem pendentes. Registrar em
cada uma os resultados, comandos, falhas e verificações manuais que restarem. Os testes citados
abaixo devem ser ampliados para os casos novos.

**L24a — Provar a paginação com música.** Sem dependências de outras
etapas de L24. Usar um exemplo original em `target/`, sem ler documentos
de terceiros. Produzir A4 e A5 com capa, imagem, rubrica, duas colunas,
canto repetido em larguras diferentes, canto longo com capitular de duas
pautas, NABC, cifras e marcações quando habilitadas. Incluir um bloco v3
entre pautas e um caso estreito demais.

1. Medir a largura útil após margens e colunas. Chamar `ui/layout.ts` para
   essa largura, com as fronteiras necessárias. Extrair a lógica de recorte
   de `ui/pagination.ts` para o ensaio e usar `ui/Sheet.vue` em modo de
   impressão. Agrupar título, capitular e pautas abrangidas numa unidade
   indivisível. As demais pautas podem mudar de página individualmente.
2. Entregar ao compositor unidades vetoriais com dimensões físicas e
   identificação da ocorrência e dos grupos musicais. Reservar espaço
   para a letra e os sinais acima e abaixo. Limitar o primeiro teste a
   contêineres de largura estável. Sinalizar largura ou altura inviável
   em vez de cortar, esticar ou comprimir o canto inteiro.
3. Comparar as quebras e a ordem dos grupos com a saída atual de
   `ui/PrintPage.vue`. Verificar com `npm run test:print`, inspeção das
   páginas e extração de texto do PDF. Aceite: nenhuma perda, duplicação
   acidental ou sobreposição, inclusive na mudança de coluna ou página.

**Resultado L24a (01/01) — implementado, validação da impressão HTML
pendente em L24b.** `ui/printGeometry.ts` compartilha seleção, limites e
recorte de sistemas com `pagination.ts`. A margem horizontal permanece
fixa ao deslocar referências de catálogo junto ao título. `ui/folio.ts`
redistribui pela largura útil da ocorrência, fornece medidas físicas e
índices originais, mantém a capitular indivisível e devolve os blocos v3
nas fronteiras válidas como unidades editoriais. `ui/FolioMusic.vue`
reutiliza a gravura de impressão em SVG. O protótipo recusa largura que
exija comprimir uma pauta, altura insuficiente, marcações que ultrapassem
a largura e âncoras editoriais indisponíveis.

`npm run test:folio` gera `target/folio/A4.html` e `A5.html` autocontidos
com fontes, imagem e CSS, e os PDFs `A4-referencia.pdf` (3 páginas) e
`A5-referencia.pdf` (5 páginas). Os PDFs de referência distribuem as
unidades explicitamente em páginas e colunas com o exportador atual;
não são o resultado de imprimir HTML. No exemplo original, a repetição
passa de 8 para 14 unidades em A4 e de 8 para 16 em A5, contando o bloco
editorial. Os testes conferem ordem e unicidade das notas, comparação
da geometria com a impressão existente quando a largura é suportada,
capitular, âncora, marcações, limites, título, texto extraído, imagem,
fontes NABC, ausência de sobreposição das caixas e integridade via
Ghostscript. A comparação em coluna A5 usa diretamente `layout.ts`,
pois a impressão de página avulsa aceita no mínimo 80 mm. A primeira
execução falhou nessa restrição do teste de referência; corrigida.

Inspeção dos PDFs por Poppler e do HTML A5 em LibreWolf headless
(arquivo local, perfil temporário) confirmou apresentação da capa e da
partitura em página contínua. Não foi executada impressão pelo WebView
nem comparada paginação CSS entre sistemas. A sessão GTK e a abertura
de uma porta TCP local estavam indisponíveis. Os limites geométricos
são estimativas do renderizador e requerem confirmação por motor.
Os arquivos gerados ficam apenas em `target/`. O fluxo v3 permanece
ativo; não houve interface de autoria, migração ou decisão do motor.
Passaram `npm run test:folio`, `npm run test:print`, `npm run test:advanced`,
`npm run build`, `npm run test:docs` e `git diff --check`. O build mantém
o aviso conhecido de tamanho de chunks.

**Complemento L24a (01/01) — interrupções HTML implementadas no
protótipo.** `ui/folioMarkup.ts` lê as diretivas `notker-chant` e
`notker-insert` de um template inerte. `folioUnits` reúne as fronteiras
v3 e HTML, valida a referência e a assinatura fornecidas pela revisão
musical, força a quebra e retorna unidades `html` independentes entre
os fragmentos vetoriais. A ordenação é estável; blocos v3 vêm antes das
inserções HTML na mesma fronteira. Nenhum HTML arbitrário é inserido no
DOM privilegiado. O conteúdo extraído ainda exige a validação e o
isolamento previstos em L24c.

O teste original gera também `ocorrencia.html` (fonte das diretivas),
`A4-insercoes.html` e `A5-insercoes.html` (saída de ensaio com rubrica,
estilo inline, texto formatado e tabela na primeira ocorrência). A
repetição permanece sem essas pausas. O teste compara as alturas e
assinaturas reais de três GABCs originais pelo exemplo Rust
`visual --booklet-basis`, confere o retorno ao grupo musical, clave,
custos, ordem das notas, NABC, duas inserções na mesma fronteira,
coexistência com bloco v3, largura inteira e de coluna, e recusa
assinatura antiga, referência incorreta, fronteira inválida e
diretivas malformadas. Não há mudança da persistência, do painel, nem
PDF de HTML neste estágio. A leitura das diretivas foi conferida
também no parser HTML nativo do LibreWolf headless em uma página de
teste isolada, com rejeição de assinatura ausente. A inspeção de
`A5-insercoes.png` confirmou a posição dos parágrafos, estilo e tabela
entre as pautas. O navegador produziu as duas capturas, mas não encerrou
dentro do limite de 45 segundos (status 124); isso não valida impressão
HTML. Passaram `npm run test:folio`, `npm run test:print`,
`npm run build`, `npm run test:docs` e `git diff --check`. Permanece o
aviso conhecido de chunks grandes no build.

**L24b — Escolher o motor e a saída (em andamento).** Depende dos fragmentos
L24a. Por decisão do mantenedor em 01/01, priorizar a WebView nativa
para não aumentar o instalador nem manter outro navegador. Usar o mesmo
exemplo e as mesmas fontes para comparar a composição atual e os WebViews
nativos. Se não atender aos critérios de aceite, comparar um motor de
impressão com versão controlada. Triar WeasyPrint, Vivliostyle, Paged.js
e Chromium Headless por licença,
dependências, tamanho do instalador, manutenção e execução offline.
Registrar aqui candidatos descartados, motivos, versões, tempo de primeira
prévia e após edição, memória e tamanho do PDF curto e longo.

Triagem documental (01/01/2027; sem benchmark dos motores externos):

| Motor | Vantagens | Riscos para o folheto e encaminhamento |
| --- | --- | --- |
| [WebView nativa](https://v2.tauri.app/reference/webview-versions/) | Reaproveita a dependência do desktop; pouco impacto no instalador. | Chromium/WebView2 no Windows, WKWebView no macOS, WebKitGTK no Linux; versões e APIs de impressão diferentes. Candidato prioritário, medir a estabilidade geométrica entre plataformas. |
| [Chromium Headless](https://developer.chrome.com/docs/automation-and-testing/headless) | HTML/CSS e SVG do navegador; impressão PDF e `@page` com caixas de margem desde Chromium 131; versão controlável. | Maior distribuição e processo auxiliar, atualizações de segurança, isolamento, integração de metadados PDF e limites de CSS de publicação. Alternativa se a WebView e WeasyPrint não atenderem; avaliar também `chrome-headless-shell` e a licença da distribuição concreta. |
| [WeasyPrint 70.0](https://doc.courtbouillon.org/weasyprint/stable/api_reference.html) | BSD-3, composição dedicada a impressão, SVG vetorial, anexos PDF, sem execução de JavaScript do documento. | Python/Pango e bibliotecas nativas para distribuir; suporte documentadamente parcial a colunas complexas, paginação e overflow pouco testados. Primeira alternativa à WebView: confirmar colunas, SVG e fontes musicais. |
| [Paged.js](https://github.com/pagedjs/pagedjs) | MIT, paginação CSS no DOM, recursos editoriais que complementam o navegador. | Acrescenta transformação por JS; ainda requer navegador com versão controlada para consistência. Avaliar se faltarem recursos de publicação no Chromium puro. |
| [Vivliostyle](https://github.com/vivliostyle/vivliostyle.js) | Composição de livros, CSS paginado, prévia por páginas e geração PDF. | Outra camada sobre o navegador e integração mais complexa; Core AGPL-3.0, revisar distribuição com GPL-3.0-only do Notker. Avaliar se houver necessidade editorial não atendida pelos finalistas. |

Preferência atual: WebView nativa, sem novo runtime. Não exigir identidade
binária dos PDFs; avaliar contagem de páginas, quebras, tipografia e posição
das unidades. Usar dimensões físicas, fontes embutidas e blocos musicais
indivisíveis no CSS padrão; diferenças em recursos editoriais avançados
devem ser identificadas antes de oferecer essas opções. Se não for viável,
avaliar WeasyPrint e Chromium com versão controlada como processo auxiliar
offline, sem substituir a WebView da interface. Não recorrer ao wkhtmltopdf
(projeto arquivado) nem criar outro motor de HTML/CSS próprio. Avaliar motor
opcional para não aumentar o instalador básico de todos os usuários, sem exigir
internet durante a composição e impressão.

Em qualquer motor, usar o PDF gerado como fonte da prévia (já há PDF.js
em `ui/reference.ts`), da exportação e da impressão. Medir a largura efetiva
da coluna e o efeito da fonte nas métricas da gravura (`textWidth` em
`ui/layout.ts` usa o canvas), para que a quebra das pautas não dependa do
WebView que desenha a interface. Usar fontes incorporadas, limitar o refluxo,
preservar fragmentos musicais inteiros na paginação e atualizar a prévia em
segundo plano com descarte de revisões obsoletas. A versão controlada ajuda
a manter a geometria; não garante PDFs binariamente idênticos entre sistemas.

Referência local: `target/folio/A4-insercoes.html` e `A5-insercoes.html`
ocupam cerca de 2,8 MiB cada (incluindo fontes). Os PDFs A4/A5 de referência,
do compositor anterior, ocupam aproximadamente 298/300 KiB. Não há Chromium,
WeasyPrint ou Playwright instalados no ambiente consultado; não foram
medidos tempo, memória, tamanho do instalador ou PDF dos finalistas. A captura
HTML anterior não equivale a imprimir.

Ensaio nativo iniciado em 01/01: `npm run test:folio:native` gera
`A4-insercoes.html`, `A5-insercoes.html` e `A5-longo.html` (seis
repetições da seção editorial e musical, fontes incorporadas uma vez).
`tests/folio-native.py` usa a API `WebKit2.PrintOperation` do WebKitGTK
4.1 com contexto efêmero, destino virtual PDF exclusivo, configuração
A4/A5, margens de 12 mm, espera de fontes/imagens e limite de 120 s.
Somente HTML sintético gerado pelo teste, sem entrada real do projeto, com
CSP restritiva e sem IPC. Python/GI/Poppler são ferramentas de ensaio,
não novas dependências de distribuição. A análise verifica dimensões de
todas as páginas, presença de texto, interrupções, fontes incorporadas e
ausência de rasters fora da capa. Guarda PDFs, relatório JSON com tempos,
marcadores por página e coordenadas de palavras em `target/folio/native/`.
Para analisar PDFs de outro sistema com os mesmos nomes, usar
`python3 -B tests/folio-native.py --inspect-only --pdf-dir target/folio/outro-motor`.

API local WebKitGTK 2.54.5 e backend GTK de impressão em arquivo presentes.
O comando gerou os HTMLs, e o ensaio de unidades passou. A etapa de
impressão encerrou com código 1, pois `Gtk.init_check` não conseguiu acessar
a sessão gráfica deste ambiente. Não há ainda PDF produzido pelo WebKitGTK.
O verificador Poppler foi conferido usando o PDF vetorial A4 anterior:
dimensões/fontes aceitas e falta da rubrica HTML detectada. Executar o
ensaio em uma sessão gráfica Linux; em seguida implementar teste equivalente
para WebView2 (Windows) e WKWebView (macOS). O código de produção Tauri,
anexos PDF, prévia e validação de HTML continuam pendentes; o fluxo v3
permanece inalterado.

**Resultado do ensaio Linux (01/01, WebKitGTK 2.54.5) — reprovado.** O
comando gerou os três PDFs em sessão gráfica. A conferência textual passava,
mas a inspeção das páginas mostrou duas falhas de aceite:

- `column-count` não forma a segunda coluna na impressão;
- dentro desse contêiner as pautas são fatiadas entre páginas, apesar de
  `break-inside: avoid`. Envolver cada SVG em um bloco ou usar grid também
  cortou. `inline-block` não cortou, mas distribui em linhas, não em colunas.

`tests/folio-native.py` passou a rasterizar as páginas e acusar conteúdo no
limite da área útil e ausência de página em duas colunas. O comando agora
**falha de propósito** enquanto o HTML depender de `column-count`.

Experimento descartável: páginas e colunas montadas explicitamente (flex,
altura fixa, unidades distribuídas pelas alturas conhecidas) imprimiram 15
unidades estreitas em duas colunas, sem corte. Foi preciso fixar a largura do
corpo na largura útil; sem isso o motor ampliou a página em cerca de 7% e
cortou a coluna direita. Só foram ensaiadas unidades musicais: texto e tabelas
exigiriam medir alturas no motor antes de distribuir.

**Decisão (01/01): sem múltiplas colunas por enquanto.** A paginação fica com
a WebView, sem motor novo nem paginador próprio. O WebKit desativa colunas na
impressão ([bug 15546](https://bugs.webkit.org/show_bug.cgi?id=15546), aberto
desde 2007). O validador de L24c deve recusar `column-count`, `columns` e
`column-width`. O ensaio perdeu o bloco em colunas e conserva o canto em
largura reduzida; `npm run test:folio:native` passou nos três casos (4, 6 e 31
páginas), sem conteúdo no limite da área útil. Os resultados de L24a acima que
citam colunas são anteriores a esta decisão.

**Metadados no PDF do WebKitGTK (01/01) — compatíveis.** O anexo falhava no
PDF impresso, pois `provenance.rs` exigia o catálogo de `ui/pdf.ts`. Agora lê
o `/Root` do trailer e acrescenta os anexos ao catálogo existente, recusando
catálogo que já tenha `/Names` ou `/AF`, e PDF cifrado. Vale só para tabela
`xref` clássica; os PDFs de WebView2 e WKWebView precisam ser conferidos. No
`A5-insercoes.pdf`, título, autor e dois GABCs foram lidos por `pdfinfo` e
`pdfdetach`, e o Ghostscript aceitou o arquivo. Há teste de regressão.

**Editor de código no app (01/01) — primeira fatia de L24c–e, só Linux.**
`project.folio` abre `ui/FolioDialog.vue` (código, prévia pelo próprio PDF,
guardar e exportar). `ui/folioCompose.ts` filtra HTML e CSS por lista
permitida; `src-tauri/src/folio_print.rs` imprime em WebView fora da tela, sem
IPC e sem scripts do documento. `ProjectFile.folio` usa a versão 4.
Composição conferida na WebKitGTK e impressão pelo teste ignorado
`prints_a_folio` (4 páginas A5). A janela não foi exercitada no app.
Ficam pendentes, frente ao contrato acima: IDs persistentes dos cantos (hoje
nome ou número), imagens, `notker-insert`, marcações do maestro, indicação de
linha e coluna, oferta de cópia antes de promover para v4, limites de tempo e
páginas testados, e Windows/macOS.

**Integração na área principal (01/01).** A pedido do mantenedor,
`FolioDialog.vue` deu lugar aos arquivos na barra Projeto, com
`ui/FolioWorkspace.vue` e `ui/useFolio.ts`; o editor é o `GabcEditor.vue` com
a propriedade `file`. Gravação automática no histórico, prévia automática e
imagens PNG/JPEG em `folio.assets` (até 20, 12 MiB ao todo). A tela foi
capturada na WebKitGTK com backend simulado; falta o uso no app real. Com
imagens grandes, cada revisão do histórico repete os bytes: medir memória.

**Ajustes de uso (01/01).** IDs persistentes (`ProjectGroup.ids` e
`last_id`, atribuídos só a projetos com folheto; substituem a pendência
anterior), divisória ajustável (`ui/SplitHandle.vue`), comandos de projeto
ocultos sem projeto e **Novo projeto…** pedindo o destino.

- Conferir no Linux, Windows e macOS a contagem de páginas, as quebras
  de texto e pauta, fontes incorporadas, texto selecionável e música
  vetorial. Comparar páginas renderizadas e identificar diferenças de
  geometria separadamente da suavização dos contornos.
- Testar primeiro uma prévia do próprio PDF e impressão a partir dele,
  com mapeamento de páginas para ocorrências. Se o motor produzir páginas
  intermediárias, demonstrar que alimentam prévia e PDF sem repaginação.
- Hoje `PrintPreview.vue` imprime com `window.print()` e exporta via
  `vectorPdf.ts`. `src-tauri/src/provenance.rs` procura o catálogo exato de
  `ui/pdf.ts` até para gravar metadados sem anexos. Testar um PDF real de
  cada finalista em `files.rs` e `provenance.rs`. Se necessário, validar
  uma forma compatível de gravar e recuperar metadados e GABC antes de
  escolher o motor.
- **Decisão de continuidade:** WebView nativa escolhida como primeira opção,
  condicionada ao aceite de isolamento, saída offline, consistência de
  paginação, prévia fiel e integração PDF. Se falhar, manter v3 em
  produção e registrar o impedimento antes de iniciar L24c ou comparar
  alternativas. L24b não está validada.

**L24c — Isolar o documento e validar recursos.** Depende de L24b. Criar
um caminho único de validação para abertura, digitação, colagem, prévia e
exportação. Analisar HTML e CSS com parsers e uma lista explícita de
elementos, atributos, propriedades e recursos permitidos. Executar a composição
fora do DOM privilegiado, sem acesso a IPC/Tauri, rede ou arquivos arbitrários.
O motor recebe apenas conteúdo validado e recursos resolvidos pelo app.
Bloquear scripts, eventos, navegação, formulários, frames, SVG do usuário,
`@import` e URLs externas ou locais, inclusive em CSS. Limitar bytes, pixels,
profundidade, páginas e tempo de processamento. Medir os limites atuais
de 16 MB de entrada, 2400 px e 24 MiB editoriais ao incluir novos recursos.

Reproduzir o «loading error» com arquivo real nesta etapa. Verificar a URL
`blob:` criada por `bookletImage` em `ui/booklet.ts` frente a `img-src`
em `src-tauri/tauri.conf.json`, sem presumir a causa nem relaxar a política
global. Aceite em testes Rust e desktop: imagens válidas reaparecem offline,
arquivo corrompido ou excessivo gera diagnóstico, casos bloqueados não
produzem acesso externo ou IPC e a revisão anterior permanece disponível.

**L24d — Persistir e recuperar uma revisão.** Depende de L24c. Implementar
o contrato validado em `src/document.rs`, `src-tauri/src/project.rs` e
`editor.rs`. Integrar `View`, `ui/useDocument.ts` e `ui/recovery.ts`.
Aplicar fonte, estilos, recursos e referências em uma operação atômica
com verificação da revisão de origem. Preservar o caminho `project_booklet`
para os blocos v3. Testar custo de reprocessar imagens em edições musicais
e evitar reenviar recursos inalterados a cada nota.

Aceite com `cargo test -p notker -p notker-desktop --locked --offline` e
`npm run test:drag`: abrir v1–v3, criar, cancelar, salvar como, reabrir v4,
mover, duplicar, importar, excluir, desfazer e refazer. Recusar IDs duplicados
ou ausentes. Conferir GABC byte a byte após alterações editoriais. Recuperar
rascunhos HTML/CSS e GABC separadamente, testar conflito de gravação e
cota insuficiente de `localStorage` sem perder a última cópia válida.

**L24e — Integrar código, prévia e PDF.** Depende de L24d. Ligar a criação
e a edição de fonte à composição aprovada. Resolver as diretivas de
interrupção de cada ocorrência com a assinatura da mesma revisão musical. Conservar o rascunho inválido
fora da revisão válida, sinalizar erros e integrar Salvar, fechar, trocar de
documento e salvamento automático. Descartar respostas tardias de prévia.
Recalcular ocorrências por revisão musical, largura, gravura e fontes.
Resolver referências e exportar usando a mesma revisão. Respeitar a opção
de incorporar GABC, incluindo apenas cantos usados, uma vez por ID na ordem
da primeira aparição. O original editorial continua sendo o `.notker`.

Aceite com `npm run test:print`, `npm run test:advanced` e testes de
`provenance`: repetir L24a no app, mudar CSS e uma nota, verificar prévia,
impressão, PDF com e sem anexos, reabertura dos GABCs e ausência de
regressões nas saídas isoladas e na impressão de projetos antigos.

**L24f — Editar visualmente e validar no desktop.** Depende de L24e.
Mapear cada bloco para o trecho de origem na revisão atual. Ao inserir
uma pausa pelo mouse, criar a diretiva com a fronteira e a assinatura;
oferecer revisão/reancoragem quando a assinatura deixar de coincidir. Reusar comandos
de `ui/actions.ts` e `ui/App.vue`, painel contextual, atalhos e traduções
PT/EN/IT. Diferenciar a seleção da ocorrência da edição do canto. Desabilitar
ações incompatíveis com indicação do motivo. Preservar a seleção ao alternar
entre visual e código. Atualizar manual e tutorial quando a interface existir.

Aceite: realizar o exemplo completo por mouse e teclado nos três sistemas,
alternar modos após CSS manual, conferir desfazer/refazer, imprimir e reabrir
em outra máquina. Executar `npm run build`, `npm run test:toolbar`,
`npm run test:drag`, `npm run test:traducao`, `npm run test:docs`, repetir
as regressões de L24d–e e rodar `git diff --check`. Só substituir o fluxo
anterior após esse aceite.

**Decisão do mantenedor (01/01) — escopo da 1.0.** O folheto sai como
recurso experimental, só com edição por código. A edição visual (L24f) fica
para depois da 1.0. Comando e prévia passam a indicar “experimental”.

No Windows e no macOS, a prévia é o HTML corrido (protocolo `folio:`) e o PDF
sai pelo diálogo do sistema (`folio_print_dialog`), sem GABC anexado. **Falta
aceite nos dois:** fontes carregadas antes do diálogo (espera fixa de 1,5 s),
papel e margens, quebras, fechamento da janela de impressão e do app.

**Versão no `.notker` (01/01).** Cada gravação registra `notker` (versão do
app) além de `version` (formato). Formato acima de `ProjectFile::FORMAT` é
recusado com aviso. Numa futura mudança grande de formato, avisar ao abrir o
projeto antigo e oferecer salvar uma cópia antes de convertê-lo.

**L15 — tempo por comando (01/01).** `cargo test --release -p notker-desktop
command_benchmark -- --ignored --nocapture`, Ryzen 7 5825U, mediana de 7, peças
sintéticas quadradas e Triplex. Com 4.800 notas nenhuma operação do Rust passou
de 9 ms; com 1.200, de 2 ms. A resposta integral tem ~0,5 MB (1.200) e ~2 MB
(4.800). Transporte, leitura do JSON, diagramação e pintura não entram. Logo,
tirar comandos da thread principal pouco mudaria; medir a interface. Com
`NOTKER_SESSAO`, o app anota `tempo` por comando (resposta e redesenho).

**Interface — tradução e diálogos (01/01).** Os textos fixos dos templates e as
mensagens dos diálogos passam por `t()`, com inglês e italiano; `test:traducao`
falha com texto novo fora do tradutor ou chave sem catálogo. `ui/dialog.ts`
(`v-dialog`) leva o foco à janela, prende o Tab e o devolve a campos de texto.
**Falta aceite:** revisão das traduções por falante (são novas), frases montadas
em partes, larguras em inglês/italiano e o foco na janela real.

**L15 — edição que muda a altura da pauta (01/01).** A posição da pauta
entrava no `v-memo`: uma nota mais alta redesenhava todas as pautas seguintes
(10 de 18). Agora `Sheet.vue` só atualiza o `transform` delas. Em
`tests/performance.mjs` com Vue de produção, edição em 1.200 notas: 24–26 →
8 ms (quadrada) e 30–33 → 10–14 ms (Triplex); DOM simulado, sem pintura.
**Falta aceite na janela:** posição das pautas após editar, desfazer e trocar
de peça, em edição, Mão/Zoom e exportação SVG/PNG.

**L15 — janela de pautas na Mão (01/01).** `stepWindow` monta no máximo uma
pauta por lado e por quadro, com margem de 0,75 da vista, e conserva até 4 já
montadas além dela; o visível entra de imediato. Custo: ~30–40% mais nós em
Mão/Zoom que antes no ensaio (ainda metade da folha integral). Fluidez não
medida na janela; se o zoom piorar, reduzir margem e reserva em
`ui/viewportRows.ts`.

**L15 — causa do travamento da Mão (01/01).** Medido no app real (WebKitGTK,
monitor virtual 1920×1080, peça de 29 pautas): registrar ou remover qualquer
ouvinte de ponteiro custa ~100 ms com a folha na tela, assim como trocar o
cursor da área. A Mão fazia os dois ao apertar e ao soltar, e cada pauta montada
registrava ouvintes (60–140 ms). Agora `pan` usa ouvintes fixos, sem cursor de
mão fechada, e a folha de navegação não registra nenhum. Quadro mais longo em
cinco arrastos: 100–200 → 17–31 ms. A troca por `transform` foi medida sem
efeito e retirada. **Falta:** aceite na máquina do mantenedor.

**Registro de 01/01 (lupa e edição).** A lupa passou a usar os mesmos ouvintes
fixos. Na edição, aproximar o mouse de uma nota trocava o cursor da folha
inteira: quadro máximo 146 → 38 ms com a seta vertical fixa na própria nota
(ela deixa de aparecer no vão ao redor; o realce continua). **Aberto:** arrastar
nota mantém quadros de 40–60 ms (JS e estilo abaixo de 8 ms; provável pintura);
a primeira nota inserida leva ~550 ms e a segunda ~190 ms, sem causa medida.

**Registro de 01/01 (sessão gravada).** Com `NOTKER_SESSAO`, o tempo de cada
`session_log` gerava outro, sem fim; corrigido em `ui/timing.ts`. Sessões
gravadas antes disso não servem para diagnosticar lentidão.

**Registro de 01/01 (planejamento):** `npm run test:docs` e
`git diff --check` passaram. Em seguida foi implementada L24a, registrada
acima. Não houve mudança de formato, escolha de motor ou correção do
erro de imagem.
