<template>
  <AppLayout>
    <div class="page fade-up" v-if="ticket">
      <!-- Header -->
      <div class="ticket-header">
        <div class="ticket-header-top">
          <button class="btn btn-ghost btn-sm" @click="router.push('/mesas')" style="padding:4px 0">← Volver</button>
          <div class="ticket-badges">
            <span class="estado-badge" :class="`estado-${ticket.estado}`">{{ ticket.estado }}</span>
          </div>
        </div>
        <div class="ticket-header-main">
          <div>
            <h2 class="page-title" style="margin-bottom:4px">Ticket #{{ ticket.id }}</h2>
            <p class="page-subtitle">{{ ticket.mesa_nombre ?? 'Barra' }} · {{ ticket.usuario_nombre }} · {{ formatFecha(ticket.fecha_creacion) }}</p>
          </div>
          <div class="ticket-actions" v-if="ticket.estado === 'abierto'">
            <button v-if="auth.isAdmin" class="btn btn-danger btn-sm" @click="modalCancelar=true">Cancelar</button>
            <button class="btn btn-primary" @click="modalCobrar=true" :disabled="ticket.detalles.length===0">
              Cobrar ${{ fmtNum(ticket.total) }}
            </button>
          </div>
        </div>
      </div>

      <!-- Layout: en mobile se apilan, en desktop lado a lado -->
      <div class="ticket-layout">
        <!-- Panel de productos (solo ticket abierto) -->
        <div class="productos-panel" v-if="ticket.estado === 'abierto'">
          <p class="section-label" style="margin-bottom:10px">Agregar producto</p>

          <div class="barcode-row">
            <input v-model="codigoBusqueda" class="form-input" placeholder="Código de barras..." @keyup.enter="buscarPorCodigo" />
            <button class="btn btn-secondary btn-sm" @click="buscarPorCodigo">🔍</button>
          </div>

          <div class="categoria-tabs">
            <button class="tab-btn" :class="{ 'tab-btn--active': categoriaFiltro===null }" @click="categoriaFiltro=null">Todos</button>
            <button v-for="cat in categorias" :key="cat.id" class="tab-btn" :class="{ 'tab-btn--active': categoriaFiltro===cat.id }" @click="categoriaFiltro=cat.id">
              {{ cat.nombre }}
            </button>
          </div>

          <div class="productos-lista">
            <button v-for="p in productosFiltrados" :key="p.id" class="producto-btn" @click="agregarProducto(p)">
              <div class="producto-nombre">{{ p.nombre }}</div>
              <div class="producto-precio">${{ fmtNum(p.precio) }}</div>
            </button>
            <p v-if="!productosFiltrados.length" class="empty-msg">Sin productos</p>
          </div>
        </div>

        <!-- Panel detalles -->
        <div class="detalles-panel">
          <p class="section-label" style="margin-bottom:10px">Pedido</p>

          <div class="detalles-lista">
            <div v-if="!ticket.detalles.length" class="empty-pedido">Aún no hay productos</div>
            <div v-for="d in ticket.detalles" :key="d.id" class="detalle-row">
              <div class="detalle-info">
                <span class="detalle-nombre">{{ d.producto_nombre }}</span>
                <span class="detalle-precio">${{ fmtNum(d.precio_unitario) }}</span>
              </div>
              <div class="detalle-qty" v-if="ticket.estado==='abierto'">
                <button class="qty-btn" @click="cambiarCantidad(d,-1)">−</button>
                <span>{{ d.cantidad }}</span>
                <button class="qty-btn" @click="cambiarCantidad(d,1)">+</button>
              </div>
              <div v-else class="qty-static">×{{ d.cantidad }}</div>
              <div class="detalle-sub">${{ fmtNum(d.subtotal) }}</div>
            </div>
          </div>

          <div class="total-row">
            <span>Total</span>
            <span class="total-val">${{ fmtNum(ticket.total) }}</span>
          </div>

          <div v-if="ticket.notas" class="notas-box">📝 {{ ticket.notas }}</div>
        </div>
      </div>

      <!-- Modal cobrar -->
      <BaseModal v-model="modalCobrar" title="Cobrar ticket">
        <div class="cobro-total">
          <span>Total</span><strong>${{ fmtNum(ticket.total) }}</strong>
        </div>
        <div class="cobro-grid mt-4">
          <div class="form-group">
            <label class="form-label">Efectivo</label>
            <input v-model.number="cobro.efectivo" type="number" class="form-input" placeholder="0.00" min="0" step="0.01" inputmode="decimal" />
          </div>
          <div class="form-group">
            <label class="form-label">Tarjeta</label>
            <input v-model.number="cobro.tarjeta" type="number" class="form-input" placeholder="0.00" min="0" step="0.01" inputmode="decimal" />
          </div>
        </div>
        <div v-if="vuelto > 0" class="cobro-vuelto">Vuelto: <strong>${{ fmtNum(vuelto) }}</strong></div>
        <div v-if="cobroError" class="alert alert-error mt-4">{{ cobroError }}</div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalCobrar=false">Cancelar</button>
          <button class="btn btn-primary" @click="confirmarCobro" :disabled="store.loading">
            <span v-if="store.loading" class="spinner"></span>
            <span v-else>Confirmar cobro</span>
          </button>
        </template>
      </BaseModal>

      <!-- Modal cancelar -->
      <BaseModal v-model="modalCancelar" title="Cancelar ticket">
        <p style="color:var(--c-text-2);font-size:.9rem">¿Cancelar el Ticket #{{ ticket.id }}? Esta acción no se puede deshacer.</p>
        <template #footer>
          <button class="btn btn-secondary" @click="modalCancelar=false">No</button>
          <button class="btn btn-danger" @click="confirmarCancelar">Sí, cancelar</button>
        </template>
      </BaseModal>
    </div>

    <div v-else class="loading-page">
      <span class="spinner" style="width:32px;height:32px;border-width:3px"></span>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import AppLayout  from '../components/AppLayout.vue'
