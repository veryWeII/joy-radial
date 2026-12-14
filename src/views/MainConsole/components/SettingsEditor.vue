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
          <RefreshCw :size="15" />
          <span>刷新状态</span>
        </button>
        <button class="primary-button" type="button" @click="handleSave">
          <Save :size="15" />
          <span>保存设置</span>
        </button>
        <span v-if="saveStatus" class="save-status" :class="{ success: isSuccess, error: !isSuccess }">
          {{ saveStatus }}
        </span>
      </div>
    </header>

    <main class="settings-layout">
      <aside class="settings-index" aria-label="设置分区">
        <div class="index-card">
          <span class="index-card-label">渲染架构</span>
          <strong class="index-card-title">原生 GPU 加速</strong>
          <small class="index-card-desc">高性能透明模糊与硬件加速</small>
        </div>
        <nav class="index-nav">
          <button
            v-for="tab in settingsTabs"
            :key="tab.id"
            type="button"
            :class="{ active: activeSettingsTab === tab.id }"
            @click="activeSettingsTab = tab.id"
          >
            <strong>{{ tab.title ?? tab.label }}</strong>
            <small>{{ tab.description }}</small>
          </button>
        </nav>
      </aside>

      <div class="settings-sections">
        <section v-if="activeSettingsTab === 'startup'" id="startup-settings" class="panel">
          <div class="panel-heading">
            <div class="panel-icon-wrap">
              <Rocket :size="18" />
            </div>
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
          <SettingToggle
            title="集成到 Windows 资源管理器右键菜单"
            description="在文件或文件夹右键菜单中添加「添加到 JoyRadial 轮盘」，一键快速将目标加入轮盘。"
            :model-value="settings.contextMenuIntegration"
            @update:model-value="updateAppSetting('contextMenuIntegration', $event)"
          />
          <div class="status-row">
            <span>当前运行权限</span>
            <strong :class="{ elevated: runtimeStatus?.isElevated }">
              {{ runtimeStatus?.isElevated ? '管理员权限' : '普通用户权限' }}
            </strong>
          </div>
          <SettingToggle
            title="下次启动优先管理员运行"
            description="启动后若不是管理员权限，会尝试弹出 UAC 并以管理员身份重启。"
            :model-value="settings.runAsAdmin"
            @update:model-value="updateAppSetting('runAsAdmin', $event)"
          />
          <div class="panel-action-box">
            <button class="secondary-button wide" type="button" @click="handleRestartAsAdmin">
              <Shield :size="15" />
              <span>立即以管理员身份重启</span>
            </button>
          </div>
        </section>

        <section v-if="activeSettingsTab === 'display'" id="display-settings" class="panel">
          <div class="panel-heading">
            <div class="panel-icon-wrap">
              <Maximize2 :size="18" />
            </div>
            <div>
              <h3>轮盘显示</h3>
              <p>调整呼出轮盘的整体显示面积，不改变菜单内容。</p>
            </div>
          </div>

          <div class="range-setting">
            <div class="range-copy">
              <strong>显示面积缩放</strong>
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

          <div class="sub-setting border-top">
            <div class="sub-setting-header">
              <strong>呼出默认轮盘</strong>
              <small>选择每次长按呼出轮盘时默认定位到哪一个轮盘。</small>
            </div>

            <div class="mode-options two-columns compact-mode-options">
              <label
                v-for="mode in wheelOpenModes"
                :key="mode.value"
                class="mode-option"
                :class="{ active: currentWheelOpenMode === mode.value }"
              >
                <input
                  type="radio"
                  name="wheel-open-mode"
                  :value="mode.value"
                  :checked="currentWheelOpenMode === mode.value"
                  @change="handleWheelOpenModeChange(mode.value)"
                />
                <span>
                  <strong>{{ mode.title }}</strong>
                  <small>{{ mode.description }}</small>
                </span>
              </label>
            </div>

            <div v-if="currentWheelOpenMode === 'fixed'" class="select-setting">
              <label class="select-copy" for="fixed-wheel-select">
                <strong>默认目标轮盘</strong>
                <small>仅在长按呼出时自动切回该轮盘。</small>
              </label>
              <select
                id="fixed-wheel-select"
                class="setting-select"
                :value="resolvedFixedWheelId"
                :disabled="wheels.length === 0"
                @change="handleFixedWheelChange(($event.target as HTMLSelectElement).value)"
              >
                <option
                  v-for="(wheel, index) in wheels"
                  :key="wheel.id ?? index"
                  :value="wheel.id ?? ''"
                >
                  {{ index + 1 }}. {{ wheel.name }}
                </option>
              </select>
            </div>
          </div>
        </section>

        <section v-if="activeSettingsTab === 'performance'" id="performance-settings" class="panel">
          <div class="panel-heading">
            <div class="panel-icon-wrap">
              <Gauge :size="18" />
            </div>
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
            <div class="panel-icon-wrap">
              <FolderOpen :size="18" />
            </div>
            <div>
              <h3>配置维护</h3>
              <p>打开应用配置目录，便于备份或手动检查配置文件。</p>
            </div>
          </div>

          <div class="path-box">{{ runtimeStatus?.configDirectory || '正在读取...' }}</div>
          <div class="panel-action-box">
            <button class="secondary-button wide" type="button" @click="handleOpenConfigDirectory">
              <FolderOpen :size="15" />
              <span>打开配置目录</span>
            </button>
          </div>
        </section>

        <BreakGuardSettings v-if="activeSettingsTab === 'break-guard' && BreakGuardSettings" />
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, defineComponent, h, onMounted, ref } from 'vue'
import { FolderOpen, Gauge, Maximize2, RefreshCw, Rocket, Save, Shield } from '@lucide/vue'
import { saveConfiguration, store, updateAppSetting } from '../../../store'
import type { AppRuntimeStatus, PerformanceMode, WheelOpenMode } from '../../../types'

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

