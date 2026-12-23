import { ApplicationServices, NativeHost, createThemeRuntime, type NativeBridge, type NativeNode } from '@nullui/host'
import { ThemeProvider, render, useNativeHost } from '@nullui/solid'
import { widgetThemeDefinition, type WidgetTheme } from '@nullui/widgets/solid'
import { Gallery } from './gallery'

/** Mounts the Solid gallery into a native or browser NullUI host. */
export function mountGallery(bridge: NativeBridge, expectedAbiHash: string, browser = false): () => void {
  const host = new NativeHost(bridge, expectedAbiHash)
  const runtime = createThemeRuntime<WidgetTheme>(bridge, widgetThemeDefinition)
  const services = new ApplicationServices(bridge)
  useNativeHost(host)
  const root = host.createElement('column')
  host.setProperty(root, 'width', '100%')
  host.setProperty(root, 'height', '100%')
  const dispose = render(() => (
    <ThemeProvider runtime={runtime}>
      <Gallery runtime={runtime} services={services} browser={browser} />
    </ThemeProvider>
  ) as unknown as NativeNode, root)
  host.setRoot(root)
  return () => { dispose(); services.dispose(); runtime.dispose(); host.dispose() }
}