import BaseModal  from '../components/BaseModal.vue'
import { useMesasStore }    from '../stores/mesas'
import { useProductosStore} from '../stores/productos'
import { useAuthStore }     from '../stores/auth'
import { useToast }         from '../composables/useToast'
import { useApi }           from '../composables/useApi'
import type { DetalleTicket, Producto } from '../types'

const props   = defineProps<{ id: string }>()
const router  = useRouter()
const store   = useMesasStore()
const pStore  = useProductosStore()
const auth    = useAuthStore()
const toast   = useToast()
const { call } = useApi()

const modalCobrar   = ref(false)
const modalCancelar = ref(false)
const cobro         = ref({ efectivo: 0, tarjeta: 0 })
const cobroError    = ref('')
const codigoBusqueda  = ref('')
const categoriaFiltro = ref<number | null>(null)

const ticket     = computed(() => store.ticketActivo)
const categorias = computed(() => pStore.categorias)
const productosFiltrados = computed(() =>
  pStore.productos.filter(p => p.activo && (categoriaFiltro.value === null || p.categoria_id === categoriaFiltro.value))
)
const vuelto = computed(() => Math.max(0, cobro.value.efectivo + cobro.value.tarjeta - (ticket.value?.total ?? 0)))

const fmtNum    = (n: number) => n.toLocaleString('es-AR', { minimumFractionDigits:2 })
const formatFecha = (s: string) => new Date(s).toLocaleString('es-AR', { day:'2-digit', month:'2-digit', hour:'2-digit', minute:'2-digit' })

async function cargar() {
  try {
    await store.cargarTicket(Number(props.id))
    await pStore.cargarProductos()
    await pStore.cargarCategorias()
  } catch (e: any) { toast.error(e.message) }
}