type SettingsTabId = 'startup' | 'display' | 'performance' | 'maintenance' | 'break-guard'

interface SettingsTabItem {
  id: SettingsTabId
  title?: string
  label?: string
  description: string
}

const BreakGuardSettings =
  import.meta.env.VITE_ENABLE_BREAK_GUARD !== 'false'
    ? defineAsyncComponent(() => import('../../../modules/break-guard/BreakGuardSettings.vue'))
    : null

const activeSettingsTab = ref<SettingsTabId>('startup')
const saveStatus = ref('')
const isSuccess = ref(false)
const runtimeStatus = ref<AppRuntimeStatus | null>(null)
let statusTimeout: ReturnType<typeof setTimeout> | null = null

const settings = computed(() => store.appSettings)
const wheels = computed(() => store.menuConfig?.wheels ?? [])
const currentWheelOpenMode = computed<WheelOpenMode>(() => settings.value?.wheelOpenMode ?? 'last')
const resolvedFixedWheelId = computed(() => {
  const list = wheels.value
  const currentId = settings.value?.fixedWheelId ?? ''
  if (currentId && list.some((wheel) => wheel.id === currentId)) {
    return currentId
  }
  return list[0]?.id ?? ''
})

const baseSettingsTabs: SettingsTabItem[] = [
  { id: 'startup', title: '启动与权限', description: '开机自启、托盘行为与管理员模式' },
  { id: 'display', title: '轮盘显示', description: '缩放比例、激活放大与呼出默认轮盘' },
  { id: 'performance', title: '性能模式', description: 'GPU 模糊质量与调试输出' },
  { id: 'maintenance', title: '配置维护', description: '配置文件目录与数据备份' },
]

const settingsTabs: SettingsTabItem[] =
  import.meta.env.VITE_ENABLE_BREAK_GUARD !== 'false'
    ? [
        ...baseSettingsTabs,
        {
          id: 'break-guard',
          label: '久坐提醒',
          description: '连续工作计时、幕帘提醒与离座重置',
        },
      ]
    : baseSettingsTabs

const wheelOpenModes: Array<{ value: WheelOpenMode; title: string; description: string }> = [
  { value: 'last', title: '记忆上次轮盘', description: '每次呼出时停留在上次退出时的轮盘（默认）' },
  { value: 'fixed', title: '固定指定轮盘', description: '每次长按呼出自动切回指定轮盘（仍支持双击与滚轮切页）' },
]

const performanceModes: Array<{ value: PerformanceMode; title: string; description: string }> = [
  { value: 'quality', title: '高品质', description: '完整毛玻璃与平滑过渡动画' },
  { value: 'balanced', title: '均衡模式', description: '适合日常使用的适中特效' },
  { value: 'performance', title: '极限性能', description: '极简渲染，优先保证低延迟' },
]

function showStatus(message: string, success: boolean) {
  saveStatus.value = message
  isSuccess.value = success
  if (statusTimeout) {
    clearTimeout(statusTimeout)
  }
  statusTimeout = setTimeout(() => {
    saveStatus.value = ''
  }, 3000)
}

function updateWheelScale(value: string) {
  updateAppSetting('wheelScale', Number(value))
}

function updateActiveSegmentGrowthScale(value: string) {
  updateAppSetting('activeSegmentGrowthScale', Number(value))
}

