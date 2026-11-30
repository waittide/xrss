<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { LuCheck, LuMonitor, LuMoon, LuSun } from 'vue-icons-plus/lu'
import { MdCard, MdChip, MdColorPicker, MdSwitch } from '@/components/ui'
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

function onCustomColor(hex: string): void {
  if (hex) {
    theme.setSeed(hex)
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

        <MdColorPicker
          :model-value="theme.seed"
          :label="t('settings.customSeed')"
          @update:model-value="onCustomColor"
        />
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
