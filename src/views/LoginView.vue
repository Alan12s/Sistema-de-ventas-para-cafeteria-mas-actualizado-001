<template>
  <div class="login-layout">
    <div class="login-bg">
      <div class="bg-glow"></div>
    </div>

    <!-- Panel de marca (oculto en mobile) -->
    <div class="login-brand">
      <div class="brand-content">
        <div class="brand-icon">☕</div>
        <h1 class="brand-title">Cafetería<br/>Sistema</h1>
        <p class="brand-subtitle">Gestión integral de tu negocio</p>
        <div class="brand-features">
          <div class="feature" v-for="f in features" :key="f">
            <span class="feature-dot"></span><span>{{ f }}</span>
          </div>
        </div>
      </div>
      <span class="version-tag">v1.0.0</span>
    </div>

    <!-- Panel de login -->
    <div class="login-panel">
      <div class="login-card fade-up">
        <!-- Icono y título -->
        <div class="login-header">
          <div class="login-icon">
            <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
              <circle cx="12" cy="8" r="4"/><path d="M6 20v-2a6 6 0 0 1 12 0v2"/>
            </svg>
          </div>
          <h2 class="login-title">Iniciar sesión</h2>
          <p style="color:var(--c-text-3);font-size:.86rem">Ingresá con tu usuario y contraseña</p>
        </div>

        <!-- Formulario -->
        <div class="login-form">
          <div class="form-group">
            <label class="form-label" for="usu">Usuario</label>
            <div class="input-wrap">
              <svg class="input-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="8" r="4"/><path d="M6 20v-2a6 6 0 0 1 12 0v2"/></svg>
              <input id="usu" v-model="form.usuario" type="text" class="form-input with-icon" placeholder="nombre de usuario" autocomplete="username" @keyup.enter="handleLogin" :disabled="auth.loading" />
            </div>
          </div>

          <div class="form-group">
            <label class="form-label" for="pwd">Contraseña</label>
            <div class="input-wrap">
              <svg class="input-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>
              <input id="pwd" v-model="form.contrasena" :type="showPwd ? 'text' : 'password'" class="form-input with-icon with-icon-right" placeholder="••••••••" autocomplete="current-password" @keyup.enter="handleLogin" :disabled="auth.loading" />
              <button type="button" class="input-eye" @click="showPwd=!showPwd" tabindex="-1">
                <svg v-if="!showPwd" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
                <svg v-else          width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94"/><path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19"/><line x1="1" y1="1" x2="23" y2="23"/></svg>
              </button>
            </div>
          </div>

          <Transition name="slide-err">
            <div v-if="auth.error" class="alert alert-error">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" style="flex-shrink:0;margin-top:2px"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>
              {{ auth.error }}
            </div>
          </Transition>

          <button class="btn btn-primary btn-block btn-lg" @click="handleLogin" :disabled="auth.loading || !form.usuario || !form.contrasena">
            <span v-if="auth.loading" class="spinner"></span>
            <span v-else>Ingresar al sistema</span>
          </button>

          <p class="hint">Primera vez: <strong>admin</strong> / <strong>admin123</strong></p>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const auth   = useAuthStore()
const router = useRouter()
const showPwd = ref(false)
const form    = ref({ usuario: '', contrasena: '' })

const features = ['Control de mesas y tickets', 'Gestión de productos e inventario', 'Reportes y ventas en tiempo real', 'Acceso desde celular por WiFi']

onMounted(() => auth.clearError())

async function handleLogin() {
  if (!form.value.usuario || !form.value.contrasena) return
  const ok = await auth.login(form.value.usuario, form.value.contrasena)
  if (ok) router.push('/dashboard')
}
</script>

<style scoped>
.login-layout {
  display: flex;
  min-height: 100vh;
  position: relative;
}

.login-bg { position:fixed; inset:0; z-index:0; pointer-events:none; }
.bg-glow  { position:absolute; width:600px; height:600px; border-radius:50%; background:radial-gradient(circle,rgba(212,146,58,.07) 0%,transparent 70%); top:50%; left:40%; transform:translate(-50%,-50%); }

/* Panel de marca — oculto en mobile */
.login-brand {
  display: none;
}
@media(min-width:900px){
  .login-brand {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    flex: 0 0 400px;
    padding: 48px 52px;
    background: linear-gradient(160deg,var(--c-bg-2) 0%,var(--c-bg) 100%);
    border-right: 1px solid var(--c-border-soft);
    position: relative; z-index:1;
  }
}

.brand-content { display:flex; flex-direction:column; justify-content:center; flex:1; }
.brand-icon {
  font-size:3rem; margin-bottom:20px;
  filter:drop-shadow(0 0 18px rgba(212,146,58,.4));
  animation:float 3s ease-in-out infinite;
}
@keyframes float { 0%,100%{transform:translateY(0)} 50%{transform:translateY(-6px)} }

.brand-title {
  font-family:var(--font-display); font-size:2.6rem; font-weight:700; line-height:1.1; margin-bottom:14px;
  background:linear-gradient(135deg,var(--c-text) 0%,var(--c-accent-soft) 100%);
  -webkit-background-clip:text; -webkit-text-fill-color:transparent; background-clip:text;
}
.brand-subtitle { font-size:.95rem; color:var(--c-text-3); margin-bottom:36px; }
.brand-features { display:flex; flex-direction:column; gap:12px; }
.feature        { display:flex; align-items:center; gap:10px; color:var(--c-text-2); font-size:.88rem; }
.feature-dot    { width:5px; height:5px; border-radius:50%; background:var(--c-accent); flex-shrink:0; box-shadow:0 0 5px rgba(212,146,58,.5); }
.version-tag    { font-size:.72rem; color:var(--c-text-muted); letter-spacing:.08em; background:var(--c-surface); padding:3px 10px; border-radius:var(--r-full); border:1px solid var(--c-border-soft); align-self:flex-start; }

/* Panel de login */
.login-panel {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px 16px;
  position: relative; z-index:1;
}

.login-card {
  width: 100%;
  max-width: 400px;
}

.login-header { text-align:center; margin-bottom:28px; }
.login-icon {
  width:52px; height:52px; border-radius:var(--r-xl); margin:0 auto 16px;
  background:var(--c-accent-bg); border:1px solid rgba(212,146,58,.25);
  color:var(--c-accent); display:flex; align-items:center; justify-content:center;
}
.login-title { font-size:1.5rem; margin-bottom:6px; }

.login-form { display:flex; flex-direction:column; gap:18px; }

.input-wrap    { position:relative; }
.input-icon    { position:absolute; left:13px; top:50%; transform:translateY(-50%); color:var(--c-text-3); pointer-events:none; }
.input-eye     { position:absolute; right:10px; top:50%; transform:translateY(-50%); background:none; border:none; color:var(--c-text-3); cursor:pointer; padding:4px; border-radius:var(--r-sm); display:flex; align-items:center; transition:color var(--dur-fast) var(--ease); min-height:30px; }
.input-eye:hover { color:var(--c-text); }
.with-icon       { padding-left:40px; }
.with-icon-right { padding-right:40px; }

.hint { text-align:center; font-size:.76rem; color:var(--c-text-muted); }
.hint strong { color:var(--c-text-3); }

.slide-err-enter-active { transition:all .2s var(--ease-out); }
.slide-err-leave-active { transition:all .15s var(--ease); }
.slide-err-enter-from   { opacity:0; transform:translateY(-6px); }
.slide-err-leave-to     { opacity:0; }
</style>
