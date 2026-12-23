/** @jsxImportSource @nullui/react */
import { NativeHost, type NativeBridge } from '@nullui/host'
import { createRoot } from '@nullui/react'
import { useState } from 'react'

function App() {
  const [count, setCount] = useState(0)
  return <column width="100%" height="100%" padding={32} gap={16}>
    <text fontSize={30}>Hello from NullUI</text>
    <text>{`Count: ${count}`}</text>
    <rectangle id="increment" width={180} height={48} background="#2563eb" onClick={() => setCount(value => value + 1)}>
      <text color="#ffffff">Increment</text>
    </rectangle>
  </column>
}

/** Mounts the shared React scene into a native or Web NullUI bridge. */
export function mountGallery(bridge: NativeBridge, expectedAbiHash: string): () => void {
  const host = new NativeHost(bridge, expectedAbiHash)
  const root = createRoot(host, 'Column', { width: '100%', height: '100%' })
  root.render(<App />)
  return () => root.unmount()
}