function handleWheelOpenModeChange(mode: WheelOpenMode) {
  updateAppSetting('wheelOpenMode', mode)
  if (mode === 'fixed') {
    const list = wheels.value
    const currentId = settings.value?.fixedWheelId ?? ''
    const isValid = Boolean(currentId && list.some((wheel) => wheel.id === currentId))
    if (!isValid) {
      updateAppSetting('fixedWheelId', list[0]?.id ?? '')
    }
  }
}

function handleFixedWheelChange(wheelId: string) {
  updateAppSetting('fixedWheelId', wheelId)
}

async function refreshStatus() {
  if (!window.electronAPI?.getRuntimeStatus) return
  runtimeStatus.value = await window.electronAPI.getRuntimeStatus()
}

async function handleSave() {
  try {
    const result = await saveConfiguration()
    if (result.success) {
      showStatus('基础设置已成功保存！', true)
    } else {
      showStatus(`保存失败：${result.message || '未知错误'}`, false)
    }
  } catch (error) {
    showStatus(`保存失败：${String(error)}`, false)
  }
}

async function handleOpenConfigDirectory() {
  if (!window.electronAPI?.openConfigDirectory) return
  const result = await window.electronAPI.openConfigDirectory()
  if (!result.success) {
    showStatus(`打开目录失败：${result.error ?? '未知错误'}`, false)
  }
}

async function handleRestartAsAdmin() {
  if (!window.electronAPI?.restartAsAdmin) return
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
  color: var(--text-muted);
}

.settings-workbench {
  display: flex;
  flex-direction: column;
  min-height: calc(100vh - 100px);
  color: var(--text-main);
  box-sizing: border-box;
}

.settings-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border-subtle);
  flex-shrink: 0;
}

.settings-toolbar h2 {
  margin: 0;
  font-size: 17px;
  font-weight: 700;
  color: var(--text-main);
}

.settings-toolbar p {
  margin: 3px 0 0;
  color: var(--text-muted);
  font-size: 12px;
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.settings-layout {
  display: grid;
  grid-template-columns: 240px minmax(0, 1fr);
  gap: 16px;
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
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 14px 16px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  box-shadow: var(--shadow-card);
}

.index-card-label {
  color: var(--text-muted);
  font-size: 11px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.index-card-title {
  color: var(--text-main);
  font-size: 17px;
  font-weight: 700;
}

.index-card-desc {
  color: var(--text-muted);
  font-size: 11.5px;
  margin-top: 2px;
}

.index-nav {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  box-shadow: var(--shadow-card);
}

.index-nav button {
  display: flex;
  flex-direction: column;
  gap: 2px;
  align-items: flex-start;
  min-height: 48px;
  padding: 8px 12px;
  border: none;
  border-radius: var(--radius-md);
  background: transparent;
  color: var(--text-regular);
  cursor: pointer;
  text-align: left;
  transition: all 0.15s ease;
}

.index-nav button:hover {
  background: var(--bg-hover);
  color: var(--text-main);
}

.index-nav button.active {
  background: var(--primary-light);
  color: var(--primary);
}

.index-nav button strong {
  font-size: 13px;
  font-weight: 600;
}

.index-nav button.active strong {
  color: var(--primary);
}

.index-nav button small {
  color: var(--text-muted);
  font-size: 11px;
}

.index-nav button.active small {
  color: var(--primary);
  opacity: 0.85;
}

.settings-sections {
  display: grid;
  gap: 16px;
}

.panel {
  min-width: 0;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  box-shadow: var(--shadow-card);
  overflow: hidden;
}

.panel-heading {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border-light);
}

.panel-icon-wrap {
  width: 34px;
  height: 34px;
  border-radius: var(--radius-md);
  background: var(--primary-light);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--primary);
  flex-shrink: 0;
}

.panel-heading h3 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
}

.panel-heading p {
  margin: 2px 0 0;
  color: var(--text-muted);
  font-size: 12px;
}

.setting-row,
.status-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 16px;
  min-height: 56px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border-light);
  transition: background 0.15s ease;
}

.setting-row {
  cursor: pointer;
}

.setting-row:hover {
  background: var(--bg-hover);
}

.setting-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.setting-copy strong,
.status-row span {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.setting-copy small {
  color: var(--text-muted);
  font-size: 12px;
  line-height: 1.45;
}

input[type='checkbox'] {
  width: 38px;
  height: 20px;
  accent-color: var(--primary);
  cursor: pointer;
}

.status-row strong {
  padding: 3px 10px;
  border-radius: 999px;
  background: var(--bg-subtle);
  color: var(--text-regular);
  font-size: 12px;
  font-weight: 600;
  border: 1px solid var(--border-subtle);
}

.status-row strong.elevated {
  background: var(--success-subtle);
  color: var(--success);
  border-color: rgba(22, 163, 74, 0.2);
}

.mode-options {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border-light);
}

