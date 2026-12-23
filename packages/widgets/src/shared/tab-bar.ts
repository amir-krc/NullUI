import type { WidgetLayoutProps } from './types'

/** One destination of a tab bar. */
export interface TabBarItem<Content> {
  value: string
  label: string
  /** Drawn above the label. */
  icon?: Content
  /** Drawn instead of `icon` while this destination is highlighted. */
  activeIcon?: Content
  disabled?: boolean
}

/** Configuration of a bottom navigation bar with a sliding selection droplet. */
export type TabBarOptions<Content> = Pick<WidgetLayoutProps, 'alignSelf' | 'margin'> & {
  id?: string
  accessibleName: string
  items: readonly TabBarItem<Content>[]
  /** Logical width; the droplet geometry is computed from it. */
  width?: number
  height?: number
  /** Liquid-glass bar with a lens droplet that lifts while pressed or travelling. */
  glass?: boolean
} & (
  | { value: string; onValueChange: (value: string) => void; defaultValue?: never }
  | { value: string; onValueChange?: never; defaultValue?: never }
  | { value?: never; defaultValue?: string; onValueChange?: (value: string) => void }
)

/** Gap between the bar edge and the resting selection pill. */
export const TAB_BAR_INSET = 4
/** How long the droplet stays lifted after release, while its spring travels. */
export const TAB_BAR_SETTLE_MS = 380
/** How long the lens stays clear while the droplet lands back into its slot. */
export const TAB_BAR_LAND_MS = 320

/** Returns the enabled item whose slot centre is closest to `x`, or -1 if none is enabled. */
export function tabBarIndexAt<Content>(items: readonly TabBarItem<Content>[], width: number,
  x: number): number {
  const slot = (width - TAB_BAR_INSET * 2) / Math.max(1, items.length)
  let best = -1
  let distance = Infinity
  items.forEach((item, index) => {
    const away = Math.abs(TAB_BAR_INSET + slot * (index + 0.5) - x)
    if (!item.disabled && away < distance) {
      best = index
      distance = away
    }
  })
  return best
}

/**
 * Returns the insets and radius of the selection droplet. `index` picks its slot;
 * `dragX`, when defined, centres it under the pointer instead. A lifted droplet
 * grows past the bar.
 */
export function tabBarDroplet(width: number, height: number, count: number, index: number,
  dragX: number | undefined, lifted: boolean) {
  const slot = (width - TAB_BAR_INSET * 2) / Math.max(1, count)
  const half = slot / 2
  const low = TAB_BAR_INSET + half
  const center = dragX === undefined
    ? low + slot * Math.max(0, index)
    : Math.max(low, Math.min(width - low, dragX))
  const growX = lifted ? 10 : 0
  const edge = lifted ? -7 : TAB_BAR_INSET
  return {
    inset: { left: center - half - growX, right: width - center - half - growX, top: edge, bottom: edge },
    radius: (height - edge * 2) / 2,
  }
}
