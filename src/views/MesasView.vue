<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">Mesas</h2>
          <p class="page-subtitle">{{ mesasLibres }} libres · {{ mesasOcupadas }} ocupadas</p>
        </div>
        <div class="header-actions">
          <button class="btn btn-secondary btn-sm" @click="cargar" :disabled="store.loading">
            <span v-if="store.loading" class="spinner" style="width:13px;height:13px;border-width:2px"></span>
            <span v-else>↻</span>
          </button>
          <button class="btn btn-secondary btn-sm" @click="abrirTicketBarra">☕ Barra</button>
          <button v-if="auth.isAdmin" class="btn btn-primary btn-sm" @click="modalNuevaMesa=true">+ Mesa</button>
        </div>
      </div>

      <!-- Grid de mesas -->
      <div class="mesas-grid">
        <button
          v-for="mesa in store.mesas" :key="mesa.id"
          class="mesa-card"
          :class="mesa.disponible ? 'mesa--libre' : 'mesa--ocupada'"
          @click="handleMesaClick(mesa)"
        >
          <div class="mesa-nombre">{{ mesa.nombre }}</div>
          <div class="mesa-estado">{{ mesa.disponible ? 'Libre' : 'Ocupada' }}</div>
          <div v-if="mesa.capacidad" class="mesa-cap">👤 {{ mesa.capacidad }}</div>
          <div v-if="!mesa.disponible" class="mesa-ticket">#{{ mesa.ticket_id }}</div>
        </button>
      </div>

      <!-- Modal nueva mesa -->
      <BaseModal v-model="modalNuevaMesa" title="Nueva mesa">
        <div class="form-group">
          <label class="form-label">Nombre *</label>
          <input v-model="nuevaMesa.nombre" class="form-input" placeholder="ej: Mesa 6, Terraza..." @keyup.enter="crearMesa" />
        </div>
        <div class="form-group mt-4">
          <label class="form-label">Capacidad</label>
          <input v-model.number="nuevaMesa.capacidad" type="number" class="form-input" placeholder="ej: 4" min="1" />
        </div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalNuevaMesa=false">Cancelar</button>
          <button class="btn btn-primary" @click="crearMesa" :disabled="!nuevaMesa.nombre.trim()">Crear</button>
        </template>
      </BaseModal>

      <!-- Modal abrir ticket -->
      <BaseModal v-model="modalAbrirTicket" :title="`Abrir ticket — ${mesaSeleccionada?.nombre}`">
        <div class="form-group">
          <label class="form-label">Notas (opcional)</label>
          <input v-model="notasTicket" class="form-input" placeholder="Alergias, preferencias..." />
        </div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalAbrirTicket=false">Cancelar</button>
          <button class="btn btn-primary" @click="confirmarAbrirTicket" :disabled="store.loading">
            <span v-if="store.loading" class="spinner"></span>
            <span v-else>Abrir ticket</span>
          </button>
        </template>
      </BaseModal>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import AppLayout  from '../components/AppLayout.vue'
import BaseModal  from '../components/BaseModal.vue'
import { useMesasStore }  from '../stores/mesas'
import { useAuthStore }   from '../stores/auth'
import { useToast }       from '../composables/useToast'
import { useApi }         from '../composables/useApi'
import type { Mesa }      from '../types'

const store  = useMesasStore()
const auth   = useAuthStore()
const router = useRouter()
const toast  = useToast()
const { call } = useApi()

const modalNuevaMesa   = ref(false)
const modalAbrirTicket = ref(false)
const mesaSeleccionada = ref<Mesa | null>(null)
const notasTicket      = ref('')
const nuevaMesa        = ref({ nombre: '', capacidad: null as number | null })

const mesasLibres   = computed(() => store.mesas.filter(m =>  m.disponible).length)
const mesasOcupadas = computed(() => store.mesas.filter(m => !m.disponible).length)

async function cargar() {
  try { await store.cargarMesas() }
  catch (e: any) { toast.error(e.message) }
}

function handleMesaClick(mesa: Mesa) {
  if (!mesa.disponible && mesa.ticket_id) {
    router.push(`/ticket/${mesa.ticket_id}`)
  } else if (mesa.disponible) {
    mesaSeleccionada.value = mesa
    notasTicket.value = ''
    modalAbrirTicket.value = true
  }
}

async function confirmarAbrirTicket() {
  if (!mesaSeleccionada.value) return
  try {
    const id = await store.abrirTicket(mesaSeleccionada.value.id, notasTicket.value || undefined)
    modalAbrirTicket.value = false
    router.push(`/ticket/${id}`)
  } catch (e: any) { toast.error(e.message) }
}

async function abrirTicketBarra() {
  try {
    const id = await store.abrirTicket(null)
    router.push(`/ticket/${id}`)
  } catch (e: any) { toast.error(e.message) }
}

async function crearMesa() {
  if (!nuevaMesa.value.nombre.trim()) return
  try {
    await call('crear_mesa', { nombre: nuevaMesa.value.nombre, capacidad: nuevaMesa.value.capacidad })
    toast.success(`Mesa "${nuevaMesa.value.nombre}" creada`)
    nuevaMesa.value = { nombre: '', capacidad: null }
    modalNuevaMesa.value = false
    await cargar()
  } catch (e: any) { toast.error(e.message) }
}

onMounted(cargar)
</script>

<style scoped>
.mesas-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
  gap: 10px;
}
@media(min-width:480px){ .mesas-grid { grid-template-columns: repeat(auto-fill, minmax(150px,1fr)); gap:12px; } }
@media(min-width:768px){ .mesas-grid { grid-template-columns: repeat(auto-fill, minmax(160px,1fr)); gap:14px; } }

.mesa-card {
  display:flex; flex-direction:column; align-items:center; justify-content:center;
  gap:5px; padding:18px 12px; border-radius:var(--r-xl); border:2px solid;
  cursor:pointer; transition:all var(--dur-base) var(--ease);
  background:var(--c-surface); position:relative; min-height:110px;
}
@media(min-width:600px){ .mesa-card { min-height:130px; padding:24px 16px; } }

.mesa--libre  { border-color:rgba(90,158,111,.3); color:var(--c-success); }
.mesa--libre:hover  { background:rgba(90,158,111,.08); border-color:var(--c-success); transform:translateY(-2px); box-shadow:0 6px 20px rgba(0,0,0,.3); }
.mesa--ocupada { border-color:rgba(212,146,58,.35); color:var(--c-accent-soft); }
.mesa--ocupada:hover { background:var(--c-accent-bg); border-color:var(--c-accent); transform:translateY(-2px); box-shadow:var(--shadow-accent); }

.mesa-nombre { font-size:.9rem; font-weight:700; font-family:var(--font-display); color:var(--c-text); }
@media(min-width:600px){ .mesa-nombre { font-size:1rem; } }
.mesa-estado { font-size:.68rem; font-weight:600; letter-spacing:.05em; text-transform:uppercase; }
.mesa-cap    { font-size:.68rem; color:var(--c-text-3); }
.mesa-ticket { position:absolute; top:6px; right:6px; font-size:.62rem; font-weight:600; background:var(--c-accent-bg); color:var(--c-accent); padding:2px 7px; border-radius:var(--r-full); border:1px solid rgba(212,146,58,.25); }
</style>