.mode-option {
  display: grid;
  grid-template-columns: 18px minmax(0, 1fr);
  gap: 8px;
  min-height: 80px;
  box-sizing: border-box;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  cursor: pointer;
  transition: all 0.15s ease;
}

.mode-option:hover {
  border-color: var(--border-strong);
  background: #ffffff;
}

.mode-option.active {
  border-color: var(--primary);
  background: var(--primary-light);
  box-shadow: 0 1px 3px rgba(37, 99, 235, 0.1);
}

.mode-option input {
  margin-top: 2px;
  accent-color: var(--primary);
}

.mode-option span {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.mode-option strong {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.mode-option.active strong {
  color: var(--primary);
}

.mode-option small {
  color: var(--text-muted);
  font-size: 11px;
  line-height: 1.4;
}

.mode-option.active small {
  color: var(--primary);
  opacity: 0.85;
}

.range-setting {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px 16px;
}

.range-setting.border-top {
  border-top: 1px solid var(--border-light);
}

.range-copy {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 14px;
}

.range-copy strong {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.range-copy small {
  color: var(--text-muted);
  font-size: 12px;
  text-align: right;
}

.range-setting input[type='range'] {
  width: 100%;
  height: 5px;
  appearance: none;
  background: var(--border-subtle);
  border-radius: 3px;
  outline: none;
  cursor: pointer;
}

.range-setting input[type='range']::-webkit-slider-thumb {
  appearance: none;
  width: 15px;
  height: 15px;
  border-radius: 50%;
  background: var(--primary);
  border: 2px solid #ffffff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
  cursor: pointer;
  transition: transform 0.1s ease;
}

.range-setting input[type='range']::-webkit-slider-thumb:hover {
  transform: scale(1.2);
}

.range-labels {
  display: flex;
  justify-content: space-between;
  color: var(--text-muted);
  font-size: 11px;
}

.sub-setting {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px 16px;
}

.sub-setting.border-top {
  border-top: 1px solid var(--border-light);
}

.sub-setting-header {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.sub-setting-header strong {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.sub-setting-header small {
  color: var(--text-muted);
  font-size: 12px;
  line-height: 1.45;
}

.mode-options.two-columns {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.mode-options.compact-mode-options {
  padding: 0;
  border-bottom: none;
}

.select-setting {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(180px, 240px);
  align-items: center;
  gap: 16px;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
}

.select-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.select-copy strong {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.select-copy small {
  color: var(--text-muted);
  font-size: 11.5px;
  line-height: 1.4;
}

.setting-select {
  width: 100%;
  height: 34px;
  padding: 0 10px;
  box-sizing: border-box;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  color: var(--text-main);
  font-family: inherit;
  font-size: 13px;
  cursor: pointer;
  transition: border-color 0.15s, box-shadow 0.15s;
}

.setting-select:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.setting-select:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.path-box {
  margin: 14px 16px;
  padding: 10px 12px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-sm);
  background: var(--bg-canvas);
  color: var(--text-regular);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 12px;
  overflow-wrap: anywhere;
}

.panel-action-box {
  padding: 12px 16px;
}

.primary-button,
.secondary-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 32px;
  padding: 0 14px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  transition: all 0.15s ease;
}

.primary-button {
  border: 1px solid var(--primary);
  background: var(--primary);
  color: #ffffff;
  box-shadow: 0 1px 2px rgba(37, 99, 235, 0.2);
}

.primary-button:hover {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.secondary-button {
  border: 1px solid var(--border-strong);
  background: #ffffff;
  color: var(--text-regular);
}

.secondary-button:hover {
  background: var(--bg-hover);
  border-color: var(--text-muted);
  color: var(--text-main);
}

.secondary-button.wide {
  width: 100%;
}

.save-status {
  font-size: 12px;
  font-weight: 600;
  padding: 4px 8px;
  border-radius: 4px;
}

.save-status.success {
  color: var(--success);
  background: var(--success-subtle);
}

.save-status.error {
  color: var(--danger);
  background: var(--danger-subtle);
}

@media (max-width: 980px) {
  .settings-toolbar {
    align-items: flex-start;
    flex-direction: column;
  }

  .settings-layout,
  .mode-options,
  .mode-options.two-columns,
  .select-setting {
    grid-template-columns: 1fr;
  }

  .settings-index {
    position: static;
  }
}
</style>
