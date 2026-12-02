import { createApp } from 'vue'
import { createPinia } from 'pinia'
import '@/m3e'
import { i18n } from '@/i18n'
import '@/styles/main.css'
import { setupAutoHideScrollbars } from '@/utils/autoHideScrollbars'
import { captureLaunchTokenFromHash } from './api'
import ClientApp from './App.vue'

captureLaunchTokenFromHash()
setupAutoHideScrollbars()

const app = createApp(ClientApp)
app.use(createPinia())
app.use(i18n)
app.mount('#app')