async function agregarProducto(p: Producto) {
  try { await store.agregarDetalle(Number(props.id), { productoId: p.id, cantidad: 1 }) }
  catch (e: any) { toast.error(e.message) }
}

async function cambiarCantidad(d: DetalleTicket, delta: number) {
  try { await store.actualizarDetalle(d.id, d.cantidad + delta) }
  catch (e: any) { toast.error(e.message) }
}

async function buscarPorCodigo() {
  if (!codigoBusqueda.value.trim()) return
  try {
    const p = await call<Producto | null>('buscar_producto_codigo', { codigo: codigoBusqueda.value.trim() })
    if (p) { await agregarProducto(p); codigoBusqueda.value = '' }
    else toast.warning('Producto no encontrado')
  } catch (e: any) { toast.error(e.message) }
}

async function confirmarCobro() {
  cobroError.value = ''
  const total  = ticket.value?.total ?? 0
  const pagado = cobro.value.efectivo + cobro.value.tarjeta
  if (pagado < total) { cobroError.value = `El pago ($${fmtNum(pagado)}) es menor al total ($${fmtNum(total)}).`; return }
  try {
    await store.cerrarTicket(Number(props.id), cobro.value.efectivo, cobro.value.tarjeta)
    toast.success('Ticket cobrado')
    router.push('/mesas')
  } catch (e: any) { cobroError.value = e.message }
}

async function confirmarCancelar() {
  try {
    await store.cancelarTicket(Number(props.id))
    toast.info('Ticket cancelado')
    router.push('/mesas')
  } catch (e: any) { toast.error(e.message) }
}

onMounted(cargar)
</script>

<style scoped>
/* Header */
.ticket-header { margin-bottom:20px; }
.ticket-header-top { display:flex; align-items:center; justify-content:space-between; margin-bottom:8px; }
.ticket-header-main { display:flex; flex-direction:column; gap:12px; }
@media(min-width:600px){ .ticket-header-main { flex-direction:row; align-items:flex-start; justify-content:space-between; } }
.ticket-actions { display:flex; gap:8px; flex-wrap:wrap; }
.ticket-badges  { display:flex; gap:8px; }

