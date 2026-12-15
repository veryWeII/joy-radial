<template>
  <div class="break-guard-settings">
    <section class="panel">
      <div class="panel-heading">
        <div class="panel-icon-wrap">
          <Timer :size="18" />
        </div>
        <div class="heading-copy">
          <h3>久坐提醒</h3>
          <p>连续工作达到阈值后以四周渐进幕帘与顶部可拖拽卡片提醒起身休息，离座后自动解除。</p>
        </div>
        <span
          v-if="saveBadge"
          class="save-pill"
          :class="{ error: saveError, saving: isSaving }"
        >
          {{ saveBadge }}
        </span>
      </div>

      <!-- 总开关（默认关闭） -->
      <label class="setting-row">
        <span class="setting-copy">
          <strong>启用久坐提醒</strong>
          <small>默认关闭。开启后将在后台持续统计键鼠活动与离座空闲时长，所有参数修改即时生效。</small>
        </span>
        <input
          type="checkbox"
          :checked="config.enabled"
          @change="handleToggleEnabled(($event.target as HTMLInputElement).checked)"
        />
      </label>

      <!-- 实时状态条 -->
      <div class="status-strip">
        <div class="status-metrics">
          <div class="metric-item">
            <span class="metric-label">当前状态</span>
            <strong class="phase-badge" :class="phaseClass">{{ phaseLabel }}</strong>
          </div>
          <div class="metric-item">
            <span class="metric-label">已工作</span>
            <strong class="metric-value">{{ formatDuration(status.workedSeconds) }}</strong>
          </div>
          <div class="metric-item">
            <span class="metric-label">已空闲</span>
            <strong class="metric-value">{{ formatDuration(displayedIdleSeconds) }}</strong>
          </div>
        </div>

        <div class="status-actions">
          <button
            v-if="config.enabled"
            type="button"
            class="secondary-button"
            :disabled="actionBusy"
            @click="handleTogglePause"
          >
            <Play v-if="isManualPaused" :size="14" />
            <Pause v-else :size="14" />
            <span>{{ isManualPaused ? '继续计时' : '暂停提醒' }}</span>
          </button>
          <button
            v-if="config.enabled"
            type="button"
            class="secondary-button"
            :disabled="actionBusy"
            @click="handleReset"
          >
            <RotateCcw :size="14" />
            <span>重置计时</span>
          </button>
          <button
            type="button"
            class="primary-button"
            :disabled="actionBusy"
            @click="handlePreview"
          >
            <Eye :size="14" />
            <span>预览幕帘与弹窗</span>
          </button>
        </div>
      </div>
    </section>

    <section class="panel">
      <div class="panel-heading">
        <div class="panel-icon-wrap">
          <Clock :size="18" />
        </div>
        <div class="heading-copy">
          <h3>计时与提醒参数</h3>
          <p>调节连续工作阈值、空闲暂停/回退机制、延后配额以及幕帘视觉压迫感。</p>
        </div>
      </div>

      <!-- 连续工作分钟 -->
      <div class="range-setting">
        <div class="range-copy">
          <div>
            <strong>连续工作分钟</strong>
            <small>累计工作达到此时长后触发休息提醒与四周幕帘。</small>
          </div>
          <div class="number-unit-group">
            <input
              type="number"
              class="number-input"
              min="1"
              max="480"
              step="1"
              :value="drafts.workMinutes"
              @focus="onNumberFocus('workMinutes')"
              @input="onNumberInput('workMinutes', $event)"
              @blur="commitNumberField('workMinutes', 1, 480, $event)"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
            <span class="unit-text">分钟</span>
          </div>
        </div>
        <input
          type="range"
          min="1"
          max="480"
          step="1"
          :value="config.workMinutes"
          @input="updateRangeField('workMinutes', ($event.target as HTMLInputElement).value, 1, 480)"
        />
        <div class="range-labels">
          <span>1 分钟</span>
          <span>当前 {{ config.workMinutes }} 分钟</span>
          <span>480 分钟</span>
        </div>
      </div>

      <!-- 提前预警秒数 -->
      <div class="range-setting border-top">
        <div class="range-copy">
          <div>
            <strong>提前预警秒数</strong>
            <small>在正式到期前提前给出 HUD 收尾提醒（设为 0 则关闭提前预警）。</small>
          </div>
          <div class="number-unit-group">
            <input
              type="number"
              class="number-input"
              min="0"
              :max="maxWarningSeconds"
              step="5"
              :value="drafts.warningSeconds"
              @focus="onNumberFocus('warningSeconds')"
              @input="onNumberInput('warningSeconds', $event)"
              @blur="commitNumberField('warningSeconds', 0, maxWarningSeconds, $event)"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
            <span class="unit-text">秒</span>
          </div>
        </div>
        <input
          type="range"
          min="0"
          :max="maxWarningSeconds"
          step="5"
          :value="config.warningSeconds"
          @input="updateRangeField('warningSeconds', ($event.target as HTMLInputElement).value, 0, maxWarningSeconds)"
        />
        <div class="range-labels">
          <span>0 秒</span>
          <span>当前 {{ config.warningSeconds }} 秒</span>
          <span>{{ maxWarningSeconds }} 秒</span>
        </div>
      </div>

      <!-- 离座判定与回退 -->
      <div class="param-grid border-top">
        <label class="param-card">
          <div class="param-copy">
            <strong>无操作暂停秒数</strong>
            <small>键鼠无操作超过该秒数后暂停累计工作时间。</small>
          </div>
          <div class="number-unit-group">
            <input
              type="number"
              class="number-input"
              min="1"
              max="600"
              step="5"
              :value="drafts.pauseIdleSeconds"
              @focus="onNumberFocus('pauseIdleSeconds')"
              @input="onNumberInput('pauseIdleSeconds', $event)"
              @blur="commitNumberField('pauseIdleSeconds', 1, 600, $event)"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
            <span class="unit-text">秒</span>
          </div>
        </label>

        <label class="param-card">
          <div class="param-copy">
            <strong>空闲回退阈值秒数</strong>
            <small>连续无操作达到该秒数后，开始每秒回退已累计工作时间（不小于无操作暂停秒数）。</small>
          </div>
          <div class="number-unit-group">
            <input
              type="number"
              class="number-input"
              :min="config.pauseIdleSeconds"
              max="1800"
              step="5"
              :value="drafts.rollbackIdleSeconds"
              @focus="onNumberFocus('rollbackIdleSeconds')"
              @input="onNumberInput('rollbackIdleSeconds', $event)"
              @blur="commitNumberField('rollbackIdleSeconds', config.pauseIdleSeconds, 1800, $event)"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
            <span class="unit-text">秒</span>
          </div>
        </label>

        <label class="param-card">
          <div class="param-copy">
            <strong>离座解除秒数</strong>
            <small>提醒期间连续无操作达到此秒数即判定已离座休息，自动解除提醒。</small>
          </div>
          <div class="number-unit-group">
            <input
              type="number"
              class="number-input"
              min="1"
              max="1800"
              step="5"
              :value="drafts.breakReleaseSeconds"
              @focus="onNumberFocus('breakReleaseSeconds')"
              @input="onNumberInput('breakReleaseSeconds', $event)"
              @blur="commitNumberField('breakReleaseSeconds', 1, 1800, $event)"
              @keydown.enter="($event.target as HTMLInputElement).blur()"
            />
            <span class="unit-text">秒</span>
          </div>
        </label>

        <div class="param-card">
          <div class="param-copy">
            <strong>延后分钟与次数</strong>
            <small>每次点击「延后」推迟的时长以及单轮允许延后的最大次数。</small>
          </div>
          <div class="dual-number-inputs">
            <div class="number-unit-group">
              <input
                type="number"
                class="number-input compact"
                min="1"
                max="30"
                step="1"
                :value="drafts.snoozeMinutes"
                @focus="onNumberFocus('snoozeMinutes')"
                @input="onNumberInput('snoozeMinutes', $event)"
                @blur="commitNumberField('snoozeMinutes', 1, 30, $event)"
                @keydown.enter="($event.target as HTMLInputElement).blur()"
              />
              <span class="unit-text">分</span>
            </div>
            <div class="number-unit-group">
              <input
                type="number"
                class="number-input compact"
                min="0"
                max="10"
                step="1"
                :value="drafts.maxSnoozeCount"
                @focus="onNumberFocus('maxSnoozeCount')"
                @input="onNumberInput('maxSnoozeCount', $event)"
                @blur="commitNumberField('maxSnoozeCount', 0, 10, $event)"
                @keydown.enter="($event.target as HTMLInputElement).blur()"
              />
              <span class="unit-text">次</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 幕帘压迫强度滑块 -->
      <div class="range-setting border-top">
        <div class="range-copy">
          <div>
            <strong>幕帘压迫强度</strong>
            <small>调节四周暗角深度与呼吸警示光晕强度，中央输入区域始终保持透明清晰。</small>
          </div>
          <span class="intensity-badge">{{ Math.round(config.curtainIntensity * 100) }}%</span>
        </div>
        <input
          type="range"
          min="0.1"
          max="1"
          step="0.05"
          :value="config.curtainIntensity"
          @input="updateIntensityField(($event.target as HTMLInputElement).value)"
        />
        <div class="range-labels">
          <span>10%（柔和）</span>
          <span>55%（适中）</span>
          <span>100%（强烈）</span>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { Clock, Eye, Pause, Play, RotateCcw, Timer } from '@lucide/vue'
