import { createMemo, createSignal, createUniqueId, For, onCleanup } from 'solid-js'
import type { JSX } from '@nullui/solid/jsx-runtime'
import { useTheme } from '@nullui/solid'
import type { NativeEventPayload } from '@nullui/host'
import type { WidgetTheme } from '../shared/theme'
import { nextEnabledTab } from '../shared/new-controls'
import { keyName } from '../shared/types'
import { TAB_BAR_INSET, TAB_BAR_LAND_MS, TAB_BAR_SETTLE_MS, tabBarDroplet, tabBarIndexAt, type TabBarOptions } from '../shared/tab-bar'

/** Props for a bottom navigation bar. */
export type TabBarProps = TabBarOptions<JSX.Element>

/** Renders a navigation bar whose selection droplet follows taps, drags and arrow keys. */
export function TabBar(props: TabBarProps): JSX.Element {
  const id = props.id ?? `nullui-tab-bar-${createUniqueId()}`
  const theme = useTheme<WidgetTheme>()
  const width = () => props.width ?? 328
  const height = () => props.height ?? 64
  const [localValue, setLocalValue] = createSignal(props.items.find(
    (item) => item.value === props.defaultValue && !item.disabled,
  )?.value ?? props.items.find((item) => !item.disabled)?.value ?? '')
  const value = () => props.value ?? localValue()
  const readOnly = () => props.value !== undefined && !props.onValueChange
  const selected = () => props.items.findIndex((item) => item.value === value())
  const [dragX, setDragX] = createSignal<number | undefined>(undefined)
  const [lifted, setLifted] = createSignal(false)
  // Outlasts `lifted`, so the droplet is still a lens while it lands.
  const [clear, setClear] = createSignal(false)
  let pressed = false
  let settle: ReturnType<typeof setTimeout> | undefined
  onCleanup(() => clearTimeout(settle))
  const droplet = createMemo(() => tabBarDroplet(width(), height(), props.items.length, selected(), dragX(), lifted()))
  // The edge facing the direction of travel is the stiffer one.
  const travel = createMemo<{ left: number; lead: 'left' | 'right' }>((previous) => {
    const left = droplet().inset.left
    if (!previous || Math.abs(left - previous.left) <= 0.5) return previous ?? { left, lead: 'right' }
    return { left, lead: left > previous.left ? 'right' : 'left' }
  })
  const highlighted = () => {
    const x = dragX()
    return x === undefined ? selected() : tabBarIndexAt(props.items, width(), x)
  }
  const select = (index: number) => {
    const item = props.items[index]
    if (!item || item.disabled || readOnly() || item.value === value()) return
    if (props.value === undefined) setLocalValue(item.value)
    props.onValueChange?.(item.value)
  }
  const press = (payload: NativeEventPayload<'pointerDown' | 'pointerMove'>) => {
    if (payload.localX === undefined) return
    setDragX(payload.localX)
  }
  const release = (x: number | undefined, commit: boolean) => {
    if (!pressed) return
    pressed = false
    if (commit && x !== undefined) select(tabBarIndexAt(props.items, width(), x))
    setDragX(undefined)
    settle = setTimeout(() => {
      setLifted(false)
      settle = setTimeout(() => setClear(false), TAB_BAR_LAND_MS)
    }, TAB_BAR_SETTLE_MS)
  }
  const onKey = (payload: unknown, index: number) => {
    const key = keyName(payload)
    if (key === 'ArrowRight') select(nextEnabledTab(asTabs(props.items), index, 1))
    else if (key === 'ArrowLeft') select(nextEnabledTab(asTabs(props.items), index, -1))
    else if (key === 'Home') select(nextEnabledTab(asTabs(props.items), -1, 1))
    else if (key === 'End') select(nextEnabledTab(asTabs(props.items), 0, -1))
  }
  const glass = () => props.glass === true
  return <container width={width()} height={height()} position="relative"
    alignSelf={props.alignSelf} margin={props.margin}>
    <rectangle position="absolute" inset={{ top: 0, left: 0, right: 0, bottom: 0 }} radii={height() / 2}
      background={glass() ? 'transparent' : theme().muted}
      backdropFilter={glass() ? 'liquid-glass(regular 2px)' : undefined} />
    <rectangle position="absolute" inset={droplet().inset} radii={droplet().radius}
      background={theme().controlHover} opacity={glass() && clear() ? 0 : 1}
      transitionLiquid={travel().lead} />
    <container position="absolute" inset={{ top: 0, left: TAB_BAR_INSET, right: TAB_BAR_INSET, bottom: 0 }}
      role="tabList" accessibleName={props.accessibleName} orientation="horizontal">
      <row width="100%" height="100%">
        <For each={props.items}>{(item, index) => <focusScope
          id={`${id}-tab-${encodeURIComponent(item.value)}`} role="tab" accessibleName={item.label}
          selected={item.value === value()} enabled={!item.disabled && !readOnly()} grow={1} height="100%"
          keyboardActivation="enterOrSpace" onClick={() => select(index())}
          onKey={(payload) => onKey(payload, index())}>
          <column width="100%" height="100%" gap={2} alignItems="center" justifyContent="center"
            opacity={item.disabled ? 0.5 : 1}>
            {index() === highlighted() ? item.activeIcon ?? item.icon : item.icon}
            <text color={index() === highlighted() ? theme().primary : theme().text}>{item.label}</text>
          </column>
        </focusScope>}</For>
      </row>
    </container>
    <rectangle position="absolute" inset={droplet().inset} radii={droplet().radius}
      opacity={glass() && clear() ? 1 : 0}
      backdropFilter={glass() && clear() ? 'liquid-glass(lens)' : undefined}
      transitionLiquid={travel().lead} />
    <touchArea position="absolute" inset={{ top: 0, left: 0 }} width={width()} height={height()}
      enabled={!readOnly()} mouseCursor={readOnly() ? 'notAllowed' : 'pointer'}
      onPointerDown={(payload) => {
        clearTimeout(settle)
        pressed = true
        setLifted(true)
        setClear(true)
        press(payload)
      }}
      onMoved={(payload) => { if (pressed) press(payload) }}
      onPointerUp={(payload) => release(payload.localX, true)}
      onPointerCancel={() => release(undefined, false)} />
  </container>
}

/** Adapts bar items to the shared keyboard navigation, which only reads `disabled`. */
function asTabs(items: TabBarProps['items']) {
  return items.map((item) => ({ value: item.value, label: item.label, content: null, disabled: item.disabled }))
}