.estado-badge { font-size:.62rem; font-weight:700; letter-spacing:.06em; text-transform:uppercase; padding:3px 10px; border-radius:var(--r-full); border:1px solid; }
.estado-abierto  { background:var(--c-success-bg); color:var(--c-success); border-color:rgba(90,158,111,.3); }
.estado-cerrado  { background:rgba(74,142,196,.12); color:#6ab0e0; border-color:rgba(74,142,196,.25); }
.estado-cancelado{ background:var(--c-error-bg); color:var(--c-error); border-color:rgba(196,83,74,.3); }

/* Layout: stack en mobile, 2 cols en desktop */
.ticket-layout { display:flex; flex-direction:column; gap:20px; }
@media(min-width:900px){ .ticket-layout { display:grid; grid-template-columns:1fr 340px; gap:24px; } }

/* Panel productos */
.productos-panel { display:flex; flex-direction:column; gap:10px; }

.barcode-row { display:flex; gap:8px; }
.barcode-row .form-input { flex:1; }

.categoria-tabs { display:flex; gap:6px; flex-wrap:wrap; }
.tab-btn {
  padding:5px 12px; border-radius:var(--r-full);
  border:1px solid var(--c-border); background:var(--c-surface);
  color:var(--c-text-2); font-size:.76rem; cursor:pointer;
  transition:all var(--dur-base) var(--ease); min-height:34px;
}
.tab-btn--active { background:var(--c-accent-bg); color:var(--c-accent); border-color:rgba(212,146,58,.35); }

.productos-lista {
  display:grid;
  grid-template-columns: repeat(auto-fill, minmax(110px,1fr));
  gap:8px; max-height:360px; overflow-y:auto;
}
@media(min-width:600px){ .productos-lista { grid-template-columns:repeat(auto-fill,minmax(130px,1fr)); max-height:420px; } }

.producto-btn {
  display:flex; flex-direction:column; align-items:center; justify-content:center;
  gap:4px; padding:12px 8px; background:var(--c-surface); border:1px solid var(--c-border);
  border-radius:var(--r-lg); cursor:pointer; text-align:center; min-height:70px;
  transition:all var(--dur-base) var(--ease);
}
.producto-btn:hover { background:var(--c-surface-2); border-color:var(--c-accent-dim); transform:translateY(-1px); }
.producto-nombre { font-size:.78rem; font-weight:500; color:var(--c-text); line-height:1.3; }
.producto-precio { font-size:.84rem; font-weight:700; color:var(--c-accent); }

/* Panel detalles */
.detalles-panel { background:var(--c-surface); border:1px solid var(--c-border); border-radius:var(--r-xl); padding:16px; display:flex; flex-direction:column; }
@media(min-width:600px){ .detalles-panel { padding:20px; } }

.detalles-lista { flex:1; display:flex; flex-direction:column; gap:2px; margin-bottom:14px; max-height:340px; overflow-y:auto; }
.empty-pedido   { text-align:center; color:var(--c-text-3); font-size:.84rem; padding:32px 0; }

.detalle-row { display:flex; align-items:center; gap:8px; padding:9px 6px; border-radius:var(--r-md); transition:background var(--dur-fast) var(--ease); }
.detalle-row:hover { background:var(--c-bg-2); }
.detalle-info { flex:1; min-width:0; }
.detalle-nombre { display:block; font-size:.84rem; font-weight:500; color:var(--c-text); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
.detalle-precio { font-size:.72rem; color:var(--c-text-3); }
.detalle-qty { display:flex; align-items:center; gap:5px; }
.qty-btn { width:26px; height:26px; border-radius:var(--r-sm); background:var(--c-bg-3); border:1px solid var(--c-border); color:var(--c-text); font-size:.9rem; cursor:pointer; display:flex; align-items:center; justify-content:center; transition:all var(--dur-fast) var(--ease); }
.qty-btn:hover { background:var(--c-accent-bg); color:var(--c-accent); border-color:var(--c-accent-dim); }
.detalle-qty span { font-size:.86rem; font-weight:600; min-width:20px; text-align:center; }
.qty-static { font-size:.84rem; color:var(--c-text-2); }
.detalle-sub { font-size:.88rem; font-weight:600; color:var(--c-text); min-width:58px; text-align:right; }

.total-row { display:flex; justify-content:space-between; align-items:center; padding:12px 6px 0; border-top:1px solid var(--c-border-soft); font-size:.9rem; color:var(--c-text-2); }
.total-val  { font-size:1.35rem; font-weight:700; font-family:var(--font-display); color:var(--c-accent-soft); }
.notas-box  { margin-top:10px; padding:8px 12px; background:var(--c-bg-3); border-radius:var(--r-md); font-size:.8rem; color:var(--c-text-2); }

/* Cobro */
.cobro-total { display:flex; justify-content:space-between; align-items:center; padding:10px 14px; background:var(--c-bg-3); border-radius:var(--r-lg); font-size:.9rem; color:var(--c-text-2); }
.cobro-total strong { font-size:1.2rem; font-family:var(--font-display); color:var(--c-accent-soft); }
.cobro-grid { display:grid; grid-template-columns:1fr 1fr; gap:12px; }
.cobro-vuelto { margin-top:10px; padding:8px 14px; background:var(--c-success-bg); border-radius:var(--r-md); font-size:.86rem; color:var(--c-success); }

.empty-msg { color:var(--c-text-3); font-size:.82rem; text-align:center; padding:20px 0; }
.loading-page { display:flex; align-items:center; justify-content:center; min-height:60vh; }
</style>
