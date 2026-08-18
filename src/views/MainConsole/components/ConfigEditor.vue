<template>
  <div v-if="store.isLoading" class="loading-container">
    <p>正在加载配置...</p>
  </div>

  <div v-else class="menu-workbench">
    <header class="workbench-toolbar">
      <div class="wheel-tabs" role="tablist">
        <button
          v-for="(wheel, index) in wheels"
          :key="`${wheel.name}-${index}`"
          class="wheel-tab"
          :class="{ active: store.currentWheelIndex === index }"
          type="button"
          @click="switchWheel(index)"
        >
          <CircleDot :size="16" />
          <span>{{ wheel.name }}</span>
        </button>
      </div>

      <div class="toolbar-actions">
        <button class="icon-button icon-only" type="button" title="添加轮盘" @click="handleAddWheel">
          <Plus :size="18" />
          <span class="button-symbol">+</span>
        </button>
        <button
          class="icon-button icon-only danger"
          type="button"
          title="删除当前轮盘"
          :disabled="wheels.length <= 1"
          @click="handleDeleteCurrentWheel"
        >
          <Trash2 :size="18" />
          <span class="button-symbol">×</span>
        </button>
        <button class="primary-button" type="button" @click="handleSave">
          <Save :size="17" />
          <span>保存</span>
        </button>
        <span v-if="saveStatus" class="save-status" :class="{ success: isSuccess, error: !isSuccess }">
          {{ saveStatus }}
        </span>
      </div>
    </header>

    <main class="editor-grid">
      <section class="panel sector-panel" aria-label="扇区">
        <div class="panel-heading">
          <div>
            <h2>扇区</h2>
            <p>{{ currentWheel?.name || '未命名轮盘' }}</p>
          </div>
          <input
            v-if="currentWheel"
            class="wheel-name-input"
            :value="currentWheel.name"
            aria-label="轮盘名称"
            @input="handleUpdateWheelName"
          />
        </div>

        <div v-if="currentWheel" class="wheel-theme-picker">
          <label for="wheel-theme">轮盘主题</label>
          <div class="theme-select-row">
            <span class="theme-swatch" :style="{ background: currentWheelTheme?.previewColor || '#94a3b8' }"></span>
            <select id="wheel-theme" :value="currentWheel.themeId || store.themeConfig?.defaultThemeId || store.themeConfig?.defaultPresetId || ''" @change="handleWheelThemeChange">
              <option v-for="preset in themePresets" :key="preset.id" :value="preset.id">
                {{ preset.name }}
              </option>
            </select>
          </div>
        </div>

        <div class="sector-list">
          <button
            v-for="(segment, index) in currentWheel?.segments || []"
            :key="`${segment.label}-${index}`"
            class="sector-row"
            :class="{ active: store.selectedSegmentIndex === index }"
            type="button"
            @click="selectSegment(index)"
          >
            <span class="sector-index">{{ index + 1 }}</span>
            <span class="sector-name">{{ segment.label || '未命名扇区' }}</span>
            <span class="count-badge">{{ segment.items.length }}</span>
          </button>
        </div>

        <div class="mini-preview" aria-hidden="true">
          <svg viewBox="0 0 120 120">
            <template v-for="(_, index) in currentWheel?.segments || []" :key="index">
              <path
                :d="getPreviewSectorPath(index)"
                :class="{ active: store.selectedSegmentIndex === index }"
              />
            </template>
            <circle cx="60" cy="60" r="22" />
          </svg>
        </div>
      </section>

      <section class="panel actions-panel" aria-label="动作">
        <div class="panel-heading compact">
          <div>
            <h2>动作</h2>
            <p>{{ selectedSegment?.label || '请选择扇区' }}</p>
          </div>
          <button
            class="primary-button small"
            type="button"
            :disabled="store.selectedSegmentIndex === -1"
            @click="handleAddAction"
          >
            <Plus :size="16" />
            <span>添加</span>
          </button>
        </div>

        <div v-if="store.selectedSegmentIndex === -1" class="empty-state">选择一个扇区</div>

        <div v-else-if="selectedActions.length === 0" class="empty-state">
          <button class="primary-button" type="button" @click="handleAddAction">
            <Plus :size="17" />
            <span>添加动作</span>
          </button>
        </div>

        <div v-else class="action-list">
          <button
            v-for="(action, index) in selectedActions"
            :key="`${action.name}-${index}`"
            class="action-row"
            :class="{ active: activeItemIndex === index }"
            type="button"
            @click="selectCurrentSegmentItem(index)"
          >
            <span class="action-icon">{{ action.icon || action.name.slice(0, 2) }}</span>
            <span class="action-main">
              <strong>{{ action.name || '未命名动作' }}</strong>
              <small>{{ actionTypeLabel(action.type) }} · {{ actionSummary(action) }}</small>
            </span>
            <span class="row-tools">
              <button
                class="tool-button icon-only"
                type="button"
                title="上移"
                :disabled="index === 0"
                @click.stop="moveAction(index, 'up')"
              >
                <ArrowUp :size="15" />
                <span class="button-symbol">↑</span>
              </button>
              <button
                class="tool-button icon-only"
                type="button"
                title="下移"
                :disabled="index === selectedActions.length - 1"
                @click.stop="moveAction(index, 'down')"
              >
                <ArrowDown :size="15" />
                <span class="button-symbol">↓</span>
              </button>
              <button class="tool-button icon-only danger" type="button" title="删除" @click.stop="handleDeleteAction(index)">
                <Trash2 :size="15" />
                <span class="button-symbol">×</span>
              </button>
            </span>
          </button>
        </div>
      </section>

      <section class="panel detail-panel" aria-label="详情">
        <div class="panel-heading compact">
          <div>
            <h2>详情</h2>
            <p>{{ selectedAction ? actionTypeLabel(selectedAction.type) : '未选择动作' }}</p>
          </div>
        </div>

        <div v-if="store.selectedSegmentIndex !== -1" class="field-group">
          <label for="segment-label">扇区名称</label>
          <input id="segment-label" :value="selectedSegment?.label || ''" @input="handleUpdateSegmentLabel" />
        </div>

        <div v-if="selectedAction" class="detail-form">
          <div class="field-row two-columns">
            <div class="field-group">
              <label for="action-name">名称</label>
              <input id="action-name" v-model="selectedAction.name" />
            </div>
            <div class="field-group">
              <label for="action-icon">图标</label>
              <input id="action-icon" v-model="selectedAction.icon" />
            </div>
          </div>

          <div class="field-group">
            <label for="action-type">类型</label>
            <select id="action-type" :value="selectedAction.type" @change="handleTypeChange">
              <option value="ACTIVATE_OR_LAUNCH">启动或激活</option>
              <option value="OPEN_URL">打开网址</option>
              <option value="OPEN_PATH">打开路径</option>
              <option value="PASTE_TEXT">粘贴文本</option>
              <option value="PASTE_IMAGE">粘贴图片</option>
              <option value="COMMAND">执行快捷键</option>
            </select>
          </div>

          <div v-if="selectedAction.type === 'OPEN_URL'" class="field-group">
            <label for="action-url">URL</label>
            <input id="action-url" v-model="selectedAction.url" placeholder="https://example.com" />
          </div>

          <div v-if="selectedAction.type === 'OPEN_PATH' || selectedAction.type === 'ACTIVATE_OR_LAUNCH'" class="field-group">
            <label for="action-path">路径</label>
            <div class="input-with-button">
              <input id="action-path" v-model="selectedAction.path" />
              <button class="icon-button icon-only" type="button" title="选择路径" @click="chooseActionPath">
                <FolderOpen :size="17" />
                <span class="button-symbol">…</span>
              </button>
            </div>
          </div>

          <div v-if="selectedAction.type === 'ACTIVATE_OR_LAUNCH'" class="field-group">
            <label for="action-process">进程名</label>
            <input id="action-process" v-model="selectedAction.processName" placeholder="Code.exe" />
          </div>

          <div v-if="selectedAction.type === 'PASTE_TEXT'" class="field-group">
            <label for="action-text">文本</label>
            <textarea id="action-text" v-model="selectedAction.text" rows="7" />
          </div>

          <div v-if="selectedAction.type === 'PASTE_IMAGE'" class="field-group">
            <label>图片</label>
            <div class="image-preview">
              <img v-if="selectedAction.imageDataUrl" :src="selectedAction.imageDataUrl" alt="剪贴板图片预览" />
              <span v-else>未设置图片</span>
            </div>
          </div>

          <div v-if="selectedAction.type === 'ACTIVATE_OR_LAUNCH' || selectedAction.type === 'COMMAND'" class="field-group">
            <label>{{ selectedAction.type === 'ACTIVATE_OR_LAUNCH' ? '已运行时唤起快捷键' : '快捷键' }}</label>
            <div class="shortcut-recorder" :class="{ recording: isRecordingShortcut }">
              <code>{{ displayedShortcut }}</code>
              <button class="secondary-button" type="button" @click="startShortcutRecording">
                <Keyboard :size="16" />
                <span>{{ isRecordingShortcut ? '按下组合键' : '录制' }}</span>
              </button>
              <button class="icon-button icon-only" type="button" title="清空快捷键" @click="clearShortcut">
                <RotateCcw :size="16" />
                <span class="button-symbol">↺</span>
              </button>
            </div>
            <input
              v-if="isRecordingShortcut"
              ref="shortcutCaptureInput"
              class="shortcut-capture"
              @keydown="handleShortcutKeydown"
              @keyup="handleShortcutKeyup"
              @blur="isRecordingShortcut = false"
            />
          </div>

          <footer class="detail-actions">
            <button class="danger-button" type="button" @click="handleDeleteAction(activeItemIndex)">
              <Trash2 :size="16" />
              <span>删除动作</span>
            </button>
          </footer>
        </div>

        <div v-else class="empty-state">没有可编辑动作</div>
      </section>
    </main>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import {
  ArrowDown,
  ArrowUp,
  CircleDot,
  FolderOpen,
  Keyboard,
  Plus,
  RotateCcw,
  Save,
  Trash2,
} from '@lucide/vue'
import {
  addSegmentItem,
  addWheel,
  deleteSegmentItem,
  deleteWheel,
  moveSegmentItem,
  saveConfiguration,
  selectSegment,
  selectSegmentItem,
  setWheelTheme,
  store,
  switchWheel,
  updateSegmentAction,
  updateSegmentLabel,
  updateWheelName,
} from '../../../store'
import type { Action, ActionType, ThemePreset } from '../../../types'

