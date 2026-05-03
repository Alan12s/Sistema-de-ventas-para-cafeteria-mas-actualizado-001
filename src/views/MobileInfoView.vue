<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">Acceso desde celular</h2>
          <p class="page-subtitle">Servidor HTTP embebido en el ejecutable — puerto {{ PORT }}</p>
        </div>
      </div>

      <!-- Estado + QR -->
      <div class="status-card">
        <div class="status-top">
          <div class="status-row">
            <div class="status-dot" :class="serverOk ? 'dot--on' : 'dot--checking'"></div>
            <span>{{ serverOk ? 'Servidor activo' : 'Verificando...' }}</span>
          </div>
          <div class="url-chip">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="5" y="2" width="14" height="20" rx="2"/><line x1="12" y1="18" x2="12.01" y2="18"/></svg>
            <code>http://{{ localIp }}:{{ PORT }}</code>
          </div>
        </div>

        <!-- QR code -->
        <div class="qr-layout">
          <div class="qr-wrap">
            <canvas ref="qrCanvas" class="qr-canvas"></canvas>
            <div v-if="!qrReady" class="qr-loading">
              <span class="spinner"></span>
            </div>
          </div>
          <div class="qr-info">
            <h3 style="font-size:1rem;margin-bottom:8px">Escaneá para acceder</h3>
            <p style="font-size:.84rem;color:var(--c-text-2);line-height:1.6;margin-bottom:16px">
              Apuntá la cámara del celular al código QR. No hace falta ninguna app especial.
            </p>
            <div class="info-row">
              <span class="info-key">URL completa</span>
              <code class="info-code accent">http://{{ localIp }}:{{ PORT }}</code>
            </div>
            <div class="info-row" style="margin-top:12px">
              <span class="info-key">API REST</span>
              <code class="info-code">http://{{ localIp }}:{{ PORT }}/api/</code>
            </div>
          </div>
        </div>
      </div>

      <!-- Cómo conectarse -->
      <div class="card" style="margin-top:20px">
        <div class="card-header"><span class="section-label">Cómo conectarse</span></div>
        <ol class="steps">
          <li v-for="(s,i) in steps" :key="i" class="step">
            <div class="step-num">{{ i+1 }}</div>
            <div>
              <div class="step-title">{{ s.title }}</div>
              <div class="step-desc">{{ s.desc }}</div>
            </div>
          </li>
        </ol>
      </div>

      <!-- Arquitectura rápida -->
      <div class="arch-strip">
        <div class="arch-node">
          <span>🖥️</span>
          <span>Esta PC<br/><small>Tauri + SQLite</small></span>
        </div>
        <div class="arch-line">
          <div class="arch-line-bar"></div>
          <small>WiFi local</small>
        </div>
        <div class="arch-node">
          <span>📱</span>
          <span>Celular<br/><small>Navegador web</small></span>
        </div>
      </div>

      <!-- Endpoints -->
      <div class="card" style="margin-top:20px">
        <div class="card-header">
          <span class="section-label">Endpoints disponibles</span>
          <span style="font-size:.72rem;color:var(--c-text-3)">{{ PORT }}/api/...</span>
        </div>
        <div class="endpoints">
          <div v-for="ep in endpoints" :key="ep.path" class="ep-row">
            <span class="ep-badge" :class="`ep-${ep.method.toLowerCase()}`">{{ ep.method }}</span>
            <code class="ep-path">{{ ep.path }}</code>
            <span class="ep-desc">{{ ep.desc }}</span>
          </div>
        </div>
      </div>

      <!-- Seguridad -->
      <div class="security-note">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
        Solo dispositivos en la misma red WiFi pueden conectarse.
        Tokens de sesión con expiración de 8 horas. Requiere usuario y contraseña del sistema.
      </div>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import QRCode from 'qrcode'
import AppLayout from '../components/AppLayout.vue'

const PORT      = 7878
const localIp   = ref('...')
const serverOk  = ref(false)
const qrReady   = ref(false)
const qrCanvas  = ref<HTMLCanvasElement | null>(null)

const steps = [
  { title: 'Misma red WiFi', desc: 'El celular y la PC deben estar conectados a la misma red.' },
  { title: 'Ejecutar build (una sola vez)', desc: 'Si la interfaz no aparece: ./build.sh mobile desde la terminal.' },
  { title: 'Escanear el QR', desc: 'Abrí la cámara del celular y apuntá al código de arriba.' },
  { title: 'Iniciar sesión', desc: 'Usá tu usuario y contraseña del sistema. El token dura 8 horas.' },
]

const endpoints = [
  { method:'POST', path:'login',             desc:'Iniciar sesión → devuelve token' },
  { method:'GET',  path:'session',           desc:'Verificar sesión activa' },
  { method:'GET',  path:'mesas',             desc:'Listar mesas con estado' },
  { method:'GET',  path:'productos',         desc:'Catálogo completo' },
  { method:'GET',  path:'tickets',           desc:'Tickets abiertos' },
  { method:'GET',  path:'ticket/:id',        desc:'Detalle de un ticket' },
  { method:'POST', path:'ticket/abrir',      desc:'Abrir ticket para una mesa' },
  { method:'POST', path:'ticket/agregar',    desc:'Agregar producto' },
  { method:'POST', path:'ticket/actualizar', desc:'Cambiar cantidad de ítem' },
  { method:'POST', path:'ticket/cerrar',     desc:'Cobrar y cerrar' },
  { method:'POST', path:'ticket/cancelar',   desc:'Cancelar (admin)' },
  { method:'GET',  path:'dashboard',         desc:'Resumen del día' },
]

