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
          <CircleDot :size="15" />
          <span>{{ wheel.name }}</span>
        </button>
      </div>

      <div class="toolbar-actions">
        <button class="icon-button" type="button" title="添加轮盘" @click="handleAddWheel">
          <Plus :size="17" />
        </button>
        <button
          class="icon-button btn-danger-outline"
          type="button"
          :title="wheels.length <= 1 ? '至少保留一个轮盘，无法删除' : '删除当前轮盘'"
          :disabled="wheels.length <= 1"
          @click="handleDeleteCurrentWheel"
        >
          <Trash2 :size="17" />
        </button>
        <button class="primary-button" type="button" @click="handleSave">
          <Save :size="16" />
          <span>保存设置</span>
        </button>
        <span v-if="saveStatus" class="save-status" :class="{ success: isSuccess, error: !isSuccess }">
          {{ saveStatus }}
        </span>
      </div>
    </header>

    <main class="editor-grid">
      <!-- 左栏：扇区与主题 -->
      <section class="panel sector-panel" aria-label="扇区">
        <div class="panel-heading">
          <div>
            <h2>扇区列表</h2>
            <p>{{ currentWheel?.name || '未命名轮盘' }}</p>
          </div>
          <input
            v-if="currentWheel"
            class="wheel-name-input"
            :value="currentWheel.name"
            aria-label="轮盘名称"
            @input="handleUpdateWheelName"
            placeholder="轮盘名称"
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
            <span class="sector-name">{{ segment.label || `扇区 ${index + 1}` }}</span>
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

      <!-- 中栏：动作列表 -->
      <section class="panel actions-panel" aria-label="动作">
        <div class="panel-heading compact">
          <div>
            <h2>动作列表</h2>
            <p>{{ selectedSegment?.label || '请选择扇区' }}</p>
          </div>
          <button
            class="primary-button small"
            type="button"
            :disabled="store.selectedSegmentIndex === -1"
            @click="handleAddAction"
          >
            <Plus :size="15" />
            <span>添加动作</span>
          </button>
        </div>

        <!-- 空态 1：未选择扇区 -->
        <div v-if="store.selectedSegmentIndex === -1" class="empty-state modern-empty-state">
          <div class="empty-icon-box">
            <Compass :size="30" class="empty-icon" />
          </div>
          <h3 class="empty-title">选择一个扇区开始配置</h3>
          <p class="empty-desc">从左侧 1~8 号扇区列表中选择一个方向，即可查看和编辑对应绑定的动作列表。</p>
        </div>

        <!-- 空态 2：已选扇区但无动作 -->
        <div v-else-if="selectedActions.length === 0" class="empty-state modern-empty-state">
          <div class="empty-icon-box empty-icon-dashed">
            <Layers :size="30" class="empty-icon" />
          </div>
          <h3 class="empty-title">当前扇区暂无动作</h3>
          <p class="empty-desc">为该扇区添加应用启动、全局快捷键、网页跳转或剪贴板文本粘贴动作。</p>
          <button class="primary-button add-first-btn" type="button" @click="handleAddAction">
            <Plus :size="15" />
            <span>添加首个动作</span>
          </button>
        </div>

        <!-- 动作列表 -->
        <div v-else class="action-list">
          <button
            v-for="(action, index) in selectedActions"
            :key="`${action.name}-${index}`"
            class="action-row"
            :class="{ active: activeItemIndex === index }"
            type="button"
            @click="selectCurrentSegmentItem(index)"
          >
            <span class="action-icon">
              <ActionIconHtml :icon="action.icon" :fallback-text="action.name.slice(0, 2)" :size="18" />
            </span>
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
                <ArrowUp :size="14" />
                <span class="button-symbol">↑</span>
              </button>
              <button
                class="tool-button icon-only"
                type="button"
                title="下移"
                :disabled="index === selectedActions.length - 1"
                @click.stop="moveAction(index, 'down')"
              >
                <ArrowDown :size="14" />
                <span class="button-symbol">↓</span>
              </button>
              <button class="tool-button icon-only danger" type="button" title="删除" @click.stop="handleDeleteAction(index)">
                <Trash2 :size="14" />
                <span class="button-symbol">×</span>
              </button>
            </span>
          </button>
        </div>
      </section>

      <!-- 右栏：动作与扇区详情 -->
      <section class="panel detail-panel" aria-label="详情">
        <div class="panel-heading compact">
          <div>
            <h2>详细配置</h2>
            <p>{{ selectedAction ? actionTypeLabel(selectedAction.type) : '未选择动作' }}</p>
          </div>
        </div>

        <div v-if="store.selectedSegmentIndex !== -1" class="field-group segment-name-group">
          <label for="segment-label">扇区显示名称</label>
          <input id="segment-label" :value="selectedSegment?.label || ''" @input="handleUpdateSegmentLabel" placeholder="例如：开发工具 / 常用网页" />
        </div>

        <div v-if="selectedAction" class="detail-form">
          <div class="field-row two-columns">
            <div class="field-group">
              <label for="action-name">动作名称</label>
              <input id="action-name" v-model="selectedAction.name" placeholder="动作名称" />
            </div>
            <div class="field-group">
              <label>动作图标</label>
              <div class="icon-picker-field">
                <button
                  class="icon-picker-trigger"
                  type="button"
                  :title="selectedIconColorBadge ? `图标颜色：${selectedIconColorBadge.text}` : undefined"
                  @click="isIconPickerOpen = true"
                >
                  <span class="icon-picker-preview">
                    <ActionIconHtml
                      :icon="selectedAction.icon"
                      :fallback-text="selectedAction.name.slice(0, 2)"
                      :size="20"
                    />
                  </span>
                  <span class="icon-picker-label">{{ getIconDisplayLabel(selectedAction.icon) }}</span>
                  <span class="icon-picker-badge">
                    <span
                      v-if="selectedIconColorBadge?.dotColor"
                      class="icon-color-dot"
                      :style="{ backgroundColor: selectedIconColorBadge.dotColor }"
                    />
                    <span>{{ selectedIconColorBadge && !selectedIconColorBadge.dotColor ? selectedIconColorBadge.text : '更换' }}</span>
                  </span>
                </button>
                <button
                  v-if="selectedAction.icon"
                  class="icon-button"
                  type="button"
                  title="清除图标"
                  @click="handleIconSelect('')"
                >
                  <X :size="14" />
                </button>
              </div>
            </div>
          </div>

          <div class="field-group">
            <label for="action-type">动作类型</label>
            <select id="action-type" :value="selectedAction.type" @change="handleTypeChange">
              <option value="ACTIVATE_OR_LAUNCH">启动或激活程序</option>
              <option value="OPEN_URL">打开网址 (URL)</option>
              <option value="OPEN_PATH">打开文件夹或文件路径</option>
              <option value="PASTE_TEXT">粘贴文本</option>
              <option value="PASTE_IMAGE">粘贴剪贴板图片</option>
              <option value="COMMAND">执行快捷键组合</option>
            </select>
          </div>

          <div v-if="selectedAction.type === 'OPEN_URL'" class="field-group">
            <label for="action-url">目标网址 (URL)</label>
            <input id="action-url" v-model="selectedAction.url" placeholder="https://example.com" />
          </div>

          <div v-if="selectedAction.type === 'OPEN_PATH' || selectedAction.type === 'ACTIVATE_OR_LAUNCH'" class="field-group">
            <label for="action-path">程序或路径</label>
            <div class="input-with-button">
              <input id="action-path" v-model="selectedAction.path" placeholder="C:\Program Files\..." />
              <button class="icon-button" type="button" title="浏览路径" @click="chooseActionPath">
                <FolderOpen :size="16" />
              </button>
            </div>
          </div>

          <div v-if="selectedAction.type === 'ACTIVATE_OR_LAUNCH'" class="field-group">
            <label for="action-process">进程名 (可选)</label>
            <input id="action-process" v-model="selectedAction.processName" placeholder="例如：Code.exe" />
          </div>

          <div v-if="selectedAction.type === 'PASTE_TEXT'" class="field-group">
            <label for="action-text">粘贴文本内容</label>
            <textarea id="action-text" v-model="selectedAction.text" rows="6" placeholder="输入要快速粘贴的常用文本内容..." />
          </div>

          <div v-if="selectedAction.type === 'PASTE_IMAGE'" class="field-group">
            <label>图片预览</label>
            <div class="image-preview">
              <img v-if="selectedAction.imageDataUrl" :src="selectedAction.imageDataUrl" alt="剪贴板图片预览" />
              <span v-else>未设置图片</span>
            </div>
          </div>

          <div v-if="selectedAction.type === 'ACTIVATE_OR_LAUNCH' || selectedAction.type === 'COMMAND'" class="field-group">
            <label>{{ selectedAction.type === 'ACTIVATE_OR_LAUNCH' ? '已运行时唤起快捷键' : '触发快捷键' }}</label>
            <div class="shortcut-recorder" :class="{ recording: isRecordingShortcut }">
              <code>{{ displayedShortcut }}</code>
              <button class="secondary-button" type="button" @click="startShortcutRecording">
                <Keyboard :size="15" />
                <span>{{ isRecordingShortcut ? '按下组合键...' : '录制快捷键' }}</span>
              </button>
              <button class="secondary-button" type="button" @click="isShortcutPickerOpen = true">
                <SlidersHorizontal :size="15" />
                <span>点选</span>
              </button>
              <button class="icon-button" type="button" title="清空快捷键" @click="clearShortcut">
                <RotateCcw :size="15" />
              </button>
            </div>
            <div v-if="!isRecordingShortcut && shortcutConflicts.length > 0" class="shortcut-conflicts-list">
              <div
                v-for="(conflict, idx) in shortcutConflicts"
                :key="`${conflict.kind}-${idx}`"
                class="shortcut-conflict-banner"
                :class="`level-${conflict.level}`"
                role="alert"
              >
                <AlertTriangle :size="14" class="conflict-icon" />
                <span class="conflict-message">{{ conflict.message }}</span>
              </div>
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
              <Trash2 :size="15" />
              <span>删除动作</span>
            </button>
          </footer>
        </div>

        <!-- 空态 3：未选择动作 -->
        <div v-else class="empty-state modern-empty-state">
          <div class="empty-icon-box">
            <MousePointerClick :size="30" class="empty-icon" />
          </div>
          <h3 class="empty-title">未选择动作</h3>
          <p class="empty-desc">从中间动作列表中点击选中一个动作进行编辑，或点击上方“添加动作”创建新动作。</p>
        </div>
      </section>
    </main>

    <!-- 删除轮盘确认模态弹窗 (Modern Light Modal) -->
    <Teleport to="body">
      <Transition name="modal-fade">
        <div
          v-if="isDeleteModalOpen"
          class="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-labelledby="modal-title"
          @click.self="closeDeleteModal"
        >
          <div class="modal-card">
            <header class="modal-header">
              <div class="modal-icon-badge danger">
                <AlertTriangle :size="20" />
              </div>
              <div class="modal-title-group">
                <h3 id="modal-title" class="modal-title">删除轮盘确认</h3>
                <p class="modal-subtitle">此操作将移除该轮盘及其所有配置</p>
              </div>
              <button class="modal-close-btn" type="button" title="关闭" @click="closeDeleteModal">
                <X :size="18" />
              </button>
            </header>

            <div class="modal-body">
              <p class="modal-desc">
                确定要彻底删除轮盘 <strong class="highlight-wheel-name">“{{ currentWheel?.name }}”</strong> 吗？
              </p>
              <div class="modal-warning-box">
                <AlertTriangle :size="16" class="flex-shrink-0" />
                <p>删除后该轮盘下所有 8 个扇区的动作配置将一并清除，且不可恢复。</p>
              </div>
            </div>

            <footer class="modal-footer">
              <button class="btn-modal-cancel" type="button" @click="closeDeleteModal">
                取消
              </button>
              <button class="btn-modal-confirm-delete" type="button" @click="confirmDeleteCurrentWheel">
                <Trash2 :size="15" />
                <span>确认删除</span>
              </button>
            </footer>
          </div>
        </div>
      </Transition>
    </Teleport>

    <IconPickerModal
      v-model:visible="isIconPickerOpen"
      :model-value="selectedAction?.icon"
      :action-path="selectedAction?.path"
      @select="handleIconSelect"
    />

    <ShortcutPickerModal
      v-model:visible="isShortcutPickerOpen"
      :model-value="selectedAction?.shortcut"
      :existing-shortcuts="otherActionShortcuts"
      @confirm="handleShortcutConfirm"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import {
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  CircleDot,
  Compass,
  FolderOpen,
  Keyboard,
  Layers,
  MousePointerClick,
  Plus,
  RotateCcw,
  Save,
  SlidersHorizontal,
  Trash2,
  X,
} from '@lucide/vue'
import ActionIconHtml from '../../../components/ActionIconHtml.vue'
import IconPickerModal from './IconPickerModal.vue'
import ShortcutPickerModal from './ShortcutPickerModal.vue'
import {
  getIconDisplayLabel,
  getIconResolvedHex,
  parseIconValue,
} from '../../../constants/iconLibrary'
import {
  checkShortcutConflicts,
  formatShortcut,
  normalizeShortcutOrder,
  type ShortcutActionRef,
} from '../../../constants/vkCodes'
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
const isIconPickerOpen = ref(false)
const isShortcutPickerOpen = ref(false)
let statusTimeout: ReturnType<typeof setTimeout> | null = null

