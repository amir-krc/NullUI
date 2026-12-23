import init, { NullUIWebHost } from '@nullui/web-host/nullui_app_web.js'
import type { NativeBridge } from '@nullui/host'
import { loadWebAssets } from '../../../crates/nullui-cli/assets/templates/assets-web'

/** Starts the shared TSX gallery with NullUI's browser renderer. */
export async function mountWebGallery(
  elementId: string,
  mountGallery: (bridge: NativeBridge, expectedAbiHash: string, browser: boolean) => () => void,
): Promise<() => void> {
  const root = document.getElementById(elementId)
  if (!root) throw new Error(`Missing NullUI mount element #${elementId}`)
  root.addEventListener('nullui:error', event => {
    const message = `NullUI could not render: ${String((event as CustomEvent).detail)}`
    root.textContent = message
    window.parent.postMessage({ type: 'nullui:error', message }, window.location.origin)
  })
  await init()
  const assets = await loadWebAssets(document.baseURI, import.meta.env.MODE === 'development')
  const bridge = new NullUIWebHost(elementId, assets)
  const adapter: NativeBridge = {
    contract: () => bridge.contract(),
    commit: operations => bridge.commit(operations),
    subscribe: callback => bridge.subscribe(callback),
    theme: {
      create: definition => bridge.themeCreate(definition),
      update: (id, patch) => bridge.themeUpdate(id, patch),
      subscribe: (id, callback) => bridge.themeSubscribe(id, callback),
      dispose: id => bridge.themeDispose(id),
    },
  }
  const dispose = mountGallery(adapter, adapter.contract().abiHash, true)
  window.parent.postMessage({ type: 'nullui:mounted' }, window.location.origin)
  return dispose
}
