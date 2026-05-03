// main.ts — Bootstrap de la aplicación Vue
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import router from './router'
import './assets/main.css'

const app = createApp(App)
app.use(createPinia())
app.use(router)

import { useAuthStore } from './stores/auth'
const auth = useAuthStore()
auth.restoreSession().finally(() => {
  app.mount('#app')
})
