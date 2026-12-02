import { createApp } from 'vue'
import { createPinia } from 'pinia'
import '@/m3e'
import { i18n } from '@/i18n'
import '@/styles/main.css'
import { setupAutoHideScrollbars } from '@/utils/autoHideScrollbars'
import App from './App.vue'
import { installServerClientApi } from './clientApiAdapter'
import { router } from './router'

installServerClientApi()
setupAutoHideScrollbars()

const app = createApp(App)
app.use(createPinia())
app.use(i18n)
app.use(router)
app.mount('#app')