const saveStatus = ref('')
const isSuccess = ref(false)
const isRecordingShortcut = ref(false)
const recordingShortcut = ref<number[]>([])
const shortcutCaptureInput = ref<HTMLInputElement | null>(null)
let statusTimeout: ReturnType<typeof setTimeout> | null = null

const wheels = computed(() => store.menuConfig?.wheels ?? [])
const themePresets = computed<ThemePreset[]>(() => store.themeConfig?.themes ?? store.themeConfig?.presets ?? [])
const currentWheel = computed(() => store.menuConfig?.wheels[store.currentWheelIndex] ?? null)
const currentWheelTheme = computed(() => {
  const themeId = currentWheel.value?.themeId ?? store.themeConfig?.defaultThemeId ?? store.themeConfig?.defaultPresetId
  return themePresets.value.find((preset) => preset.id === themeId) ?? themePresets.value[0] ?? null
})
const selectedSegment = computed(() => {
  if (store.selectedSegmentIndex === -1) return null
  return currentWheel.value?.segments[store.selectedSegmentIndex] ?? null
})
const selectedActions = computed(() => selectedSegment.value?.items ?? [])
const activeItemIndex = computed(() => {
  if (store.selectedSegmentIndex === -1) return -1
  return store.segmentSelection[store.selectedSegmentIndex] ?? 0
})
const selectedAction = computed(() => selectedActions.value[activeItemIndex.value] ?? null)
const displayedShortcut = computed(() => {
  if (isRecordingShortcut.value) {
    return recordingShortcut.value.length > 0 ? formatShortcut(recordingShortcut.value) : '按下组合键'
  }
  return formatShortcut(selectedAction.value?.shortcut)
})

