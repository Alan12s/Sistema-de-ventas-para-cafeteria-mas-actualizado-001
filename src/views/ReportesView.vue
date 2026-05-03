<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">Reportes</h2>
          <p class="page-subtitle">Análisis de ventas por período</p>
        </div>
      </div>

      <!-- Filtros de fecha -->
      <div class="filtros-card">
        <div class="filtros-row">
          <div class="form-group" style="flex:1;min-width:130px">
            <label class="form-label">Desde</label>
            <input v-model="filtro.desde" type="date" class="form-input" />
          </div>
          <div class="form-group" style="flex:1;min-width:130px">
            <label class="form-label">Hasta</label>
            <input v-model="filtro.hasta" type="date" class="form-input" />
          </div>
          <button class="btn btn-primary" @click="cargar" :disabled="loading" style="align-self:flex-end">
            <span v-if="loading" class="spinner" style="width:14px;height:14px;border-width:2px"></span>
            <span v-else>Consultar</span>
          </button>
        </div>
      </div>

      <!-- Stats del período -->
      <div class="stats-grid" v-if="resumen">
        <div class="stat-card" v-for="s in resumenStats" :key="s.label">
          <div class="stat-icon" v-html="s.icon"></div>
          <div>
            <div class="stat-value">{{ s.value }}</div>
            <div class="stat-label">{{ s.label }}</div>
          </div>
        </div>
      </div>

      <!-- Barras por día -->
      <div class="card" v-if="ventasPorDia.length" style="margin-bottom:20px">
        <div class="card-header"><span class="section-label">Ventas por día</span></div>
        <div class="barras">
          <div v-for="d in ventasPorDia" :key="d.fecha" class="barra-col" :title="`${d.fecha}: $${fmtNum(d.total)}`">
            <div class="barra-val">${{ fmtNum(d.total) }}</div>
            <div class="barra" :style="{ height:`${barraH(d.total)}px` }"></div>
            <div class="barra-fecha">{{ fmtDia(d.fecha) }}</div>
          </div>
        </div>
      </div>

      <!-- Two cols en desktop, stack en mobile -->
      <div class="two-cols" v-if="topProductos.length || ventas.length">
        <div class="card">
          <div class="card-header"><span class="section-label">Top productos</span></div>
          <div class="top-lista">
            <div v-for="(p,i) in topProductos" :key="p.nombre" class="top-row">
              <span class="top-rank">#{{ i+1 }}</span>
              <span class="top-nombre">{{ p.nombre }}</span>
              <span class="top-cant">{{ p.cantidad }} u</span>
              <span class="top-monto">${{ fmtNum(p.monto) }}</span>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-header"><span class="section-label">Últimas ventas</span></div>
          <div class="ventas-lista">
            <div v-for="v in ventas.slice(0,12)" :key="v.id" class="venta-row">
              <div class="venta-info">
                <span class="venta-fecha">{{ fmtFecha(v.fecha) }}</span>
                <span class="venta-operador">{{ v.usuario_nombre ?? '—' }}</span>
              </div>
              <div class="venta-montos">
                <span class="venta-total">${{ fmtNum(v.total) }}</span>
                <div class="venta-metodos">
                  <span v-if="v.pago_efectivo">💵 ${{ fmtNum(v.pago_efectivo) }}</span>
                  <span v-if="v.pago_tarjeta">💳 ${{ fmtNum(v.pago_tarjeta) }}</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div v-if="!loading && !ventas.length && consultado" class="empty-state">
        Sin ventas en el período seleccionado
      </div>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import AppLayout from '../components/AppLayout.vue'
import { useApi } from '../composables/useApi'
import type { Venta } from '../types'

const { call, loading } = useApi()
const hoy    = new Date().toISOString().slice(0,10)
const hace7  = new Date(Date.now()-6*86400000).toISOString().slice(0,10)
const filtro = ref({ desde:hace7, hasta:hoy })
const ventas       = ref<Venta[]>([])
const ventasPorDia = ref<{fecha:string;total:number;cantidad:number}[]>([])
const topProductos = ref<{nombre:string;cantidad:number;monto:number}[]>([])
const consultado   = ref(false)

