<template>
  <AppLayout>
    <div class="page fade-up">
      <div class="page-header">
        <div>
          <h2 class="page-title">Usuarios</h2>
          <p class="page-subtitle">{{ usuarios.length }} cuentas registradas</p>
        </div>
        <div class="header-actions">
          <button class="btn btn-primary btn-sm" @click="abrirModalCrear">+ Nuevo usuario</button>
        </div>
      </div>

      <Transition name="slide-fade">
        <div v-if="feedback.msg" class="alert" :class="`alert-${feedback.type}`" style="margin-bottom:16px">{{ feedback.msg }}</div>
      </Transition>

      <!-- Cards en mobile, tabla en desktop -->
      <div class="usuarios-cards" v-if="usuarios.length">
        <div v-for="u in usuarios" :key="u.id" class="usuario-card">
          <div class="usuario-card-left">
            <div class="mini-avatar">{{ u.nombre_usuario[0].toUpperCase() }}</div>
            <div>
              <div class="usuario-nombre">
                {{ u.nombre_usuario }}
                <span v-if="u.id === auth.user?.id" class="self-tag">Vos</span>
              </div>
              <div class="usuario-meta">{{ u.nombre_completo || '—' }}</div>
            </div>
          </div>
          <div class="usuario-card-right">
            <span class="badge" :class="u.rol==='admin' ? 'badge-admin' : 'badge-vendedor'">{{ u.rol }}</span>
            <div class="usuario-actions">
              <button class="btn btn-ghost btn-sm" @click="abrirModalPwd(u)" title="Cambiar contraseña">🔑</button>
              <button v-if="u.id !== auth.user?.id" class="btn btn-danger btn-sm" @click="confirmarEliminar(u)" title="Eliminar">✕</button>
            </div>
          </div>
        </div>
      </div>

      <div v-else-if="!loadingUsuarios" class="empty-state">No hay usuarios registrados</div>
      <div v-else style="text-align:center;padding:40px"><span class="spinner" style="margin:auto;display:block;width:28px;height:28px"></span></div>

      <!-- Modal crear usuario -->
      <BaseModal v-model="modalCrear" title="Nuevo usuario">
        <div class="form-stack">
          <div class="form-grid">
            <div class="form-group">
              <label class="form-label">Usuario *</label>
              <input v-model="createForm.nombre_usuario" class="form-input" placeholder="ej: vendedor1" />
            </div>
            <div class="form-group">
              <label class="form-label">Nombre completo</label>
              <input v-model="createForm.nombre_completo" class="form-input" placeholder="ej: Juan Pérez" />
            </div>
            <div class="form-group">
              <label class="form-label">Contraseña *</label>
              <input v-model="createForm.contrasena" type="password" class="form-input" placeholder="Mínimo 6 caracteres" />
            </div>
            <div class="form-group">
              <label class="form-label">Rol *</label>
              <select v-model="createForm.rol" class="form-input form-select">
                <option value="vendedor">Vendedor</option>
                <option value="admin">Administrador</option>
              </select>
            </div>
          </div>
          <div v-if="createError" class="alert alert-error">{{ createError }}</div>
        </div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalCrear=false">Cancelar</button>
          <button class="btn btn-primary" @click="handleCrear" :disabled="loading">
            <span v-if="loading" class="spinner"></span>
            <span v-else>Crear usuario</span>
          </button>
        </template>
      </BaseModal>

      <!-- Modal cambiar contraseña -->
      <BaseModal v-model="modalPwd" :title="`Contraseña — ${pwdTarget?.nombre_usuario}`">
        <div class="form-stack">
          <div class="form-group" v-if="pwdTarget?.id === auth.user?.id">
            <label class="form-label">Contraseña actual</label>
            <input v-model="pwdForm.actual" type="password" class="form-input" />
          </div>
          <div class="form-group">
            <label class="form-label">Nueva contraseña</label>
            <input v-model="pwdForm.nueva" type="password" class="form-input" />
          </div>
          <div v-if="pwdError" class="alert alert-error">{{ pwdError }}</div>
        </div>
        <template #footer>
          <button class="btn btn-secondary" @click="modalPwd=false">Cancelar</button>
          <button class="btn btn-primary" @click="handleCambiarPwd" :disabled="loading">
            <span v-if="loading" class="spinner"></span>
            <span v-else>Actualizar</span>
          </button>
        </template>
      </BaseModal>

      <!-- Modal confirmar eliminar -->
      <BaseModal v-model="modalEliminar" title="Eliminar usuario">
        <p style="color:var(--c-text-2);font-size:.9rem">
          ¿Eliminás a <strong>{{ eliminarTarget?.nombre_usuario }}</strong>? Esta acción no se puede deshacer.
        </p>
        <template #footer>
          <button class="btn btn-secondary" @click="modalEliminar=false">Cancelar</button>
          <button class="btn btn-danger" @click="handleEliminar" :disabled="loading">
            <span v-if="loading" class="spinner"></span>
            <span v-else>Eliminar</span>
          </button>
        </template>
      </BaseModal>
    </div>
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import AppLayout from '../components/AppLayout.vue'
import BaseModal from '../components/BaseModal.vue'
import { useAuthStore } from '../stores/auth'
import { useApi }       from '../composables/useApi'
import type { Usuario } from '../types'

const auth = useAuthStore()
const { call } = useApi()
const usuarios        = ref<Usuario[]>([])
const loadingUsuarios = ref(false)
const loading         = ref(false)
const feedback        = reactive({ msg:'', type:'success' as 'success'|'error' })

