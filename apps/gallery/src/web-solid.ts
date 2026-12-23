import { mountGallery } from './solid/main'
import { mountWebGallery } from './web-mount'

mountWebGallery('nullui-root', mountGallery).catch(error => {
  const root = document.getElementById('nullui-root')
  if (root) root.textContent = `NullUI could not start: ${String(error)}`
  window.parent.postMessage({ type: 'nullui:error', message: String(error) }, window.location.origin)
  console.error(error)
})
