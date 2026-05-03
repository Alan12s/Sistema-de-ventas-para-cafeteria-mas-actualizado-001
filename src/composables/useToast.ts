// ============================================================
// composables/useToast.ts — Sistema de notificaciones toast
//
// Uso:
//   const toast = useToast()
//   toast.success('Producto guardado')
//   toast.error('Error al guardar')
// ============================================================

import { ref, readonly } from 'vue'

export type ToastType = 'success' | 'error' | 'info' | 'warning'

export interface Toast {
  id:      number
  type:    ToastType
  message: string
}

// Estado global de toasts (singleton fuera del setup para que persista entre componentes)
const toasts = ref<Toast[]>([])
let nextId = 1

export function useToast() {
  function add(message: string, type: ToastType = 'info', duration = 3500) {
    const id = nextId++
    toasts.value.push({ id, type, message })
    setTimeout(() => remove(id), duration)
  }

  function remove(id: number) {
    toasts.value = toasts.value.filter(t => t.id !== id)
  }

  return {
    toasts: readonly(toasts),
    success: (msg: string) => add(msg, 'success'),
    error:   (msg: string) => add(msg, 'error', 5000),
    info:    (msg: string) => add(msg, 'info'),
    warning: (msg: string) => add(msg, 'warning'),
    remove,
  }
}
