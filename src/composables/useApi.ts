// ============================================================
// composables/useApi.ts — Capa de comunicación isomórfica
//
// Detecta si el código corre dentro de Tauri (escritorio) o en
// un navegador web (celular via WiFi) y usa el canal correcto:
//
//   Tauri   → invoke()     (IPC nativo, sin HTTP)
//   Browser → fetch()      (HTTP a la API REST del servidor)
//
// El resto del código (stores, vistas) no necesita saber cuál
// de los dos se está usando — todo pasa por `call()`.
//
// En modo browser, el token de sesión se guarda en sessionStorage
// para persistir entre navegaciones sin exponerlo en la URL.
// ============================================================

import { ref } from 'vue'
import type { ApiResponse } from '../types'

// ── Detección de entorno ──────────────────────────────────────
// `window.__TAURI_INTERNALS__` existe solo dentro de una ventana Tauri.
const IS_TAURI = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

// ── Token para modo browser ───────────────────────────────────
// sessionStorage: dura mientras la pestaña esté abierta (más seguro que localStorage).
const SESSION_KEY = 'cafeteria_token'

export function getStoredToken(): string {
  return sessionStorage.getItem(SESSION_KEY) ?? ''
}

export function setStoredToken(token: string) {
  if (token) sessionStorage.setItem(SESSION_KEY, token)
  else        sessionStorage.removeItem(SESSION_KEY)
}

// ── URL base de la API REST ───────────────────────────────────
// En producción apunta al mismo servidor que sirvió el HTML.
// En dev apunta al backend Rust directamente.
const API_BASE = IS_TAURI ? '' : (import.meta.env.VITE_API_URL ?? `${window.location.origin}`)

// ─────────────────────────────────────────────────────────────
// Función principal: call()
// ─────────────────────────────────────────────────────────────

export function useApi() {
  const loading = ref(false)

  /**
   * Llama a un comando (Tauri) o endpoint (HTTP) y retorna los datos.
   * Lanza un Error con el mensaje del backend si `ok` es false.
   *
   * @param command  Nombre del comando Tauri (ej: 'get_mesas')
   * @param args     Argumentos para Tauri invoke O body para fetch POST
   * @param httpOpts Opciones extra para modo browser (method, path override)
   */
  async function call<T>(
    command: string,
    args: Record<string, unknown> = {},
    httpOpts?: { method?: 'GET' | 'POST'; path?: string }
  ): Promise<T> {
    loading.value = true
    try {
      if (IS_TAURI) {
        return await callTauri<T>(command, args)
      } else {
        return await callHttp<T>(command, args, httpOpts)
      }
    } finally {
      loading.value = false
    }
  }

  /** Igual que `call` pero no lanza — devuelve null en caso de error. */
  async function callSafe<T>(
    command: string,
    args: Record<string, unknown> = {},
    httpOpts?: { method?: 'GET' | 'POST'; path?: string }
  ): Promise<T | null> {
    try { return await call<T>(command, args, httpOpts) }
    catch { return null }
  }

  return { loading, call, callSafe }
}

// ─────────────────────────────────────────────────────────────
// Canal Tauri: invoke() nativo
// ─────────────────────────────────────────────────────────────

async function callTauri<T>(command: string, args: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core')
  const res = await invoke<ApiResponse<T>>(command, args)
  if (!res.ok) throw new Error(res.message || 'Error desconocido')
  return res.data as T
}

// ─────────────────────────────────────────────────────────────
// Canal HTTP: fetch() para navegador (celular)
// ─────────────────────────────────────────────────────────────

// Tabla de traducción: comando Tauri → endpoint REST
// Si el path empieza con GET: usa GET, sino POST.
const COMMAND_MAP: Record<string, string> = {
  // Auth
  login:              'POST:/api/login',
  logout:             'POST:/api/logout',
  get_session:        'GET:/api/session',

  // Mesas y tickets
  get_mesas:          'GET:/api/mesas',
  get_ticket:         'GET:/api/ticket/{id}',       // args.id se interpola
  get_tickets:        'GET:/api/tickets',
  abrir_ticket:       'POST:/api/ticket/abrir',
  agregar_detalle:    'POST:/api/ticket/agregar',
  actualizar_detalle: 'POST:/api/ticket/actualizar',
  cerrar_ticket:      'POST:/api/ticket/cerrar',
  cancelar_ticket:    'POST:/api/ticket/cancelar',

  // Productos
  get_productos:      'GET:/api/productos',

  // Dashboard
  get_resumen_dia:    'GET:/api/dashboard',
}

async function callHttp<T>(
  command: string,
  args: Record<string, unknown>,
  httpOpts?: { method?: 'GET' | 'POST'; path?: string }
): Promise<T> {
  // Resolver método y path
  let method: string
  let path: string

  if (httpOpts?.path) {
    method = httpOpts.method ?? 'POST'
    path   = httpOpts.path
  } else {
    const mapping = COMMAND_MAP[command]
    if (!mapping) {
      throw new Error(`Comando '${command}' no disponible en modo web. Usá la app de escritorio.`)
    }
    const [m, p] = mapping.split(':')
    method = m
    // Interpolar parámetros en el path (ej: {id} → args.id)
    path = p.replace(/\{(\w+)\}/g, (_, key) => String(args[key] ?? ''))
  }

  const token = getStoredToken()

  let url = `${API_BASE}${path}`
  let body: string | undefined

  if (method === 'GET') {
    // Los args van como query params solo para GET no-auth
    // Para GET autenticados el token va en el header
  } else {
    // En POST: el body es los args más el token
    body = JSON.stringify({ ...args, token })
  }

  const res = await fetch(url, {
    method,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { 'X-Token': token } : {}),
    },
    ...(body ? { body } : {}),
  })

  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${res.statusText}`)
  }

  const data: ApiResponse<T> = await res.json()

  // Guardar token si es un login exitoso
  if (command === 'login' && data.ok && data.data) {
    const d = data.data as any
    if (d.token) setStoredToken(d.token)
    // Normalizar: en web el login devuelve { token, user }, en Tauri devuelve el user directo
    return (d.user ?? d) as T
  }

  if (!data.ok) throw new Error(data.message || 'Error desconocido')
  return data.data as T
}