const wheels = computed(() => store.menuConfig?.wheels ?? [])
const themePresets = computed<ThemePreset[]>(() => store.themeConfig?.themes ?? store.themeConfig?.presets ?? [])

const currentWheel = computed(() => {
  if (wheels.value.length === 0) return null
  const idx = store.currentWheelIndex
  return wheels.value[idx] ?? wheels.value[0] ?? null
})

const currentWheelTheme = computed(() => {
  const currentThemeId = currentWheel.value?.themeId || store.themeConfig?.defaultThemeId || store.themeConfig?.defaultPresetId
  return themePresets.value.find((preset) => preset.id === currentThemeId) ?? themePresets.value[0] ?? null
})

const selectedSegment = computed(() => {
  if (!currentWheel.value || store.selectedSegmentIndex === -1) return null
  return currentWheel.value.segments[store.selectedSegmentIndex] ?? null
})

const selectedActions = computed(() => {
  return selectedSegment.value?.items ?? []
})

const activeItemIndex = computed(() => {
  if (store.selectedSegmentIndex === -1) return -1
  return store.segmentSelection[store.selectedSegmentIndex] ?? 0
})
const selectedAction = computed(() => {
  if (activeItemIndex.value === -1 || !selectedActions.value[activeItemIndex.value]) return null
  return selectedActions.value[activeItemIndex.value]
})