const actionTypeLabels: Record<ActionType, string> = {
  ACTIVATE_OR_LAUNCH: '启动或激活',
  OPEN_URL: '打开网址',
  OPEN_PATH: '打开路径',
  PASTE_TEXT: '粘贴文本',
  PASTE_IMAGE: '粘贴图片',
  COMMAND: '执行快捷键',
  CLIPBOARD_SAVE_SELECTION: '保存选中文本',
  CLIPBOARD_SAVE_CLIPBOARD: '保存剪贴板',
  CLIPBOARD_CLEAR_SLOT: '清空剪贴板槽位',
}

const shortcutNames: Record<number, string> = {
  16: 'Shift',
  17: 'Ctrl',
  18: 'Alt',
  91: 'Win',
  13: 'Enter',
  27: 'Esc',
  32: 'Space',
  46: 'Delete',
  9: 'Tab',
}

const actionTypeLabel = (type: ActionType) => actionTypeLabels[type] ?? type

function actionSummary(action: Action) {
  if (action.type === 'OPEN_URL') return action.url || '未设置 URL'
  if (action.type === 'OPEN_PATH') return action.path || '未设置路径'
  if (action.type === 'ACTIVATE_OR_LAUNCH') {
    const hotkey = action.shortcut && action.shortcut.length > 0 ? `快捷键 ${formatShortcut(action.shortcut)}` : ''
    return hotkey || action.processName || action.path || '未设置程序'
  }
  if (action.type === 'PASTE_TEXT') return action.text ? action.text.slice(0, 28) : '未设置文本'
  if (action.type === 'PASTE_IMAGE') return action.imageDataUrl ? '已保存图片' : '未设置图片'
  return formatShortcut(action.shortcut)
}

