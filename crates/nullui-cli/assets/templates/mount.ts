import init, { NullUIWebHost } from '@nullui/web-host/nullui_app_web.js'
import type { NativeBridge } from '@nullui/host'
import { mountGallery } from './main'
import { loadWebAssets } from './assets-web'

declare const __NULLUI_DEV_ASSETS__: boolean

/** Mounts the app's WASM renderer and shared TSX scene into an HTML element. */
export async function mountNullUI(elementId: string): Promise<() => void> {
  const root = document.getElementById(elementId)
  if (!root) throw new Error(`Missing NullUI mount element #${elementId}`)
  root.addEventListener('nullui:error', event => {
    root.textContent = `NullUI could not render: ${String((event as CustomEvent).detail)}`
  })
  await init()
  const development = typeof __NULLUI_DEV_ASSETS__ !== 'undefined' && __NULLUI_DEV_ASSETS__
  const assets = await loadWebAssets(document.baseURI, development)
  const bridge = new NullUIWebHost(elementId, assets)
  const adapter: NativeBridge = {
    contract: () => bridge.contract(),
    commit: operations => bridge.commit(operations),
    subscribe: callback => {
      const unsubscribe = bridge.subscribe(callback)
      return () => unsubscribe()
    },
    theme: {
      create: definition => bridge.themeCreate(definition),
      update: (id, patch) => bridge.themeUpdate(id, patch),
      subscribe: (id, callback) => {
        const unsubscribe = bridge.themeSubscribe(id, callback)
        return () => { unsubscribe() }
      },
      dispose: id => bridge.themeDispose(id),
    },
  }
  return mountGallery(adapter, adapter.contract().abiHash)
}
