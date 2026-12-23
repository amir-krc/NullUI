declare module '@nullui/web-host/nullui_app_web.js' {
  import type { NativeBridge, ThemeBridge } from '@nullui/host'

  export default function init(): Promise<unknown>

  export class NullUIWebHost {
    constructor(parentId: string, assets: unknown[])
    contract: NativeBridge['contract']
    commit: NativeBridge['commit']
    subscribe: NativeBridge['subscribe']
    themeCreate: ThemeBridge['create']
    themeUpdate: ThemeBridge['update']
    themeSubscribe: ThemeBridge['subscribe']
    themeDispose: ThemeBridge['dispose']
  }
}
