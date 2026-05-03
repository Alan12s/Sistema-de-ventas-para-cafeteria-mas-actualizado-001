<template>
  <div class="layout">
    <!-- Sidebar desktop -->
    <aside class="sidebar" :class="{ 'sidebar--collapsed': collapsed }" v-if="!isMobile">
      <div class="sidebar-logo">
        <span class="logo-icon">☕</span>
        <span v-if="!collapsed" class="logo-text">Cafetería</span>
      </div>

      <nav class="sidebar-nav">
        <RouterLink
          v-for="item in navItems" :key="item.to" :to="item.to"
          class="nav-item" active-class="nav-item--active"
          :title="collapsed ? item.label : ''"
        >
          <span class="nav-icon" v-html="item.icon"></span>
          <span v-if="!collapsed" class="nav-label">{{ item.label }}</span>
        </RouterLink>
      </nav>

      <button class="collapse-btn" @click="collapsed = !collapsed">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
          <path v-if="!collapsed" d="m15 18-6-6 6-6"/>
          <path v-else d="m9 18 6-6-6-6"/>
        </svg>
      </button>

      <div class="sidebar-user">
        <div class="user-avatar">{{ userInitial }}</div>
        <div v-if="!collapsed" class="user-info">
          <p class="user-name">{{ displayName }}</p>
          <span class="badge" :class="auth.isAdmin ? 'badge-admin' : 'badge-vendedor'">{{ auth.user?.rol }}</span>
        </div>
        <button class="logout-btn" @click="handleLogout" title="Cerrar sesión">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>
            <polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/>
          </svg>
        </button>
      </div>
    </aside>

    <!-- Main -->
    <div class="main-wrapper">
      <!-- Top bar mobile -->
      <header class="topbar" v-if="isMobile">
        <div class="topbar-left">
          <span class="logo-icon" style="font-size:1.3rem">☕</span>
          <span class="logo-text" style="font-size:.95rem">Cafetería</span>
        </div>
        <div class="topbar-right">
          <span class="badge" :class="auth.isAdmin ? 'badge-admin' : 'badge-vendedor'" style="font-size:.65rem">{{ auth.user?.rol }}</span>
          <button class="burger" @click="mobileMenuOpen = !mobileMenuOpen" :class="{ 'burger--open': mobileMenuOpen }">
            <span></span><span></span><span></span>
          </button>
        </div>
      </header>

      <!-- Menú mobile -->
      <Transition name="menu-slide">
        <div class="mobile-menu" v-if="isMobile && mobileMenuOpen" @click.self="mobileMenuOpen = false">
          <div class="mobile-menu-panel">
            <div class="mobile-user">
              <div class="user-avatar">{{ userInitial }}</div>
              <div>
                <div class="user-name">{{ displayName }}</div>
                <span class="badge" :class="auth.isAdmin ? 'badge-admin' : 'badge-vendedor'">{{ auth.user?.rol }}</span>
              </div>
            </div>
            <nav class="mobile-nav">
              <RouterLink
                v-for="item in navItems" :key="item.to" :to="item.to"
                class="nav-item" active-class="nav-item--active"
                @click="mobileMenuOpen = false"
              >
                <span class="nav-icon" v-html="item.icon"></span>
                <span class="nav-label">{{ item.label }}</span>
              </RouterLink>
            </nav>
            <button class="btn btn-secondary btn-block" style="margin-top:auto" @click="handleLogout">
              Cerrar sesión
            </button>
          </div>
        </div>
      </Transition>

      <main class="main-content">
        <slot />
      </main>

      <!-- Bottom nav mobile (accesos rápidos) -->
      <nav class="bottom-nav" v-if="isMobile">
        <RouterLink
          v-for="item in navItems.slice(0,5)" :key="item.to" :to="item.to"
          class="bottom-nav-item" active-class="bottom-nav-item--active"
        >
          <span v-html="item.icon"></span>
          <span class="bottom-nav-label">{{ item.label }}</span>
        </RouterLink>
      </nav>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const auth    = useAuthStore()