function formatShortcut(shortcut?: number[]) {
  if (!shortcut || shortcut.length === 0) return '未设置'
  return shortcut.map((code) => shortcutNames[code] ?? String.fromCharCode(code)).join(' + ')
}

function handleUpdateWheelName(event: Event) {
  updateWheelName((event.target as HTMLInputElement).value)
}

function handleWheelThemeChange(event: Event) {
  setWheelTheme(store.currentWheelIndex, (event.target as HTMLSelectElement).value)
}

function handleUpdateSegmentLabel(event: Event) {
  if (store.selectedSegmentIndex === -1) return
  updateSegmentLabel(store.selectedSegmentIndex, (event.target as HTMLInputElement).value)
}

function handleAddWheel() {
  addWheel()
}

function handleDeleteCurrentWheel() {
  if (!currentWheel.value || wheels.value.length <= 1) return
  if (confirm(`确定要删除轮盘 "${currentWheel.value.name}" 吗？`)) {
    deleteWheel(store.currentWheelIndex)
  }
}

function handleAddAction() {
  if (store.selectedSegmentIndex === -1) return
  addSegmentItem(store.selectedSegmentIndex)
}

function handleDeleteAction(itemIndex: number) {
  if (store.selectedSegmentIndex === -1 || itemIndex < 0) return
  const actionName = selectedActions.value[itemIndex]?.name ?? '此动作'
  if (confirm(`确定要删除动作 "${actionName}" 吗？`)) {
    deleteSegmentItem(store.selectedSegmentIndex, itemIndex)
  }
}

function moveAction(itemIndex: number, direction: 'up' | 'down') {
  if (store.selectedSegmentIndex === -1) return
  moveSegmentItem(store.selectedSegmentIndex, itemIndex, direction)
}

function selectCurrentSegmentItem(itemIndex: number) {
  if (store.selectedSegmentIndex === -1) return
  selectSegmentItem(store.selectedSegmentIndex, itemIndex)
}

function handleTypeChange(event: Event) {
  if (store.selectedSegmentIndex === -1 || activeItemIndex.value < 0) return

  const type = (event.target as HTMLSelectElement).value as ActionType
  const defaults: Partial<Action> = { type }
  if (type === 'OPEN_URL') defaults.url = selectedAction.value?.url ?? ''
  if (type === 'OPEN_PATH') defaults.path = selectedAction.value?.path ?? ''
  if (type === 'ACTIVATE_OR_LAUNCH') {
    defaults.path = selectedAction.value?.path ?? ''
    defaults.processName = selectedAction.value?.processName ?? ''
    defaults.shortcut = selectedAction.value?.shortcut ?? []
  }
  if (type === 'PASTE_TEXT') defaults.text = selectedAction.value?.text ?? ''
  if (type === 'PASTE_IMAGE') defaults.imageDataUrl = selectedAction.value?.imageDataUrl ?? ''
  if (type === 'COMMAND') defaults.shortcut = selectedAction.value?.shortcut ?? []

  updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, defaults)
}

async function chooseActionPath() {
  if (!selectedAction.value) return

  const mode = selectedAction.value.type === 'OPEN_PATH' ? 'both' : 'file'
  const path = await window.electronAPI.selectPath(mode)
  if (path) {
    selectedAction.value.path = path
  }
}

async function startShortcutRecording() {
  recordingShortcut.value = []
  isRecordingShortcut.value = true
  await nextTick()
  shortcutCaptureInput.value?.focus()
}

const modifierKeyCodes = new Set([16, 17, 18, 91, 93])