// 解析当前动作图标的颜色模式，供图标选择器按钮展示极简色点/模式状态
const selectedIconColorBadge = computed<{ dotColor: string | null; text: string } | null>(() => {
  const icon = selectedAction.value?.icon
  const parsed = parseIconValue(icon)
  if (parsed.kind === 'brand' && parsed.colorMode === 'brand') {
    return {
      dotColor: getIconResolvedHex(icon) ?? parsed.brand.brandColor,
      text: '官方原色',
    }
  }
  if ((parsed.kind === 'brand' || parsed.kind === 'lucide') && parsed.colorMode === 'custom') {
    const customColor = getIconResolvedHex(icon) ?? parsed.customColor ?? null
    return {
      dotColor: customColor,
      text: customColor?.toUpperCase() || '自定义色',
    }
  }
  if ((parsed.kind === 'brand' || parsed.kind === 'lucide') && parsed.colorMode === 'theme') {
    return {
      dotColor: null,
      text: '随主题',
    }
  }
  return null
})

const displayedShortcut = computed(() => formatShortcut(selectedAction.value?.shortcut))

const otherActionShortcuts = computed<ShortcutActionRef[]>(() => {
  const wheelsList = store.menuConfig?.wheels ?? []
  const currentWheelIdx = wheelsList[store.currentWheelIndex] ? store.currentWheelIndex : 0
  const result: ShortcutActionRef[] = []

  wheelsList.forEach((wheel, wheelIdx) => {
    const wheelName = wheel.name || '轮盘'
    ;(wheel.segments ?? []).forEach((segment, segIdx) => {
      const segmentLabel = segment.label || `扇区${segIdx + 1}`
      ;(segment.items ?? []).forEach((action, itemIdx) => {
        if (
          wheelIdx === currentWheelIdx &&
          segIdx === store.selectedSegmentIndex &&
          itemIdx === activeItemIndex.value
        ) {
          return
        }
        if (
          (action.type === 'ACTIVATE_OR_LAUNCH' || action.type === 'COMMAND') &&
          Array.isArray(action.shortcut) &&
          action.shortcut.length > 0
        ) {
          result.push({
            wheelName,
            segmentLabel,
            actionName: action.name || '未命名动作',
            shortcut: action.shortcut,
          })
        }
      })
    })
  })

  return result
})

