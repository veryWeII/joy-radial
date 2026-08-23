<template>
  <div id="main-console">
    <header class="console-header">
      <div class="brand-area">
        <div class="brand-title-wrap">
          <div class="brand-logo-mark"></div>
          <h1>JoyRadial</h1>
        </div>
        <p>配置轮盘功能、主题外观、基础选项与摇杆参数。</p>
      </div>
      <nav class="tab-nav" aria-label="控制台页面">
        <button @click="activeTab = 'menu'" :class="{ active: activeTab === 'menu' }">功能菜单设置</button>
        <button @click="activeTab = 'settings'" :class="{ active: activeTab === 'settings' }">基础设置</button>
        <button @click="activeTab = 'theme'" :class="{ active: activeTab === 'theme' }">主题设置</button>
        <button @click="activeTab = 'guide'" :class="{ active: activeTab === 'guide' }">使用说明</button>
        <button @click="activeTab = 'debug'" :class="{ active: activeTab === 'debug' }">摇杆设置</button>
      </nav>
    </header>
    <main>
      <!-- 根据 activeTab 的值，条件性地渲染组件 -->
      <div v-if="activeTab === 'menu'">
        <ConfigEditor />
      </div>
      <div v-if="activeTab === 'settings'">
        <SettingsEditor />
      </div>
      <div v-if="activeTab === 'theme'">
        <ThemeEditor />
      </div>
      <div v-if="activeTab === 'guide'">
        <UsageGuide />
      </div>
      <div v-if="activeTab === 'debug'">
        <DebugView />
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import DebugView from './components/DebugView.vue';
import ConfigEditor from './components/ConfigEditor.vue';
import SettingsEditor from './components/SettingsEditor.vue';
import ThemeEditor from './components/ThemeEditor.vue';
import UsageGuide from './components/UsageGuide.vue';
import { initState, selectSegmentItem, store, syncState } from '../../store';
import userConfig from '../../../user-config.json';
import themeConfig from '../../../theme-config.json';
import appSettings from '../../../app-settings.json';
import type { AppSettings, MenuConfig, ThemeConfig } from '../../types';

const localMenuConfig = userConfig as MenuConfig
const localThemeConfig = themeConfig as ThemeConfig
const localAppSettings = appSettings as AppSettings

const activeTab = ref('menu');

// 在组件挂载后，主动从主进程获取配置
onMounted(async () => {
  const configs = await window.electronAPI?.getConfig?.();
  if (configs) {
    console.log('Received configs in renderer process:', configs);
    initState(configs);
  } else {
    initState({ menuConfig: localMenuConfig, themeConfig: localThemeConfig, appSettings: localAppSettings });
  }

  window.electronAPI?.onConfigUpdated?.((payload) => {
    syncState(payload.config);
    if (
      typeof payload.wheelIndex === 'number' &&
      store.currentWheelIndex === payload.wheelIndex &&
      typeof payload.segmentIndex === 'number' &&
      typeof payload.selectionIndex === 'number'
    ) {
      selectSegmentItem(payload.segmentIndex, payload.selectionIndex);
    }
  });
});
</script>

<style>
/* App.vue 全局布局与外壳样式 */
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, 'PingFang SC', 'Microsoft YaHei', sans-serif;
  font-size: 14px;
  background-color: var(--bg-canvas);
  color: var(--text-regular);
}

#main-console {
  background-color: var(--bg-canvas);
  color: var(--text-regular);
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.console-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 18px;
  padding: 14px 28px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border-subtle);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.02);
  flex-shrink: 0;
  z-index: 10;
}

.brand-area {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.brand-title-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
}

.brand-logo-mark {
  width: 10px;
  height: 10px;
  border-radius: 3px;
  background: linear-gradient(135deg, var(--primary), #60a5fa);
  box-shadow: 0 2px 4px rgba(37, 99, 235, 0.25);
}

.console-header h1 {
  margin: 0;
  color: var(--text-main);
  font-size: 19px;
  font-weight: 700;
  letter-spacing: -0.02em;
  line-height: 1.25;
}

.console-header p {
  margin: 0;
  color: var(--text-muted);
  font-size: 12px;
}

/* 分段 Tab 控制器 (Segmented Control) */
.tab-nav {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border: 1px solid var(--border-subtle);
  border-radius: 9px;
  background: var(--bg-subtle);
  user-select: none;
}

.tab-nav button {
  min-height: 30px;
  padding: 0 14px;
  border: none;
  border-radius: 7px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  transition: all 0.15s cubic-bezier(0.4, 0, 0.2, 1);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  white-space: nowrap;
}

.tab-nav button:hover:not(.active) {
  color: var(--text-main);
  background: rgba(255, 255, 255, 0.5);
}

.tab-nav button.active {
  background: #ffffff;
  color: var(--primary);
  font-weight: 600;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08), 0 1px 2px rgba(0, 0, 0, 0.04);
}

main {
  flex-grow: 1;
  overflow-y: auto;
  padding: 20px 28px;
  background-color: var(--bg-canvas);
}

@media (max-width: 980px) {
  .console-header {
    align-items: flex-start;
    flex-direction: column;
    padding: 12px 20px;
  }
  main {
    padding: 16px 20px;
  }
}
</style>