import {
  DEFAULT_BREAK_GUARD_CONFIG,
  DEFAULT_BREAK_GUARD_STATUS,
  clampNumber,
  formatDuration,
  getBreakGuardPhaseLabel,
  isBreakGuardManualPaused,
  normalizeBreakGuardPhase,
  type BreakGuardConfig,
  type BreakGuardStatus,
} from './types'

type NumberFieldKey =
  | 'workMinutes'
  | 'warningSeconds'
  | 'pauseIdleSeconds'
  | 'rollbackIdleSeconds'
  | 'breakReleaseSeconds'
  | 'snoozeMinutes'
  | 'maxSnoozeCount'

const NUMBER_FIELD_KEYS: NumberFieldKey[] = [
  'workMinutes',
  'warningSeconds',
  'pauseIdleSeconds',
  'rollbackIdleSeconds',
  'breakReleaseSeconds',
  'snoozeMinutes',
  'maxSnoozeCount',
]

const config = ref<BreakGuardConfig>({ ...DEFAULT_BREAK_GUARD_CONFIG })
const status = ref<BreakGuardStatus>({ ...DEFAULT_BREAK_GUARD_STATUS })
const drafts = reactive<Record<NumberFieldKey, string>>({
  workMinutes: String(DEFAULT_BREAK_GUARD_CONFIG.workMinutes),
  warningSeconds: String(DEFAULT_BREAK_GUARD_CONFIG.warningSeconds),
  pauseIdleSeconds: String(DEFAULT_BREAK_GUARD_CONFIG.pauseIdleSeconds),
  rollbackIdleSeconds: String(DEFAULT_BREAK_GUARD_CONFIG.rollbackIdleSeconds),
  breakReleaseSeconds: String(DEFAULT_BREAK_GUARD_CONFIG.breakReleaseSeconds),
  snoozeMinutes: String(DEFAULT_BREAK_GUARD_CONFIG.snoozeMinutes),
  maxSnoozeCount: String(DEFAULT_BREAK_GUARD_CONFIG.maxSnoozeCount),
})
const editingField = ref<NumberFieldKey | null>(null)
const isSaving = ref(false)
const saveError = ref(false)
const saveBadge = ref('')
const actionBusy = ref(false)