const shortcutConflicts = computed(() =>
  checkShortcutConflicts(selectedAction.value?.shortcut, otherActionShortcuts.value),
)

function actionTypeLabel(type: ActionType): string {
  const map: Record<ActionType, string> = {
    ACTIVATE_OR_LAUNCH: '启动或激活',
    OPEN_URL: '打开网址',
    OPEN_PATH: '打开路径',
    PASTE_TEXT: '粘贴文本',
    PASTE_IMAGE: '粘贴图片',
    COMMAND: '执行快捷键',
    CLIPBOARD_SAVE_SELECTION: '保存选中文本',
    CLIPBOARD_SAVE_CLIPBOARD: '保存剪贴板内容',
    CLIPBOARD_CLEAR_SLOT: '清空槽位',
  }
  return map[type] || type
}

function actionSummary(action: Action): string {
  switch (action.type) {
    case 'OPEN_URL':
      return action.url || '未设置网址'
    case 'OPEN_PATH':
      return action.path || '未设置路径'
    case 'ACTIVATE_OR_LAUNCH':
      return action.path ? (action.path.split(/[\\/]/).pop() ?? action.path) : '未设置程序'
    case 'PASTE_TEXT':
      return action.text ? (action.text.length > 20 ? `${action.text.slice(0, 20)}...` : action.text) : '空文本'
    case 'PASTE_IMAGE':
      return action.imageDataUrl ? '已设置图片' : '未设置图片'
    case 'COMMAND':
      return action.shortcut?.length ? '已设置快捷键' : '未设置快捷键'
    default:
      return ''
  }
}

function handleAddWheel() {
  addWheel()
}

// 模态弹窗控制
const isDeleteModalOpen = ref(false)

function handleDeleteCurrentWheel() {
  if (wheels.value.length <= 1) return
  isDeleteModalOpen.value = true
}

function closeDeleteModal() {
  isDeleteModalOpen.value = false
}

function confirmDeleteCurrentWheel() {
  deleteWheel(store.currentWheelIndex)
  closeDeleteModal()
}

function handleUpdateWheelName(e: Event) {
  const val = (e.target as HTMLInputElement).value
  updateWheelName(val)
}

function handleWheelThemeChange(e: Event) {
  const val = (e.target as HTMLSelectElement).value
  setWheelTheme(store.currentWheelIndex, val)
}

function handleUpdateSegmentLabel(e: Event) {
  const val = (e.target as HTMLInputElement).value
  updateSegmentLabel(store.selectedSegmentIndex, val)
}

function handleAddAction() {
  if (store.selectedSegmentIndex === -1) return
  addSegmentItem(store.selectedSegmentIndex)
}

function handleDeleteAction(index: number) {
  if (store.selectedSegmentIndex === -1 || index < 0) return
  deleteSegmentItem(store.selectedSegmentIndex, index)
}

