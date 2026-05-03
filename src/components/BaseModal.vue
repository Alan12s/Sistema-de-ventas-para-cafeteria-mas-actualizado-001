<!-- BaseModal.vue — Modal reutilizable con slot para contenido -->
<template>
  <Teleport to="body">
    <Transition name="modal-fade">
      <div v-if="modelValue" class="modal-overlay" @click.self="$emit('update:modelValue', false)">
        <div class="modal" :style="{ maxWidth: width }">
          <div class="modal-header">
            <h3 class="modal-title">{{ title }}</h3>
            <button class="modal-close" @click="$emit('update:modelValue', false)">✕</button>
          </div>
          <div class="modal-body">
            <slot />
          </div>
          <div v-if="$slots.footer" class="modal-footer">
            <slot name="footer" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
defineProps<{ modelValue: boolean; title: string; width?: string }>()
defineEmits<{ (e: 'update:modelValue', v: boolean): void }>()
</script>

<style scoped>
.modal-overlay {
  position: fixed; inset: 0;
  background: rgba(8,6,4,.82);
  backdrop-filter: blur(4px);
  display: flex; align-items: center; justify-content: center;
  z-index: 200; padding: 20px;
}
.modal {
  width: 100%; max-width: 480px;
  background: var(--c-bg-2);
  border: 1px solid var(--c-border);
  border-radius: var(--r-2xl);
  box-shadow: var(--shadow-xl);
}
.modal-header {
  display: flex; align-items: center; justify-content: space-between;
  padding: 22px 24px 0;
}
.modal-title { font-size: 1.1rem; }
.modal-close {
  background: none; border: none; color: var(--c-text-3); cursor: pointer;
  font-size: .9rem; padding: 4px 8px; border-radius: var(--r-sm);
  transition: color var(--dur-fast) var(--ease);
}
.modal-close:hover { color: var(--c-text); }
.modal-body   { padding: 20px 24px; }
.modal-footer { padding: 0 24px 22px; display: flex; justify-content: flex-end; gap: 10px; }

.modal-fade-enter-active { transition: all .22s var(--ease-out); }
.modal-fade-leave-active { transition: all .15s var(--ease); }
.modal-fade-enter-from   { opacity: 0; }
.modal-fade-leave-to     { opacity: 0; }
.modal-fade-enter-from .modal { transform: scale(.94) translateY(14px); }
</style>
