// ============================================================
// stores/auth.ts — Store de autenticación
//
// Funciona en dos modos:
//   Tauri   → invoke('login', ...)
//   Browser → fetch('/api/login') + guarda token en sessionStorage
// ============================================================

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { useApi, getStoredToken, setStoredToken } from '../composables/useApi'
import type { SessionUser } from '../types'

const IS_TAURI = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

export const useAuthStore = defineStore('auth', () => {
  const user    = ref<SessionUser | null>(null)
  const loading = ref(false)
  const error   = ref<string | null>(null)

  const isAuthenticated = computed(() => user.value !== null)
  const isAdmin         = computed(() => user.value?.rol === 'admin')

  async function login(nombreUsuario: string, contrasena: string): Promise<boolean> {
    loading.value = true
    error.value   = null
    try {
      const { call } = useApi()
      const u = await call<SessionUser>('login', {
        nombreUsuario,   // Tauri: camelCase → snake_case automático
        nombre_usuario: nombreUsuario,  // HTTP body: snake_case directo
        contrasena,
      })
      user.value = u
      return true
    } catch (e: unknown) {
      error.value = e instanceof Error ? e.message : 'Error de conexión'
      return false
    } finally {
      loading.value = false
    }
  }

  async function logout() {
    try {
      const { call } = useApi()
      await call('logout', { token: getStoredToken() })
    } catch { /* ignorar */ }
    setStoredToken('')
    user.value  = null
    error.value = null
  }

  async function restoreSession() {
    try {
      if (IS_TAURI) {
        // En Tauri: la sesión vive en el proceso Rust
        const { invoke } = await import('@tauri-apps/api/core')
        const u = await invoke<SessionUser | null>('get_session')
        if (u) user.value = u
      } else {
        // En browser: intentar restaurar con el token guardado
        const token = getStoredToken()
        if (!token) return
        const res = await fetch(`${window.location.origin}/api/session`, {
          headers: { 'X-Token': token, 'Content-Type': 'application/json' },
        })
        const data = await res.json()
        if (data.ok && data.data) user.value = data.data
        else setStoredToken('')
      }
    } catch { /* Sin sesión previa — normal */ }
  }

  function clearError() { error.value = null }

  return {
    user, loading, error,
    isAuthenticated, isAdmin,
    login, logout, restoreSession, clearError,
  }
})