function selectCurrentSegmentItem(index: number) {
  selectSegmentItem(store.selectedSegmentIndex, index)
}

function moveAction(index: number, direction: 'up' | 'down') {
  if (store.selectedSegmentIndex === -1) return
  moveSegmentItem(store.selectedSegmentIndex, index, direction)
}

function handleTypeChange(e: Event) {
  const val = (e.target as HTMLSelectElement).value as ActionType
  if (!selectedAction.value) return
  updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, {
    ...selectedAction.value,
    type: val,
  })
}

async function chooseActionPath() {
  const path = await window.electronAPI?.selectPath?.('both')
  if (path && selectedAction.value) {
    updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, {
      ...selectedAction.value,
      path,
    })
  }
}

function startShortcutRecording() {
  isRecordingShortcut.value = true
  recordingShortcut.value = []
  nextTick(() => {
    shortcutCaptureInput.value?.focus()
  })
}

function handleShortcutKeydown(e: KeyboardEvent) {
  e.preventDefault()
  e.stopPropagation()
  if (!recordingShortcut.value.includes(e.keyCode)) {
    recordingShortcut.value.push(e.keyCode)
  }
}

function handleIconSelect(icon: string) {
  if (!selectedAction.value) return
  updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, { icon })
}

function handleShortcutKeyup(e: KeyboardEvent) {
  e.preventDefault()
  e.stopPropagation()
  if (recordingShortcut.value.length > 0 && selectedAction.value) {
    updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, {
      ...selectedAction.value,
      shortcut: normalizeShortcutOrder(recordingShortcut.value),
    })
  }
  isRecordingShortcut.value = false
}

function handleShortcutConfirm(shortcut: number[]) {
  if (!selectedAction.value) return
  updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, {
    shortcut,
  })
}

function clearShortcut() {
  if (!selectedAction.value) return
  updateSegmentAction(store.selectedSegmentIndex, activeItemIndex.value, {
    ...selectedAction.value,
    shortcut: [],
  })
}

async function handleSave() {
  try {
    const res = await saveConfiguration()
    if (res.success) {
      saveStatus.value = '已成功保存配置！'
      isSuccess.value = true
    } else {
      saveStatus.value = `保存失败：${res.message || '未知错误'}`
      isSuccess.value = false
    }
  } catch (err) {
    saveStatus.value = `保存失败：${String(err)}`
    isSuccess.value = false
  }

  if (statusTimeout) clearTimeout(statusTimeout)
  statusTimeout = setTimeout(() => {
    saveStatus.value = ''
  }, 3000)
}

function getPreviewSectorPath(index: number) {
  const center = 60
  const outerR = 54
  const innerR = 25
  const segmentCount = currentWheel.value?.segments.length || 8
  const anglePerSegment = 360 / segmentCount
  const gap = 1.5
  const startDeg = index * anglePerSegment - 90 + gap
  const endDeg = (index + 1) * anglePerSegment - 90 - gap

  const toRad = (deg: number) => (deg * Math.PI) / 180
  const x1 = center + outerR * Math.cos(toRad(startDeg))
  const y1 = center + outerR * Math.sin(toRad(startDeg))
  const x2 = center + outerR * Math.cos(toRad(endDeg))
  const y2 = center + outerR * Math.sin(toRad(endDeg))
  const ix1 = center + innerR * Math.cos(toRad(endDeg))
  const iy1 = center + innerR * Math.sin(toRad(endDeg))
  const ix2 = center + innerR * Math.cos(toRad(startDeg))
  const iy2 = center + innerR * Math.sin(toRad(startDeg))

  const largeArc = endDeg - startDeg > 180 ? 1 : 0
  return `M ${x1} ${y1} A ${outerR} ${outerR} 0 ${largeArc} 1 ${x2} ${y2} L ${ix1} ${iy1} A ${innerR} ${innerR} 0 ${largeArc} 0 ${ix2} ${iy2} Z`
}
</script>

<style scoped>
.loading-container {
  display: grid;
  place-items: center;
  height: 100%;
  color: var(--text-muted);
}

.menu-workbench {
  display: flex;
  flex-direction: column;
  height: calc(100vh - 100px);
  min-height: 560px;
  color: var(--text-main);
  box-sizing: border-box;
}

/* 顶部工具栏 */
.workbench-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border-subtle);
  flex-shrink: 0;
}

.wheel-tabs {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  padding: 3px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-subtle);
  max-width: 60%;
  overflow-x: auto;
  user-select: none;
}

.wheel-tab {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 30px;
  padding: 0 12px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--text-muted);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: all 0.15s ease;
}

.wheel-tab:hover:not(.active) {
  color: var(--text-main);
  background: rgba(255, 255, 255, 0.5);
}

.wheel-tab.active {
  background: #ffffff;
  color: var(--primary);
  font-weight: 600;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

/* 三栏工作区网格 */
.editor-grid {
  display: grid;
  grid-template-columns: minmax(240px, 0.78fr) minmax(340px, 1.15fr) minmax(320px, 1fr);
  gap: 16px;
  flex: 1;
  min-height: 0;
  padding-top: 14px;
}

.panel {
  min-width: 0;
  min-height: 0;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  display: flex;
  flex-direction: column;
  box-shadow: var(--shadow-card);
  overflow: hidden;
}

.panel-heading {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border-light);
  flex-shrink: 0;
}

