# Barras de ferramentas e perfis do Notker

Plano de implementação para o primeiro lançamento público. Base conferida na versão 0.3.0, commit `f8ba533`. Este documento reúne o plano, o estado implementado e o trabalho restante. Os nomes e IDs históricos das tarefas eram propostas; o código atual é a referência. Em caso de divergência, localize os símbolos no código atual antes de editar.

## Como executar com um modelo menor

Em uma implementação nova, comece pela tarefa 0. Para retomar este repositório, consulte primeiro “Progresso” e execute somente os itens pendentes da primeira tarefa não concluída. Não repita tarefas concluídas. Cada tarefa cabe em uma solicitação separada. Copie a instrução abaixo, trocando N pelo número da tarefa. A tarefa 4 foi separada em 4A e 4B para reduzir o tamanho de cada alteração. A ordem é 0 → 1 → 2 → 3 → 4A → 4B → 5 → 6. Na tarefa 1, consultar também as tabelas de IDs das tarefas 3, 4A e 4B.

> Leia em docs/plano-barras-e-perfis.md o escopo, as regras comuns, a tarefa N e os itens de verificação correspondentes. Implemente somente essa tarefa no repositório atual. Confira as dependências da tarefa e preserve as alterações locais. Reutilize as ações e componentes existentes. Rode as verificações indicadas, corrija regressões introduzidas e revise o diff. Ao terminar, informe os arquivos alterados, os testes executados, as falhas anteriores e o que ficou sem validar. Atualize apenas o item correspondente em “Progresso” com o resultado. Não publique, não altere versões e não faça commit.

### Progresso

- [x] 0 — Registrar o estado de partida
- [x] 1 — Dar identidade estável aos comandos
- [x] 2 — Definir a composição das barras e os perfis
- [x] 3 — Montar a barra recolhível e testar a navegação
- [x] 4A — Conectar escrita, letra e seleção
- [x] 4B — Conectar NABC, aparência, estudo e projetos
- [x] 5 — Ativar os perfis, ajustar a janela estreita e revisar os textos
- [ ] 6 — Atualizar o tour, testar por mouse e fechar a documentação (faixa verificada no desktop, demais fluxos e sessões com usuários pendentes)

### Retomada por outro modelo

