<template>
  <div v-if="!settings" class="settings-loading">正在加载设置...</div>

  <div v-else class="settings-workbench">
    <header class="settings-toolbar">
      <div>
        <h2>基础设置</h2>
        <p>管理启动行为、权限、性能模式和维护入口。</p>
      </div>
      <div class="toolbar-actions">
        <button class="secondary-button" type="button" @click="refreshStatus">
          <RefreshCw :size="16" />
          <span>刷新状态</span>
        </button>
        <button class="primary-button" type="button" @click="handleSave">
          <Save :size="16" />
          <span>保存</span>
        </button>
        <span v-if="saveStatus" class="save-status" :class="{ success: isSuccess, error: !isSuccess }">
          {{ saveStatus }}
        </span>
      </div>
    </header>

    <main class="settings-layout">
      <aside class="settings-index" aria-label="设置分区">
        <div class="index-card">
          <span>渲染架构</span>
          <strong>原生 GPU 加速</strong>
          <small>高性能透明模糊与硬件加速</small>
        </div>
        <nav class="index-nav">
          <button
            v-for="tab in settingsTabs"
            :key="tab.id"
            type="button"
            :class="{ active: activeSettingsTab === tab.id }"
            @click="activeSettingsTab = tab.id"
          >
            <strong>{{ tab.title }}</strong>
            <small>{{ tab.description }}</small>
          </button>
        </nav>
      </aside>

      <div class="settings-sections">
      <section v-if="activeSettingsTab === 'startup'" id="startup-settings" class="panel">
        <div class="panel-heading">
          <Rocket :size="18" />
          <div>
            <h3>启动与权限</h3>
            <p>控制应用启动方式、托盘行为，以及是否需要管理员权限。</p>
          </div>
        </div>

        <SettingToggle
          title="开机自启"
          description="登录 Windows 后自动启动轮盘助手。"
          :model-value="settings.launchAtLogin"
          @update:model-value="updateAppSetting('launchAtLogin', $event)"
        />
        <SettingToggle
          title="启动时最小化到托盘"
          description="适合配合开机自启使用，启动后不主动显示控制台窗口。"
          :model-value="settings.startMinimized"
          @update:model-value="updateAppSetting('startMinimized', $event)"
        />
        <SettingToggle
          title="关闭窗口时最小化到托盘"
          description="关闭控制台窗口时保持后台轮盘能力；关闭后仍可从托盘退出。"
          :model-value="settings.closeToTray"
          @update:model-value="updateAppSetting('closeToTray', $event)"
        />
        <div class="status-row">
          <span>当前权限</span>
          <strong :class="{ elevated: runtimeStatus?.isElevated }">
            {{ runtimeStatus?.isElevated ? '管理员' : '普通用户' }}
          </strong>
        </div>
        <SettingToggle
          title="下次启动优先管理员运行"
          description="启动后若不是管理员权限，会尝试弹出 UAC 并以管理员身份重启。"
          :model-value="settings.runAsAdmin"
          @update:model-value="updateAppSetting('runAsAdmin', $event)"
        />
        <button class="secondary-button wide" type="button" @click="handleRestartAsAdmin">
          <Shield :size="16" />
          <span>立即以管理员身份重启</span>
        </button>
      </section>

      <section v-if="activeSettingsTab === 'display'" id="display-settings" class="panel">
        <div class="panel-heading">
          <Maximize2 :size="18" />
          <div>
            <h3>轮盘显示</h3>
            <p>调整呼出轮盘的整体显示面积，不改变菜单内容。</p>
          </div>
        </div>

        <div class="range-setting">
          <div class="range-copy">
            <strong>显示面积</strong>
            <small>当前 {{ Math.round((settings.wheelScale ?? 1) * 100) }}%，可在呼出轮盘空白区按住中键拖动调整。</small>
          </div>
          <input
            type="range"
            min="0.75"
            max="2"
            step="0.01"
            :value="settings.wheelScale ?? 1"
            @input="updateWheelScale(($event.target as HTMLInputElement).value)"
          />
          <div class="range-labels">
            <span>75%</span>
            <span>100%</span>
            <span>200%</span>
          </div>
        </div>

        <SettingRange
          title="激活放大幅度"
          :description="`当前 ${Math.round((settings.activeSegmentGrowthScale ?? 1) * 100)}%，可在选中扇区时按住中键拖动调整。`"
          :model-value="settings.activeSegmentGrowthScale ?? 1"
          :min="0.75"
          :max="1.5"
          :step="0.01"
          :labels="['75%', '100%', '150%']"
          @update:model-value="updateActiveSegmentGrowthScale(String($event))"
        />
      </section>

      <section v-if="activeSettingsTab === 'performance'" id="performance-settings" class="panel">
        <div class="panel-heading">
          <Gauge :size="18" />
          <div>
            <h3>性能模式</h3>
            <p>调节轮盘透明模糊、动画节奏与拖动预览的视觉复杂度。</p>
          </div>
        </div>

        <div class="mode-options">
          <label
            v-for="mode in performanceModes"
            :key="mode.value"
            class="mode-option"
            :class="{ active: settings.performanceMode === mode.value }"
          >
            <input
              type="radio"
              name="performance-mode"
              :value="mode.value"
              :checked="settings.performanceMode === mode.value"
              @change="updateAppSetting('performanceMode', mode.value)"
            />
            <span>
              <strong>{{ mode.title }}</strong>
              <small>{{ mode.description }}</small>
            </span>
          </label>
        </div>

        <SettingToggle
          title="启用拖动调试日志"
          description="仅在排查轮盘拖动手感时开启；关闭可减少磁盘写入和控制台噪音。"
          :model-value="settings.enableDebugLog"
          @update:model-value="updateAppSetting('enableDebugLog', $event)"
        />
      </section>

      <section v-if="activeSettingsTab === 'maintenance'" id="maintenance-settings" class="panel">
        <div class="panel-heading">
          <FolderOpen :size="18" />
          <div>
            <h3>配置维护</h3>
            <p>打开应用配置目录，便于备份或手动检查配置文件。</p>
          </div>
        </div>

        <div class="path-box">{{ runtimeStatus?.configDirectory || '正在读取...' }}</div>
        <button class="secondary-button wide" type="button" @click="handleOpenConfigDirectory">
          <FolderOpen :size="16" />
          <span>打开配置目录</span>
        </button>
      </section>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { computed, defineComponent, h, onMounted, ref } from 'vue'