let unlistenFn: UnlistenFn | null = null
let saveDebounceTimer: ReturnType<typeof setTimeout> | null = null
let badgeClearTimer: ReturnType<typeof setTimeout> | null = null
let isMounted = true

const normalizedPhase = computed(() => normalizeBreakGuardPhase(status.value.phase))

const isManualPaused = computed(() => isBreakGuardManualPaused(status.value.phase))

const maxWarningSeconds = computed(() => Math.min(600, Math.max(0, config.value.workMinutes * 60)))

const phaseLabel = computed(() => {
  return getBreakGuardPhaseLabel(status.value.phase, status.value.warningSentForCycle)
})

const phaseClass = computed(() => {
  if (!status.value.enabled || normalizedPhase.value === 'disabled') return 'muted'
  if (
    isManualPaused.value ||
    normalizedPhase.value === 'paused' ||
    normalizedPhase.value === 'rolling_back'
  ) {
    return 'neutral'
  }
  if (normalizedPhase.value === 'break_required') return 'danger'
  if (
    normalizedPhase.value === 'snoozed' ||
    (normalizedPhase.value === 'working' && status.value.warningSentForCycle)
  ) {
    return 'warning'
  }
  return 'active'
})

const displayedIdleSeconds = computed(() => {
  if (normalizedPhase.value === 'break_required' && status.value.breakIdleSeconds > 0) {
    return status.value.breakIdleSeconds
  }
  return status.value.idleSeconds
})