**Próximo passo:** revisar a consistência entre janelas e painéis. Quando o desktop estiver disponível, validar as dicas de indisponibilidade e repetir o roteiro de criação do zero e exportação (incluindo PNG e diálogo da impressora); os testes automáticos já cobrem criação, salvamento, PDF e LaTeX. Não marcar o aceite manual como concluído sem essa revisão. Para automatizar o desktop, usar o [monitor virtual isolado](desenvolvimento.md#capturas-em-monitor-virtual).

- Registro de ações: `ui/actions.ts` e `menus` em `ui/App.vue`.
- Composição/presentação da faixa: `ui/toolbar.ts` e `ui/ContextToolbar.vue`.
- Perfis e migração: `ui/preferences.ts`.
- Tour: `ui/tour.ts`, `ui/TourGuide.vue` e integração em `ui/App.vue`.
- Testes rápidos: `npm run test:toolbar`, `npm run test:docs`.
- Teste de integração simulado: `npm run test:drag`.
- Validação desktop: `cargo build --release` e `npm run docs:imagens -- target/capturas-revisao`. Inspecione as imagens antes de substituir as existentes.

### Preparação do teste com usuários

A aba Início reúne escrita, edição e saída por meio dos mesmos comandos das
outras abas. A paleta iniciante indica o efeito do próximo clique antes das
formas e permite iniciar a inserção mesmo com uma seleção. As setas da faixa
dependem do espaço disponível. O teste simulado cobre os extremos da rolagem
e a inserção pela paleta. A legibilidade e a descoberta seguem pendentes na
tarefa 6. Registrar as observações no [roteiro](roteiro-usuario.md).

Revisões prioritárias antes das sessões com usuários (parte da tarefa 6):

- [x] Hierarquia visual da faixa: grupos nomeados, categoria destacada,
  contorno nos comandos ativos e inserção em verde como na pauta. Ícones
  distintos na mesma aba nos dois perfis. Medir a descoberta com iniciantes.
- [x] Espaço da faixa e da pauta: verificar rolagem e acesso aos comandos
  nas três dimensões da tarefa 6 com a partitura de exemplo.
- [ ] Ferramentas desabilitadas: informar o motivo e o pré-requisito
  para ativar a ação (implementação e regressão simulada concluídas;
  validação desktop das dicas pendente).
- [ ] Criação do zero: conferir o caminho completo da tela inicial até
  a letra, a inserção de notas, a mudança de forma e o salvamento
  (implementação e testes automáticos concluídos; aceite desktop pendente).
- [ ] Consistência entre janelas e painéis: revisar rótulos, botões
  primários, foco, confirmação e cancelamento. Configuração inicial e
  tela de boas-vindas revisadas automaticamente (aceite visual pendente).
- [ ] Impressão e exportação: conferir a descoberta do PDF, a prévia,
  a escolha de destino e o retorno à edição (PDF e LaTeX exercitados na
  montagem simulada; SVG e metadados testados; PNG pelo navegador e
  diálogos nativos pendentes nesta revisão).
- [ ] Revisão visual nos dois temas e três idiomas, seguida do roteiro
  com usuários.

Tratar obstáculos encontrados em correções pequenas, com testes de regressão.
A personalização livre permanece adiada.

**Revisão contextual de 01/01/2027 (L19b).** A paleta diferencia
substituição de sinal escrito e inserção, incluindo claves, acidentes, quebras
e custos; a linha da clave selecionada pode ser alterada pelo mesmo comando
da barra/teclado ou pelo seletor de linha. Textos, títulos, marcas anexas e
capitular encaminham aos editores existentes pelo registro de ações, sem
abrir outro editor concorrente. Sem seleção musical, os comandos de mudar
forma e transpor notas continuam indisponíveis; seleções múltiplas sem notas
oferecem a exclusão conjunta. A capitular usa clique simples para selecionar,
duplo para editar. Não altera a escolha de recolher o painel. A verificação
física da consistência entre diálogos, temas, tamanhos e idiomas permanece
na tarefa 6.

**Revisão de disponibilidade sobre `fe86d64`** (30/12/2026) — A nota do
cursor interno não é mais considerada alvo quando uma barra, texto ou
neuma NABC está selecionado ou quando a seleção é limpa por clique no
vazio. O cursor inicial visível continua permitindo navegação e edição
por teclado, sem tornar Mudar forma ativo até a escolha explícita de
notas. Excluir e inserir depois de uma divisão mantêm os alvos próprios;
copiar, recortar, duplicar, transpor e colar não usam uma nota oculta.
As ações de sílaba seguem o grupo selecionado, inclusive uma letra sem
notas. O painel NABC acompanha o neuma selecionado e não mantém edição
de um alvo antigo ao limpar a seleção. Motivos de bloqueio ficam no
registro compartilhado, com descrição acessível e tradução nos três
idiomas; menu, busca e faixa recebem os mesmos motivos.

O teste `test:drag` cobre os seis estados, compara as descrições do menu,
da busca e da faixa, tenta executar botões desabilitados e verifica que
nenhuma operação musical indevida chega ao backend simulado. A mesma
regressão com `App.vue` de `fe86d64` falhou em `note.up` após clique no
vazio (habilitado em vez de desabilitado); com a correção passou. Passaram `npm run build`,
`test:toolbar`, `test:docs`, `test:editor`, `test:drag`, `test:buscas`,
`test:nabc`, `test:traducao`, `test:print` e `git diff --check`.
A compilação de release offline também passou durante a revisão;
a tentativa de monitor virtual falhou antes de iniciar o aplicativo
(`dbus-daemon: Failed to bind socket ... Operation not permitted`).
Ainda falta verificar visualmente as dicas e os cliques no desktop.
Mantidos os avisos do Vite e de ouvintes de teclado no teste simulado.

**Criação do zero e saída sobre `fe86d64`** (30/12/2026) — Uma nova
peça no perfil iniciante abre na pauta, com o campo de letra inicial em
foco. O comando de edição de letra usa o mesmo campo enquanto o modelo
estiver intacto. O estado de criação é explícito: abrir uma peça igual
ao modelo não permite substituir sua música por engano. Rascunhos
iniciais participam da confirmação de descarte e são aplicados antes
de salvar, imprimir ou exportar; rascunho inválido ou incompatível
bloqueia a saída sem perder seu conteúdo. Mantidos os comandos de
arquivo existentes e as traduções PT/EN/IT.

A regressão em `test:drag` cobre tela inicial, cancelamento de abertura
com letra pendente, criação de três sílabas, inserção de nota, virga,
salvamento, reabertura, prévia, cancelamento e gravação do PDF, retorno à
edição e exportação LaTeX. Usa projeções reais do Rust, montagem Vue e
ponte Tauri simulada; o PDF e o LaTeX são produzidos pelo código de saída
real. A regressão Rust cobre edição, gravação, reabertura e histórico.
O primeiro teste detectou a marcação de nova peça depois de um retorno
antecipado; corrigido. O primeiro teste XML do SVG detectou atributos
de escopo Vue sem valor na serialização SSR; removidos somente na
montagem de teste, não no exportador.

Passaram `npm run build`, `test:toolbar`, `test:docs`, `test:editor`,
`test:drag`, `test:buscas`, `test:traducao`, `test:print` (14 casos),
`test:advanced`, `cargo test -p notker-desktop --locked --offline`
(88 passaram, 4 ignorados) e `git diff --check`. O PDF
`target/drag/criacao.pdf` tem uma página A4, duas fontes incorporadas
e nenhuma imagem; o SVG independente `target/print/criacao.svg` é XML
válido e contém fontes. O LaTeX exportado foi compilado com Gregorio e
LuaLaTeX em `target/criacao-exportacao/latex/main.pdf` (uma página A4;
aviso do Gregorio indicando nova compilação para estabilizar dimensões).
Os PDFs passaram pelo Ghostscript. A primeira compilação de LaTeX
coincidiu com a regeneração dos arquivos temporários pelo teste de
arrasto e foi repetida após sua conclusão. O teste de proveniência
com arquivos de saída reais e uma amostra PNG rasterizada pelo Poppler
confirmou os anexos GABC do PDF, XML do SVG e metadados do PNG
(validado pelo Pillow). Isso não testa o canvas do exportador PNG.
O monitor virtual continua indisponível por falha de permissão do
D-Bus; falta validar os diálogos nativos, descoberta pelo mouse e
exportação PNG de ponta a ponta. Permanecem os avisos de tamanho de
bundle e de ouvintes no teste simulado.

**Primeiro uso e boas-vindas sobre `fe86d64`** (30/12/2026) — A
configuração inicial solicita idioma, perfil, tema, vista, tela de
abertura e som ao editar. Usa `InitialPreferences.vue`, o mesmo
componente de controles de `SettingsDialog.vue`; idioma e tema
permitem prévia imediata e as demais preferências são confirmadas
em conjunto, inclusive quando todos os padrões são mantidos.
Preferências válidas de instalações existentes e a marca de tour
anterior dispensam o assistente; a limpeza de memória já remove
essas chaves. A recuperação de rascunho tem prioridade e a peça
recebida na abertura não é substituída. Nome de autor, incorporação
do GABC e opções avançadas continuam na janela de configurações.

A tela inicial destaca Nova partitura, agrupa as outras entradas,
mostra recentes (inclusive estado vazio) e oferece configurações,
tutorial, manual e tour. Todos esses comandos usam o registro
compartilhado, incluindo `file.importMedia`, que reutiliza a
importação existente com o filtro de PDF/imagem. Textos novos
traduzidos para PT/EN/IT.

Passaram `npm run build`, `test:toolbar`, `test:drag`, `test:docs`,
`test:buscas` e `git diff --check`. A regressão simulada cobre
migração, os três idiomas, perfil, tema, som, vista dividida,
abertura em branco, confirmação sem alterações, reabertura sem
assistente, acesso às configurações e preservação de arquivo
recebido. A primeira execução de `test:drag` falhou porque o teste
alterava controles consecutivos sem aguardar a atualização do Vue;
com uma espera entre as escolhas, passou. O D-Bus continua
bloqueado por permissão ao criar o socket; falta revisar visualmente
o primeiro uso e a tela inicial nos dois temas, três idiomas e
janelas estreitas. Avisos anteriores de bundle e ouvintes mantidos.

**Refinamento das boas-vindas e configurações** (30/12/2026) — A
captura do usuário mostrou que os três filhos do botão de recentes
herdavam as duas colunas de `sc-list__row` (nome deslocado e seta
em outra linha), além da aparência nativa do botão. A lista agora
tem uma superfície única, linhas compactas em três colunas
(ícone por tipo de arquivo, nome/pasta e seta), truncamento e
caminho completo na dica. Continua usando os IDs `recent:<path>`.

A configuração inicial e as preferências gerais compartilham o
nome de tratamento opcional, com saudação localizada na tela
inicial. A nova propriedade `displayName` não substitui `author`
nem é exportada. A escolha de guardar a partitura editável nos
PDFs, PNGs e SVGs está no primeiro uso e na seção Exportação,
com explicação do benefício e do acesso ao código/comentários
por quem receber o arquivo. Mantido `embedSource` desligado por
padrão, sem reativar em instalações existentes. A janela de
configurações agora tem navegação por Geral, Edição e som,
Exportação, Estilos, Atalhos e Memória; o atalho de busca de
memória aponta à seção correta. Rótulos novos em PT/EN/IT.

Passaram `npm run build`, `test:toolbar`, `test:drag`, `test:docs`,
`test:print` (14 casos), `cargo test -p notker-desktop --locked --offline
provenance::tests` (3 passaram) e `git diff --check`. A montagem simulada
testa saudação, migração, persistência da escolha, as seis seções e
abertura de recente pelo caminho, inclusive nome longo. O PDF
gerado no roteiro simulado entrega `embedSource: true` ao backend,
sem gravar o nome local como autor; o teste Rust verifica a
incorporação e recuperação em PDF, PNG e SVG. O D-Bus segue
bloqueado no ambiente; conferir no desktop a nova lista, as
preferências em janelas estreitas e os dois temas. Mantidos os
avisos do Vite e de ouvintes no teste simulado.

**Descoberta dos comandos** — A aba Editar reúne os comandos visíveis do menu
homônimo. Retirar sinais vem primeiro e continua em Notação. A busca do GregoBase
mostra as opções de retirada ao abrir. A busca de ações aceita “retirar episemas”
e “tornar edição vaticana”. A revisão do menu Inserir levou entrada por teclado,
nota após a seleção e quebra de linha a Notação, e texto acima da pauta a Texto.
Projeto reúne também as exportações SVG, PNG, PDF e LaTeX + GABC.

**Barra fixa e PDF** — Abrir, Salvar e imprimir ficam na aba Início. As ações
de comentário e escrita acima da pauta ficam em Texto. Abrir melisma permanece
em Início, Editar e Texto. A barra fixa mantém o teclado e as ferramentas de
ponteiro. Início e Projeto usam `file.print` para abrir a mesma prévia paginada.
**Exportar PDF…** salva o PDF vetorial com as fontes incorporadas. O comando
`project.printAll` abre a prévia com o projeto completo.

A revisão da exportação passou em `npm run build`, `test:toolbar`, `test:docs`,
`test:buscas`, `test:traducao`, `test:drag`, `test:print`, `test:advanced` e
`git diff --check`. A primeira execução do teste de arrasto falhou porque
o rótulo do botão estava em um nó de texto filho no renderizador simulado.
No monitor virtual, a automação inicial não pôde substituir a ponte Tauri.
O teste seguinte usou o diálogo nativo para salvar, confirmou a mensagem e
voltou ao editor. O Poppler encontrou uma página A4, quatro fontes incorporadas
e nenhuma imagem no PDF. O diálogo da impressora e a descoberta dos comandos
em sessões com usuários ainda precisam de revisão.

O teste de montagem compara os rótulos do menu Editar com a faixa e abre e
cancela a retirada de sinais. Antes da implementação, `test:drag` falhou pela
ausência da aba Editar e `test:buscas` pelo painel fechado. O teste de busca
passou após conferir a presença do atributo booleano `open` no DOM simulado.
Na primeira captura em 850 × 560, o botão da edição Vaticana ficava cortado.
Depois de movê-lo para cima, a lista ganhou 100 px nessa janela. Cliques no
monitor virtual confirmaram a marcação dos sinais, o recolhimento e a reabertura
do painel e a busca por “tornar edição vaticana”. A primeira tentativa de simular
resultados do GregoBase no desktop expirou. A revisão seguinte conferiu o espaço
da lista sem depender da resposta do serviço. Capturas em `target/revisao-editar`.
Falta repetir a matriz completa de temas, perfis e idiomas com a oitava aba.

**Revisão da faixa sobre `ea02124`** — No Linux com WebKitWebDriver e perfil
temporário, a rolagem cobria as legendas e a reprodução passava à segunda
linha em 850 × 560. As legendas ganharam espaço próprio e a barra fixa passou
de 74 para 43 px nessa janela. Capturas de referência em `target/antes`.
O novo teste de ícones falhou em Início antes da correção (14 ícones para 15
comandos). Também havia duplicações em Aparência e Projeto.

Após a correção, a automação percorreu as sete abas em 36 combinações de
perfil, tema, idioma e tamanho (850 × 560, 1280 × 720 e 1400 × 900). Conferiu
os limites dos botões e as duas extremidades onde havia rolagem. A barra fixa
ficou em uma linha. Capturas em `target/revisao-final`, com inspeção visual
por amostragem. Em monitor virtual do Mutter, cliques do WebDriver em 850 × 560
confirmaram a navegação pelas sete abas, a rolagem, a preservação da inserção
ao recolher e reabrir a faixa e a volta à seleção (`target/cliques-isolados`).
A descoberta por pessoas iniciantes e a revisão das demais janelas continuam
pendentes.

Passaram `npm run build`, os oito testes da tarefa 6, `npm run test:advanced`,
`cargo build --release --locked --offline`, `npm run docs:imagens` em diretório
de revisão e `git diff --check`. Persistem os avisos do Vite sobre
importação e tamanho de pacotes e o de 11 ouvintes de teclado no teste de arrasto.


### Resultado da implementação (30/12/2026)

- Oito categorias e dois perfis implementados; as preferências antigas são migradas para Avançado, preservando o estado salvo do painel. Instalações novas começam em Iniciante.
- Comandos compartilhados por ID, motivos de indisponibilidade, dicas e traduções. Sem alteração nos motores Rust ou formatos.
- Verificações automatizadas: build, toolbar, docs, editor, drag, buscas, nabc, traducao e print concluíram com sucesso. O teste de arrasto agora verifica também a faixa, mudança de perfil sem editar, inserção após selecionar, mudança de forma em trecho, abertura de modelos, acesso a Triplex, criação de projeto pela tela inicial e impressão dos dois cantos de um projeto pela faixa.
- O tour foi testado nos 12 passos, com alvos da faixa, troca temporária de categoria, restauração da aba e recolhimento, saída por botão, Esc e conclusão. O teste de catálogo verifica as traduções dos passos em inglês e italiano. Essas verificações são simuladas, não visuais.
- A primeira tentativa de captura encontrou `connect EPERM 127.0.0.1:4490`. A revisão da faixa acima conseguiu executar o WebKitWebDriver com acesso local autorizado e binário recompilado. As imagens publicadas foram preservadas.
- Avisos anteriores mantidos: tamanho dos chunks do Vite e MaxListenersExceededWarning no ambiente simulado do teste de arrasto.
- Não foi feito commit, publicação, alteração de versão ou personalização livre.

## Escopo e decisões de produto

O objetivo é que uma pessoa consiga começar um canto, encontrar as ferramentas musicais e produzir um PDF usando o mouse para navegar e o teclado apenas para preencher campos. O primeiro lançamento inclui oito abas, dois perfis, recolhimento, dicas de uso, comandos compartilhados e acesso permanente aos menus. Os perfis oferecem as mesmas funções.

A personalização livre de botões, abas arrastáveis, painéis destacáveis, importação de perfis e o novo painel de propriedades ficam para outra entrega. Também ficam de fora novas operações musicais, uma paleta gráfica de modelos compostos e mudanças no motor Rust, OMR, renderizador ou formatos de arquivo. Nesta entrega, facilitar o acesso aos modelos que já existem em `NoteDialog.vue`.

### Regras comuns a todas as tarefas

1. Manter o estilo visual do Notker. Reutilizar `parchment-design`, as variáveis de tema, `ui/scoreIcons.ts`, `ui/paletteSections.ts` e `@lucide/vue`. Não adicionar dependências.
2. Distinguir **aba de ferramentas**, **vista** e **ferramenta ativa**. Clicar na aba Texto apenas mostra comandos. Clicar em Editar letra abre a vista Texto. Trocar para a aba NABC durante uma inserção mantém o modo e a prévia até a pessoa escolher outro comando. A faixa atual continua informando o modo e oferecendo Voltar a selecionar.
3. Mudar aba, perfil ou recolhimento preserva documento, seleção, histórico, zoom manual, estado da reprodução e rascunhos. Respeitar o salvamento já existente ao sair de campos. Nenhuma dessas preferências deve aparecer no GABC ou no projeto.
4. Os menus, a busca, os atalhos, o botão direito e a barra devem chamar os mesmos manipuladores quando executam a mesma operação. Respeitar diferenças intencionais, como imprimir a vista Moderna e imprimir uma lista de cantos. Não invocar diretamente o backend nos novos componentes.
5. Cada botão tem nome acessível, dica traduzida, foco visível e estado ativo quando aplicável. O atalho exibido acompanha o definido pelo usuário. Para ações indisponíveis, mostrar o motivo em texto acessível também ao passar o mouse sobre o contêiner. Não depender do evento de um botão HTML desabilitado.
6. Manter as chaves internas independentes do idioma. Traduzir novos textos via `ui/i18n.ts` e `ui/languages.json` no formato existente, com português como chave e traduções inglesa e italiana. Evitar formatar arquivos inteiros em mudanças pequenas.
7. Ao final de cada tarefa de código executar `git diff --check` e `npm run build`. O build já inclui Vue TypeScript e Vite. Conferir também os arquivos novos com `git status --short`. Rodar os testes adicionais indicados em cada tarefa. Falha ou indisponibilidade deve ser registrada, nunca convertida em sucesso pelo simples fato de o app compilar.

## Tarefa 0 — Registrar o estado de partida

**Dependências** — Nenhuma. Sem alteração no editor.

1. Conferir `git status --short`, `git log -1 --oneline`, `node --version`, `npm --version` e `cargo --version`. Usar as dependências locais quando já instaladas.
2. Rodar individualmente os comandos abaixo e anotar falhas existentes. O teste de arrasto usa Cargo e uma ponte Tauri simulada. Não executar duas cópias simultâneas do mesmo teste.
3. Ler somente os trechos relevantes de `ui/App.vue` com `rg -n 'const menus|const viewTabs|data-tour|syllable-actions|const guidance|watch\(preferences' ui/App.vue`. Conferir `ui/actions.ts`, `ui/MenuBar.vue` e `ui/CommandPalette.vue`.

```sh
npm run build
npm run test:docs
npm run test:editor
npm run test:drag
```

**Referência desta análise** — No commit citado, `test:docs` e `test:drag` passaram. O segundo já emitiu um aviso `MaxListenersExceededWarning` de keydown. Registrar se a quantidade aumentar. O roteiro acima deve ser repetido ao iniciar a implementação, pois a base pode ter mudado.

**Aceite** — O executor sabe quais testes estão verdes antes da alteração e quais arquivos já tinham mudanças do usuário.

## Tarefa 1 — Dar identidade estável aos comandos

**Depende de 0.** Alterar `ui/actions.ts`, `ui/App.vue`, `ui/MenuBar.vue` e `ui/CommandPalette.vue`. Criar `tests/toolbar.mjs` e a entrada `test:toolbar` em `package.json`.

1. Acrescentar `id: string` a `MenuAction`. Adicionar `disabledReason?: string` traduzível. Preservar `run`, `checked`, `disabled`, `shortcut`, `searchOnly`, `anytime`, `keywords`, títulos e separadores.
2. Atribuir IDs às ações em `menus`, inclusive às geradas por laços. Usar os IDs das tabelas adiante para os comandos das barras. Nos demais, usar chaves semânticas como `file.home`, `tool.punctum`, `mark.r1`, `theme.auto`. Para vistas, mapear os seis índices explicitamente a nomes. Para recentes, usar a identidade do arquivo apenas internamente, sem expor o caminho em atributos de teste. Não usar tradução, texto exibido ou posição de um item como chave.
3. Em `ui/actions.ts`, criar `indexActions(menus: Menu[]): Map<string, MenuAction>` e `runAction(action: MenuAction)`. A primeira valida IDs ausentes e repetidos. A segunda ignora desabilitados e chama `action.run()` uma vez, sem argumentos. Preservar a ordem atual de fechar menus e a espera por `nextTick` da busca. Usar o ID como chave dos resultados.
4. Em `App.vue`, criar `const actionsById = computed(() => indexActions(menus.value))`. Indexar a lista final, depois da localização e do bloqueio da tela inicial. Só há uma definição reativa por comando. É importante que Salvar como, Reproduzir/Pausar, Desfazer e os atalhos mudem sem recriar a janela.
5. Manter `searchOnly` como filtro exclusivo do menu tradicional. Não usar esse campo para decidir a presença na barra. Manter a busca por sinônimos e sem acentos. Usar o motivo específico no lugar de “Indisponível agora” quando disponível.
6. Criar testes com `node:assert/strict` e o carregamento de TypeScript usado em `tests/editor.mjs`. Cobrir ID repetido, comando ausente, execução única, desabilitado sem efeito, busca por sinônimo e identidade ao mudar rótulo. Verificar a lista real de menus usando a captura existente em `tests/docs.mjs` antes de filtrar `searchOnly`.

**Aceite** — A interface permanece visualmente igual. Toda ação possui ID único. Pesquisar “melisma” encontra a janela de sílaba. A busca ainda oferece comandos indisponíveis ao digitar um termo. Rodar `npm run test:toolbar`, `npm run test:docs` e `npm run test:drag`.

## Tarefa 2 — Definir as barras e os perfis como dados

**Depende de 1.** Criar `ui/toolbar.ts`. Alterar `ui/preferences.ts` e `tests/toolbar.mjs`. Manter a aparência antiga até a integração dos componentes.

Separar a ordem dos comandos, os rótulos curtos e os ícones dos manipuladores. Um formato suficiente é o seguinte.

```ts
type InterfaceProfile = 'beginner' | 'advanced'
type ToolbarTabId = 'home' | 'edit' | 'notation' | 'lyrics' | 'nabc' | 'appearance' | 'study' | 'project'
type ToolbarGroup = { label: string; actions: readonly string[] }
type ToolbarTab = { id: ToolbarTabId; label: string; groups: readonly ToolbarGroup[] }
```

- Guardar o mapa de apresentação por ID, com ícone e rótulo curto opcional. Se o rótulo variar, usar o nome atual do comando. Manter uma lista comum de abas e comandos para os dois perfis. A ordem sugerida está nas tarefas 4A e 4B. Registrar os IDs novos junto com seus manipuladores nessas tarefas para não criar botões vazios.
- Criar uma função pura que resolva os grupos a partir do índice de ações. Testar referências inexistentes e duplicadas dentro da mesma aba. Reuso entre abas é permitido. Não guardar `run`, ícones ou objetos Vue em preferências.
- Acrescentar a `Preferences` os campos `interfaceProfile` e `toolbarCollapsed`. Preparar uma função pura para validar dados e aplicar padrões. Guardar a aba ativa só em memória, inicialmente `home`. Reabrir a faixa mostra a última aba da sessão.
- Diferenciar primeira instalação de dados antigos. Na ativação da tarefa 5, uma instalação nova começa em Iniciante, painel aberto e faixa expandida. Uma configuração antiga sem perfil começa em Avançado, com o valor salvo de `sidebar` e faixa expandida. Se faltar `sidebar` em dados antigos, usar o padrão antigo, recolhido. Dados ilegíveis voltam a padrões seguros. Valores inválidos não devem apagar outros campos válidos.
- Ao trocar explicitamente de perfil, aplicar o padrão de painel daquele perfil uma vez. Manter o recolhimento da faixa que a pessoa escolheu. Ao reiniciar respeitar o último estado manual do painel. Clicar no perfil já ativo não redefine nada. Reutilizar `notker.preferences` e atribuir um objeto novo a `preferences.value` para acionar o observador existente.
- Testar primeira instalação, migração dos dois valores antigos de `sidebar`, leitura após gravação, perfil inválido, JSON inválido, armazenamento indisponível e preservação de tema, andamento, autoria e demais preferências. Tema e atalhos têm chaves próprias e não devem ser regravados.

**Aceite** — Os testes de dados novos e antigos passam. Se a política nova de abertura já estiver ligada, atualizar nesse mesmo passo a expectativa inicial em `tests/drag.mjs` descrita na tarefa 5. Rodar `npm run test:toolbar` e `npm run test:drag`.

## Tarefa 3 — Montar a barra recolhível

**Depende de 2.** Criar `ui/ContextToolbar.vue` e, se útil, `ui/ActionButton.vue`. Integrar no cabeçalho de `ui/App.vue` e ajustar `ui/style.css`. Começar pela aba Início com os comandos já existentes da tabela da tarefa 4A. Atribuir os IDs dessa tabela na tarefa 1 sempre que o comando já existir. Para testar a navegação antes de 4A, usar uma segunda aba de teste apenas na montagem simulada.

### Organização da janela

| Região | Conteúdo |
| --- | --- |
| Menus | Logo, Arquivo, Editar, Inserir, Exibir, Ouvir, Ajuda, título e estado da gravação |
| Barra fixa | Vistas atuais, referência, seletor de peça quando aplicável, abrir, salvar, imprimir, desfazer, refazer, buscar ações, ferramentas de edição e reprodução atuais |
| Faixa de abas | Início, Editar, Notação, Texto, NABC, Aparência, Estudo, Projeto, controle Recolher ferramentas |
| Comandos da aba | Uma linha de grupos com nomes e ícones, recolhível |
| Área de trabalho | Painéis existentes, faixa contextual, pauta e controles de zoom |

1. Montar a nova faixa apenas com `editorOpen`, dentro do cabeçalho já protegido por `inert`. Não exibi-la na tela inicial nem na prévia de impressão. Manter a barra fixa existente no primeiro passo. Conectar os botões comuns ao índice com os IDs abaixo. Preservar as entradas especiais de tom, andamento, seleção de peça e a lógica de impressão.
2. Usar `file.open`, `file.save`, `file.print`, `edit.undo`, `edit.redo`, `help.search`, `view.reference`, `play.toggle` e `play.start`. Conferir eventuais diferenças entre bloqueios dos botões antigos e os menus. Se um rascunho impede salvar ou imprimir, manter a validação e a mensagem existentes. Nunca gravar o último GABC válido silenciosamente no lugar de um rascunho inválido.
3. Manter a estrutura de `Teleport` que move os controles para `#syllable-actions`, `#syllable-panel` e `#syllable-strip`. O estado `docked` depende da montagem de `SyllableWindow.vue`. O grupo de edição deve continuar montado mesmo se a faixa estiver recolhida. Não criar duas cópias ativas dos botões. Conservar os seletores `data-tour` e os títulos usados por testes quando o comportamento continuar igual.
4. O componente recebe abas resolvidas, aba ativa, perfil e estado de recolhimento. Emite a escolha da aba e a mudança de recolhimento. Usar um grupo de botões nativos com `aria-pressed` para a categoria, uma região identificada e `aria-expanded` no controle de recolher. Para usar `role="tablist"`, implementar também setas, Home, End, foco e associação dos painéis. Preferir os botões simples para reduzir o trabalho.
5. Clicar em uma aba recolhida expande a faixa já na categoria escolhida. Clicar de novo na aba ativa expandida a mantém aberta. O controle dedicado recolhe. Nenhuma troca de categoria chama `chooseTool`, `chooseMode`, `stop` ou muda `view`.
6. Distinguir no DOM as categorias das vistas por `data-toolbar-tab` e cada botão pelo `data-action-id`. Usar `type="button"` e mostrar estado pressionado apenas para alternativas ou ações alternáveis. Dicas devem explicar o resultado de um clique, sobretudo em botões de ícone.
7. Conter a largura com `min-width: 0`. Se os grupos excederem a largura, usar uma faixa rolável com botões de rolagem visíveis nas extremidades quando houver conteúdo fora da tela. Mostrar o item focado. Não exigir Shift, trackpad ou roda horizontal. Não criar rolagem horizontal na janela inteira.

**Aceite** — Recolher não desmonta a faixa contextual nem esconde Salvar, Buscar ações ou o caminho de volta à seleção. Abrir e fechar a janela de melisma ainda funciona. A troca de aba não altera a partitura. Adicionar testes de montagem, recolhimento e clique único. Rodar `test:toolbar`, `test:drag` e `test:docs` via `npm run`.

## Tarefa 4A — Conectar escrita, letra e seleção

**Depende de 3.** Trabalhar em `ui/App.vue`, `ui/toolbar.ts`, `ui/Palette.vue`, `ui/NoteDialog.vue` e testes. Cada linha abaixo define um grupo de ações. Os IDs definem a ordem sugerida. Ações existentes recebem o ID indicado, sem nova entrada duplicada.

| Aba e grupo | Rótulos curtos | IDs |
| --- | --- | --- |
| Início · Começar | Nova partitura, Abrir, GregoBase, Título | `file.new`, `file.open`, `file.gregobase`, `file.metadata` |
| Início · Escrita | Editar letra, Inserir notas, Mudar forma, Abrir melisma | `lyrics.edit`, `notation.insert`, `notation.shape`, `syllable.open` |
| Início · Saída | Salvar, Exportar PDF | `file.save`, `file.print` |
| Início · Trecho | Recortar, Copiar, Colar, Duplicar | `edit.cut`, `edit.copy`, `edit.paste`, `edit.duplicate` |
| Início · Seleção | Selecionar neuma, Selecionar sílaba | `select.neume`, `select.syllable` |
| Notação · Escrita | Inserir notas, Mudar forma, Neumas compostos | `notation.insert`, `notation.shape`, `notation.figures` |
| Notação · Sinais | Ritmo, Liquescência, Marcas da nota | `palette.rhythm`, `palette.liquescence`, `palette.marks` |
| Notação · Pauta | Divisões, Outras divisões, Acidentes e custos, Claves e quebras | `palette.bars`, `palette.extraBars`, `palette.accidentals`, `palette.clefs` |
| Notação · Ajustes | Ajustes da nota, Retirar sinais | `note.advanced`, `edit.clean` |
| Texto · Escrita | Editar letra, Tradução, Texto acima, Comentário | `lyrics.edit`, `lyrics.translate`, `lyrics.aboveMode`, `lyrics.comment` |
| Texto · Sílaba | Abrir melisma, Dividir, Unir, Anotações | `syllable.open`, `syllable.split`, `syllable.join`, `syllable.annotations` |
| Texto · Peça | Título e dados | `file.metadata` |

### Comportamentos que precisam de cuidado

- **Selecionar neuma e sílaba.** Usar as ações `searchOnly` já existentes. Remover apenas dessas duas a restrição de menu para que apareçam também em Editar. Selecionar sílaba significa selecionar as notas dela. Abrir melisma chama `lockSyllable`. Evitar confundir as duas operações.
- **Inserir notas.** Em vista editável, abrir `showSection('Neumas simples')` e ativar `chooseTool('punctum')` como ponto de partida explícito. Isso evita repetir uma barra ou clave guardada em `lastTool`. A pessoa pode escolher outra forma antes de clicar na pauta. Se a vista precisar mudar, aguardar `nextTick` para o observador de `view` não cancelar a ferramenta. Nenhuma nota é criada até clicar na pauta.
- **Mudar forma.** Requer uma nota ou seleção de notas. Preservar seleção e intervalo, desativar ferramentas incompatíveis e abrir Neumas simples com o comportamento de substituição. Conferir `noteChosen`, `selectedBar`, `activeNote` e `chosenNotes`. Não usar `chooseMode('select')` sem cuidado, pois ele limpa `noteChosen`. Manter o funcionamento atual da paleta fora desses comandos. A dica deve indicar os dois caminhos pelo mouse e explicar quando a próxima escolha modifica várias notas.
- **Neumas compostos.** Com uma nota ativa, abrir os ajustes diretamente na seção `patterns`, mesmo que `lastOpen` esteja em outra seção. Passar uma opção inicial a `NoteDialog` e preservar o comportamento de Ajustes da nota. A janela já contém seis figuras e 19 modelos. Abrir a janela não aplica o modelo. Sem nota apta, exibir “Selecione uma nota para montar o neuma”. Não oferecer inserção livre de um modelo no espaço vazio nesta etapa.
- **Grupos da paleta.** Mapear os sete comandos de sinais e pauta para o nome exato de cada seção de `sectionIcons` e usar `showSection`. Abrir um grupo não aplica símbolo. Se uma busca da paleta estiver escondendo o grupo, limpar o filtro ao pedir explicitamente o grupo. Manter as condições atuais de cada sinal.
- **Texto.** Usar `editLyric`, `translate`, o modo existente “Vários textos acima da pauta”, `editComment` e as ações de divisão, união e anotações. Conferir `splittable` e as restrições de NABC. Se a sílaba ou a próxima tem NABC, informar o impedimento real. Evitar comandos ativos que alterem a nota anterior quando apenas um texto ou sinal estiver selecionado.

**Aceite** — Por mouse, selecionar uma nota, inserir outra sem substituir a primeira, mudar a forma da segunda, aplicar um modelo, desfazer uma vez e voltar ao estado anterior. Repetir Mudar forma com duas notas selecionadas. Confirmar que as ações de texto abrem o campo correto. Cobrir visualmente a indicação do modo de inserção e a saída por Voltar a selecionar. Rodar `test:toolbar`, `test:drag`, `test:traducao` e `test:docs`.

## Tarefa 4B — Conectar NABC, aparência, estudo e projetos

**Depende de 4A.** Completar `ui/toolbar.ts` e `ui/App.vue`. Consultar `ui/NabcEdit.vue`, `ui/EngravingPanel.vue`, `ui/panelSections.ts`, `ui/ProjectPanel.vue`, `ui/ModernBar.vue` e `ui/WelcomeScreen.vue`.

| Aba e grupo | Rótulos curtos | IDs |
| --- | --- | --- |
| NABC · Notação antiga | Inserir neumas, Editar neuma, Catálogo e nomes | `nabc.insert`, `nabc.edit`, `nabc.catalog` |
| NABC · Disposição | Duplex e Triplex, Revisar campos | `appearance.nabc`, `nabc.review` |
| Aparência · Estilos | Aparência da peça, Gerenciar estilos | `view.appearance`, `settings.styles` |
| Aparência · Seções | Título, Textos, Pauta e notas, Composição, Dimensões, Notações antigas | `appearance.heading`, `appearance.text`, `appearance.music`, `appearance.layout`, `appearance.spacing`, `appearance.nabc` |
| Estudo · Leitura | Moderna, Partitura, Letras GABC, Referência | `view.modern`, `view.score`, `view.staffLetters`, `view.reference` |
| Estudo · Som | Altura original, Voltar ao início | `play.resetPitch`, `play.start` |
| Projeto · Organizar | Novo projeto, Transformar em projeto, Salvar projeto como | `project.new`, `project.convert`, `project.saveAs` |
| Projeto · Saída | PDF do projeto, Exportar todos os GABC | `project.printAll`, `file.saveAsGabc` |

1. **NABC.** `openNabcCatalog()` abre a paleta de inserção. O catálogo de nomes é a ação Exibir → Neumas, que abre `NeumesDialog`. O botão Editar usa `editNabc` com o alvo correto, preservando camada e segmento escolhidos. Conferir a seleção de um neuma de Laon na segunda camada. Revisar chama `reviewNabc` quando `issues.length > 0`. Sem pendências, mostrar “Não há campos sem desenho”. Manter letras e alinhamento no editor NABC existente.
2. **Aparência.** Criar um único auxiliar para `showPanel('style')`, `setSection(nome, true)`, `await nextTick()` e rolagem até a seção. Usar um atributo estável no elemento `details` dentro do painel aberto. As chaves atuais são “Título e subtítulo”, “Textos”, “Pauta e notas”, “Composição”, “Dimensões e espaços” e “Notações antigas”. Abrir Duplex e Triplex não altera o estilo nem o número de linhas do arquivo. Não selecionar por texto traduzido nem atingir o painel de configurações gerais.
3. **Estudo.** Reusar controles existentes de reprodução e vista moderna. Garantir Tom e BPM acessíveis também em janela estreita, por exemplo movendo os controles para Estudo quando não couberem na barra fixa. Evitar entradas duplicadas com estados divergentes. A transposição de reprodução deixa o GABC intacto.
4. **Projeto.** Reutilizar a ação Novo projeto do menu e adicionar um cartão na tela inicial com essa mesma ação. A verificação de `opened` evita conversão se o usuário cancelar. Usar `openPrint` com todos os índices, seguindo o botão PDF do projeto. A ação de exportação muda de rótulo com o documento. Mostrar o botão de exportar todos apenas em projeto. Sem projeto, oferecer Novo projeto e Transformar em projeto. Com projeto, manter as ações específicas de grupo e canto na árvore, onde o destino é explícito. Nunca escolher automaticamente o primeiro grupo para importar.
5. **Disponibilidade.** Usar os bloqueios de `editable`, `pending`, `applying`, `inspecting`, `modern`, `lockedGroup`, seleção e texto pendente já presentes. Um comando exclusivo da barra pode ser registrado em `menus` com `searchOnly: true` para também aparecer na busca. Para comandos que só navegam até um painel, permitir a mudança de vista já prevista por `leaveForPanel` quando segura. Nunca abandonar edição inválida para abrir outro painel.

**Aceite** — O catálogo de nomes e a inserção NABC abrem destinos distintos. Acessar Triplex expande a seção correta. Um projeto de dois cantos leva ambos à prévia de impressão. Cancelar Novo projeto mantém a peça editada. Rodar `test:toolbar`, `test:drag`, `test:nabc`, `test:editor`, `test:print` e `test:docs`.

## Tarefa 5 — Ativar os dois perfis e testar o espaço disponível

**Depende de 4B.** Alterar `ui/preferences.ts`, `ui/App.vue`, `ui/SettingsDialog.vue`, `ui/ContextToolbar.vue`, `ui/style.css`, `ui/languages.json` e os testes.

| Comportamento inicial | Iniciante | Avançado |
| --- | --- | --- |
| Comandos da faixa | Ícone e nome curto | Ícone com nome na dica |
| Categorias | Nomes sempre visíveis | Nomes sempre visíveis |
| Painel lateral | Expandido | Recolhido com ícones |
| Orientação | Explicar o próximo clique | Resumir a ação |
| Ferramenta ativa e saída | Sempre identificadas | Sempre identificadas |

- Adicionar “Perfil da interface” em Editar → Configurações → Geral → Interface. Em Exibir, incluir duas ações marcáveis “Interface iniciante” e “Interface avançada” e uma ação “Mostrar ferramentas” para expandir ou recolher a faixa. O menu atual é plano. Compartilhar a lógica de mudança de perfil entre as duas entradas. Deixar os perfis acessíveis na tela inicial e o recolhimento disponível quando há editor.
- Ativar os padrões e a migração da tarefa 2. Os presets de `ui/presets.ts` são estilos da partitura e continuam independentes. Usar nomes como `interfaceProfile` para evitar confusão.
- Revisar as dicas de `guidance` e da paleta. No perfil iniciante, explicar como inserir, substituir, sair de um modo e desfazer pelo mouse. Não depender de Esc, Shift ou Ctrl. Não remover atalhos existentes.
- Conferir os pontos de quebra de `ui/style.css` em 1480, 1280, 1100 e 1000 px. A janela Tauri inicia em 1400 × 900 e admite 850 × 560. Comprimir primeiro os grupos secundários. Os nomes das categorias devem permanecer alcançáveis. Garantir espaço para a pauta com painel, referência e projeto abertos. Se necessário usar recolhimento temporário em janela estreita, sem sobrescrever a escolha salva.
- Em `tests/drag.mjs`, revisar a seção inicial que exige `rail`, lista botões ausentes e compara a ordem de controles. Verificar a nova posição por região. Iniciar em perfil Iniciante e comprovar o painel aberto. Recolher pelo botão e repetir o fluxo original da coluna de ícones. Testar também Avançado. Substituir buscas ambíguas por título por seletores limitados à região ou por ID. Manter as verificações musicais.
- Em `tests/toolbar.mjs`, verificar que o conjunto de comandos não diminui entre perfis, que o rótulo acessível existe em modo compacto, que todos os IDs usados se resolvem e que cada nova chave tem traduções. Exercitar troca de perfil, recolhimento e remontagem com armazenamento simulado.

**Aceite** — A mudança de perfil funciona sem reiniciar e sem marcar a peça como editada. Reabrir preserva perfil, visibilidade da faixa e escolha manual do painel. Nomes e dicas respondem à mudança de idioma. Rodar `test:toolbar`, `test:drag`, `test:editor` e `test:docs`.

## Tarefa 6 — Tour, documentação e validação final

**Depende de 5.** Atualizar `ui/tour.ts`, `ui/TourGuide.vue` se necessário, `ui/HelpDialog.vue`, `docs/tutorial.md`, `docs/manual.md` e `docs/roteiro-usuario.md`. Verificar `tools/capturas.mjs`, `tests/docs.mjs` e o README.

1. Mostrar no tour onde escolher a categoria, como recolher e onde trocar perfil. Reaproveitar passos quando possível. Se a quantidade mudar, atualizar o convite em `WelcomeScreen.vue` e os textos que dizem doze passos. O tour deve encontrar alvos visíveis mesmo com faixa recolhida. Se expandir temporariamente, restaurar aba e recolhimento ao sair pelo botão, por Esc ou ao concluir. Não persistir a expansão temporária.
2. Revisar o tutorial que pressupõe painel recolhido, as instruções de inserção com Esc, a diferença entre aba e vista Texto e o caminho para os modelos de neumas. Preservar os nomes exatos dos menus. Os documentos são exibidos também dentro do app.
3. Conferir seletores das capturas, especialmente “Aparência”, “Paletas” e “Buscar ações”. Quando houver sessão gráfica Linux, WebKitWebDriver e binário atualizado, rodar `cargo build --release` e `npm run docs:imagens`. Inspecionar o resultado antes de substituir imagens antigas. Se não houver ambiente gráfico, registrar a pendência.
4. Rodar a bateria abaixo a partir da raiz. Verificar o código de saída de cada comando.

```sh
npm run build
npm run test:toolbar
npm run test:docs
npm run test:editor
npm run test:drag
npm run test:buscas
npm run test:nabc
npm run test:traducao
npm run test:print
git diff --check
git status --short
```

### Roteiro de aceite por mouse

Executar no aplicativo desktop com `cargo run` em um perfil de teste. Não apagar a memória real do usuário. Usar textos digitados somente em campos de conteúdo ou busca. Para medir descoberta, dar ao participante só a primeira coluna. Registrar primeiro clique, resultado, tempo e necessidade de ajuda.

| Tarefa para o participante | Resultado observado pelo avaliador |
| --- | --- |
| Começar uma partitura com “Ky-ri-e” | Cria as sílabas, encontra a paleta e põe uma nota em cada uma |
| Inserir outra nota depois de selecionar uma existente | A primeira permanece intacta e a contagem sobe em uma |
| Mudar uma nota para virga | A contagem fica igual e apenas o alvo muda |
| Criar um torculus e depois desfazer | Encontra os modelos e desfaz uma única operação |
| Trabalhar em um melisma e voltar à pauta | A janela ampliada mantém paleta, seleção e borracha operantes |
| Traduzir uma sílaba e acrescentar “Schola” | A tradução aparece abaixo e a indicação acima da pauta |
| Consultar um neuma e trocar a disposição Triplex | Encontra catálogo e disposição sem editar código |
| Selecionar a sílaba e ouvir só as notas dela | Reprodução começa e termina na seleção |
| Mudar perfil e recolher a faixa | Seleção, modo e conteúdo permanecem intactos |
| Abrir um projeto, reunir dois cantos e gerar um PDF | A prévia contém os cantos esperados na ordem escolhida |
| Salvar, reabrir e voltar ao perfil inicial | Arquivo e preferências são restaurados corretamente |

### Verificações de regressão para o executor

- [ ] Conferir os dois perfis em 1400 × 900, 1280 × 720 e 850 × 560. Em janela mínima, alcançar os extremos de todas as abas pelo mouse e verificar sobreposição de menus, dicas e pauta.
- [ ] Conferir temas Pergaminho e Vigília e os três idiomas. Testar pelo menos uma janela mínima em italiano e outra em inglês.
- [ ] Alternar entre as seis vistas. Em Código, provocar erro e comprovar que mudanças de aba não descartam o rascunho. Em Moderna, conferir impressão e transposição. Em Inspecionar, confirmar o bloqueio da edição.
- [ ] Testar nota, barra, texto, neuma antigo, intervalo e seleção vazia. Um comando desabilitado explica o pré-requisito e nunca opera sobre a seleção anterior.
- [ ] Testar todos os passos do tour e atalhos já configuráveis. Verificar que clique, Enter e Espaço em botões não disparam duas operações.
- [ ] Confirmar que nenhuma mudança de perfil altera o estilo geral, o estilo da peça, o histórico ou o GABC. Testar recuperação e cancelar uma troca de arquivo com alterações pendentes.

**Critério de conclusão** — As oito abas estão ligadas a comandos reais. Os dois perfis funcionam com mouse, incluindo na janela mínima. Testes que já passavam continuam passando. Registrar verificações manuais pendentes separadamente dos resultados automatizados. Uma montagem simulada não comprova legibilidade nem descoberta por iniciantes.

## Se o prazo apertar

Preservar o registro de ações, o recolhimento, os dois perfis e os testes. A redução de menor risco é lançar primeiro Início, Notação e Texto, mantendo as demais operações nos caminhos atuais. Nesse caso, documentar o escopo reduzido, adaptar a tarefa 5 para depender de 4A e executar a tarefa 6 sobre as três abas entregues. Não mostrar categorias vazias. O plano principal continua sendo entregar as oito.

## Depois do lançamento

A sequência de personalização, de favoritos até o intercâmbio de perfis, está nas tarefas P1 a P4 do [plano de implementação](plano-implementacoes.md#5-personalização-da-interface).
