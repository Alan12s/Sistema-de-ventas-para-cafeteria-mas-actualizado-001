<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">Productos</h2>
          <p class="page-subtitle">{{ store.productos.length }} productos activos</p>
        </div>
        <div class="header-actions">
          <select v-model="categoriaFiltro" class="form-input form-select" style="width:160px">
            <option :value="null">Todas las categorías</option>
            <option v-for="c in store.categorias" :key="c.id" :value="c.id">{{ c.nombre }}</option>
          </select>
          <button class="btn btn-secondary btn-sm" @click="modalCategorias = true">Categorías</button>
          <button class="btn btn-primary btn-sm" @click="abrirModalCrear">+ Producto</button>
        </div>
      </div>

      <!-- Alerta feedback -->
      <Transition name="slide-fade">
        <div v-if="feedback.msg" class="alert" :class="`alert-${feedback.type}`" style="margin-bottom:18px">
          {{ feedback.msg }}
        </div>
      </Transition>

      <!-- Tabla -->
      <div class="card">
        <div class="table-wrapper">
          <table>
            <thead>
              <tr>
                <th>Nombre</th>
                <th>Categoría</th>
                <th>Precio</th>
                <th>Stock</th>
                <th>Cód. barras</th>
                <th>Acciones</th>
              </tr>
            </thead>
            <tbody>
              <tr v-if="store.loading && !productosFiltrados.length">
                <td colspan="6" style="text-align:center;padding:32px"><span class="spinner" style="margin:auto;display:block"></span></td>
              </tr>
              <tr v-else-if="!productosFiltrados.length">
                <td colspan="6" style="text-align:center;padding:28px;color:var(--c-text-3)">Sin productos</td>
              </tr>
              <tr v-for="p in productosFiltrados" :key="p.id">
                <td>
                  <strong style="color:var(--c-text)">{{ p.nombre }}</strong>
                  <div v-if="p.descripcion" style="font-size:.74rem;color:var(--c-text-3)">{{ p.descripcion }}</div>
                </td>
                <td>{{ p.categoria_nombre ?? '—' }}</td>
                <td style="font-weight:600;color:var(--c-accent)">${{ fmtNum(p.precio) }}</td>
                <td>
                  <span class="stock-badge" :class="p.cantidad === 0 ? 'stock-agotado' : p.cantidad < 5 ? 'stock-bajo' : 'stock-ok'">
                    {{ p.cantidad }}
                  </span>
                </td>
                <td style="font-size:.78rem;font-family:monospace;color:var(--c-text-2)">{{ p.codigo_barras }}</td>
                <td>
                  <div style="display:flex;gap:6px">
                    <button class="btn btn-ghost btn-sm" @click="abrirModalEditar(p)" title="Editar">✎</button>
                    <button class="btn btn-ghost btn-sm" @click="abrirModalStock(p)" title="Ajustar stock">📦</button>
                    <button class="btn btn-danger btn-sm" @click="confirmarDesactivar(p)" title="Desactivar">✕</button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- Modal: crear/editar producto -->
      <BaseModal v-model="modalProducto" :title="modoEdicion ? 'Editar producto' : 'Nuevo producto'" width="560px">
        <div class="form-grid-2">
          <div class="form-group" style="grid-column:1/-1">
            <label class="form-label">Nombre *</label>
            <input v-model="form.nombre" class="form-input" placeholder="ej: Café con leche" />
          </div>
          <div class="form-group" style="grid-column:1/-1">
            <label class="form-label">Descripción</label>
            <input v-model="form.descripcion" class="form-input" placeholder="Descripción opcional" />
          </div>
          <div class="form-group">
            <label class="form-label">Precio *</label>
            <input v-model.number="form.precio" type="number" class="form-input" min="0" step="0.01" placeholder="0.00" />
          </div>
          <div class="form-group">
            <label class="form-label">Stock inicial</label>
            <input v-model.number="form.cantidad" type="number" class="form-input" min="0" placeholder="0" />
          </div>
          <div class="form-group">
            <label class="form-label">Código de barras *</label>
            <input v-model="form.codigo_barras" class="form-input" placeholder="1234567890" />
          </div>
          <div class="form-group">
            <label class="form-label">Código manual</label>
            <input v-model="form.codigo_manualmente" class="form-input" placeholder="CF01" />
          </div>
          <div class="form-group" style="grid-column:1/-1">
            <label class="form-label">Categoría</label>
            <select v-model="form.categoria_id" class="form-input form-select">
              <option :value="null">Sin categoría</option>
              <option v-for="c in store.categorias" :key="c.id" :value="c.id">{{ c.nombre }}</option>
            </select>
          </div>
        </div>
        <div v-if="formError" class="alert alert-error mt-4">{{ formError }}</div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalProducto = false">Cancelar</button>
          <button class="btn btn-primary" @click="guardarProducto" :disabled="store.loading">
            <span v-if="store.loading" class="spinner"></span>
            <span v-else>{{ modoEdicion ? 'Actualizar' : 'Crear producto' }}</span>
          </button>
        </template>
      </BaseModal>

      <!-- Modal: ajustar stock -->
      <BaseModal v-model="modalStock" :title="`Stock — ${productoSeleccionado?.nombre}`" width="380px">
        <p style="font-size:.88rem;color:var(--c-text-2);margin-bottom:16px">
          Stock actual: <strong style="color:var(--c-text)">{{ productoSeleccionado?.cantidad }}</strong>
        </p>
        <div class="form-group">
          <label class="form-label">Cambio (positivo para agregar, negativo para reducir)</label>
          <input v-model.number="deltaStock" type="number" class="form-input" placeholder="ej: +10 o -5" />
        </div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalStock = false">Cancelar</button>
          <button class="btn btn-primary" @click="aplicarStock" :disabled="!deltaStock">Aplicar</button>
        </template>
      </BaseModal>

      <!-- Modal: categorías -->
      <BaseModal v-model="modalCategorias" title="Categorías" width="400px">
        <div class="categorias-lista">
          <div v-for="c in store.categorias" :key="c.id" class="categoria-row">
            <span>{{ c.nombre }}</span>
            <button class="btn btn-danger btn-sm" @click="eliminarCat(c.id)">✕</button>
          </div>
          <p v-if="!store.categorias.length" style="color:var(--c-text-3);font-size:.84rem">Sin categorías</p>
        </div>
        <div class="form-group mt-4">
          <label class="form-label">Nueva categoría</label>
          <div style="display:flex;gap:8px">
            <input v-model="nuevaCategoria" class="form-input" placeholder="Nombre" @keyup.enter="crearCat" />
            <button class="btn btn-primary" @click="crearCat">+</button>
          </div>
        </div>
      </BaseModal>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, computed, reactive, onMounted } from 'vue'