import { FolderOpen, Gauge, Maximize2, RefreshCw, Rocket, Save, Shield } from '@lucide/vue'
import { saveConfiguration, store, updateAppSetting } from '../../../store'
import type { AppRuntimeStatus, PerformanceMode } from '../../../types'

const SettingRange = defineComponent({
  name: 'SettingRange',
  props: {
    title: { type: String, required: true },
    description: { type: String, required: true },
    modelValue: { type: Number, required: true },
    min: { type: Number, required: true },
    max: { type: Number, required: true },
    step: { type: Number, required: true },
    labels: { type: Array, required: true }
  },
  emits: ['update:modelValue'],
  setup(props, { emit }) {
    return () => h('div', { class: 'range-setting border-top' }, [
      h('div', { class: 'range-copy' }, [
        h('strong', props.title),
        h('small', props.description),
      ]),
      h('input', {
        type: 'range',
        min: String(props.min),
        max: String(props.max),
        step: String(props.step),
        value: props.modelValue,
        onInput: (event: Event) => emit('update:modelValue', Number((event.target as HTMLInputElement).value)),
      }),
      h('div', { class: 'range-labels' },
        (props.labels as string[]).map(label => h('span', label))
      )
    ])
  },
})
const SettingToggle = defineComponent({
  name: 'SettingToggle',
  props: {
    title: { type: String, required: true },
    description: { type: String, required: true },
    modelValue: { type: Boolean, required: true },
  },
  emits: ['update:modelValue'],
  setup(props, { emit }) {
    return () => h('label', { class: 'setting-row' }, [
      h('span', { class: 'setting-copy' }, [
        h('strong', props.title),
        h('small', props.description),
      ]),
      h('input', {
        type: 'checkbox',
        checked: props.modelValue,
        onChange: (event: Event) => emit('update:modelValue', (event.target as HTMLInputElement).checked),
      }),
    ])
  },
})

const settings = computed(() => store.appSettings)
const runtimeStatus = ref<AppRuntimeStatus | null>(null)
const saveStatus = ref('')
const isSuccess = ref(false)
const activeSettingsTab = ref('startup')
let statusTimer: ReturnType<typeof setTimeout> | null = null


