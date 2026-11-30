import { ref } from 'vue'
import { defineStore } from 'pinia'

export interface SnackbarItem {
  id: number
  message: string
  tone: 'neutral' | 'error' | 'success'
}

let seq = 1

export const useSnackbarStore = defineStore('snackbar', () => {
  const items = ref<SnackbarItem[]>([])

  function show(message: string, tone: SnackbarItem['tone'] = 'neutral', durationMs = 3200): void {
    const id = seq++
    items.value.push({ id, message, tone })
    if (items.value.length > 3) {
      items.value.shift()
    }
    setTimeout(() => dismiss(id), durationMs)
  }

  function dismiss(id: number): void {
    items.value = items.value.filter((item) => item.id !== id)
  }

  return { items, show, dismiss }
})