const fmtNum  = (n:number) => n.toLocaleString('es-AR',{minimumFractionDigits:2})
const fmtFecha= (s:string) => new Date(s).toLocaleString('es-AR',{day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'})
const fmtDia  = (s:string) => new Date(s+'T12:00:00').toLocaleDateString('es-AR',{day:'2-digit',month:'2-digit'})

const resumen = computed(()=>{
  if (!ventas.value.length) return null
  return {
    total:    ventas.value.reduce((a,v)=>a+v.total,0),
    efectivo: ventas.value.reduce((a,v)=>a+v.pago_efectivo,0),
    tarjeta:  ventas.value.reduce((a,v)=>a+v.pago_tarjeta,0),
    cantidad: ventas.value.length,
  }
})

const resumenStats = computed(()=>{
  const r=resumen.value; if(!r) return []
  return [
    { label:'Total ventas',  value:`$${fmtNum(r.total)}`,    icon:`<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><line x1="12" y1="1" x2="12" y2="23"/><path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/></svg>` },
    { label:'Transacciones', value:String(r.cantidad),       icon:`<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>` },
    { label:'Efectivo',      value:`$${fmtNum(r.efectivo)}`, icon:`<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="2" y="6" width="20" height="12" rx="2"/><circle cx="12" cy="12" r="3"/></svg>` },
    { label:'Tarjeta',       value:`$${fmtNum(r.tarjeta)}`,  icon:`<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="1" y="4" width="22" height="16" rx="2"/><line x1="1" y1="10" x2="23" y2="10"/></svg>` },
  ]
})

const maxBarra = computed(()=>Math.max(...ventasPorDia.value.map(d=>d.total),1))
const barraH   = (t:number)=>Math.max(4,(t/maxBarra.value)*140)

async function cargar() {
  consultado.value=false
  try {
    const [v,vpd,top] = await Promise.all([
      call<Venta[]>('get_ventas',{desde:filtro.value.desde,hasta:filtro.value.hasta}),
      call<any[]>('get_ventas_por_dia',{desde:filtro.value.desde,hasta:filtro.value.hasta}),
      call<any[]>('get_productos_top',{desde:filtro.value.desde,hasta:filtro.value.hasta,limite:10}),
    ])
    ventas.value=v; ventasPorDia.value=vpd; topProductos.value=top
  } catch { /* silencioso */ }
  finally { consultado.value=true }
}

onMounted(cargar)
</script>

<style scoped>
.filtros-card { background:var(--c-surface); border:1px solid var(--c-border); border-radius:var(--r-xl); padding:16px; margin-bottom:24px; }
.filtros-row  { display:flex; gap:12px; flex-wrap:wrap; align-items:flex-end; }

.stats-grid { display:grid; grid-template-columns:repeat(2,1fr); gap:10px; margin-bottom:20px; }
@media(min-width:600px){ .stats-grid { grid-template-columns:repeat(4,1fr); gap:14px; margin-bottom:24px; } }

.stat-card  { display:flex; align-items:center; gap:10px; background:var(--c-surface); border:1px solid var(--c-border); border-radius:var(--r-xl); padding:14px; }
@media(min-width:600px){ .stat-card { gap:14px; padding:18px; } }
.stat-icon  { width:38px; height:38px; border-radius:var(--r-lg); background:var(--c-accent-bg); border:1px solid rgba(212,146,58,.18); color:var(--c-accent); display:flex; align-items:center; justify-content:center; flex-shrink:0; }
.stat-value { font-size:1.1rem; font-weight:700; font-family:var(--font-display); color:var(--c-text); }
@media(min-width:600px){ .stat-value { font-size:1.25rem; } }
.stat-label { font-size:.7rem; color:var(--c-text-3); margin-top:2px; }

/* Barras */
.barras { display:flex; align-items:flex-end; gap:6px; height:190px; overflow-x:auto; padding:4px 2px 0; -webkit-overflow-scrolling:touch; }
.barra-col  { display:flex; flex-direction:column; align-items:center; gap:3px; min-width:42px; flex:1; }
.barra-val  { font-size:.58rem; color:var(--c-text-3); text-align:center; white-space:nowrap; }
.barra      { width:100%; background:var(--c-accent); border-radius:var(--r-sm) var(--r-sm) 0 0; min-height:3px; opacity:.85; transition:height .4s var(--ease-bounce); }
.barra-fecha{ font-size:.62rem; color:var(--c-text-3); }

/* Two cols */
.two-cols { display:grid; grid-template-columns:1fr; gap:16px; }
@media(min-width:768px){ .two-cols { grid-template-columns:1fr 1fr; } }

/* Top */
.top-lista { display:flex; flex-direction:column; gap:4px; }
.top-row   { display:flex; align-items:center; gap:8px; padding:9px 8px; border-radius:var(--r-md); transition:background var(--dur-fast) var(--ease); }
.top-row:hover { background:var(--c-bg-2); }
.top-rank  { width:22px; font-size:.74rem; font-weight:700; color:var(--c-accent); flex-shrink:0; }
.top-nombre{ flex:1; font-size:.84rem; color:var(--c-text); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
.top-cant  { font-size:.76rem; color:var(--c-text-3); }
.top-monto { font-size:.84rem; font-weight:600; color:var(--c-accent); min-width:65px; text-align:right; }

/* Ventas lista */
.ventas-lista { display:flex; flex-direction:column; gap:2px; max-height:360px; overflow-y:auto; }
.venta-row    { display:flex; align-items:center; justify-content:space-between; gap:8px; padding:9px 8px; border-radius:var(--r-md); transition:background var(--dur-fast) var(--ease); }
.venta-row:hover { background:var(--c-bg-2); }
.venta-info   { flex:1; min-width:0; }
.venta-fecha  { display:block; font-size:.78rem; color:var(--c-text-2); }
.venta-operador{ font-size:.72rem; color:var(--c-text-3); }
.venta-montos { text-align:right; }
.venta-total  { display:block; font-size:.9rem; font-weight:600; color:var(--c-accent); }
.venta-metodos{ font-size:.7rem; color:var(--c-text-3); display:flex; gap:8px; justify-content:flex-end; }

.empty-state { text-align:center; color:var(--c-text-3); padding:60px; }
</style>
