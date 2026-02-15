import { mount } from 'svelte'
import './app.css'
import './styles/design-system.css'
import App from './App.svelte'

const target = document.getElementById('app')

if (!target) {
  throw new Error('Target element #app not found')
}

const app = mount(App, {
  target: target,
})

export default app