onMounted(async () => {
  try {
    localIp.value = await invoke<string>('util_get_local_ip')

    const url = `http://${localIp.value}:${PORT}`

    // Generar QR
    if (qrCanvas.value) {
      await QRCode.toCanvas(qrCanvas.value, url, {
        width:        200,
        margin:       2,
        color: { dark: '#f0e8df', light: '#231d18' },
        errorCorrectionLevel: 'M',
      })
      qrReady.value = true
    }

    // Verificar que el servidor responde
    const res = await fetch(`${url}/api/session`, {
      headers: { 'X-Token': '', 'Content-Type': 'application/json' },
      signal: AbortSignal.timeout(2000),
    }).catch(() => null)
    serverOk.value = res !== null

  } catch {
    localIp.value = '(no disponible)'
    qrReady.value = true
  }
})
</script>

<style scoped>
/* Status card */
.status-card { background:var(--c-surface); border:1px solid var(--c-border); border-radius:var(--r-xl); padding:20px; }
@media(min-width:600px){ .status-card { padding:24px; } }

.status-top { display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:10px; margin-bottom:20px; }
.status-row { display:flex; align-items:center; gap:8px; font-size:.86rem; font-weight:500; color:var(--c-text-2); }
.status-dot { width:9px; height:9px; border-radius:50%; animation:pulse 2s ease-in-out infinite; flex-shrink:0; }
.dot--on      { background:var(--c-success); box-shadow:0 0 8px rgba(90,158,111,.5); }
.dot--checking{ background:var(--c-warning); }
@keyframes pulse { 0%,100%{opacity:1;transform:scale(1)} 50%{opacity:.5;transform:scale(.8)} }

.url-chip { display:flex; align-items:center; gap:6px; background:var(--c-bg-3); border:1px solid var(--c-border); padding:5px 12px; border-radius:var(--r-full); }
.url-chip code { font-family:monospace; font-size:.8rem; color:var(--c-accent-soft); }

/* QR layout */
.qr-layout { display:flex; flex-direction:column; align-items:center; gap:20px; }
@media(min-width:600px){ .qr-layout { flex-direction:row; align-items:flex-start; } }

.qr-wrap { position:relative; flex-shrink:0; }
.qr-canvas { display:block; border-radius:var(--r-lg); border:3px solid var(--c-border); }
.qr-loading { position:absolute; inset:0; display:flex; align-items:center; justify-content:center; background:var(--c-bg-3); border-radius:var(--r-lg); }

.qr-info { flex:1; }
.info-row { display:flex; flex-direction:column; gap:4px; }
.info-key  { font-size:.7rem; font-weight:600; text-transform:uppercase; letter-spacing:.06em; color:var(--c-text-3); }
.info-code { font-family:monospace; font-size:.8rem; color:var(--c-text); background:var(--c-bg-3); border:1px solid var(--c-border); padding:5px 10px; border-radius:var(--r-sm); display:block; word-break:break-all; }
.info-code.accent { color:var(--c-accent-soft); }

/* Steps */
.steps { list-style:none; display:flex; flex-direction:column; gap:14px; }
.step  { display:flex; gap:14px; align-items:flex-start; }
.step-num { width:26px; height:26px; border-radius:var(--r-md); background:var(--c-accent-bg); border:1px solid rgba(212,146,58,.25); color:var(--c-accent); font-size:.78rem; font-weight:700; display:flex; align-items:center; justify-content:center; flex-shrink:0; margin-top:2px; }
.step-title { font-size:.88rem; font-weight:600; color:var(--c-text); margin-bottom:2px; }
.step-desc  { font-size:.8rem; color:var(--c-text-3); line-height:1.5; }

/* Arch strip */
.arch-strip { display:flex; align-items:center; gap:0; margin-top:20px; background:var(--c-surface); border:1px solid var(--c-border); border-radius:var(--r-xl); padding:16px 20px; }
.arch-node  { display:flex; align-items:center; gap:10px; font-size:.84rem; color:var(--c-text-2); line-height:1.4; }
.arch-node span:first-child { font-size:1.5rem; }
.arch-node small { font-size:.72rem; color:var(--c-text-3); }
.arch-line  { flex:1; display:flex; flex-direction:column; align-items:center; gap:4px; padding:0 12px; }
.arch-line-bar { width:100%; height:2px; background:linear-gradient(90deg,rgba(212,146,58,.4),rgba(74,142,196,.4)); border-radius:2px; }
.arch-line small { font-size:.7rem; color:var(--c-text-3); }

/* Endpoints */
.endpoints { display:flex; flex-direction:column; gap:3px; }
.ep-row    { display:flex; align-items:center; gap:10px; padding:7px 8px; border-radius:var(--r-md); transition:background var(--dur-fast) var(--ease); flex-wrap:wrap; }
.ep-row:hover { background:var(--c-bg-2); }
.ep-badge  { font-size:.64rem; font-weight:700; letter-spacing:.05em; padding:2px 7px; border-radius:var(--r-full); border:1px solid; flex-shrink:0; }
.ep-get    { background:rgba(90,158,111,.12); color:var(--c-success); border-color:rgba(90,158,111,.25); }
.ep-post   { background:rgba(212,146,58,.1);  color:var(--c-accent);  border-color:rgba(212,146,58,.2); }
.ep-path   { font-family:monospace; font-size:.78rem; color:var(--c-text-2); }
.ep-desc   { font-size:.76rem; color:var(--c-text-3); margin-left:auto; }
@media(max-width:600px){ .ep-desc { display:none; } }

/* Security */
.security-note { display:flex; align-items:flex-start; gap:10px; margin-top:20px; padding:12px 16px; background:var(--c-warning-bg); border:1px solid rgba(196,148,58,.2); border-radius:var(--r-lg); font-size:.8rem; color:#d4a85a; line-height:1.5; }
</style>
