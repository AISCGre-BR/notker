<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { onBeforeUnmount, onMounted } from 'vue'

const emit = defineEmits<{ close: []; tutorial: [] }>()
const tasks = [
  ['Achar uma ação', 'Escolha uma categoria de ferramentas, use os menus ou clique em Buscar ações e digite o que quer fazer.'],
  ['Mudar o perfil da interface', 'Em Exibir, escolha Interface iniciante ou Interface avançada. A seta junto às categorias recolhe a faixa.'],
  ['Começar uma peça', 'Nova partitura, escreva a letra com hífens (Ky-ri-e e-le-i-son) e clique em “Criar sílabas”.'],
  ['Mudar a altura', 'Arraste a nota para cima ou para baixo, ou selecione e use ↑ ↓.'],
  ['Acrescentar notas', 'Na aba Notação, clique em Inserir notas, escolha a forma e clique na pauta. Use Voltar a selecionar para terminar.'],
  ['Mudar a forma de uma nota', 'Selecione a nota, escolha Notação, clique em Mudar forma e depois em Punctum, Virga, Quilisma… Vale também para várias notas.'],
  ['Fazer um melisma', 'Selecione uma nota da sílaba. Na aba Início, clique em “Abrir melisma” e clique várias vezes na pauta.'],
  ['Escrever a letra', 'Clique duplo na sílaba, ou F2. Hífen passa à próxima sílaba; espaço começa outra palavra.'],
  ['Voltar a selecionar', 'Esc, o botão direito ou a ferramenta Selecionar, na barra. A moldura colorida indica que um clique insere ou apaga.'],
  ['Só olhar a partitura', 'A ferramenta Mão move a folha sem mudar nada. A ferramenta Zoom amplia a área que você arrastar.'],
  ['Escrever em GABC', 'Ctrl+K e digite. A pauta acompanha o que você escreve.'],
  ['Pôr episemas em várias notas', 'Selecione o trecho e clique em Episema H. Se alguma nota já tem, o primeiro clique tira de todas.'],
  ['Colocar uma barra', 'Escolha uma Divisão na paleta e clique onde ela deve ficar.'],
  ['Começar outra linha', 'Ctrl+Enter depois da sílaba selecionada. O mesmo atalho desfaz a quebra.'],
  ['Marcar Schola ou Todos', 'Na aba Texto, clique em “Vários textos acima da pauta”. Clique no lugar e escreva, ou escolha uma sugestão.'],
  ['Pôr a tradução', 'Vista Texto. Escreva em sílabas (Se-nhor, ten-de), e cada uma fica sob a sua nota.'],
  ['Mudar a cor de um texto', 'Clique nele. A cor e o tamanho aparecem acima da folha. A estrela guarda uma cor.'],
  ['Pôr uma liquescência', 'Selecione uma nota do neuma e escolha em Liquescência, na paleta. Outro clique tira.'],
  ['Achar um ajuste raro', 'Na aba Notação, clique em Ajustes da nota ou Neumas compostos.'],
  ['Dar um título', 'Clique em “+ Título”, no alto da folha, ou clique duplo no título que já existe.'],
  ['Retirar episemas, ij. e *', 'Editar › Retirar sinais. Na busca do GregoBase há a mesma opção.'],
  ['Apagar', 'Selecione a nota, a barra ou o ↵ e tecle Delete, ou use a Borracha, que apaga qualquer elemento.'],
  ['Desfazer', 'Clique em Desfazer ou Refazer, na barra principal.'],
  ['Ouvir', 'Botão ▶ ou a tecla Espaço.'],
  ['Selecionar qualquer elemento', 'Clique nele, ou arraste um retângulo sobre vários. Ctrl + clique acrescenta ou tira; Shift + clique leva tudo até ali.'],
  ['Copiar um trecho', 'Arraste a partir de um espaço vazio da pauta, depois Ctrl+C e Ctrl+V.'],
  ['Copiar de um livro', 'O botão “Referência”, na barra, abre um PDF ou imagem ao lado da pauta.'],
  ['Salvar e imprimir', 'Na aba Início, clique em Salvar ou em Exportar PDF. Ctrl+P abre a prévia para imprimir ou salvar em PDF.'],
]
function key(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}
onMounted(() => window.addEventListener('keydown', key))
onBeforeUnmount(() => window.removeEventListener('keydown', key))
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section v-dialog class="sc-dialog wide-dialog" role="dialog" aria-modal="true" :aria-label="translate('Como fazer')">
      <h2 class="sc-dialog__title">{{ translate('Como fazer') }}</h2>
      <dl class="dialog-body">
        <template v-for="[title, text] in tasks" :key="title">
          <dt>{{ translate(title) }}</dt>
          <dd>{{ translate(text) }}</dd>
        </template>
      </dl>
      <div class="sc-dialog__actions">
        <button class="sc-btn" @click="emit('tutorial')">{{ translate('Abrir o tutorial') }}</button>
        <span class="sc-spacer" />
        <button class="sc-btn sc-btn--filled" @click="emit('close')">{{ translate('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  z-index: 9;
}
dl {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: 10px 20px;
  margin: 0;
}
dt {
  font-weight: 600;
}
dd {
  margin: 0;
  color: var(--ink-soft);
}
</style>
