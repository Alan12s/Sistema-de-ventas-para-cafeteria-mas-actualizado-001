<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">Configuración</h2>
          <p class="page-subtitle">Parámetros del negocio y acceso móvil</p>
        </div>
      </div>

      <div class="config-grid">
        <!-- Datos del negocio -->
        <div class="card">
          <div class="card-header"><span class="section-label">Datos del negocio</span></div>
          <div v-if="!loading" class="form-stack">
            <div class="form-group" v-for="item in editables" :key="item.clave">
              <label class="form-label">{{ item.label }}</label>
              <input v-model="item.valor" class="form-input" :placeholder="item.placeholder" />
            </div>
            <button class="btn btn-primary" @click="guardar" :disabled="guardando">
              <span v-if="guardando" class="spinner"></span>
              <span v-else>Guardar cambios</span>
            </button>
            <Transition name="slide-fade">
              <div v-if="feedback" class="alert alert-success">{{ feedback }}</div>
            </Transition>
          </div>
          <div v-else style="text-align:center;padding:24px"><span class="spinner" style="margin:auto;display:block"></span></div>
        </div>

        <!-- Info del sistema -->
        <div class="card">
          <div class="card-header"><span class="section-label">Sistema</span></div>
          <div class="info-stack">
            <div class="info-row">
              <span class="info-key">Versión</span>
              <span class="info-val">1.0.0</span>
            </div>
            <div class="info-row">
              <span class="info-key">Base de datos</span>
              <code class="info-code" :title="dbPath">{{ dbPath || '...' }}</code>
            </div>
            <div class="info-row">
              <span class="info-key">Acceso móvil</span>
              <code class="info-code accent">http://{{ localIp }}:7878</code>
            </div>
          </div>

          <!-- QR compacto -->
          <div class="qr-mini-section" v-if="localIp !== '...'">
            <p class="section-label" style="margin-bottom:10px">QR de acceso</p>
            <div class="qr-mini-layout">
              <canvas ref="qrCanvas" class="qr-mini"></canvas>
              <div style="font-size:.78rem;color:var(--c-text-3);line-height:1.5">
                Escaneá con el celular para acceder al sistema desde la misma WiFi.
                <RouterLink to="/admin" style="display:block;margin-top:8px;font-size:.78rem;color:var(--c-accent)">Ver detalle completo →</RouterLink>
              </div>
            </div>
          </div>

          <div class="backup-tip">
            <strong>Backup:</strong> Copiá el archivo <code>.db</code> indicado arriba para hacer copia de seguridad completa del sistema.
          </div>
        </div>
      </div>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import QRCode from 'qrcode'
import AppLayout from '../components/AppLayout.vue'
import { useApi } from '../composables/useApi'
import type { ConfigItem } from '../types'

const { call, loading } = useApi()
const guardando = ref(false)
const feedback  = ref('')
const dbPath    = ref('')
const localIp   = ref('...')
const qrCanvas  = ref<HTMLCanvasElement | null>(null)

const editables = ref([
  { clave:'nombre_negocio', label:'Nombre del negocio', valor:'', placeholder:'Mi Cafetería' },
  { clave:'moneda',         label:'Moneda (código)',    valor:'', placeholder:'ARS' },
  { clave:'moneda_simbolo', label:'Símbolo',            valor:'', placeholder:'$' },
  { clave:'impuesto_pct',   label:'Impuesto (%)',       valor:'', placeholder:'0' },
])

async function cargar() {
  const items = await call<ConfigItem[]>('get_configuracion').catch(()=>[])
  editables.value.forEach(e=>{
    const f=items.find(i=>i.clave===e.clave); if(f) e.valor=f.valor??''
  })
  dbPath.value  = await invoke<string>('util_get_db_path').catch(()=>'')
  localIp.value = await invoke<string>('util_get_local_ip').catch(()=>'?')

  if (qrCanvas.value && localIp.value !== '?') {
    await QRCode.toCanvas(qrCanvas.value, `http://${localIp.value}:7878`, {
      width:120, margin:1,
      color:{ dark:'#f0e8df', light:'#231d18' },
    }).catch(()=>{})
  }
}

async function guardar() {
  guardando.value=true
  try {
    await Promise.all(editables.value.map(e=>call('set_configuracion',{clave:e.clave,valor:e.valor})))
    feedback.value='Configuración guardada.'
    setTimeout(()=>feedback.value='',3000)
  } catch(e:any){ alert(e.message) }
  finally{ guardando.value=false }
}

onMounted(cargar)
</script>

<style scoped>
.config-grid { display:grid; grid-template-columns:1fr; gap:16px; }
@media(min-width:768px){ .config-grid { grid-template-columns:1fr 1fr; gap:20px; } }

.form-stack  { display:flex; flex-direction:column; gap:14px; }
.info-stack  { display:flex; flex-direction:column; gap:12px; margin-bottom:20px; }
.info-row    { display:flex; flex-direction:column; gap:3px; }
.info-key    { font-size:.7rem; font-weight:600; text-transform:uppercase; letter-spacing:.06em; color:var(--c-text-3); }
.info-val    { font-size:.9rem; color:var(--c-text); }
.info-code   { font-family:monospace; font-size:.78rem; color:var(--c-text); background:var(--c-bg-3); border:1px solid var(--c-border); padding:4px 10px; border-radius:var(--r-sm); word-break:break-all; }
.info-code.accent { color:var(--c-accent-soft); }

.qr-mini-section { padding-top:16px; border-top:1px solid var(--c-border-soft); margin-bottom:16px; }
.qr-mini-layout  { display:flex; gap:14px; align-items:flex-start; }
.qr-mini         { border-radius:var(--r-md); border:2px solid var(--c-border); display:block; flex-shrink:0; }

.backup-tip { padding:12px 14px; background:var(--c-warning-bg); border:1px solid rgba(196,148,58,.2); border-radius:var(--r-lg); font-size:.8rem; color:#d4a85a; line-height:1.6; }
.backup-tip code { background:rgba(212,146,58,.12); padding:1px 6px; border-radius:3px; }

.slide-fade-enter-active { transition:all .2s var(--ease-out); }
.slide-fade-leave-active { transition:all .15s var(--ease); }
.slide-fade-enter-from, .slide-fade-leave-to { opacity:0; transform:translateY(-4px); }
</style>
