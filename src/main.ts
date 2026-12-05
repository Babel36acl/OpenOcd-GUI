import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import './styles/theme-tokens.css'
import './styles/base.css'
import './styles/glass.css'

const app = createApp(App)
app.use(createPinia())
app.mount('#app')
