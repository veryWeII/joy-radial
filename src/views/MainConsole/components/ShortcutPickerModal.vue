<template>
  <Teleport to="body">
    <Transition name="modal-fade">
      <div
        v-if="visible"
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-labelledby="shortcut-picker-title"
        @click.self="close"
      >
        <div class="shortcut-modal-card">
          <header class="shortcut-modal-header">
            <div class="shortcut-title-wrap">
              <div class="shortcut-badge">
                <Keyboard :size="18" />
              </div>
              <div>
                <h3 id="shortcut-picker-title" class="shortcut-modal-title">点选快捷键</h3>
                <p class="shortcut-modal-subtitle">可选修饰键并点击任意主键，支持单键与多修饰键组合</p>
              </div>
            </div>
            <button class="modal-close-btn" type="button" title="关闭" @click="close">
              <X :size="18" />
            </button>
          </header>

          <div class="shortcut-preview-bar">
            <div class="preview-code-box">
              <span class="preview-label">当前组合</span>
              <code class="preview-code">{{ formatShortcut(previewCodes) }}</code>
            </div>
            <button
              class="btn-clear-shortcut"
              type="button"
              :disabled="selectedModifiers.length === 0 && selectedMainKey === null"
              @click="clearSelection"
            >
              <RotateCcw :size="14" />
              <span>清空</span>
            </button>
          </div>

          <div v-if="conflictWarnings.length > 0" class="conflict-warnings-bar">
            <div
              v-for="(item, index) in conflictWarnings"
              :key="`${item.kind}-${index}`"
              class="conflict-item"
              :class="`level-${item.level}`"
            >
              <AlertTriangle :size="15" class="conflict-icon" />
              <span class="conflict-message">{{ item.message }}</span>
            </div>
          </div>

          <div class="shortcut-modal-body">
            <!-- 修饰键多选栏 -->
            <section class="modifier-section">
              <div class="section-label">修饰键（可多选或留空）</div>
              <div class="modifier-grid">
                <button
                  v-for="mod in modifierOptions"
                  :key="mod.vk"
                  class="modifier-btn"
                  :class="{ active: selectedModifiers.includes(mod.vk) }"
                  type="button"
                  @click="toggleModifier(mod.vk)"
                >
                  {{ mod.label }}
                </button>
              </div>
            </section>

            <!-- 主键搜索 -->
            <div class="search-box">
              <Search :size="15" class="search-icon" />
              <input
                v-model="searchQuery"
                type="search"
                placeholder="搜索主键（如 F12、Enter、PrintScreen、Play/Pause、音量、截图）..."
              />
            </div>

            <!-- 分组主键面板 -->
            <div v-if="filteredGroups.length > 0" class="groups-container">
              <section
                v-for="group in filteredGroups"
                :key="group.id"
                class="key-group"
              >
                <button
                  class="group-header-btn"
                  type="button"
                  @click="toggleGroup(group.id)"
                >
                  <ChevronDown
                    :size="15"
                    class="group-chevron"
                    :class="{ collapsed: !isGroupExpanded(group.id) }"
                  />
                  <span class="group-title">{{ group.label }}</span>
                  <span class="group-count">{{ group.keys.length }}</span>
                </button>

                <div v-show="isGroupExpanded(group.id)" class="key-grid">
                  <button
                    v-for="entry in group.keys"
                    :key="entry.vk"
                    class="key-btn"
                    :class="{ active: selectedMainKey === entry.vk }"
                    type="button"
                    @click="selectMainKey(entry.vk)"
                  >
                    {{ entry.label }}
                  </button>
                </div>
              </section>
            </div>
            <div v-else class="empty-search-state">未找到匹配的按键</div>
          </div>

          <footer class="shortcut-modal-footer">
            <span v-if="needsMainKeyHint" class="footer-hint">请至少选择一个主键</span>
            <span v-else class="footer-hint muted">
              {{ previewCodes.length === 0 ? '确认后将清空快捷键' : '可点击「应用快捷键」保存' }}
            </span>
            <div class="footer-actions">
              <button class="btn-modal-cancel" type="button" @click="close">取消</button>
              <button
                class="btn-modal-confirm"
                type="button"
                :disabled="needsMainKeyHint"
                @click="confirmSelection"
              >
                应用快捷键
              </button>
            </div>
          </footer>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertTriangle, ChevronDown, Keyboard, RotateCcw, Search, X } from '@lucide/vue'
import {
  MODIFIER_VKS,
  SHORTCUT_KEY_GROUPS,
  checkShortcutConflicts,
  formatShortcut,
  formatVkCode,
  normalizeShortcutOrder,
  type ShortcutActionRef,
} from '../../../constants/vkCodes'

