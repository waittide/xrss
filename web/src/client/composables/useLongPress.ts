import { onBeforeUnmount } from 'vue'

/**
 * Re-render safe touch/pointer long-press & right-click helper.
 * - Hold >= delayMs without moving > 10px triggers callback (with subtle haptic vibration)
 * - Suppresses follow-up click event after long-press fires so item selection doesn't trigger
 * - Right-click (contextmenu) triggers immediately on desktop
 */
export function useLongPress<T>(onTrigger: (item: T) => void, delayMs = 480) {
  let timer: ReturnType<typeof setTimeout> | null = null
  let startX = 0
  let startY = 0
  let suppressNextClick = false

  function clear(): void {
    if (timer) {
      clearTimeout(timer)
      timer = null
    }
  }

  onBeforeUnmount(clear)

  function onPointerDown(item: T, e: PointerEvent): void {
    if (e.pointerType === 'mouse' && e.button !== 0) return
    clear()
    suppressNextClick = false
    startX = e.clientX
    startY = e.clientY
    timer = setTimeout(() => {
      timer = null
      suppressNextClick = true
      if (typeof navigator !== 'undefined' && typeof navigator.vibrate === 'function') {
        navigator.vibrate(12)
      }
      onTrigger(item)
    }, delayMs)
  }

  function onPointerMove(e: PointerEvent): void {
    if (!timer) return
    const dx = Math.abs(e.clientX - startX)
    const dy = Math.abs(e.clientY - startY)
    if (dx > 10 || dy > 10) {
      clear()
    }
  }

  function onPointerEnd(): void {
    clear()
  }

  function onContextMenu(item: T, e: MouseEvent): void {
    e.preventDefault()
    clear()
    suppressNextClick = false
    onTrigger(item)
  }

  function shouldIgnoreClick(): boolean {
    if (suppressNextClick) {
      suppressNextClick = false
      return true
    }
    return false
  }

  return {
    onPointerDown,
    onPointerMove,
    onPointerEnd,
    onContextMenu,
    shouldIgnoreClick,
  }
}
