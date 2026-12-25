# Notker 0.2.0 · Roteiro de testes manuais

**Pessoa** ____________________  **Data** __________  **Sistema e escala de tela** ____________________

Abra o editor com `cargo run`. Em **Aparência**, restaure os padrões. Use fones ou caixas de som e mantenha o volume baixo. Para um teste rápido, faça primeiro os itens **01, 02, 05, 09, 13, 18, 22 e 26**.

Use `Ctrl+O` para abrir [edicao-02.gabc](../examples/edicao-02.gabc). A peça contém 39 notas. Volte ao original antes de cada item, salvo indicação em contrário. Use `Ctrl+Z` ou reabra o exemplo descartando apenas as alterações do teste. Salve cópias em uma pasta separada. Ao conferir a grafia GABC, abra a cópia em um editor de texto.

| Trecho | Notas | Referência |
| --- | --- | --- |
| Ky-ri-e | 1–4 | Um *pes* vertical em “Ky” e uma mora em “e” |
| A-ve | 5–8 | Três notas em “A” e uma em “ve” |
| Ma-ri-a | 9–14 | *Oriscus* em “Ma” e duas inclinadas em “ri” |
| Stel-la | 15–18 | Dois episemas em “Stel” |
| A-men | 23–28 | Fusão explícita e automática |
| Li-mi-tes | 29–31 | Extremos inferior e superior da pauta |

Marque o quadrado após observar o resultado. Se algo falhar, registre o número, o arquivo, o zoom, os passos e o que apareceu. As verificações de áudio, foco e ponteiro precisam ser feitas na janela real.

## Nota e ponteiro

- [ ] **01 · Seleção.** Em “Ky”, clique na nota inferior e depois na superior. O rodapé distingue as notas 1 e 2. Repita a 75%, 100% e 125%, inclusive perto da borda de cada nota. Um clique com leve tremor não altera a música.
- [ ] **02 · Arrasto.** Em “Stel”, suba a nota central um grau. Durante o arrasto, a pauta permanece imóvel. Ao soltar, ouça um si uma vez. A cópia GABC contém `Stel(g_i_g)`. Um único `Ctrl+Z` restaura `g_h_g` e `Ctrl+Shift+Z` refaz a mudança.
- [ ] **03 · Cancelamento.** Arraste a mesma nota dois graus para baixo. Confira a mudança de desenho. Repita cancelando por Esc, botão direito, retorno à posição inicial e troca de janela. A prévia desaparece sem som, alteração pendente ou nova operação de desfazer.
- [ ] **04 · Limites.** Tente elevar “mi” de “Limites” e baixar “Li”. Solte também sobre outra pauta. A prévia indica o limite e a peça permanece intacta. Repita após rolar a página e ocultar o painel lateral.

## Paletas e sinais

- [ ] **05 · Inserção.** Escolha Virga. Aponte para a coluna do *pes* de “Ky” e procure no rodapé “depois da nota 1”. Mova na vertical sem ouvir som e clique na altura da nota inferior. A virga entra entre as duas originais, soa um sol uma vez e fica selecionada. Confira 40 notas e `Ky(ggvh)`. A ferramenta permanece ativa até Esc.
- [ ] **06 · Arrastar da paleta.** Arraste uma Mínima para a pauta e solte. Confira uma única divisão. Desfaça. Arraste uma Mora sobre uma nota. Repita soltando fora da pauta. Só o primeiro destino válido recebe a marca.
- [ ] **07 · Divisões.** Insira Mínima, Menor, Maior e Final, uma de cada vez. Confira a prévia no interior de “A” e na extremidade de “ve”. Saia da ferramenta e remova o sinal pelo botão direito. Nenhuma nota deve mudar de posição musical.
- [ ] **08 · Clave.** Insira uma clave de fá na terceira linha antes de “Ma”. A nota 9 passa de sol para mi e mantém a posição na pauta. Saia da ferramenta com Esc. O botão direito na clave repetida no início da pauta seguinte não deve oferecer remoção. Remova a clave inserida e confirme o retorno ao sol. Repita antes de “Stel” e confira que a clave escrita no início da segunda pauta aparece uma só vez e pode ser removida.
- [ ] **09 · Quebra.** Introduza uma quebra entre “Ky” e “ri”. “ri” passa ao sistema seguinte e uma seta aparece na margem anterior. Com Esc, saia da ferramenta. Remova a quebra pelo botão direito na seta. Tente uma quebra antes da primeira nota. O editor recusa a operação sem alterar a peça.

## Menu de contexto

- [ ] **10 · Alcance.** Clique com o botão direito na nota 6. Alterne entre Nota, Neuma e Sílaba. O destaque muda de uma nota para as três notas de “A”. Feche com Esc. Experimente também `Shift+F10`, Tab e Enter.
- [ ] **11 · Ritmo e forma.** Na nota 8, aplique mora e os dois episemas. Reabra o menu entre as ações. Troque a forma para virga. A altura, as marcas e o número de notas permanecem. Acione cada sinal novamente para removê-lo.
- [ ] **12 · Extremidades.** Na nota 6, abra Neuma. Aplique *initio debilis* e teste separadamente *deminutus*, *auctus* ascendente e descendente. No GABC, o ataque fica antes da primeira nota e a terminação após a última. Normal retira a terminação.
- [ ] **13 · Substituir ou acrescentar.** Em “A” de “Ave”, escolha Pes e substitua três notas por duas. Confira 38 notas no total. Desfaça e use Acrescentar na primeira nota de “A”. Confira 40 notas e a mesma letra.
- [ ] **14 · Orientação.** Na nota 9, alterne o *oriscus* entre ascendente, descendente e automático. Na nota 12, experimente Reta. Salve e reabra. A orientação explícita deve permanecer e a automática deve ficar sem dígito de orientação.
- [ ] **15 · Fronteiras.** Após a nota 5, escolha Fundir, Sem espaço, Separar e Automático. Confira sucessivamente `g@hg`, `g!hg`, `g/hg` e `ghg`. Compare com as grafias de “A-men”, que devem permanecer intactas.