const router  = useRouter()
const collapsed     = ref(false)
const mobileMenuOpen = ref(false)
const isMobile      = ref(false)

function checkMobile() { isMobile.value = window.innerWidth < 768 }
onMounted(() => { checkMobile(); window.addEventListener('resize', checkMobile) })
onUnmounted(() => window.removeEventListener('resize', checkMobile))

const userInitial = computed(() =>
  (auth.user?.nombre_completo || auth.user?.nombre_usuario || '?')[0].toUpperCase()
)
const displayName = computed(() =>
  auth.user?.nombre_completo || auth.user?.nombre_usuario || ''
)

const ICONS = {
  dashboard:    `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/></svg>`,
  mesas:        `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 6h18M3 18h18M6 6v12M18 6v12"/></svg>`,
  productos:    `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4z"/><line x1="3" y1="6" x2="21" y2="6"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>`,
  reportes:     `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>`,
  usuarios:     `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>`,
  configuracion:`<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>`,
}

const navItems = computed(() => {
  const base = [
    { to:'/dashboard',    label:'Dashboard',    icon:ICONS.dashboard },
    { to:'/mesas',        label:'Mesas',        icon:ICONS.mesas     },
  ]
  if (auth.isAdmin) base.push(
    { to:'/productos',    label:'Productos',    icon:ICONS.productos    },
    { to:'/reportes',     label:'Reportes',     icon:ICONS.reportes     },
    { to:'/admin',        label:'Usuarios',     icon:ICONS.usuarios     },
    { to:'/configuracion',label:'Config',       icon:ICONS.configuracion},
  )
  return base
})

async function handleLogout() {
  mobileMenuOpen.value = false
  await auth.logout()
  router.push('/login')
}
</script>

<style scoped>
.layout { display:flex; min-height:100vh; }

/* ── Sidebar desktop ──────────────────────────────────────── */
.sidebar {
  width:var(--sidebar-w); flex-shrink:0;
  background:var(--c-bg-2); border-right:1px solid var(--c-border-soft);
  display:flex; flex-direction:column; padding:16px 10px;
  gap:2px; transition:width var(--dur-slow) var(--ease); overflow:hidden;
  position:sticky; top:0; height:100vh;
}
.sidebar--collapsed { width:var(--sidebar-w-collapsed); }

.sidebar-logo { display:flex; align-items:center; gap:10px; padding:6px 8px 16px; overflow:hidden; }
.logo-icon    { font-size:1.4rem; flex-shrink:0; filter:drop-shadow(0 0 6px rgba(212,146,58,.4)); }
.logo-text    { font-family:var(--font-display); font-size:1rem; font-weight:700; white-space:nowrap; }

.sidebar-nav  { flex:1; display:flex; flex-direction:column; gap:2px; overflow:hidden; }

.nav-item {
  display:flex; align-items:center; gap:10px; padding:10px;
  border-radius:var(--r-md); color:var(--c-text-2);
  font-size:.86rem; font-weight:500; text-decoration:none;
  transition:all var(--dur-base) var(--ease); white-space:nowrap; overflow:hidden;
  min-height:42px;
}
.nav-item:hover    { background:var(--c-surface); color:var(--c-text); }
.nav-item--active  { background:var(--c-accent-bg); color:var(--c-accent-soft); border:1px solid rgba(212,146,58,.2); }
.nav-icon  { flex-shrink:0; display:flex; }
.nav-label { overflow:hidden; }

.collapse-btn {
  display:flex; align-items:center; justify-content:center;
  width:30px; height:28px; border-radius:var(--r-md);
  background:var(--c-surface); border:1px solid var(--c-border);
  color:var(--c-text-3); cursor:pointer; margin:6px auto;
  transition:all var(--dur-base) var(--ease); flex-shrink:0;
}
.collapse-btn:hover { background:var(--c-surface-2); color:var(--c-text); }