function sanitizeLocalConfig() {
  config.value.workMinutes = clampNumber(Math.round(config.value.workMinutes), 1, 480)
  config.value.warningSeconds = clampNumber(
    Math.round(config.value.warningSeconds),
    0,
    config.value.workMinutes * 60,
  )
  config.value.pauseIdleSeconds = Math.max(1, Math.round(config.value.pauseIdleSeconds))
  config.value.rollbackIdleSeconds = Math.max(
    config.value.pauseIdleSeconds,
    Math.round(config.value.rollbackIdleSeconds),
  )
  config.value.breakReleaseSeconds = Math.max(1, Math.round(config.value.breakReleaseSeconds))
  config.value.snoozeMinutes = Math.max(1, Math.round(config.value.snoozeMinutes))
  config.value.maxSnoozeCount = clampNumber(Math.round(config.value.maxSnoozeCount), 0, 10)
  config.value.curtainIntensity = Number(clampNumber(config.value.curtainIntensity, 0, 1).toFixed(2))
}

function setSaveFeedback(text: string, isError: boolean) {
  saveBadge.value = text
  saveError.value = isError
  if (badgeClearTimer) {
    clearTimeout(badgeClearTimer)
    badgeClearTimer = null
  }
  if (!isError) {
    badgeClearTimer = setTimeout(() => {
      saveBadge.value = ''
    }, 2200)
  }
}

function syncDraftsFromConfig(forceAll = false) {
  for (const key of NUMBER_FIELD_KEYS) {
    if (forceAll || editingField.value !== key) {
      drafts[key] = String(config.value[key])
    }
  }
}

async function persistConfigNow() {
  sanitizeLocalConfig()
  syncDraftsFromConfig()
  isSaving.value = true
  try {
    const next = await invoke<BreakGuardStatus>('save_break_guard_config', {
      config: { ...config.value },
    })
    if (isMounted && next && typeof next === 'object' && 'phase' in next) {
      status.value = { ...DEFAULT_BREAK_GUARD_STATUS, ...next }
    }
    setSaveFeedback('已即时保存', false)
  } catch (error) {
    console.error('[BreakGuardSettings] Failed to save config:', error)
    setSaveFeedback(`保存失败：${String(error)}`, true)
  } finally {
    isSaving.value = false
  }
}

function schedulePersistConfig(immediate: boolean) {
  if (saveDebounceTimer) {
    clearTimeout(saveDebounceTimer)
    saveDebounceTimer = null
  }
  if (immediate) {
    void persistConfigNow()
    return
  }
  saveDebounceTimer = setTimeout(() => {
    saveDebounceTimer = null
    void persistConfigNow()
  }, 150)
}

function handleToggleEnabled(checked: boolean) {
  config.value.enabled = checked
  schedulePersistConfig(true)
}