const performanceModes: Array<{ value: PerformanceMode; title: string; description: string }> = [
  {
    value: 'quality',
    title: '质感优先',
    description: '完整模糊、完整动画、完整影子轮盘预览，适合性能充足的设备。',
  },
  {
    value: 'balanced',
    title: '均衡',
    description: '降低模糊和动画时长，影子轮盘只显示近邻，适合日常使用。',
  },
  {
    value: 'performance',
    title: '性能优先',
    description: '降低模糊和动画，隐藏横向拖动影子轮盘，适合低配或高负载场景。',
  },
]

const settingsTabs = [
  { id: 'startup', title: '启动与权限', description: '自启、托盘、管理员权限' },
  { id: 'display', title: '轮盘显示', description: '尺寸和激活放大幅度' },
  { id: 'performance', title: '性能模式', description: '动画、模糊和调试日志' },
  { id: 'maintenance', title: '配置维护', description: '打开本地配置目录' },
]


function showStatus(message: string, success: boolean) {
  isSuccess.value = success
  saveStatus.value = message
  if (statusTimer) clearTimeout(statusTimer)
  statusTimer = setTimeout(() => {
    saveStatus.value = ''
  }, 3200)
}


function clampWheelScale(value: number) {
  return Math.max(0.75, Math.min(2, value))
}

function clampActiveSegmentGrowthScale(value: number) {
  return Math.max(0.75, Math.min(1.5, value))
}


function updateWheelScale(value: string) {
  updateAppSetting('wheelScale', clampWheelScale(Number(value)))
}

function updateActiveSegmentGrowthScale(value: string) {
  updateAppSetting('activeSegmentGrowthScale', clampActiveSegmentGrowthScale(Number(value)))
}


async function refreshStatus() {
  runtimeStatus.value = await window.electronAPI.getRuntimeStatus()
}

async function handleSave() {
  const result = await saveConfiguration()
  showStatus(result.message || (result.success ? '已保存' : '保存失败'), result.success)
  await refreshStatus()
}

async function handleOpenConfigDirectory() {
  const result = await window.electronAPI.openConfigDirectory()
  if (!result.success) {
    showStatus(`打开失败：${result.error ?? '未知错误'}`, false)
  }
}

async function handleRestartAsAdmin() {
  if (!confirm('将关闭当前实例并弹出 UAC，以管理员身份重新启动。是否继续？')) return

  const result = await window.electronAPI.restartAsAdmin()
  if (!result.success) {
    showStatus(`提权重启失败：${result.error ?? '未知错误'}`, false)
  }
}

onMounted(() => {
  void refreshStatus()
})
</script>

<style scoped>
.settings-loading {
  display: grid;
  place-items: center;
  min-height: 320px;
  color: #667085;
}

.settings-workbench {
  display: flex;
  flex-direction: column;
  min-height: calc(100vh - 40px);
  color: #1f2937;
}

.settings-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 10px 0 16px;
  border-bottom: 1px solid #d9dee7;
}

.settings-toolbar h2 {
  margin: 0;
  font-size: 20px;
}

