import { mountNullUI } from './mount'

mountNullUI('nullui-root').catch(error => {
  const root = document.getElementById('nullui-root')
  if (root) root.textContent = `NullUI could not start: ${String(error)}`
  console.error(error)
})