function applyFieldValue(key: NumberFieldKey, value: number) {
  config.value[key] = value
  sanitizeLocalConfig()
  syncDraftsFromConfig()
}

function onNumberFocus(key: NumberFieldKey) {
  editingField.value = key
}

function onNumberInput(key: NumberFieldKey, event: Event) {
  editingField.value = key
  drafts[key] = (event.target as HTMLInputElement).value
}

function commitNumberField(
  key: NumberFieldKey,
  min: number,
  max: number,
  event?: FocusEvent,
) {
  if (editingField.value === key) {
    editingField.value = null
  }
  const raw = drafts[key].trim()
  if (raw === '') {
    drafts[key] = String(config.value[key])
    if (event?.target instanceof HTMLInputElement) {
      event.target.value = drafts[key]
    }
    return
  }
  const parsed = Number(raw)
  if (!Number.isFinite(parsed)) {
    drafts[key] = String(config.value[key])
    if (event?.target instanceof HTMLInputElement) {
      event.target.value = drafts[key]
    }
    return
  }
  const prevValue = config.value[key]
  applyFieldValue(key, clampNumber(Math.round(parsed), min, max))
  if (event?.target instanceof HTMLInputElement) {
    event.target.value = drafts[key]
  }
  if (config.value[key] !== prevValue) {
    schedulePersistConfig(true)
  }
}

function updateRangeField(key: NumberFieldKey, raw: string, min: number, max: number) {
  const parsed = Math.round(Number(raw))
  applyFieldValue(key, clampNumber(parsed, min, max))
  schedulePersistConfig(false)
}

function updateIntensityField(raw: string) {
  const parsed = Number(raw)
  config.value.curtainIntensity = Number(clampNumber(parsed, 0.1, 1).toFixed(2))
  schedulePersistConfig(false)
}

async function runStatusAction(command: string) {
  if (actionBusy.value) return
  actionBusy.value = true
  try {
    const next = await invoke<BreakGuardStatus | void>(command)
    if (isMounted && next && typeof next === 'object' && 'phase' in next) {
      status.value = { ...DEFAULT_BREAK_GUARD_STATUS, ...next }
    }
  } catch (error) {
    console.error(`[BreakGuardSettings] Command ${command} failed:`, error)
    setSaveFeedback(`操作失败：${String(error)}`, true)
  } finally {
    actionBusy.value = false
  }
}

function handlePreview() {
  void runStatusAction('preview_break_guard_alert')
}

function handleTogglePause() {
  void runStatusAction('toggle_pause_break_guard')
}

function handleReset() {
  void runStatusAction('reset_break_guard')
}

onMounted(async () => {
  isMounted = true
  let receivedEvent = false

  try {
    const unlisten = await listen<BreakGuardStatus>('break-guard-state', (event) => {
      if (event.payload) {
        receivedEvent = true
        status.value = { ...DEFAULT_BREAK_GUARD_STATUS, ...event.payload }
      }
    })
    if (!isMounted) {
      unlisten()
      return
    }
    unlistenFn = unlisten
  } catch (error) {
    console.error('[BreakGuardSettings] Failed to listen to break-guard-state:', error)
  }

  try {
    const [loadedConfig, loadedStatus] = await Promise.all([
      invoke<BreakGuardConfig>('get_break_guard_config'),
      invoke<BreakGuardStatus>('get_break_guard_status'),
    ])
    if (isMounted && loadedConfig) {
      config.value = { ...DEFAULT_BREAK_GUARD_CONFIG, ...loadedConfig }
      sanitizeLocalConfig()
      syncDraftsFromConfig()
    }
    if (isMounted && loadedStatus && !receivedEvent) {
      status.value = { ...DEFAULT_BREAK_GUARD_STATUS, ...loadedStatus }
    }
  } catch (error) {
    console.error('[BreakGuardSettings] Failed to load break guard state:', error)
  }
})

onUnmounted(() => {
  isMounted = false
  if (unlistenFn) {
    unlistenFn()
    unlistenFn = null
  }
  if (saveDebounceTimer) {
    clearTimeout(saveDebounceTimer)
    saveDebounceTimer = null
  }
  if (badgeClearTimer) {
    clearTimeout(badgeClearTimer)
    badgeClearTimer = null
  }
})
</script>

