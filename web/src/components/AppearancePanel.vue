<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuCheck } from 'vue-icons-plus/lu'
import { MdCard, MdColorPicker, MdSelect, MdSwitch } from '@/components/ui'
import { SEED_PRESETS, useThemeStore } from '@/stores/theme'
import type { ThemeMode } from '@/theme/md3'

const { t, locale } = useI18n()
const theme = useThemeStore()

const modeOptions = computed(() => [
  { value: 'system', label: t('settings.modeSystem') },
  { value: 'light', label: t('settings.modeLight') },
  { value: 'dark', label: t('settings.modeDark') },
])

const languageOptions = [
  { value: 'zh-CN', label: '简体中文' },
  { value: 'en-US', label: 'English' },
]

function onModeChange(val: string): void {
  if (val === 'system' || val === 'light' || val === 'dark') {
    theme.setMode(val as ThemeMode)
  }
}

function onLocaleChange(val: string): void {
  if (val === 'zh-CN' || val === 'en-US') {
    locale.value = val
    theme.setLanguage(val)
  }
}

function onCustomColor(hex: string): void {
  if (hex) {
    theme.setSeed(hex)
  }
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <MdCard variant="filled" padding="lg" class="flex flex-col gap-4">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <MdSelect
          :model-value="theme.mode"
          :label="t('settings.themeMode')"
          :options="modeOptions"
          @update:model-value="onModeChange"
        />

        <MdSelect
          :model-value="String(locale)"
          :label="t('settings.language')"
          :options="languageOptions"
          @update:model-value="onLocaleChange"
        />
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

        <MdColorPicker
          :model-value="theme.seed"
          :label="t('settings.customSeed')"
          @update:model-value="onCustomColor"
        />
      </div>
    </MdCard>
  </div>
</template>
