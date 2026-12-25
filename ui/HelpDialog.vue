<script setup lang="ts">
import { onBeforeUnmount, onMounted } from 'vue'

const emit = defineEmits<{ close: [] }>()
const tasks = [
  ['Achar uma ação', 'Use os menus no topo ou Ctrl+Shift+P e digite o que quer fazer.'],
  ['Começar uma peça', 'Nova partitura, escreva a letra com hífens (Ky-ri-e e-le-i-son) e clique em “Criar sílabas”.'],
  ['Mudar a altura', 'Arraste a nota para cima ou para baixo, ou selecione e use ↑ ↓.'],
  ['Acrescentar notas', 'Escolha uma forma na paleta à esquerda e clique na pauta. Esc termina.'],
  ['Fazer um melisma', 'Selecione uma nota da sílaba, clique em “Abrir sílaba” e clique várias vezes na pauta.'],
  ['Escrever a letra', 'Clique na sílaba. Hífen passa à próxima sílaba; espaço começa outra palavra.'],
  ['Colocar uma barra', 'Escolha uma Divisão na paleta e clique onde ela deve ficar.'],
  ['Apagar', 'Selecione a nota ou a barra e tecle Delete, ou use a Borracha.'],
  ['Desfazer', 'Ctrl+Z. Ctrl+Y refaz.'],
  ['Ouvir', 'Botão ▶ ou a tecla Espaço.'],
  ['Copiar um trecho', 'Arraste a partir de um espaço vazio da pauta, depois Ctrl+C e Ctrl+V.'],
  ['Copiar de um livro', '“Referência” abre um PDF ou imagem ao lado.'],
  ['Salvar e imprimir', 'Ctrl+S salva. Arquivo › Imprimir gera o PDF.'],
]
function key(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}
onMounted(() => window.addEventListener('keydown', key))
onBeforeUnmount(() => window.removeEventListener('keydown', key))
</script>

<template>
  <div class="help-back" @pointerdown.self="emit('close')">
    <section role="dialog" aria-modal="true" aria-label="Como fazer">
      <header>
        <strong>Como fazer</strong>
        <button @click="emit('close')">Fechar</button>
      </header>
      <dl>
        <template v-for="[title, text] in tasks" :key="title">
          <dt>{{ title }}</dt>
          <dd>{{ text }}</dd>
        </template>
      </dl>
    </section>
  </div>
</template>

<style scoped>
.help-back {
  position: fixed;
  inset: 0;
  z-index: 9;
  display: grid;
  place-items: center;
  background: #0007;
}
section {
  width: min(680px, 92vw);
  max-height: 86vh;
  overflow: auto;
  padding: 16px 22px;
  background: #292c32;
  color: #e3e6ee;
  border-radius: 10px;
}
header {
  display: flex;
  justify-content: space-between;
}
button {
  padding: 4px 10px;
  background: #ffffff14;
}
dl {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: 9px 18px;
  font-size: 13px;
}
dt {
  font-weight: 600;
}
dd {
  margin: 0;
}
</style>