.settings-toolbar p {
  margin: 5px 0 0;
  color: #667085;
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.settings-layout {
  display: grid;
  grid-template-columns: 230px minmax(0, 1fr);
  gap: 14px;
  align-items: start;
  padding-top: 14px;
}

.settings-index {
  position: sticky;
  top: 14px;
  display: grid;
  gap: 12px;
  align-self: start;
}

.index-card {
  display: grid;
  gap: 4px;
  padding: 14px;
  border: 1px solid #d9dee7;
  border-radius: 10px;
  background: #ffffff;
}

.index-card span,
.index-card small {
  color: #667085;
  font-size: 12px;
}

.index-card strong {
  color: #1f2937;
  font-size: 20px;
  line-height: 1.2;
}

.index-nav {
  display: grid;
  gap: 8px;
  padding: 12px;
  border: 1px solid #d9dee7;
  border-radius: 10px;
  background: #ffffff;
}

.index-nav button {
  display: grid;
  gap: 2px;
  align-items: center;
  min-height: 48px;
  padding: 0 10px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: #344054;
  cursor: pointer;
  font: inherit;
  text-align: left;
}

.index-nav button:hover,
.index-nav button.active {
  background: #f6f8fb;
  color: #1d4ed8;
}

.index-nav button.active {
  background: #eff6ff;
}

.index-nav button strong {
  font-size: 13px;
}

.index-nav button small {
  color: #667085;
  font-size: 11px;
}

.settings-sections {
  display: grid;
  gap: 14px;
}

.panel {
  min-width: 0;
  border: 1px solid #d9dee7;
  border-radius: 10px;
  background: #ffffff;
  overflow: hidden;
}

.panel-heading {
  display: grid;
  grid-template-columns: 24px minmax(0, 1fr);
  align-items: start;
  gap: 10px;
  min-height: 60px;
  box-sizing: border-box;
  padding: 14px;
  border-bottom: 1px solid #edf0f5;
}

.panel-heading h3 {
  margin: 0;
  font-size: 15px;
}

.panel-heading p {
  margin: 4px 0 0;
  color: #667085;
  font-size: 12px;
}

.panel > .status-row:first-of-type {
  border-top: none;
}

.setting-row,
.status-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 16px;
  min-height: 60px;
  padding: 12px 14px;
  border-bottom: 1px solid #f0f2f6;
}

.setting-row {
  cursor: pointer;
}

.setting-copy {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.setting-copy strong,
.status-row span {
  color: #1f2937;
  font-weight: 700;
}

.setting-copy small {
  color: #667085;
  line-height: 1.45;
}

input[type='checkbox'] {
  width: 42px;
  height: 24px;
  accent-color: #2563eb;
}

.status-row strong {
  padding: 4px 10px;
  border-radius: 999px;
  background: #f3f4f6;
  color: #475467;
  font-size: 12px;
}

.status-row strong.elevated {
  background: #dcfce7;
  color: #166534;
}

.mode-options {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  padding: 14px;
  border-bottom: 1px solid #f0f2f6;
}

.mode-option {
  display: grid;
  grid-template-columns: 18px minmax(0, 1fr);
  gap: 9px;
  min-height: 86px;
  box-sizing: border-box;
  padding: 12px;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #f9fafb;
  cursor: pointer;
}

.mode-option.active {
  border-color: #2563eb;
  background: #eff6ff;
}

.mode-option input {
  margin-top: 3px;
  accent-color: #2563eb;
}

.mode-option span {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.mode-option strong {
  color: #1f2937;
}

.mode-option small {
  color: #667085;
  line-height: 1.45;
}

.range-setting {
  display: grid;
  gap: 12px;
  padding: 14px;
}

.range-setting.border-top {
  border-top: 1px solid #f0f2f6;
}

.range-copy {
  display: flex;
  justify-content: space-between;
  gap: 14px;
}

.range-copy strong {
  color: #1f2937;
  font-weight: 700;
}

.range-copy small {
  color: #667085;
  line-height: 1.45;
  text-align: right;
}

.range-setting input[type='range'] {
  width: 100%;
  accent-color: #2563eb;
}

.range-labels {
  display: flex;
  justify-content: space-between;
  color: #667085;
  font-size: 12px;
}

.path-box {
  margin: 14px;
  padding: 10px 12px;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #f9fafb;
  color: #475467;
  font-family: Consolas, 'Courier New', monospace;
  overflow-wrap: anywhere;
}


.primary-button,
.secondary-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  min-height: 36px;
  padding: 0 13px;
  border-radius: 7px;
  cursor: pointer;
  font: inherit;
}

.primary-button {
  border: 1px solid #2563eb;
  background: #2563eb;
  color: #ffffff;
}

.secondary-button {
  border: 1px solid #cfd6e3;
  background: #ffffff;
  color: #1f2937;
}

.secondary-button:disabled {
  cursor: not-allowed;
  opacity: 0.52;
}

.secondary-button.wide {
  width: calc(100% - 28px);
  margin: 14px;
}

.save-status {
  color: #667085;
  font-size: 12px;
}

.save-status.success {
  color: #047857;
}

.save-status.error {
  color: #b42318;
}

@media (max-width: 980px) {
  .settings-toolbar {
    align-items: flex-start;
    flex-direction: column;
  }

  .settings-layout,
  .mode-options {
    grid-template-columns: 1fr;
  }

  .settings-index {
    position: static;
  }
}
</style>
