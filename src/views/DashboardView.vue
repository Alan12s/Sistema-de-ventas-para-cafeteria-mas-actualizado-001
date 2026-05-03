<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">{{ saludo }}, {{ firstName }} 👋</h2>
          <p class="page-subtitle">{{ fechaStr }}</p>
        </div>
        <span class="badge" :class="auth.isAdmin ? 'badge-admin' : 'badge-vendedor'">
          {{ auth.user?.rol }}
        </span>
      </div>

      <!-- Stats -->
      <div class="stats-grid">
        <div class="stat-card" v-for="(s,i) in stats" :key="s.label" :style="{ animationDelay:`${i*60}ms` }">
          <div class="stat-icon" v-html="s.icon"></div>
          <div>
            <div class="stat-value">{{ s.value }}</div>
            <div class="stat-label">{{ s.label }}</div>
          </div>
        </div>
      </div>

      <!-- Acceso rápido -->
      <p class="section-label" style="margin-bottom:12px">Acceso rápido</p>
      <div class="quick-grid">
        <RouterLink to="/mesas" class="quick-card">
          <div class="quick-icon">🪑</div>
          <div class="quick-info">
            <div class="quick-title">Mesas</div>
            <div class="quick-desc">Ver y gestionar mesas activas</div>
          </div>
          <span class="quick-arrow">→</span>
        </RouterLink>
        <RouterLink v-if="auth.isAdmin" to="/productos" class="quick-card">
          <div class="quick-icon">📦</div>
          <div class="quick-info">
            <div class="quick-title">Productos</div>
            <div class="quick-desc">Inventario y precios</div>
          </div>
          <span class="quick-arrow">→</span>
        </RouterLink>
        <RouterLink v-if="auth.isAdmin" to="/reportes" class="quick-card">
          <div class="quick-icon">📊</div>
          <div class="quick-info">
            <div class="quick-title">Reportes</div>
            <div class="quick-desc">Ventas y estadísticas</div>
          </div>
          <span class="quick-arrow">→</span>
        </RouterLink>
      </div>

      <!-- IP móvil -->
      <div class="mobile-tip">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="5" y="2" width="14" height="20" rx="2"/><line x1="12" y1="18" x2="12.01" y2="18"/></svg>
        <span>Celular: <code>http://{{ localIp }}:7878</code></span>
        <RouterLink v-if="auth.isAdmin" to="/configuracion" class="tip-link">Ver QR →</RouterLink>
      </div>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import AppLayout from '../components/AppLayout.vue'
import { useAuthStore } from '../stores/auth'
import { useApi } from '../composables/useApi'
import type { ResumenDia } from '../types'

const auth     = useAuthStore()
const { call } = useApi()
const localIp  = ref('...')
const resumen  = ref<ResumenDia | null>(null)

const firstName = computed(() =>
  (auth.user?.nombre_completo || auth.user?.nombre_usuario || '').split(' ')[0]
)
const hora     = new Date().getHours()
const saludo   = hora < 12 ? 'Buenos días' : hora < 18 ? 'Buenas tardes' : 'Buenas noches'
const fechaStr = new Date().toLocaleDateString('es-AR', { weekday:'long', day:'numeric', month:'long' })
const fmt      = (n: number) => `$${n.toLocaleString('es-AR', { minimumFractionDigits:2 })}`

const stats = computed(() => {
  const r = resumen.value
  const base = [
    { label:'Tickets abiertos', value: r ? String(r.tickets_abiertos) : '—', icon:`<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>` },
    { label:'Mesas ocupadas',   value: r ? String(r.mesas_ocupadas)   : '—', icon:`<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 6h18M3 18h18M6 6v12M18 6v12"/></svg>` },
  ]
  if (auth.isAdmin && r) {
    base.push(
      { label:'Ventas hoy',  value: fmt(r.total_ventas),  icon:`<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><line x1="12" y1="1" x2="12" y2="23"/><path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/></svg>` },
      { label:'En efectivo', value: fmt(r.total_efectivo), icon:`<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="2" y="6" width="20" height="12" rx="2"/><circle cx="12" cy="12" r="3"/></svg>` },
    )
  }
  return base
})

onMounted(async () => {
  localIp.value = await invoke<string>('util_get_local_ip').catch(() => '?')
  resumen.value = await call<ResumenDia>('get_resumen_dia').catch(() => null)
})
</script>

<style scoped>
.stats-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 10px;
  margin-bottom: 28px;
}
@media(min-width:480px) { .stats-grid { grid-template-columns: repeat(2, 1fr); gap:12px; } }
@media(min-width:768px) { .stats-grid { grid-template-columns: repeat(auto-fill, minmax(190px,1fr)); gap:14px; margin-bottom:36px; } }

.stat-card {
  display:flex; align-items:center; gap:12px;
  background:var(--c-surface); border:1px solid var(--c-border);
  border-radius:var(--r-xl); padding:14px;
  animation:fade-up var(--dur-slow) var(--ease-out) both;
  transition:border-color var(--dur-base) var(--ease);
}
@media(min-width:600px){ .stat-card { padding:18px; gap:14px; } }
.stat-card:hover { border-color:var(--c-accent-dim); }

.stat-icon {
  width:38px; height:38px; border-radius:var(--r-lg); flex-shrink:0;
  background:var(--c-accent-bg); border:1px solid rgba(212,146,58,.18);
  color:var(--c-accent); display:flex; align-items:center; justify-content:center;
}
@media(min-width:600px){ .stat-icon { width:42px; height:42px; } }

.stat-value { font-size:1.15rem; font-weight:700; font-family:var(--font-display); color:var(--c-text); line-height:1.2; }
@media(min-width:600px){ .stat-value { font-size:1.35rem; } }
.stat-label { font-size:.72rem; color:var(--c-text-3); margin-top:2px; }

.quick-grid { display:flex; flex-direction:column; gap:8px; margin-bottom:24px; }
.quick-card {
  display:flex; align-items:center; gap:14px; padding:14px 16px;
  background:var(--c-surface); border:1px solid var(--c-border);
  border-radius:var(--r-lg); text-decoration:none;
  transition:all var(--dur-base) var(--ease);
}
.quick-card:hover { border-color:var(--c-accent-dim); background:var(--c-surface-2); }
.quick-icon { font-size:1.3rem; flex-shrink:0; }
.quick-info { flex:1; min-width:0; }
.quick-title{ font-size:.88rem; font-weight:600; color:var(--c-text); margin-bottom:1px; }
.quick-desc { font-size:.76rem; color:var(--c-text-3); white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
.quick-arrow{ color:var(--c-accent-dim); transition:transform var(--dur-base) var(--ease), color var(--dur-base) var(--ease); }
.quick-card:hover .quick-arrow { transform:translateX(4px); color:var(--c-accent); }

.mobile-tip {
  display:flex; align-items:center; gap:8px; flex-wrap:wrap;
  padding:10px 14px; background:rgba(74,142,196,.08);
  border:1px solid rgba(74,142,196,.18); border-radius:var(--r-lg);
  font-size:.8rem; color:#7ab8e0;
}
.mobile-tip code { background:rgba(74,142,196,.12); padding:1px 7px; border-radius:var(--r-sm); font-size:.78rem; color:#a0ccf0; }
.tip-link { margin-left:auto; font-size:.78rem; color:var(--c-accent); white-space:nowrap; }
</style>