function buildShortcutFromEvent(event: KeyboardEvent) {
  const shortcut: number[] = []
  if (event.ctrlKey) shortcut.push(17)
  if (event.altKey) shortcut.push(18)
  if (event.shiftKey) shortcut.push(16)
  if (event.metaKey) shortcut.push(91)

  const keyCode = event.keyCode || event.which
  if (!modifierKeyCodes.has(keyCode)) {
    shortcut.push(keyCode)
  }

  if (modifierKeyCodes.has(keyCode) && !shortcut.includes(keyCode)) {
    shortcut.push(keyCode === 93 ? 91 : keyCode)
  }

  return [...new Set(shortcut)]
}

function finishShortcutRecording(shortcut: number[]) {
  if (!selectedAction.value || shortcut.length === 0) return
  selectedAction.value.shortcut = shortcut
  recordingShortcut.value = []
  isRecordingShortcut.value = false
}

function handleShortcutKeydown(event: KeyboardEvent) {
  event.preventDefault()
  event.stopPropagation()

  if (!selectedAction.value) return

  const keyCode = event.keyCode || event.which
  const shortcut = buildShortcutFromEvent(event)
  recordingShortcut.value = shortcut

  if (modifierKeyCodes.has(keyCode)) {
    return
  }

  finishShortcutRecording(shortcut)
}

function handleShortcutKeyup(event: KeyboardEvent) {
  if (!isRecordingShortcut.value || recordingShortcut.value.length === 0) return
  event.preventDefault()
  event.stopPropagation()

  const hasOnlyModifiers = recordingShortcut.value.every((code) => modifierKeyCodes.has(code))
  const anyModifierStillPressed = event.ctrlKey || event.altKey || event.shiftKey || event.metaKey
  if (hasOnlyModifiers && !anyModifierStillPressed) {
    finishShortcutRecording([...recordingShortcut.value])
  }
}

function clearShortcut() {
  if (!selectedAction.value) return
  selectedAction.value.shortcut = []
  recordingShortcut.value = []
  isRecordingShortcut.value = false
}

async function handleSave() {
  const result = await saveConfiguration()
  isSuccess.value = result.success
  saveStatus.value = result.message || '未知错误'

  if (statusTimeout) clearTimeout(statusTimeout)
  statusTimeout = setTimeout(() => {
    saveStatus.value = ''
  }, 3000)
}

const getPreviewSectorPath = (index: number) => {
  const count = currentWheel.value?.segments.length ?? 0
  if (count === 0) return ''

  const center = 60
  const outerRadius = 54
  const innerRadius = 24
  const anglePerSegment = 360 / count
  const gap = 2
  const startAngle = index * anglePerSegment - 90 + gap
  const endAngle = (index + 1) * anglePerSegment - 90 - gap
  const toRad = (angle: number) => (angle * Math.PI) / 180
  const p1 = { x: center + outerRadius * Math.cos(toRad(startAngle)), y: center + outerRadius * Math.sin(toRad(startAngle)) }
  const p2 = { x: center + outerRadius * Math.cos(toRad(endAngle)), y: center + outerRadius * Math.sin(toRad(endAngle)) }
  const p3 = { x: center + innerRadius * Math.cos(toRad(endAngle)), y: center + innerRadius * Math.sin(toRad(endAngle)) }
  const p4 = { x: center + innerRadius * Math.cos(toRad(startAngle)), y: center + innerRadius * Math.sin(toRad(startAngle)) }
  const largeArcFlag = anglePerSegment > 180 ? 1 : 0

  return `M ${p1.x} ${p1.y} A ${outerRadius} ${outerRadius} 0 ${largeArcFlag} 1 ${p2.x} ${p2.y} L ${p3.x} ${p3.y} A ${innerRadius} ${innerRadius} 0 ${largeArcFlag} 0 ${p4.x} ${p4.y} Z`
}
</script>

<style scoped>
.loading-container {
  display: grid;
  place-items: center;
  height: 100%;
  color: #667085;
}

.menu-workbench {
  display: flex;
  flex-direction: column;
  height: calc(100vh - 40px);
  min-height: 620px;
  color: #1f2937;
}

.workbench-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 10px 0 16px;
  border-bottom: 1px solid #d9dee7;
}

.wheel-tabs {
  display: flex;
  gap: 8px;
  min-width: 0;
  overflow-x: auto;
}

.wheel-tab,
.sector-row,
.action-row,
button {
  font: inherit;
}

