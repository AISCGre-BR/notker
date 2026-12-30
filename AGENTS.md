# Trabalhando no Notker

Notker é um editor de canto gregoriano, com biblioteca musical, renderizador,
OMR e interface desktop independentes. Use estas instruções para trabalhar no
repositório; mantenha os detalhes de cada módulo na documentação correspondente.

## Antes de editar

1. Leia o pedido e execute `git status --short` e `git log -1 --oneline`.
   Preserve mudanças locais, inclusive arquivos novos; não presuma uma árvore limpa.
2. Consulte [docs/continuidade.md](docs/continuidade.md) para localizar o módulo,
   a documentação especializada, os testes e o ponto de retomada.
3. Para pedidos amplos, divida o trabalho em tarefas pequenas com dependências,
   escopo, critério de aceite e verificações. Ao retomar um plano, execute a
   primeira tarefa pendente aplicável, não as já concluídas.
4. Confirme os símbolos e caminhos no código atual. Documentos datados,
   protótipos e `reference/` são referências históricas, não instruções para
   substituir a implementação atual.

## Invariantes de arquitetura

- `src/`: o modelo musical em Rust é a fonte de verdade. GABC e GLY são
  formatos de entrada/saída; preserve grafia, comentários, cabeçalhos, ordem,
  segmentos e campos NABC sempre que possível. Não mantenha um segundo modelo
  musical que possa ficar dessincronizado.
- `src-tauri/src/`: alterações passam pelo editor e pelo histórico de revisões;
  uma operação composta deve ser atômica e um erro não deve destruir a revisão
  válida ou o rascunho do usuário.
- `render/`, `wasm/`, `ui/layout.ts` e `ui/Sheet.vue`: mantenha a
  correspondência entre o renderizador independente e a projeção/desenho do
  editor. Use as unidades e opções existentes, respeite fontes e índices de
  edição; o Gregorio é referência de comparação, não requisito de execução.
- `omr/`: biblioteca independente da interface. Priorize visão computacional
  e regras verificáveis antes de propor uma rede neural. Preserve resultados
  intermediários, indicação de incerteza e sobreposição de revisão. Não
  confunda desempenho sintético com precisão em fotografias de livros.
- `ui/`: use Vue/TypeScript e Parchment Design existentes. Compartilhe
  comandos por ID estável em `ui/actions.ts` e `ui/App.vue`; a barra,
  menus e busca não devem implementar ações paralelas. Reutilize operações
  existentes, exponha estados desabilitados e preserve as preferências,
  seleção, histórico, rascunhos e documentos nas mudanças de interface.
- Priorize descoberta de comandos pelo mouse, previsibilidade do próximo
  clique, consistência entre controles, feedback de ferramenta e seleção,
  exposição gradual de opções avançadas e facilidade de desfazer.
  Para a preparação dos testes com usuários, siga a revisão pendente do
  [plano de barras e perfis](docs/plano-barras-e-perfis.md).
- Traduza novos textos de interface com `ui/i18n.ts` e `ui/languages.json`
  (chave em português, inglês e italiano). Não use texto traduzido como ID.
- GABC é o formato de edição textual; `.notker` organiza projetos e seus
  textos GABC. GLY continua experimental na biblioteca/terminal.
  Não altere contratos, formatos, dependências ou versões sem necessidade
  demonstrada e sem explicar a mudança. Preserve as licenças das referências.

## Verificar e entregar

- Execute os testes relevantes para o módulo (mapa em
  [docs/continuidade.md](docs/continuidade.md)). Para mudanças Vue/TS, rode
  também `npm run build`; sempre execute `git diff --check`.
- Adicione um teste de regressão quando corrigir um erro. Registre comandos e
  resultados reais, inclusive falhas anteriores, dependências ausentes e
  verificações manuais pendentes. Compilar não equivale a validar a interface.
- Atualize somente a documentação afetada e o progresso da tarefa executada.
  Não crie um novo plano concorrente para o mesmo trabalho.
- Não baixe corpora privados ou fontes de referência sem autorização; use
  materiais disponíveis e licenciados ou exercícios originais. Não inclua
  partituras protegidas sem autorização, dados pessoais, credenciais,
  artefatos gerados ou fotos privadas no Git. Use `target/` para resultados temporários.
- Não publique, faça commit, altere versão, apague preferências reais ou
  reverta alterações locais sem solicitação explícita.
- Ao terminar, indique alterações, testes, limitações e o próximo passo.
