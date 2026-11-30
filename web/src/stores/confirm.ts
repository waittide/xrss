import { ref } from 'vue'
import { defineStore } from 'pinia'

export interface ConfirmOptions {
  title: string
  message: string
  confirmText?: string
  cancelText?: string
  danger?: boolean
}

export const useConfirmStore = defineStore('confirm', () => {
  const open = ref(false)
  const options = ref<ConfirmOptions>({ title: '', message: '' })
  let resolver: ((accepted: boolean) => void) | null = null

  function ask(opts: ConfirmOptions): Promise<boolean> {
    options.value = opts
    open.value = true
    return new Promise<boolean>((resolve) => {
      resolver = resolve
    })
  }

  function finish(accepted: boolean): void {
    open.value = false
    const fn = resolver
    resolver = null
    fn?.(accepted)
  }

  return { open, options, ask, finish }
})