.panel-heading.compact {
  align-items: center;
}

.panel-heading h2 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
  line-height: 1.25;
}

.panel-heading p {
  margin: 2px 0 0;
  color: var(--text-muted);
  font-size: 12px;
}

.wheel-name-input {
  width: 120px;
  height: 30px;
  padding: 0 8px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  font-size: 12px;
}

.wheel-name-input:focus {
  outline: none;
  border-color: var(--primary);
}

.wheel-theme-picker {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 16px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-canvas);
  flex-shrink: 0;
}

.wheel-theme-picker label {
  color: var(--text-regular);
  font-size: 11px;
  font-weight: 600;
}

.theme-select-row {
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr);
  align-items: center;
  gap: 8px;
}

.theme-swatch {
  width: 20px;
  height: 20px;
  border: 1px solid var(--border-strong);
  border-radius: 50%;
  box-shadow: inset 0 0 0 2px rgba(255, 255, 255, 0.8);
}

.sector-list,
.action-list,
.detail-form {
  overflow-y: auto;
}

/* 左侧扇区列表 */
.sector-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 12px 14px;
  flex: 1;
}

.sector-row {
  display: grid;
  grid-template-columns: 26px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  min-height: 40px;
  padding: 0 10px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: #ffffff;
  color: var(--text-regular);
  cursor: pointer;
  text-align: left;
  transition: all 0.15s ease;
}

.sector-row:hover {
  background: var(--bg-hover);
  border-color: var(--border-strong);
}

.sector-row.active {
  border-color: var(--primary);
  background: var(--primary-light);
  color: var(--primary);
  box-shadow: 0 1px 3px rgba(37, 99, 235, 0.12);
}

.sector-index {
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  border-radius: 6px;
  background: var(--bg-subtle);
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 600;
}

.sector-row.active .sector-index {
  background: var(--primary);
  color: #ffffff;
}

.sector-name {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sector-row.active .sector-name {
  color: var(--primary);
  font-weight: 600;
}

.count-badge {
  min-width: 20px;
  height: 20px;
  padding: 0 6px;
  border-radius: 999px;
  background: var(--bg-subtle);
  color: var(--text-muted);
  font-size: 11px;
  font-weight: 600;
  line-height: 20px;
  text-align: center;
}

.sector-row.active .count-badge {
  background: #dbeafe;
  color: #1d4ed8;
}

.mini-preview {
  margin-top: auto;
  padding: 12px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-canvas);
  flex-shrink: 0;
}

.mini-preview svg {
  display: block;
  width: 120px;
  max-width: 100%;
  margin: 0 auto;
}

.mini-preview path {
  fill: #e2e8f0;
  stroke: #ffffff;
  stroke-width: 2;
  transition: fill 0.15s ease;
}

.mini-preview path.active {
  fill: var(--primary);
}

.mini-preview circle {
  fill: #ffffff;
  stroke: #cbd5e1;
  stroke-width: 2;
}

/* 中栏动作列表 */
.action-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 14px;
  flex: 1;
}

.action-row {
  display: grid;
  grid-template-columns: 36px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  min-height: 52px;
  padding: 8px 10px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: #ffffff;
  color: var(--text-regular);
  text-align: left;
  cursor: pointer;
  transition: all 0.15s ease;
}

.action-row:hover {
  background: var(--bg-hover);
  border-color: var(--border-strong);
}

.action-row.active {
  border-color: var(--primary);
  background: var(--primary-light);
  box-shadow: 0 1px 3px rgba(37, 99, 235, 0.1);
}

.action-icon {
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  color: var(--text-main);
  flex-shrink: 0;
  overflow: hidden;
}

.action-icon :deep(svg),
.action-icon :deep(img) {
  display: block;
}

/* 仅对文本/Emoji 兜底生效字体样式，避免影响内部彩色 SVG */
.action-icon :deep(.action-icon-text) {
  font-size: 17px;
  color: var(--text-main);
}

.action-row.active .action-icon {
  background: #ffffff;
  border-color: var(--primary-border);
}

