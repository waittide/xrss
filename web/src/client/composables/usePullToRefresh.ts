import { computed, ref, type Ref } from 'vue'

export function usePullToRefresh(
  scrollEl: Ref<HTMLElement | null>,
  refreshing: Ref<boolean>,
  onRefresh: () => Promise<void> | void,
  threshold = 64,
) {
  const pullDistance = ref(0)
  const pulling = ref(false)

  let startY = 0
  let startX = 0
  let tracking = false
  let lockedHorizontal = false

  const progress = computed(() => Math.min(1, pullDistance.value / threshold))
  const readyToRelease = computed(() => pullDistance.value >= threshold)

  function beginPull(x: number, y: number): void {
    const el = scrollEl.value
    if (!el || refreshing.value) return
    if (el.scrollTop > 1) return
    startX = x
    startY = y
    tracking = true
    lockedHorizontal = false
    pulling.value = false
    pullDistance.value = 0
  }

  function movePull(x: number, y: number, preventDefault?: () => void): void {
    if (!tracking || refreshing.value) return
    const el = scrollEl.value
    if (!el || el.scrollTop > 1) {
      tracking = false
      pulling.value = false
      pullDistance.value = 0
      return
    }
    const dx = Math.abs(x - startX)
    const dy = y - startY
    if (!pulling.value) {
      if (dx > 12 && dx > Math.abs(dy)) {
        lockedHorizontal = true
        tracking = false
        return
      }
      if (dy <= 6) return
    }
    if (lockedHorizontal) return
    if (dy > 0) {
      pulling.value = true
      // Rubber-band damping (MD3 spring feel)
      const damped = Math.min(116, dy * 0.48)
      pullDistance.value = damped
      if (preventDefault && damped > 8) {
        preventDefault()
      }
    } else {
      pulling.value = false
      pullDistance.value = 0
    }
  }

  function endPull(): void {
    if (!tracking && !pulling.value) return
    const shouldTrigger = pullDistance.value >= threshold && !refreshing.value
    tracking = false
    pulling.value = false
    pullDistance.value = 0
    if (shouldTrigger) {
      if (typeof navigator !== 'undefined' && typeof navigator.vibrate === 'function') {
        navigator.vibrate(10)
      }
      void onRefresh()
    }
  }

  function onTouchStart(e: TouchEvent): void {
    if (e.touches.length !== 1) return
    beginPull(e.touches[0]!.clientX, e.touches[0]!.clientY)
  }

  function onTouchMove(e: TouchEvent): void {
    if (e.touches.length !== 1) return
    movePull(e.touches[0]!.clientX, e.touches[0]!.clientY, () => {
      if (e.cancelable) e.preventDefault()
    })
  }

  function onTouchEnd(): void {
    endPull()
  }

  function onMouseDown(e: MouseEvent): void {
    if (e.button !== 0) return
    const target = e.target as HTMLElement | null
    if (target?.closest('input, textarea, button, a, select')) return
    beginPull(e.clientX, e.clientY)
  }

  function onMouseMove(e: MouseEvent): void {
    if (!tracking) return
    if ((e.buttons & 1) === 0) {
      endPull()
      return
    }
    movePull(e.clientX, e.clientY)
  }

  function onMouseUp(): void {
    endPull()
  }

  return {
    pullDistance,
    pulling,
    progress,
    readyToRelease,
    onTouchStart,
    onTouchMove,
    onTouchEnd,
    onMouseDown,
    onMouseMove,
    onMouseUp,
  }
}