<style scoped>
.break-guard-settings {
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

.heading-copy {
  min-width: 0;
  flex: 1;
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

.save-pill {
  padding: 3px 10px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 600;
  background: var(--success-subtle);
  color: var(--success);
  flex-shrink: 0;
}

.save-pill.saving {
  background: var(--primary-light);
  color: var(--primary);
}

.save-pill.error {
  background: var(--danger-subtle);
  color: var(--danger);
}

.setting-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 16px;
  min-height: 56px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border-light);
  cursor: pointer;
  transition: background 0.15s ease;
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

.setting-copy strong {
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

.status-strip {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 12px;
  padding: 12px 16px;
  background: var(--bg-canvas);
}

.status-metrics {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 16px;
}

.metric-item {
  display: flex;
  align-items: center;
  gap: 8px;
}

.metric-label {
  font-size: 12px;
  color: var(--text-muted);
}

.metric-value {
  font-size: 13px;
  font-weight: 700;
  color: var(--text-main);
  font-variant-numeric: tabular-nums;
}

.phase-badge {
  padding: 2px 10px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 600;
  border: 1px solid var(--border-subtle);
}

.phase-badge.muted {
  background: var(--bg-subtle);
  color: var(--text-muted);
}

.phase-badge.neutral {
  background: var(--bg-subtle);
  color: var(--text-regular);
}

.phase-badge.active {
  background: var(--success-subtle);
  color: var(--success);
  border-color: rgba(22, 163, 74, 0.22);
}

.phase-badge.warning {
  background: var(--warning-subtle);
  color: #b45309;
  border-color: rgba(245, 158, 11, 0.3);
}

.phase-badge.danger {
  background: var(--danger-subtle);
  color: var(--danger);
  border-color: rgba(220, 38, 38, 0.25);
}

.status-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.primary-button,
.secondary-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 32px;
  padding: 0 12px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 12.5px;
  font-weight: 500;
  transition: all 0.15s ease;
}

.primary-button {
  border: 1px solid var(--primary);
  background: var(--primary);
  color: #ffffff;
  box-shadow: 0 1px 2px rgba(37, 99, 235, 0.2);
}

.primary-button:hover:not(:disabled) {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.secondary-button {
  border: 1px solid var(--border-strong);
  background: #ffffff;
  color: var(--text-regular);
}

.secondary-button:hover:not(:disabled) {
  background: var(--bg-hover);
  border-color: var(--text-muted);
  color: var(--text-main);
}

.primary-button:disabled,
.secondary-button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.range-setting {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px 16px;
}

.border-top {
  border-top: 1px solid var(--border-light);
}

.range-copy {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 14px;
}

.range-copy strong {
  display: block;
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.range-copy small {
  display: block;
  margin-top: 2px;
  color: var(--text-muted);
  font-size: 12px;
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
  transform: scale(1.18);
}

.range-labels {
  display: flex;
  justify-content: space-between;
  color: var(--text-muted);
  font-size: 11px;
}

.param-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
  padding: 14px 16px;
}

.param-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
}

.param-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.param-copy strong {
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
}

.param-copy small {
  color: var(--text-muted);
  font-size: 11.5px;
  line-height: 1.4;
}

.dual-number-inputs {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.number-unit-group {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.number-input {
  width: 78px;
  height: 32px;
  padding: 0 8px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: #ffffff;
  color: var(--text-main);
  font-size: 13px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  box-sizing: border-box;
}

.number-input.compact {
  width: 62px;
}

.number-input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.unit-text {
  font-size: 12px;
  color: var(--text-muted);
}

.intensity-badge {
  padding: 3px 10px;
  border-radius: 999px;
  background: var(--primary-light);
  color: var(--primary);
  font-size: 12px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  flex-shrink: 0;
}

@media (max-width: 760px) {
  .param-grid {
    grid-template-columns: 1fr;
  }

  .range-copy {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