const modalCrear   = ref(false)
const modalPwd     = ref(false)
const modalEliminar = ref(false)
const pwdTarget    = ref<Usuario | null>(null)
const eliminarTarget = ref<Usuario | null>(null)

const createForm = reactive({ nombre_usuario:'', contrasena:'', rol:'vendedor', nombre_completo:'' })
const createError = ref('')
const pwdForm     = reactive({ actual:'', nueva:'' })
const pwdError    = ref('')

function showFeedback(msg:string, type:'success'|'error'='success') {
  feedback.msg=msg; feedback.type=type; setTimeout(()=>feedback.msg='',3500)
}

async function cargar() {
  loadingUsuarios.value = true
  try { usuarios.value = await call<Usuario[]>('get_usuarios') }
  catch (e:any) { showFeedback(e.message,'error') }
  finally { loadingUsuarios.value = false }
}

function abrirModalCrear() {
  Object.assign(createForm,{nombre_usuario:'',contrasena:'',rol:'vendedor',nombre_completo:''})
  createError.value = ''
  modalCrear.value  = true
}

async function handleCrear() {
  createError.value = ''
  if (!createForm.nombre_usuario.trim()) { createError.value='Usuario requerido.'; return }
  if (createForm.contrasena.length<6)    { createError.value='Mínimo 6 caracteres.'; return }
  loading.value = true
  try {
    await call('crear_usuario',{
      nombreUsuario:  createForm.nombre_usuario,
      nombre_usuario: createForm.nombre_usuario,
      contrasena:     createForm.contrasena,
      rol:            createForm.rol,
      nombreCompleto: createForm.nombre_completo||null,
      nombre_completo:createForm.nombre_completo||null,
    })
    modalCrear.value = false
    showFeedback('Usuario creado correctamente')
    await cargar()
  } catch (e:any) { createError.value=e.message }
  finally { loading.value=false }
}

function abrirModalPwd(u:Usuario) {
  pwdTarget.value = u; pwdForm.actual=''; pwdForm.nueva=''; pwdError.value=''; modalPwd.value=true
}

async function handleCambiarPwd() {
  pwdError.value = ''
  if (pwdForm.nueva.length<6) { pwdError.value='Mínimo 6 caracteres.'; return }
  loading.value=true
  try {
    await call('cambiar_contrasena',{
      usuarioId:        pwdTarget.value!.id,
      usuario_id:       pwdTarget.value!.id,
      contrasenaActual: pwdForm.actual,
      contrasena_actual:pwdForm.actual,
      contrasenaNueva:  pwdForm.nueva,
      contrasena_nueva: pwdForm.nueva,
    })
    modalPwd.value=false; showFeedback('Contraseña actualizada')
  } catch (e:any) { pwdError.value=e.message }
  finally { loading.value=false }
}

function confirmarEliminar(u:Usuario) { eliminarTarget.value=u; modalEliminar.value=true }

async function handleEliminar() {
  loading.value=true
  try {
    await call('eliminar_usuario',{ id: eliminarTarget.value!.id })
    modalEliminar.value=false; showFeedback('Usuario eliminado'); await cargar()
  } catch (e:any) { showFeedback(e.message,'error'); modalEliminar.value=false }
  finally { loading.value=false }
}

onMounted(cargar)
</script>

<style scoped>
/* Cards de usuarios */
.usuarios-cards { display:flex; flex-direction:column; gap:10px; }

.usuario-card {
  display:flex; align-items:center; justify-content:space-between;
  gap:12px; padding:14px 16px;
  background:var(--c-surface); border:1px solid var(--c-border);
  border-radius:var(--r-xl); transition:border-color var(--dur-base) var(--ease);
  flex-wrap:wrap;
}
@media(min-width:600px){ .usuario-card { flex-wrap:nowrap; } }
.usuario-card:hover { border-color:var(--c-accent-dim); }

.usuario-card-left  { display:flex; align-items:center; gap:12px; min-width:0; flex:1; }
.usuario-card-right { display:flex; align-items:center; gap:10px; flex-shrink:0; }

.mini-avatar {
  width:36px; height:36px; border-radius:var(--r-md); flex-shrink:0;
  background:var(--c-accent-bg); border:1px solid rgba(212,146,58,.2);
  color:var(--c-accent); font-size:.82rem; font-weight:700;
  display:flex; align-items:center; justify-content:center;
}
.usuario-nombre { font-size:.9rem; font-weight:600; color:var(--c-text); display:flex; align-items:center; gap:6px; flex-wrap:wrap; }
.usuario-meta   { font-size:.78rem; color:var(--c-text-3); margin-top:1px; }
.usuario-actions { display:flex; gap:6px; }

.self-tag { font-size:.65rem; font-weight:600; color:var(--c-text-3); background:var(--c-bg-3); border:1px solid var(--c-border); padding:1px 7px; border-radius:var(--r-full); letter-spacing:.04em; }

.form-stack { display:flex; flex-direction:column; gap:14px; }
.form-grid  { display:grid; grid-template-columns:1fr; gap:14px; }
@media(min-width:480px){ .form-grid { grid-template-columns:1fr 1fr; } }

.empty-state { text-align:center; color:var(--c-text-3); padding:48px; font-size:.9rem; }

.slide-fade-enter-active { transition:all .2s var(--ease-out); }
.slide-fade-leave-active { transition:all .15s var(--ease); }
.slide-fade-enter-from, .slide-fade-leave-to { opacity:0; transform:translateY(-5px); }
</style>
