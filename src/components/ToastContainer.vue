<template>
  <Teleport to="body">
    <div class="toast-container">
      <TransitionGroup name="toast">
        <div
          v-for="toast in toasts"
          :key="toast.id"
          class="toast"
          :class="`toast--${toast.type}`"
          @click="remove(toast.id)"
        >
          <span class="toast-icon">{{ icons[toast.type] }}</span>
          <span class="toast-msg">{{ toast.message }}</span>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { useToast } from '../composables/useToast'
const { toasts, remove } = useToast()
const icons = { success: '✓', error: '✕', info: 'ℹ', warning: '⚠' }
</script>

<style scoped>
.toast-container {
  position: fixed;
  bottom: 24px;
  right: 24px;
  z-index: 9999;
  display: flex;
  flex-direction: column;
  gap: 10px;
  pointer-events: none;
}

.toast {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 18px;
  border-radius: var(--r-lg);
  font-size: .88rem;
  font-weight: 500;
  box-shadow: var(--shadow-lg);
  cursor: pointer;
  pointer-events: all;
  max-width: 360px;
  backdrop-filter: blur(8px);
  border: 1px solid;
}

.toast--success { background: rgba(90,158,111,.18);  color: #80c896; border-color: rgba(90,158,111,.3); }
.toast--error   { background: rgba(196,83,74,.18);   color: #e08080; border-color: rgba(196,83,74,.3);  }
.toast--info    { background: rgba(74,142,196,.18);  color: #7ab8e0; border-color: rgba(74,142,196,.3); }
.toast--warning { background: rgba(196,148,58,.18);  color: #d4a85a; border-color: rgba(196,148,58,.3); }

.toast-icon { font-size: 1rem; flex-shrink: 0; }

.toast-enter-active { transition: all .25s var(--ease-bounce); }
.toast-leave-active { transition: all .2s  var(--ease); }
.toast-enter-from   { opacity: 0; transform: translateX(24px) scale(.95); }
.toast-leave-to     { opacity: 0; transform: translateX(12px); }
</style>