.action-main {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.action-main strong {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.action-row.active .action-main strong {
  color: var(--primary);
}

.action-main small {
  color: var(--text-muted);
  font-size: 11.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.action-row.active .action-main small {
  color: var(--primary);
  opacity: 0.85;
}

.row-tools {
  display: flex;
  gap: 4px;
  opacity: 0.4;
  transition: opacity 0.15s ease;
}

.action-row:hover .row-tools,
.action-row.active .row-tools {
  opacity: 1;
}

/* 精美空态占位设计 */
.modern-empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 32px 24px;
  text-align: center;
  flex: 1;
}

.empty-icon-box {
  width: 56px;
  height: 56px;
  border-radius: 14px;
  background: var(--bg-subtle);
  border: 1px solid var(--border-subtle);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-muted);
  margin-bottom: 14px;
}

.empty-icon-dashed {
  border-style: dashed;
}

.empty-title {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
  color: var(--text-main);
}

.empty-desc {
  margin: 6px 0 0;
  font-size: 12px;
  color: var(--text-muted);
  max-width: 260px;
  line-height: 1.5;
}

.add-first-btn {
  margin-top: 16px;
}

/* 右栏详情面板 */
.detail-panel {
  padding-bottom: 14px;
}

.segment-name-group {
  padding: 10px 16px;
  background: var(--bg-canvas);
  border-bottom: 1px solid var(--border-light);
}

.detail-form {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 13px;
  flex: 1;
}

.field-row.two-columns {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(175px, 210px);
  gap: 12px;
}

.icon-picker-field {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.icon-picker-trigger {
  flex: 1;
  min-width: 0;
  height: 34px;
  padding: 0 8px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  color: var(--text-main);
  display: inline-flex;
  align-items: center;
  gap: 7px;
  overflow: hidden;
  cursor: pointer;
  transition: border-color 0.15s, background-color 0.15s;
}

.icon-picker-trigger:hover {
  border-color: var(--primary);
  background: var(--primary-light);
}

.icon-picker-preview {
  width: 22px;
  height: 22px;
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.icon-picker-preview :deep(svg),
.icon-picker-preview :deep(img) {
  display: block;
}

/* 仅对文本/Emoji 兜底生效字体样式，避免影响内部彩色 SVG */
.icon-picker-preview :deep(.action-icon-text) {
  font-size: 14px;
  color: var(--text-main);
}

.icon-picker-label {
  flex: 1;
  min-width: 0;
  text-align: left;
  font-size: 12px;
  font-weight: 500;
  color: var(--text-regular);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.icon-picker-badge {
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 6px;
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  color: var(--text-muted);
  font-size: 11px;
  font-weight: 500;
  white-space: nowrap;
}

.icon-color-dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 1px solid rgba(15, 23, 42, 0.2);
  box-sizing: border-box;
  flex-shrink: 0;
}

.icon-picker-trigger:hover .icon-picker-badge {
  background: #ffffff;
  color: var(--primary);
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.field-group label {
  color: var(--text-regular);
  font-size: 12px;
  font-weight: 600;
}

input,
select,
textarea {
  width: 100%;
  box-sizing: border-box;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  color: var(--text-main);
  font-family: inherit;
  font-size: 13px;
  transition: border-color 0.15s, box-shadow 0.15s;
}

input,
select {
  height: 34px;
  padding: 0 10px;
}

textarea {
  resize: vertical;
  min-height: 100px;
  padding: 8px 10px;
  line-height: 1.5;
}

input:focus,
select:focus,
textarea:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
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
  min-height: 36px;
  flex-wrap: wrap;
}

.shortcut-recorder code {
  flex: 1;
  min-width: 120px;
  padding: 8px 10px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  color: var(--text-regular);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 12px;
  font-weight: 600;
}

.shortcut-recorder.recording code {
  border-color: var(--primary);
  background: var(--primary-light);
  color: var(--primary);
}

.shortcut-conflicts-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 2px;
}

.shortcut-conflict-banner {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  padding: 7px 10px;
  border-radius: var(--radius-sm);
  border: 1px solid #fde68a;
  border-left: 3px solid #d97706;
  background: #fffbeb;
  color: #92400e;
  font-size: 12px;
  line-height: 1.45;
  min-width: 0;
}

.shortcut-conflict-banner.level-danger {
  border-color: #fecaca;
  border-left-color: #dc2626;
  background: #fef2f2;
  color: #991b1b;
}

.shortcut-conflict-banner.level-warning {
  border-color: #fde68a;
  border-left-color: #d97706;
  background: #fffbeb;
  color: #92400e;
}

.shortcut-conflict-banner.level-info {
  border-color: #bfdbfe;
  border-left-color: #2563eb;
  background: #eff6ff;
  color: #1e40af;
}

.shortcut-conflict-banner .conflict-icon {
  flex-shrink: 0;
  margin-top: 2px;
}

.shortcut-conflict-banner .conflict-message {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  word-break: break-word;
}

.image-preview {
  display: grid;
  place-items: center;
  min-height: 120px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-sm);
  background: var(--bg-canvas);
  color: var(--text-muted);
  font-size: 12px;
  overflow: hidden;
}

.image-preview img {
  display: block;
  max-width: 100%;
  max-height: 200px;
  object-fit: contain;
}

.shortcut-capture {
  position: fixed;
  width: 1px;
  height: 1px;
  opacity: 0;
  pointer-events: none;
}

/* 按钮通用体系 */
.primary-button,
.secondary-button,
.danger-button,
.icon-button,
.tool-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  transition: all 0.15s ease;
}

.primary-button {
  min-height: 32px;
  padding: 0 14px;
  border: 1px solid var(--primary);
  background: var(--primary);
  color: #ffffff;
  box-shadow: 0 1px 2px rgba(37, 99, 235, 0.2);
}

