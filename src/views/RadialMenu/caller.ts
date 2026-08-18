import '../../api/tauriBridge'
import { createApp } from 'vue'
import RadialMenu from './components/RadialMenu.vue'
import '../../assets/caller-style.css'
import { initState, selectSegmentItem, store, syncState } from '../../store'
import userConfig from '../../../user-config.json'
import themeConfig from '../../../theme-config.json'
import appSettings from '../../../app-settings.json'
import type { AppSettings, MenuConfig, ThemeConfig } from '../../types'

const localMenuConfig = userConfig as MenuConfig
const localThemeConfig = themeConfig as ThemeConfig
const localAppSettings = appSettings as AppSettings

function bootstrap() {
  initState({ menuConfig: localMenuConfig, themeConfig: localThemeConfig, appSettings: localAppSettings })
  createApp(RadialMenu).mount('#app')

  window.electronAPI?.getConfig?.().then((config) => {
    if (config) {
      syncState(config)
    }
  }).catch((err) => console.error('[Caller] Failed to load remote config:', err))

  window.electronAPI?.onConfigUpdated?.((payload) => {
    syncState(payload.config)
    if (
      typeof payload.wheelIndex === 'number' &&
      store.currentWheelIndex === payload.wheelIndex &&
      typeof payload.segmentIndex === 'number' &&
      typeof payload.selectionIndex === 'number'
    ) {
      selectSegmentItem(payload.segmentIndex, payload.selectionIndex)
    }
  })
}

bootstrap()
