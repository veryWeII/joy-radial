<template>
  <div id="main-console">
    <header class="console-header">
      <div>
        <h1>JoyRadial</h1>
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
/* App.vue 的一些基础样式 */
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
  font-size: 14px;
}
#main-console {
  background-color: #f0f2f5;
  color: #333;
  height: 100vh;
  display: flex;
  flex-direction: column;
}
.console-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 18px;
  padding: 14px 24px;
  background: #ffffff;
  border-bottom: 1px solid #d9dee7;
  flex-shrink: 0;
}
.console-header h1 {
  margin: 0;
  color: #1f2937;
  font-size: 20px;
  line-height: 1.25;
}
.console-header p {
  margin: 4px 0 0;
  color: #667085;
}
.tab-nav {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 4px;
  border: 1px solid #d9dee7;
  border-radius: 10px;
  background: #f8fafc;
}
.tab-nav button {
  min-height: 34px;
  padding: 0 12px;
  border: none;
  border-radius: 7px;
  background: transparent;
  color: #475467;
  cursor: pointer;
  font: inherit;
}
.tab-nav button.active {
  background: #ffffff;
  color: #1d4ed8;
  font-weight: 600;
  box-shadow: 0 1px 4px rgba(15, 23, 42, 0.08);
}
main {
  flex-grow: 1;
  overflow-y: auto; /* 关键：当内容超长时，允许垂直滚动 */
  padding: 20px; /* 提供一些内边距 */
}

@media (max-width: 980px) {
  .console-header {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