import AppLayout  from '../components/AppLayout.vue'
import BaseModal  from '../components/BaseModal.vue'
import { useProductosStore } from '../stores/productos'
import { useToast }          from '../composables/useToast'
import type { Producto, ProductoInput } from '../types'

const store = useProductosStore()
const toast = useToast()

const categoriaFiltro    = ref<number | null>(null)
const modalProducto      = ref(false)
const modalStock         = ref(false)
const modalCategorias    = ref(false)
const modoEdicion        = ref(false)
const productoSeleccionado = ref<Producto | null>(null)
const productoEditandoId   = ref<number | null>(null)
const deltaStock         = ref<number | null>(null)
const nuevaCategoria     = ref('')
const formError          = ref('')
const feedback = reactive({ msg: '', type: 'success' as 'success'|'error' })

const productosFiltrados = computed(() =>
  store.productos.filter(p => categoriaFiltro.value === null || p.categoria_id === categoriaFiltro.value)
)

const form = reactive<ProductoInput & { nombre: string }>({
  nombre: '', descripcion: null, precio: 0, cantidad: 0,
  codigo_barras: '', codigo_manualmente: null, categoria_id: null,
})

function resetForm() {
  Object.assign(form, { nombre:'', descripcion:null, precio:0, cantidad:0, codigo_barras:'', codigo_manualmente:null, categoria_id:null })
  formError.value = ''
}

function abrirModalCrear() {
  resetForm(); modoEdicion.value = false; modalProducto.value = true
}

function abrirModalEditar(p: Producto) {
  Object.assign(form, {
    nombre: p.nombre, descripcion: p.descripcion, precio: p.precio,
    cantidad: p.cantidad, codigo_barras: p.codigo_barras,
    codigo_manualmente: p.codigo_manualmente, categoria_id: p.categoria_id,
  })
  productoEditandoId.value = p.id
  modoEdicion.value = true
  modalProducto.value = true
}

