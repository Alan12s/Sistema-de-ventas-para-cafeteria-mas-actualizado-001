// ============================================================
// router/index.ts — Rutas y guards de navegación
//
// Guards implementados:
//   requiresAuth  → redirige a /login si no hay sesión
//   requiresAdmin → redirige a /dashboard si no es admin
// ============================================================

import { createRouter, createWebHashHistory } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const router = createRouter({
  // HashHistory: necesario en Tauri (no hay servidor HTTP que maneje rutas)
  history: createWebHashHistory(),

  routes: [
    { path: '/', redirect: '/login' },

    {
      path:      '/login',
      name:      'Login',
      component: () => import('../views/LoginView.vue'),
      meta:      { requiresAuth: false },
    },

    // ── Área autenticada ──────────────────────────────────────
    {
      path:      '/dashboard',
      name:      'Dashboard',
      component: () => import('../views/DashboardView.vue'),
      meta:      { requiresAuth: true },
    },
    {
      path:      '/mesas',
      name:      'Mesas',
      component: () => import('../views/MesasView.vue'),
      meta:      { requiresAuth: true },
    },
    {
      path:      '/ticket/:id',
      name:      'Ticket',
      component: () => import('../views/TicketView.vue'),
      meta:      { requiresAuth: true },
      props:     true,
    },
    {
      path:      '/productos',
      name:      'Productos',
      component: () => import('../views/ProductosView.vue'),
      meta:      { requiresAuth: true, requiresAdmin: true },
    },
    {
      path:      '/reportes',
      name:      'Reportes',
      component: () => import('../views/ReportesView.vue'),
      meta:      { requiresAuth: true, requiresAdmin: true },
    },
    {
      path:      '/admin',
      name:      'Admin',
      component: () => import('../views/AdminView.vue'),
      meta:      { requiresAuth: true, requiresAdmin: true },
    },
    {
      path:      '/configuracion',
      name:      'Configuracion',
      component: () => import('../views/ConfiguracionView.vue'),
      meta:      { requiresAuth: true, requiresAdmin: true },
    },

    // Catch-all
    { path: '/:pathMatch(.*)*', redirect: '/login' },
  ],
})

// ── Guard global ──────────────────────────────────────────────
router.beforeEach((to) => {
  const auth = useAuthStore()

  if (to.meta.requiresAuth && !auth.isAuthenticated)
    return { name: 'Login' }

  if (to.meta.requiresAdmin && !auth.isAdmin)
    return { name: 'Dashboard' }

  if (to.name === 'Login' && auth.isAuthenticated)
    return { name: 'Dashboard' }
})

export default router
