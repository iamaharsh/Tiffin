import { mount } from 'svelte'
import { invoke } from '@tauri-apps/api/core'
import './app.css'
import App from './App.svelte'

// Windows 11: put Mica behind the window, and let the sidebar show it (see app.css).
invoke<boolean>('mica').then((on) => { if (on) document.documentElement.classList.add('mica') }, () => {})

const app = mount(App, {
  target: document.getElementById('app')!,
})

export default app
