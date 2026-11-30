<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { LuCheck, LuMonitor, LuMoon, LuSun } from 'vue-icons-plus/lu'
import { MdCard, MdChip, MdSwitch } from '@/components/ui'
import { SEED_PRESETS, useThemeStore } from '@/stores/theme'
import type { ThemeMode } from '@/theme/md3'

const { t, locale } = useI18n()
const theme = useThemeStore()

const modes: { value: ThemeMode; labelKey: string; icon: typeof LuMonitor }[] = [
  { value: 'system', labelKey: 'settings.modeSystem', icon: LuMonitor },
  { value: 'light', labelKey: 'settings.modeLight', icon: LuSun },
  { value: 'dark', labelKey: 'settings.modeDark', icon: LuMoon },
]

function setLocale(next: 'zh-CN' | 'en-US'): void {
  locale.value = next
  theme.setLanguage(next)
}

function onCustomColor(event: Event): void {
  const input = event.target as HTMLInputElement
  if (input.value) {
    theme.setSeed(input.value)
  }
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <MdCard variant="filled" padding="lg">
      <h3 class="text-title-medium text-on-surface mb-3">{{ t('settings.themeMode') }}</h3>
      <div class="flex flex-wrap gap-2 mb-5">
        <MdChip
          v-for="item in modes"
          :key="item.value"
          :selected="theme.mode === item.value"
          @click="theme.setMode(item.value)"
        >
          <component :is="item.icon" class="size-4" />
          <span>{{ t(item.labelKey) }}</span>
        </MdChip>
      </div>

      <MdSwitch
        :model-value="theme.amoledDark"
        :label="t('settings.amoledDark')"
        :description="t('settings.amoledHint')"
        @update:model-value="theme.setAmoledDark"
      />
    </MdCard>

    <MdCard variant="filled" padding="lg">
      <h3 class="text-title-medium text-on-surface mb-3">{{ t('settings.seedColor') }}</h3>
      <div class="flex flex-wrap items-center gap-3">
        <button
          v-for="preset in SEED_PRESETS"
          :key="preset.hex"
          type="button"
          :title="preset.name"
          class="size-11 rounded-corner-full flex items-center justify-center transition-transform hover:scale-105 cursor-pointer border-2"
          :class="
            theme.seed.toLowerCase() === preset.hex.toLowerCase()
              ? 'border-on-surface scale-105'
              : 'border-transparent'
          "
          :style="{ backgroundColor: preset.hex }"
          @click="theme.setSeed(preset.hex)"
        >
          <LuCheck
            v-if="theme.seed.toLowerCase() === preset.hex.toLowerCase()"
            class="size-5 text-white"
          />
        </button>

        <label
          class="inline-flex items-center gap-2 h-11 px-3.5 rounded-corner-full bg-surface-container-high text-label-large text-on-surface cursor-pointer"
        >
          <input
            type="color"
            :value="theme.seed"
            class="size-6 rounded-corner-full border-0 bg-transparent cursor-pointer"
            @input="onCustomColor"
          />
          <span>{{ t('settings.customSeed') }}</span>
        </label>
      </div>
    </MdCard>

    <MdCard variant="filled" padding="lg">
      <h3 class="text-title-medium text-on-surface mb-3">{{ t('settings.language') }}</h3>
      <div class="flex gap-2">
        <MdChip :selected="locale === 'zh-CN'" @click="setLocale('zh-CN')">简体中文</MdChip>
        <MdChip :selected="locale === 'en-US'" @click="setLocale('en-US')">English</MdChip>
      </div>
    </MdCard>
  </div>
</template>