## Letra e comentários

- [ ] **16 · Edição direta.** Clique em “ve” ou selecione a nota 8 e pressione F2. Troque a letra e confirme com Enter. Repita com Esc. Confira que apenas a primeira edição foi gravada. Digitar parênteses deve gerar um aviso sem perder a música.
- [ ] **17 · Navegação.** No campo de “Ky”, digite “Ký” e hífen. O campo passa para “ri” na mesma palavra. Use espaço para iniciar outra palavra e `Ctrl+←/→` para navegar. Na última sílaba, use hífen para criar uma nova antes da barra final e digite “que”. Confira também a edição em lote com `Ctrl+L`.
- [ ] **18 · Unir e dividir.** Abra Sílaba em “A” e escolha Unir à próxima. “Ave” fica com quatro notas. Divida antes da nota 8, usando “A” e “ve”. A prévia deve indicar três notas e uma nota. Após confirmar, o texto volta à distribuição original.
- [ ] **19 · Comentários.** Adicione duas linhas em Sílaba → Comentários. Passe o mouse pelo marcador amarelo. Altere uma linha, salve e reabra. A anotação continua na mesma sílaba. Apague as duas linhas e confirme que o marcador desaparece.

## Passagens e navegação

- [ ] **20 · Seleção.** Clique na nota 2 e use Shift+clique na 16. As notas 2 a 16 ficam realçadas, inclusive entre pautas. Ajuste as pontas com `Shift+←/→`. Repita arrastando desde um espaço livre da margem. Aproxime o ponteiro da borda inferior em 200% e confira a rolagem automática. Esc desfaz a seleção.
- [ ] **21 · Audição.** Selecione as notas 5–7 e pressione Espaço. A execução termina antes de “ve”. Repita em outro andamento e interrompa durante a primeira nota. A seleção permanece.
- [ ] **22 · Copiar e duplicar.** Selecione as notas 5–8. Use `Ctrl+C`, clique em “la” e pressione `Ctrl+V`. “A-ve” aparece após “la” com quatro notas. Desfaça uma vez. Selecione apenas as notas 5–6 e use `Ctrl+D`. Duas notas são acrescentadas dentro de “A”, sem outra sílaba.
- [ ] **23 · Transposição.** Selecione as notas 15–17 e pressione ↑. Todas sobem um grau, sem perder os episemas. Desfaça de uma vez. Selecione 29–31 e tente subir ou descer. A operação deve falhar por inteiro, inclusive nas notas que caberiam.
- [ ] **24 · Excluir e recortar.** Selecione 5–8 e pressione Delete. Confira o texto e a contagem antes de cancelar. Repita e confirme. As letras ficam no lugar. Desfaça. Com `Ctrl+X`, confirme e cole após outra sílaba. Verifique o destino indicado no botão Colar.
- [ ] **25 · Página.** Com a partitura ampliada, mova-a com o botão central. Use Ctrl+roda sobre uma nota longe das margens. O ponto sob o ponteiro deve permanecer estável enquanto houver espaço para rolar. Repita em Dividido. A navegação não altera a música.

## Persistência e formatos

- [ ] **26 · NABC.** Abra [edicao-02-nabc.gabc](../examples/edicao-02-nabc.gabc). Em “ri”, suba a segunda nota um grau. Confira o aviso de revisão. Salve uma cópia GABC e confirme `ri(i|vi|k|ta)`, `Ky(gh|pe)` e “Respirar”. Abra a cópia. Dividir e unir grupos com NABC devem estar desativados.
- [ ] **27 · Cópia com anotações.** No mesmo exemplo original, duplique as duas notas de “Ky”. Confira na cópia gravada duas ocorrências de `Ky(gh|pe)` e de “Respirar”. Copie a sílaba completa e tente colá-la no exemplo sem NABC. O editor deve recusar a colagem incompatível.
- [ ] **28 · Reabertura.** No exemplo de 39 notas, suba a nota 16 um grau. Desfaça e refaça. Troque “Stel” por “Stél” e acrescente dois comentários, “Apoiar” e “Sem pausa”. Salve em GABC e GLY com nomes novos. Abra cada cópia e confira as 39 notas, o *torculus* com dois episemas em `Stél(g_i_g)`, os dois comentários e as duas quebras explícitas. Registre os avisos de conversão.
- [ ] **29 · Exportação.** Deixe uma seleção ativa e exporte SVG, PNG e PDF. Os arquivos devem mostrar só a partitura, sem seleção, marcas de edição, setas de quebra ou campos de texto. Exportar não deve marcar o documento como salvo.
- [ ] **30 · Fechamento.** Faça uma edição e tente abrir outro documento ou fechar a janela. Escolha Cancelar e confirme que a alteração permanece. Salve, reabra e confira que a peça não aparece como modificada.

## Registro de falhas

| Item | Arquivo e zoom | Passos para reproduzir | Resultado observado | Gravidade |
| --- | --- | --- | --- | --- |
| | | | | |
| | | | | |
| | | | | |

Dê prioridade a perdas de informação, gravações incorretas e alterações que não possam ser desfeitas. Anexe a cópia GABC ou GLY e uma captura de tela quando ajudarem a reproduzir a falha.