const props = withDefaults(
  defineProps<{
    visible: boolean
    modelValue?: number[]
    existingShortcuts?: ShortcutActionRef[]
  }>(),
  {
    existingShortcuts: () => [],
  },
)

const emit = defineEmits<{
  'update:visible': [value: boolean]
  confirm: [shortcut: number[]]
}>()

const modifierSet = new Set<number>(MODIFIER_VKS)
const modifierOptions = MODIFIER_VKS.map((vk) => ({ vk, label: formatVkCode(vk) }))
const mainKeyGroups = SHORTCUT_KEY_GROUPS.filter((group) => group.id !== 'modifiers')

const selectedModifiers = ref<number[]>([])
const selectedMainKey = ref<number | null>(null)
const searchQuery = ref('')
const expandedGroups = ref<Record<string, boolean>>({})

function initFromModelValue() {
  const source = Array.isArray(props.modelValue) ? props.modelValue : []
  const modList: number[] = []
  let mainKey: number | null = null

  for (const code of source) {
    if (modifierSet.has(code)) {
      if (!modList.includes(code)) {
        modList.push(code)
      }
    } else if (mainKey === null) {
      mainKey = code
    }
  }

  selectedModifiers.value = modList
  selectedMainKey.value = mainKey
  searchQuery.value = ''

  const initialExpanded: Record<string, boolean> = {}
  for (const group of mainKeyGroups) {
    initialExpanded[group.id] = !group.collapsedByDefault
  }
  expandedGroups.value = initialExpanded
}

watch(
  () => props.visible,
  (isVisible) => {
    if (isVisible) {
      initFromModelValue()
    }
  },
  { immediate: true },
)

const filteredGroups = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return mainKeyGroups

  return mainKeyGroups
    .map((group) => ({
      ...group,
      keys: group.keys.filter(
        (entry) =>
          entry.label.toLowerCase().includes(q) ||
          entry.keywords.some((kw) => kw.toLowerCase().includes(q)),
      ),
    }))
    .filter((group) => group.keys.length > 0)
})

const previewCodes = computed(() => {
  const raw = [...selectedModifiers.value]
  if (selectedMainKey.value !== null) {
    raw.push(selectedMainKey.value)
  }
  return normalizeShortcutOrder(raw)
})

const conflictWarnings = computed(() =>
  checkShortcutConflicts(previewCodes.value, props.existingShortcuts ?? []),
)

const needsMainKeyHint = computed(
  () => selectedModifiers.value.length > 0 && selectedMainKey.value === null,
)

function isGroupExpanded(groupId: string): boolean {
  if (searchQuery.value.trim()) return true
  return expandedGroups.value[groupId] ?? true
}

function toggleGroup(groupId: string) {
  if (searchQuery.value.trim()) return
  expandedGroups.value = {
    ...expandedGroups.value,
    [groupId]: !isGroupExpanded(groupId),
  }
}

function toggleModifier(vk: number) {
  if (selectedModifiers.value.includes(vk)) {
    selectedModifiers.value = selectedModifiers.value.filter((item) => item !== vk)
  } else {
    selectedModifiers.value = [...selectedModifiers.value, vk]
  }
}

function selectMainKey(vk: number) {
  selectedMainKey.value = selectedMainKey.value === vk ? null : vk
}

function clearSelection() {
  selectedModifiers.value = []
  selectedMainKey.value = null
}

function close() {
  emit('update:visible', false)
}

function confirmSelection() {
  if (needsMainKeyHint.value) return
  if (selectedModifiers.value.length === 0 && selectedMainKey.value === null) {
    emit('confirm', [])
    close()
    return
  }
  emit('confirm', normalizeShortcutOrder(previewCodes.value))
  close()
}
</script>

<style scoped>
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

.shortcut-modal-card {
  width: 100%;
  max-width: 680px;
  max-height: min(86vh, 700px);
  background: var(--bg-card);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
  color: var(--text-main);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  animation: shortcutModalPop 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes shortcutModalPop {
  from {
    opacity: 0;
    transform: scale(0.96) translateY(-8px);
  }
  to {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}

.shortcut-modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 18px;
  border-bottom: 1px solid var(--border-subtle);
}

.shortcut-title-wrap {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.shortcut-badge {
  width: 36px;
  height: 36px;
  border-radius: var(--radius-md);
  background: var(--primary-light);
  border: 1px solid var(--primary-border);
  color: var(--primary);
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.shortcut-modal-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
}

.shortcut-modal-subtitle {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--text-muted);
}

.modal-close-btn {
  width: 30px;
  height: 30px;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-muted);
  display: grid;
  place-items: center;
  padding: 0;
  cursor: pointer;
}

