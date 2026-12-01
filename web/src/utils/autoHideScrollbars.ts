const SCROLL_HIDE_DELAY_MS = 750

let installed = false

/**
 * Show thin scrollbars only while an element is actively scrolling (ReadYou-style),
 * keeping them hidden on idle, hover, and focus.
 */
export function setupAutoHideScrollbars(): void {
  if (installed || typeof window === 'undefined') return
  installed = true

  const timers = new WeakMap<Element, ReturnType<typeof setTimeout>>()

  const onScroll = (ev: Event): void => {
    const raw = ev.target
    const el =
      raw instanceof Element
        ? raw
        : raw === document
          ? document.documentElement
          : null
    if (!el) return

    if (el.getAttribute('data-scrolling') !== 'true') {
      el.setAttribute('data-scrolling', 'true')
    }
    const prev = timers.get(el)
    if (prev !== undefined) {
      clearTimeout(prev)
    }
    timers.set(
      el,
      setTimeout(() => {
        el.removeAttribute('data-scrolling')
        timers.delete(el)
      }, SCROLL_HIDE_DELAY_MS),
    )
  }

  window.addEventListener('scroll', onScroll, { capture: true, passive: true })
}