.primary-button:hover {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.primary-button.small {
  min-height: 28px;
  padding: 0 10px;
  font-size: 12px;
}

.secondary-button {
  min-height: 34px;
  padding: 0 12px;
  border: 1px solid var(--border-strong);
  background: #ffffff;
  color: var(--text-regular);
}

.secondary-button:hover {
  background: var(--bg-hover);
  border-color: var(--text-muted);
  color: var(--text-main);
}

.danger-button {
  min-height: 34px;
  padding: 0 14px;
  border: 1px solid var(--danger);
  background: #ffffff;
  color: var(--danger);
}

.danger-button:hover {
  background: var(--danger);
  color: #ffffff;
}

.icon-button {
  width: 32px;
  height: 32px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  color: var(--text-regular);
  flex-shrink: 0;
  padding: 0;
}

.icon-button:hover {
  border-color: var(--primary);
  color: var(--primary);
  background: var(--primary-light);
}

.icon-only svg {
  display: block;
}

.button-symbol {
  display: none;
}

.tool-button {
  width: 26px;
  height: 26px;
  border: 1px solid var(--border-subtle);
  background: #ffffff;
  color: var(--text-muted);
  padding: 0;
}

.tool-button:hover:not(:disabled) {
  border-color: var(--primary);
  color: var(--primary);
  background: var(--primary-light);
}

.tool-button.danger:hover:not(:disabled) {
  border-color: #fca5a5;
  color: var(--danger);
  background: #fef2f2;
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.btn-danger-outline {
  border: 1px solid #fecaca;
  background: #fef2f2;
  color: var(--danger);
}

.btn-danger-outline:hover:not(:disabled) {
  border-color: var(--danger);
  background: #fee2e2;
  color: #b91c1c;
}

.btn-danger-outline:disabled {
  border-color: var(--border-subtle);
  background: var(--bg-subtle);
  color: var(--text-subtle);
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

.detail-actions {
  display: flex;
  justify-content: flex-end;
  padding-top: 10px;
  border-top: 1px solid var(--border-light);
  margin-top: 4px;
}

@media (max-width: 1180px) {
  .menu-workbench {
    height: auto;
  }
  .editor-grid {
    grid-template-columns: 1fr;
  }
  .panel {
    min-height: 300px;
  }
}

/* ==================== 删除确认模态弹窗 (Modern Light Modal) ==================== */
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 99999;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(15, 23, 42, 0.45);
  backdrop-filter: blur(4px);
  padding: 20px;
}

.modal-card {
  width: 100%;
  max-width: 440px;
  background: #ffffff;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.1), 0 8px 10px -6px rgba(0, 0, 0, 0.1);
  color: var(--text-main);
  overflow: hidden;
  display: flex;
  flex-direction: column;
  animation: modalPopIn 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes modalPopIn {
  from {
    opacity: 0;
    transform: scale(0.96) translateY(-8px);
  }
  to {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}

.modal-header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 20px 14px;
  border-bottom: 1px solid var(--border-light);
  position: relative;
}

.modal-icon-badge {
  width: 36px;
  height: 36px;
  border-radius: var(--radius-md);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.modal-icon-badge.danger {
  background: #fee2e2;
  color: var(--danger);
  border: 1px solid #fecaca;
}

.modal-title-group {
  flex: 1;
  min-width: 0;
}

.modal-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
  line-height: 1.3;
}

.modal-subtitle {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--text-muted);
}

.modal-close-btn {
  width: 28px;
  height: 28px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: var(--text-muted);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.15s ease;
  padding: 0;
}

.modal-close-btn:hover {
  background: var(--bg-subtle);
  color: var(--text-main);
}

.modal-body {
  padding: 16px 20px;
  font-size: 13.5px;
  line-height: 1.5;
  color: var(--text-regular);
}

.modal-desc {
  margin: 0 0 12px;
}

.highlight-wheel-name {
  color: var(--primary);
  font-weight: 600;
  word-break: break-all;
}

.modal-warning-box {
  background: #fef2f2;
  border: 1px solid #fecaca;
  border-radius: var(--radius-md);
  padding: 10px 12px;
  font-size: 12px;
  color: #991b1b;
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.modal-warning-box p {
  margin: 0;
  line-height: 1.4;
}

.modal-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  padding: 12px 20px 16px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-canvas);
}

.btn-modal-cancel {
  min-height: 32px;
  padding: 0 14px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  color: var(--text-regular);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
}

.btn-modal-cancel:hover {
  background: var(--bg-hover);
  color: var(--text-main);
}

.btn-modal-confirm-delete {
  min-height: 32px;
  padding: 0 15px;
  border: 1px solid var(--danger);
  border-radius: var(--radius-sm);
  background: var(--danger);
  color: #ffffff;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  transition: all 0.15s ease;
  box-shadow: 0 1px 3px rgba(220, 38, 38, 0.25);
}

.btn-modal-confirm-delete:hover {
  background: #b91c1c;
  border-color: #b91c1c;
}

/* Modal Transition */
.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity 0.2s ease;
}

.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}
</style>
