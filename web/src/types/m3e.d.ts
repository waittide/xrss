import type { HTMLAttributes } from 'vue'

// Make all `m3e-*` custom elements from `@m3e/web` valid intrinsic elements in Vue SFC templates
// under strict `vue-tsc --noEmit`, accepting standard HTML attributes, custom element properties,
// and custom DOM event listeners (`onOpening`, `onClosed`, `onChange`, etc.).
type M3eIntrinsicElement = HTMLAttributes & {
  [key: string]: unknown
}

declare module 'vue' {
  interface GlobalComponents {}
}

declare module 'vue/jsx-runtime' {
  namespace JSX {
    interface IntrinsicElements {
      [tag: `m3e-${string}`]: M3eIntrinsicElement
    }
  }
}

export {}