.modal-close-btn:hover {
  background: var(--bg-subtle);
  color: var(--text-main);
}

.shortcut-preview-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 18px;
  background: var(--bg-canvas);
  border-bottom: 1px solid var(--border-subtle);
}

.preview-code-box {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
  flex: 1;
}

.preview-label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-muted);
  flex-shrink: 0;
}

.preview-code {
  flex: 1;
  min-width: 0;
  padding: 7px 12px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--primary);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 13px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.btn-clear-shortcut {
  height: 32px;
  padding: 0 11px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-regular);
  font-size: 12px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  cursor: pointer;
  flex-shrink: 0;
}

.btn-clear-shortcut:hover:not(:disabled) {
  border-color: var(--primary);
  color: var(--primary);
  background: var(--primary-light);
}

.btn-clear-shortcut:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.conflict-warnings-bar {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px 18px;
  background: var(--bg-canvas);
  border-bottom: 1px solid var(--border-subtle);
}

.conflict-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
  border: 1px solid var(--border-subtle);
  background: var(--bg-subtle);
  color: var(--text-regular);
  font-size: 12px;
  line-height: 1.45;
}

.conflict-item.level-danger {
  background: rgba(220, 38, 38, 0.08);
  border: 1px solid rgba(220, 38, 38, 0.25);
  color: #b91c1c;
}

.conflict-item.level-warning {
  background: rgba(245, 158, 11, 0.1);
  border: 1px solid rgba(245, 158, 11, 0.3);
  color: #b45309;
}

.conflict-icon {
  flex-shrink: 0;
  margin-top: 1px;
}

.conflict-message {
  min-width: 0;
  word-break: break-word;
}

.shortcut-modal-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 16px 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.modifier-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.section-label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-regular);
}

.modifier-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
}

.modifier-btn {
  height: 36px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.modifier-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
  background: var(--primary-light);
}

.modifier-btn.active {
  border-color: var(--primary);
  background: var(--primary);
  color: #ffffff;
  box-shadow: var(--shadow-sm);
}

.search-box {
  position: relative;
  display: flex;
  align-items: center;
}

.search-icon {
  position: absolute;
  left: 10px;
  color: var(--text-muted);
  pointer-events: none;
}

.search-box input {
  width: 100%;
  height: 34px;
  padding: 0 12px 0 32px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-main);
  font-size: 13px;
}

.search-box input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.groups-container {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.key-group {
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  overflow: hidden;
}

.group-header-btn {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 9px 12px;
  border: none;
  border-radius: 0;
  background: var(--bg-subtle);
  color: var(--text-main);
  font-size: 12px;
  font-weight: 600;
  text-align: left;
  cursor: pointer;
}

.group-header-btn:hover {
  background: var(--bg-active);
}

.group-chevron {
  color: var(--text-muted);
  transition: transform 0.15s ease;
  flex-shrink: 0;
}

.group-chevron.collapsed {
  transform: rotate(-90deg);
}

.group-title {
  flex: 1;
}

.group-count {
  font-size: 11px;
  color: var(--text-muted);
  font-weight: 500;
}

.key-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 10px 12px;
  background: var(--bg-card);
}

.key-btn {
  min-width: 44px;
  height: 30px;
  padding: 0 10px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-sm);
  background: var(--bg-canvas);
  color: var(--text-main);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
}

.key-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
  background: var(--primary-light);
}

.key-btn.active {
  border-color: var(--primary);
  background: var(--primary);
  color: #ffffff;
  font-weight: 600;
}

.empty-search-state {
  padding: 28px 16px;
  text-align: center;
  color: var(--text-muted);
  font-size: 13px;
}

.shortcut-modal-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 18px 14px;
  border-top: 1px solid var(--border-subtle);
  background: var(--bg-canvas);
}

.footer-hint {
  font-size: 12px;
  font-weight: 600;
  color: var(--danger);
}

.footer-hint.muted {
  font-weight: 400;
  color: var(--text-muted);
}

.footer-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.btn-modal-cancel {
  height: 32px;
  padding: 0 14px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-regular);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
}

.btn-modal-cancel:hover {
  background: var(--bg-hover);
  color: var(--text-main);
}

.btn-modal-confirm {
  height: 32px;
  padding: 0 16px;
  border: 1px solid var(--primary);
  border-radius: var(--radius-sm);
  background: var(--primary);
  color: #ffffff;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.btn-modal-confirm:hover:not(:disabled) {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.btn-modal-confirm:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity 0.2s ease;
}

.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}
</style>