.wheel-tab {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-height: 36px;
  padding: 0 12px;
  border: 1px solid #cfd6e3;
  border-radius: 8px;
  background: #ffffff;
  color: #475467;
  cursor: pointer;
  white-space: nowrap;
}

.wheel-tab.active {
  border-color: #2563eb;
  background: #eff6ff;
  color: #1d4ed8;
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.editor-grid {
  display: grid;
  grid-template-columns: minmax(250px, 0.8fr) minmax(360px, 1.15fr) minmax(340px, 1fr);
  gap: 14px;
  flex: 1;
  min-height: 0;
  padding-top: 14px;
}

.panel {
  min-width: 0;
  min-height: 0;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #ffffff;
  display: flex;
  flex-direction: column;
}

.panel-heading {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 14px;
  border-bottom: 1px solid #edf0f5;
}

.panel-heading.compact {
  align-items: center;
}

.panel-heading h2 {
  margin: 0;
  font-size: 16px;
  line-height: 1.2;
}

.panel-heading p {
  margin: 4px 0 0;
  color: #667085;
  font-size: 12px;
}

.wheel-name-input {
  width: 132px;
  height: 34px;
  padding: 0 10px;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
}

.wheel-theme-picker {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 12px 14px;
  border-bottom: 1px solid #edf0f5;
}

.wheel-theme-picker.compact-picker {
  padding-top: 0;
}

.wheel-theme-picker label {
  color: #475467;
  font-size: 12px;
  font-weight: 600;
}

.theme-select-row {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  align-items: center;
  gap: 8px;
}

.theme-swatch {
  width: 22px;
  height: 22px;
  border: 1px solid #cfd6e3;
  border-radius: 999px;
  box-shadow: inset 0 0 0 3px rgba(255, 255, 255, 0.62);
}

.skin-swatch {
  background:
    radial-gradient(circle at 32% 26%, rgba(255, 255, 255, 0.86), transparent 44%),
    var(--skin-swatch, #cbd5e1);
}

.sector-list,
.action-list,
.detail-form {
  overflow-y: auto;
}

.sector-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px;
}

.sector-row {
  display: grid;
  grid-template-columns: 28px minmax(0, 1fr) auto;
  align-items: center;
  gap: 8px;
  min-height: 38px;
  padding: 0 9px;
  border: 1px solid transparent;
  border-radius: 7px;
  background: transparent;
  color: #344054;
  cursor: pointer;
  text-align: left;
}

.sector-row:hover,
.action-row:hover {
  background: #f6f8fb;
}

.sector-row.active,
.action-row.active {
  border-color: #2563eb;
  background: #eff6ff;
  color: #1d4ed8;
}

.sector-index {
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  border-radius: 6px;
  background: #edf0f5;
  color: #475467;
  font-size: 12px;
}

.sector-name {
  color: #1f2937;
  font-size: 13px;
  font-weight: 500;
}

.sector-row.active .sector-name {
  color: #1d4ed8;
  font-weight: 600;
}

.sector-row.active .sector-index {
  background: #dbeafe;
  color: #1d4ed8;
  font-weight: 600;
}

.sector-row.active .count-badge {
  background: #dbeafe;
  color: #1d4ed8;
}

.sector-name,
.action-main strong,
.action-main small {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.count-badge {
  min-width: 24px;
  height: 22px;
  padding: 0 7px;
  border-radius: 999px;
  background: #e5e7eb;
  color: #475467;
  font-size: 12px;
  line-height: 22px;
  text-align: center;
}

.mini-preview {
  margin-top: auto;
  padding: 12px;
  border-top: 1px solid #edf0f5;
}

.mini-preview svg {
  display: block;
  width: 136px;
  max-width: 100%;
  margin: 0 auto;
}

.mini-preview path {
  fill: #e4e7ec;
  stroke: #ffffff;
  stroke-width: 2;
}

.mini-preview path.active {
  fill: #2563eb;
}

.mini-preview circle {
  fill: #ffffff;
  stroke: #d0d5dd;
  stroke-width: 2;
}

.action-list {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 10px;
}

.action-row {
  display: grid;
  grid-template-columns: 36px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  min-height: 54px;
  padding: 7px 8px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: #344054;
  text-align: left;
  cursor: pointer;
}
.action-icon {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border: 1px solid #e4e7ec;
  border-radius: 8px;
  background: #ffffff;
  font-size: 18px;
}

.action-main {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.action-main strong {
  color: #1f2937;
  font-size: 14px;
  font-weight: 600;
}

.action-row.active .action-main strong {
  color: #1d4ed8;
}

.action-main small {
  color: #667085;
  font-size: 12px;
}

.action-row.active .action-main small {
  color: #2563eb;
}

.action-icon {
  color: #1f2937;
}
.row-tools {
  display: flex;
  gap: 3px;
  opacity: 0.4;
}

.action-row:hover .row-tools,
.action-row.active .row-tools {
  opacity: 1;
}

.detail-panel {
  padding-bottom: 14px;
}

.detail-form,
.detail-panel > .field-group {
  padding: 14px;
}

.detail-form {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.field-row.two-columns {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 96px;
  gap: 12px;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-group label {
  color: #475467;
  font-size: 12px;
  font-weight: 600;
}

input,
select,
textarea {
  width: 100%;
  box-sizing: border-box;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
  background: #ffffff;
  color: #1f2937;
  font: inherit;
}

input,
select {
  height: 36px;
  padding: 0 10px;
}

textarea {
  resize: vertical;
  min-height: 120px;
  padding: 9px 10px;
}

input:focus,
select:focus,
textarea:focus {
  outline: none;
  border-color: #2563eb;
  box-shadow: 0 0 0 3px rgba(37, 99, 235, 0.12);
}

.input-with-button,
.shortcut-recorder {
  display: flex;
  align-items: center;
  gap: 8px;
}

.input-with-button input {
  min-width: 0;
}

.shortcut-recorder {
  min-height: 40px;
}

.shortcut-recorder code {
  flex: 1;
  min-width: 0;
  padding: 9px 10px;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
  background: #f9fafb;
  color: #344054;
  font-family: Consolas, 'Courier New', monospace;
}

.shortcut-recorder.recording code {
  border-color: #2563eb;
  background: #eff6ff;
}

.image-preview {
  display: grid;
  place-items: center;
  min-height: 140px;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
  background: #f9fafb;
  color: #667085;
  overflow: hidden;
}

.image-preview img {
  display: block;
  max-width: 100%;
  max-height: 220px;
  object-fit: contain;
}

.shortcut-capture {
  position: fixed;
  width: 1px;
  height: 1px;
  opacity: 0;
  pointer-events: none;
}

.primary-button,
.secondary-button,
.danger-button,
.icon-button,
.tool-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  border-radius: 7px;
  cursor: pointer;
}

.primary-button {
  min-height: 36px;
  padding: 0 13px;
  border: 1px solid #2563eb;
  background: #2563eb;
  color: #ffffff;
  font-weight: 600;
}

.primary-button.small {
  min-height: 32px;
  padding: 0 10px;
}

.secondary-button {
  min-height: 36px;
  padding: 0 11px;
  border: 1px solid #cfd6e3;
  background: #ffffff;
  color: #344054;
}

.danger-button {
  min-height: 36px;
  padding: 0 12px;
  border: 1px solid #fecaca;
  background: #fff1f2;
  color: #b42318;
}

.icon-button,
.tool-button {
  width: 36px;
  height: 36px;
  border: 1px solid #cfd6e3;
  background: #ffffff;
  color: #344054;
  flex-shrink: 0;
}

.icon-only svg {
  display: none;
}

.button-symbol {
  display: inline-grid;
  place-items: center;
  width: 1em;
  height: 1em;
  color: currentColor;
  font-size: 17px;
  font-weight: 700;
  line-height: 1;
}

.tool-button {
  width: 30px;
  height: 30px;
}

.tool-button .button-symbol {
  font-size: 15px;
}

.icon-button.danger,
.tool-button.danger {
  color: #b42318;
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.save-status {
  max-width: 220px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12px;
  font-weight: 600;
}

.save-status.success {
  color: #027a48;
}

.save-status.error {
  color: #b42318;
}

.empty-state {
  display: grid;
  place-items: center;
  min-height: 160px;
  padding: 18px;
  color: #667085;
  text-align: center;
}

.detail-actions {
  display: flex;
  justify-content: flex-end;
  padding-top: 4px;
  border-top: 1px solid #edf0f5;
}

@media (max-width: 1180px) {
  .menu-workbench {
    height: auto;
  }

  .editor-grid {
    grid-template-columns: 1fr;
  }

  .panel {
    min-height: 320px;
  }
}
</style>
