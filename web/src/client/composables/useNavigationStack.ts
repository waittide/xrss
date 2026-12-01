import { nextTick, onBeforeUnmount, onMounted, watch, type Ref } from 'vue'

function mergedHistoryState(depth: number): Record<string, unknown> {
  const existing =
    typeof window !== 'undefined' &&
    window.history.state &&
    typeof window.history.state === 'object'
      ? (window.history.state as Record<string, unknown>)
      : {}
  return { ...existing, xrssDepth: depth }
}

function depthUrl(depth: number): string {
  const base = window.location.pathname + window.location.search
  return depth > 0 ? `${base}#/nav/${depth}` : base
}

/**
 * Keeps UI navigation depth synchronized with window.history so Android's
 * system edge-swipe back gesture (WebView.goBack) and desktop browser back
 * step cleanly through layers instead of exiting the app.
 */
export function useNavigationStack(
  targetDepth: Ref<number>,
  onPopStep: () => void,
): void {
  let currentDepth = 0
  let syncingFromPopstate = false
  let pendingProgrammaticPops = 0

  function onPopState(ev: PopStateEvent): void {
    const state = ev.state as { xrssDepth?: number } | null
    const nextDepth =
      state && typeof state.xrssDepth === 'number' && state.xrssDepth >= 0
        ? state.xrssDepth
        : 0

    if (pendingProgrammaticPops > 0) {
      pendingProgrammaticPops -= 1
      currentDepth = nextDepth
      return
    }

    const stepsBack = Math.max(0, currentDepth - nextDepth)
    currentDepth = nextDepth
    if (stepsBack <= 0) return

    syncingFromPopstate = true
    for (let i = 0; i < stepsBack; i++) {
      onPopStep()
    }
    void nextTick(() => {
      syncingFromPopstate = false
    })
  }

  onMounted(() => {
    if (typeof window === 'undefined') return
    const initial = Math.max(0, targetDepth.value)
    window.history.replaceState(mergedHistoryState(0), '', depthUrl(0))
    currentDepth = 0
    for (let d = 1; d <= initial; d++) {
      window.history.pushState(mergedHistoryState(d), '', depthUrl(d))
      currentDepth = d
    }
    window.addEventListener('popstate', onPopState)
  })

  onBeforeUnmount(() => {
    if (typeof window !== 'undefined') {
      window.removeEventListener('popstate', onPopState)
    }
  })

  watch(targetDepth, (next) => {
    if (typeof window === 'undefined' || syncingFromPopstate) return
    const desired = Math.max(0, next)
    if (desired === currentDepth) return

    if (desired > currentDepth) {
      for (let d = currentDepth + 1; d <= desired; d++) {
        window.history.pushState(mergedHistoryState(d), '', depthUrl(d))
      }
      currentDepth = desired
    } else {
      const delta = desired - currentDepth // negative
      pendingProgrammaticPops += 1
      currentDepth = desired
      window.history.go(delta)
    }
  })
}