.sidebar-user {
  display:flex; align-items:center; gap:8px; padding:10px;
  background:var(--c-surface); border-radius:var(--r-lg);
  border:1px solid var(--c-border-soft); overflow:hidden; flex-shrink:0;
}
.user-avatar {
  width:32px; height:32px; border-radius:var(--r-md); flex-shrink:0;
  background:var(--c-accent-bg); border:1px solid rgba(212,146,58,.25);
  color:var(--c-accent); font-size:.78rem; font-weight:700;
  display:flex; align-items:center; justify-content:center;
}
.user-info { flex:1; min-width:0; overflow:hidden; }
.user-name { font-size:.78rem; font-weight:500; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; margin-bottom:3px; }
.logout-btn {
  background:none; border:none; color:var(--c-text-3); cursor:pointer;
  padding:4px; border-radius:var(--r-sm); display:flex; flex-shrink:0;
  transition:color var(--dur-fast) var(--ease); min-height:28px;
}
.logout-btn:hover { color:var(--c-error); }

/* ── Main wrapper ─────────────────────────────────────────── */
.main-wrapper { flex:1; min-width:0; display:flex; flex-direction:column; }
.main-content { flex:1; overflow-y:auto; }

/* ── Top bar mobile ───────────────────────────────────────── */
.topbar {
  display:flex; align-items:center; justify-content:space-between;
  padding:10px 16px; background:var(--c-bg-2);
  border-bottom:1px solid var(--c-border-soft);
  position:sticky; top:0; z-index:50;
}
.topbar-left  { display:flex; align-items:center; gap:8px; }
.topbar-right { display:flex; align-items:center; gap:10px; }

/* Burger */
.burger { background:none; border:none; cursor:pointer; padding:6px; display:flex; flex-direction:column; gap:5px; min-height:36px; }
.burger span { display:block; width:22px; height:2px; background:var(--c-text-2); border-radius:2px; transition:all var(--dur-base) var(--ease); }
.burger--open span:nth-child(1) { transform:translateY(7px) rotate(45deg); }
.burger--open span:nth-child(2) { opacity:0; }
.burger--open span:nth-child(3) { transform:translateY(-7px) rotate(-45deg); }

/* Menú mobile overlay */
.mobile-menu {
  position:fixed; inset:0; z-index:100;
  background:rgba(8,6,4,.6); backdrop-filter:blur(4px);
}
.mobile-menu-panel {
  position:absolute; right:0; top:0; bottom:0; width:min(280px,85vw);
  background:var(--c-bg-2); border-left:1px solid var(--c-border-soft);
  display:flex; flex-direction:column; padding:20px 16px; gap:8px;
  overflow-y:auto;
}
.mobile-user { display:flex; align-items:center; gap:12px; padding-bottom:16px; border-bottom:1px solid var(--c-border-soft); margin-bottom:8px; }

.mobile-nav { display:flex; flex-direction:column; gap:4px; flex:1; }

/* Bottom nav */
.bottom-nav {
  display:flex; background:var(--c-bg-2);
  border-top:1px solid var(--c-border-soft);
  position:sticky; bottom:0; z-index:50;
  /* Safe area para iPhone */
  padding-bottom:env(safe-area-inset-bottom, 0);
}
.bottom-nav-item {
  flex:1; display:flex; flex-direction:column; align-items:center; justify-content:center;
  gap:3px; padding:8px 4px; color:var(--c-text-3); text-decoration:none;
  font-size:.58rem; font-weight:600; letter-spacing:.04em; text-transform:uppercase;
  transition:all var(--dur-base) var(--ease);
  min-height:56px;
}
.bottom-nav-item--active { color:var(--c-accent); }
.bottom-nav-label { display:block; }

/* Transición menú */
.menu-slide-enter-active { transition:opacity .2s var(--ease-out); }
.menu-slide-leave-active { transition:opacity .15s var(--ease); }
.menu-slide-enter-from, .menu-slide-leave-to { opacity:0; }
.menu-slide-enter-from .mobile-menu-panel { transform:translateX(100%); }
.menu-slide-enter-active .mobile-menu-panel { transition:transform .25s var(--ease-out); }
</style>