function abrirModalStock(p: Producto) {
  productoSeleccionado.value = p
  deltaStock.value = null
  modalStock.value = true
}

const fmtNum = (n: number) => n.toLocaleString('es-AR', { minimumFractionDigits: 2 })

function showFeedback(msg: string, type: 'success'|'error' = 'success') {
  feedback.msg = msg; feedback.type = type
  setTimeout(() => feedback.msg = '', 3500)
}

async function guardarProducto() {
  formError.value = ''
  if (!form.nombre.trim()) { formError.value = 'El nombre es requerido.'; return }
  if (form.precio < 0)     { formError.value = 'El precio no puede ser negativo.'; return }
  if (!form.codigo_barras.trim()) { formError.value = 'El código de barras es requerido.'; return }
  try {
    if (modoEdicion.value && productoEditandoId.value) {
      await store.actualizarProducto(productoEditandoId.value, { ...form })
      showFeedback('Producto actualizado')
    } else {
      await store.crearProducto({ ...form })
      showFeedback('Producto creado')
    }
    modalProducto.value = false
  } catch (e: any) { formError.value = e.message }
}

async function aplicarStock() {
  if (!productoSeleccionado.value || !deltaStock.value) return
  try {
    const nuevo = await store.ajustarStock(productoSeleccionado.value.id, deltaStock.value)
    toast.success(`Stock actualizado: ${nuevo} unidades`)
    modalStock.value = false
    await store.cargarProductos()
  } catch (e: any) { toast.error(e.message) }
}

async function confirmarDesactivar(p: Producto) {
  if (!confirm(`¿Desactivar "${p.nombre}"?`)) return
  try {
    await store.desactivarProducto(p.id)
    showFeedback('Producto desactivado')
  } catch (e: any) { showFeedback(e.message, 'error') }
}

async function crearCat() {
  if (!nuevaCategoria.value.trim()) return
  try {
    await store.crearCategoria(nuevaCategoria.value.trim())
    nuevaCategoria.value = ''
    toast.success('Categoría creada')
  } catch (e: any) { toast.error(e.message) }
}

async function eliminarCat(id: number) {
  if (!confirm('¿Eliminar esta categoría? Los productos quedarán sin categoría.')) return
  try {
    await store.eliminarCategoria(id)
    toast.success('Categoría eliminada')
  } catch (e: any) { toast.error(e.message) }
}

onMounted(async () => {
  await store.cargarProductos()
  await store.cargarCategorias()
})
</script>

<style scoped>
.page { padding: 36px 40px; max-width: 1100px; }
.page-header { display:flex; align-items:flex-start; justify-content:space-between; margin-bottom:24px; flex-wrap:wrap; gap:12px; }
.page-title  { font-size:1.6rem; margin-bottom:5px; }
.page-subtitle { color:var(--c-text-3); font-size:.86rem; }
.header-actions { display:flex; gap:8px; align-items:center; flex-wrap:wrap; }

.stock-badge { display:inline-block; padding:2px 10px; border-radius:var(--r-full); font-size:.76rem; font-weight:600; border:1px solid; }
.stock-ok    { background:var(--c-success-bg); color:var(--c-success); border-color:rgba(90,158,111,.3); }
.stock-bajo  { background:var(--c-warning-bg); color:var(--c-warning); border-color:rgba(196,148,58,.3); }
.stock-agotado { background:var(--c-error-bg); color:var(--c-error); border-color:rgba(196,83,74,.3); }

.form-grid-2 { display:grid; grid-template-columns:1fr 1fr; gap:14px; }

.categorias-lista { display:flex; flex-direction:column; gap:8px; }
.categoria-row { display:flex; align-items:center; justify-content:space-between; padding:8px 12px; background:var(--c-bg-3); border-radius:var(--r-md); font-size:.88rem; }

.slide-fade-enter-active { transition:all .2s var(--ease-out); }
.slide-fade-leave-active { transition:all .15s var(--ease); }
.slide-fade-enter-from   { opacity:0; transform:translateY(-6px); }
.slide-fade-leave-to     { opacity:0; }
</style>
