<template>
  <div class="alert-card-stage">
    <div
      class="alert-card"
      :class="{ 'is-urgent': isUrgent, 'is-paused': isManualPaused }"
    >
      <div class="card-glow-border" aria-hidden="true"></div>
      <div class="card-texture" aria-hidden="true"></div>

      <!-- 顶部拖拽条：允许拖动到屏幕角落避免遮挡标签栏 -->
      <header
        class="card-drag-bar"
        title="按住可拖动位置"
        @mousedown.left="handleStartDragging"
      >
        <div class="drag-title-group">
          <span class="pulse-dot" aria-hidden="true"></span>
          <GripHorizontal :size="14" class="grip-icon" />
          <span class="drag-title">{{ headerTitle }}</span>
        </div>
        <div class="drag-meta">
          <span class="drag-hint">按住拖动</span>
          <span class="phase-pill" :class="phaseBadgeClass">
            {{ phaseBadgeText }}
          </span>
        </div>
      </header>

      <!-- 核心指标与离座自动解除进度 -->
      <section class="card-metrics">
        <div class="stat-chips">
          <div class="stat-chip">
            <Clock :size="13" class="stat-icon" />
            <span class="stat-label">已工作</span>
            <strong class="stat-value">{{ formatDuration(status.workedSeconds) }}</strong>
          </div>
          <div class="stat-chip overtime">
            <Timer :size="13" class="stat-icon" />
            <span class="stat-label">已超时</span>
            <strong class="stat-value">{{ overtimeDisplay }}</strong>
          </div>
        </div>

        <div class="release-progress-block">
          <div class="release-progress-header">
            <span class="release-label">离座自动解除进度</span>
            <span class="release-numbers">
              {{ formatDuration(status.breakIdleSeconds) }} / {{ formatDuration(safeReleaseSeconds) }}
            </span>
          </div>
          <div class="release-track" role="progressbar" :aria-valuenow="releasePercent" aria-valuemin="0" aria-valuemax="100">
            <div class="release-fill" :style="{ width: `${releasePercent}%` }"></div>
          </div>
        </div>
      </section>

      <!-- 3 个核心操作按钮 -->
      <footer class="card-actions">
        <button
          type="button"
          class="action-btn snooze"
          :disabled="actionBusy || (!status.isPreview && !status.canSnooze)"
          @click="handleSnooze"
        >
          <Coffee :size="13" />
          <span>延后 {{ snoozeMinutes }} 分钟（剩余 {{ remainingSnoozes }} 次）</span>
        </button>

        <button
          type="button"
          class="action-btn reset"
          :disabled="actionBusy"
          @click="handleReset"
        >
          <Check :size="13" />
          <span>我已休息 / 关闭</span>
        </button>

        <button
          type="button"
          class="action-btn pause"
          :disabled="actionBusy || !status.enabled"
          @click="handleTogglePause"
        >
          <Play v-if="isManualPaused" :size="13" />
          <Pause v-else :size="13" />
          <span>{{ isManualPaused ? '继续提醒' : '暂停提醒' }}</span>
        </button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Check, Clock, Coffee, GripHorizontal, Pause, Play, Timer } from '@lucide/vue'
import {
  DEFAULT_BREAK_GUARD_CONFIG,
  DEFAULT_BREAK_GUARD_STATUS,
  clampNumber,
  formatDuration,
  getRemainingSnoozes,
  isBreakGuardManualPaused,
  normalizeBreakGuardPhase,
  type BreakGuardConfig,
  type BreakGuardStatus,
} from './types'

const status = ref<BreakGuardStatus>({ ...DEFAULT_BREAK_GUARD_STATUS })
const snoozeMinutes = ref(DEFAULT_BREAK_GUARD_CONFIG.snoozeMinutes)
const actionBusy = ref(false)
let unlistenFn: UnlistenFn | null = null
let isMounted = true

const normalizedPhase = computed(() => normalizeBreakGuardPhase(status.value.phase))

const isManualPaused = computed(() => isBreakGuardManualPaused(status.value.phase))

const remainingSnoozes = computed(() => getRemainingSnoozes(status.value))

const isUrgent = computed(() => {
  return status.value.overtimeSeconds >= 60 || normalizedPhase.value === 'break_required'
})

const headerTitle = computed(() => {
  return status.value.isPreview ? '久坐提醒（预览）' : '久坐休息提醒'
})

const phaseBadgeText = computed(() => {
  if (isManualPaused.value) return '已暂停'
  if (status.value.isPreview) return '预览中'
  switch (normalizedPhase.value) {
    case 'working':
      return status.value.warningSentForCycle ? '即将到期' : '工作中'
    case 'break_required':
      return '请起身活动'
    case 'snoozed':
      return '延后中'
    case 'paused':
      return '空闲暂停'
    case 'rolling_back':
      return '空闲回退'
    default:
      return '提醒中'
  }
})

const phaseBadgeClass = computed(() => {
  if (isManualPaused.value) return 'paused'
  if (status.value.overtimeSeconds >= 60) return 'danger'
  return 'warning'
})

const overtimeDisplay = computed(() => {
  if (status.value.overtimeSeconds > 0) {
    return `+${formatDuration(status.value.overtimeSeconds)}`
  }
  if (normalizedPhase.value === 'working' && status.value.warningSentForCycle) {
    const remaining = Math.max(0, status.value.workTargetSeconds - status.value.workedSeconds)
    return `剩 ${formatDuration(remaining)}`
  }
  return '+00:00'
})

const safeReleaseSeconds = computed(() => {
  return Math.max(1, status.value.breakReleaseSeconds || DEFAULT_BREAK_GUARD_STATUS.breakReleaseSeconds)
})

const releasePercent = computed(() => {
  const ratio = status.value.breakIdleSeconds / safeReleaseSeconds.value
  return Math.round(clampNumber(ratio, 0, 1) * 100)
})

async function refreshConfig() {
  try {
    const cfg = await invoke<BreakGuardConfig>('get_break_guard_config')
    if (isMounted && cfg && typeof cfg.snoozeMinutes === 'number') {
      snoozeMinutes.value = Math.max(1, cfg.snoozeMinutes)
    }
  } catch (error) {
    console.error('[BreakAlertCard] Failed to fetch config:', error)
  }
}

function applyIncomingStatus(next: BreakGuardStatus) {
  const wasActive =
    status.value.isPreview || normalizeBreakGuardPhase(status.value.phase) === 'break_required'
  const merged = { ...DEFAULT_BREAK_GUARD_STATUS, ...next }
  status.value = merged
  const isActive =
    merged.isPreview || normalizeBreakGuardPhase(merged.phase) === 'break_required'
  if (!wasActive && isActive) {
    void refreshConfig()
  }
}

async function handleStartDragging() {
  try {
    await getCurrentWindow().startDragging()
  } catch (error) {
    console.error('[BreakAlertCard] Failed to start window drag:', error)
  }
}

async function runCardAction(command: string) {
  if (actionBusy.value) return
  actionBusy.value = true
  try {
    const next = await invoke<BreakGuardStatus | void>(command)
    if (next && typeof next === 'object' && 'phase' in next) {
      applyIncomingStatus(next)
    }
  } catch (error) {
    console.error(`[BreakAlertCard] Command ${command} failed:`, error)
  } finally {
    actionBusy.value = false
  }
}

function handleSnooze() {
  void runCardAction('snooze_break_guard')
}

function handleReset() {
  void runCardAction('reset_break_guard')
}

function handleTogglePause() {
  void runCardAction('toggle_pause_break_guard')
}

onMounted(async () => {
  isMounted = true
  let receivedEvent = false

  try {
    const unlisten = await listen<BreakGuardStatus>('break-guard-state', (event) => {
      if (event.payload) {
        receivedEvent = true
        applyIncomingStatus(event.payload)
      }
    })
    if (!isMounted) {
      unlisten()
      return
    }
    unlistenFn = unlisten
  } catch (error) {
    console.error('[BreakAlertCard] Failed to listen to break-guard-state:', error)
  }

  try {
    const [initialStatus, initialConfig] = await Promise.all([
      invoke<BreakGuardStatus>('get_break_guard_status'),
      invoke<BreakGuardConfig>('get_break_guard_config'),
    ])
    if (isMounted && initialConfig && typeof initialConfig.snoozeMinutes === 'number') {
      snoozeMinutes.value = Math.max(1, initialConfig.snoozeMinutes)
    }
    if (isMounted && initialStatus && !receivedEvent) {
      applyIncomingStatus(initialStatus)
    }
  } catch (error) {
    console.error('[BreakAlertCard] Failed to fetch initial status/config:', error)
  }
})

onUnmounted(() => {
  isMounted = false
  if (unlistenFn) {
    unlistenFn()
    unlistenFn = null
  }
})
</script>

<style scoped>
@property --alert-border-angle {
  syntax: '<angle>';
  initial-value: 0deg;
  inherits: false;
}

.alert-card-stage {
  width: 100vw;
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 4px;
  box-sizing: border-box;
  background: transparent;
  overflow: hidden;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'PingFang SC', 'Microsoft YaHei', sans-serif;
  user-select: none;
  -webkit-user-select: none;
}

.alert-card {
  position: relative;
  width: 100%;
  max-width: 472px;
  height: 100%;
  max-height: 168px;
  border-radius: 14px;
  padding: 8px 12px 10px;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 7px;
  color: #f8fafc;
  /* 与轮盘 #backdrop 同源的深色半透明磨砂玻璃 */
  background:
    radial-gradient(circle at 18% 0%, rgba(245, 158, 11, 0.14), transparent 55%),
    radial-gradient(circle at 86% 100%, rgba(220, 38, 38, 0.14), transparent 52%),
    rgba(24, 24, 34, 0.84);
  backdrop-filter: blur(22px) saturate(1.22);
  -webkit-backdrop-filter: blur(22px) saturate(1.22);
  box-shadow:
    0 12px 30px rgba(0, 0, 0, 0.55),
    inset 0 1px 0 rgba(255, 255, 255, 0.12);
  overflow: hidden;
}

.card-texture {
  position: absolute;
  inset: 0;
  pointer-events: none;
  background: repeating-linear-gradient(
    30deg,
    rgba(255, 255, 255, 0.045) 0 1px,
    transparent 1px 12px
  );
  mix-blend-mode: soft-light;
  opacity: 0.7;
}

/* 高对比琥珀 / 赤红警示流光边框 */
.card-glow-border {
  position: absolute;
  inset: 0;
  border-radius: 14px;
  padding: 1.5px;
  pointer-events: none;
  background: conic-gradient(
    from var(--alert-border-angle, 0deg),
    rgba(245, 158, 11, 0.95) 0deg,
    rgba(239, 68, 68, 0.98) 90deg,
    rgba(251, 191, 36, 0.35) 180deg,
    rgba(220, 38, 38, 0.95) 270deg,
    rgba(245, 158, 11, 0.95) 360deg
  );
  -webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
  -webkit-mask-composite: xor;
  mask-composite: exclude;
  animation: alert-border-spin 4.2s linear infinite;
}

.alert-card.is-paused .card-glow-border {
  opacity: 0.45;
  animation-play-state: paused;
}

@keyframes alert-border-spin {
  to {
    --alert-border-angle: 360deg;
  }
}

.card-drag-bar {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  height: 24px;
  padding: 0 4px;
  border-radius: 8px;
  cursor: grab;
  transition: background 0.15s ease;
}

.card-drag-bar:hover {
  background: rgba(255, 255, 255, 0.06);
}

.card-drag-bar:active {
  cursor: grabbing;
}

.drag-title-group {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.pulse-dot {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  background: #f59e0b;
  box-shadow: 0 0 8px rgba(245, 158, 11, 0.9);
  flex-shrink: 0;
  animation: dot-pulse 1.8s ease-in-out infinite;
}

.alert-card.is-urgent .pulse-dot {
  background: #ef4444;
  box-shadow: 0 0 10px rgba(239, 68, 68, 0.95);
}

.alert-card.is-paused .pulse-dot {
  background: #94a3b8;
  box-shadow: none;
  animation: none;
}

@keyframes dot-pulse {
  0%,
  100% {
    transform: scale(0.9);
    opacity: 0.72;
  }
  50% {
    transform: scale(1.18);
    opacity: 1;
  }
}

.grip-icon {
  color: rgba(255, 255, 255, 0.42);
  flex-shrink: 0;
}

.drag-title {
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.01em;
  color: #ffffff;
  white-space: nowrap;
}

.drag-meta {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.drag-hint {
  font-size: 10.5px;
  color: rgba(226, 232, 240, 0.48);
}

.phase-pill {
  padding: 2px 8px;
  border-radius: 999px;
  font-size: 10.5px;
  font-weight: 600;
  border: 1px solid transparent;
}

.phase-pill.warning {
  background: rgba(245, 158, 11, 0.18);
  border-color: rgba(245, 158, 11, 0.45);
  color: #fcd34d;
}

.phase-pill.danger {
  background: rgba(220, 38, 38, 0.22);
  border-color: rgba(248, 113, 113, 0.5);
  color: #fca5a5;
}

.phase-pill.paused {
  background: rgba(148, 163, 184, 0.16);
  border-color: rgba(148, 163, 184, 0.35);
  color: #cbd5e1;
}

.card-metrics {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.stat-chips {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.stat-chip {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  border-radius: 9px;
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.stat-chip.overtime {
  background: rgba(239, 68, 68, 0.12);
  border-color: rgba(248, 113, 113, 0.28);
}

.stat-icon {
  color: #fbbf24;
  flex-shrink: 0;
}

.stat-chip.overtime .stat-icon {
  color: #f87171;
}

.stat-label {
  font-size: 11.5px;
  color: rgba(226, 232, 240, 0.72);
}

.stat-value {
  margin-left: auto;
  font-size: 13.5px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  color: #ffffff;
}

.stat-chip.overtime .stat-value {
  color: #fca5a5;
}

.release-progress-block {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.release-progress-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 11px;
}

.release-label {
  color: rgba(226, 232, 240, 0.72);
}

.release-numbers {
  color: #fde68a;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.release-track {
  width: 100%;
  height: 5px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.1);
  overflow: hidden;
}

.release-fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, #f59e0b 0%, #34d399 100%);
  box-shadow: 0 0 8px rgba(52, 211, 153, 0.45);
  transition: width 0.35s ease;
}

.card-actions {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: 1.45fr 1.05fr 0.85fr;
  gap: 6px;
}

.action-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  height: 30px;
  padding: 0 8px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  background: rgba(255, 255, 255, 0.08);
  color: #f8fafc;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: background 0.15s ease, border-color 0.15s ease, transform 0.1s ease;
}

.action-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.16);
  border-color: rgba(255, 255, 255, 0.28);
}

.action-btn:active:not(:disabled) {
  transform: scale(0.98);
}

.action-btn:disabled {
  opacity: 0.42;
  cursor: not-allowed;
}

.action-btn.snooze {
  background: rgba(245, 158, 11, 0.2);
  border-color: rgba(245, 158, 11, 0.42);
  color: #fde68a;
}

.action-btn.snooze:hover:not(:disabled) {
  background: rgba(245, 158, 11, 0.3);
  border-color: rgba(251, 191, 36, 0.65);
}

.action-btn.reset {
  background: rgba(16, 185, 129, 0.2);
  border-color: rgba(52, 211, 153, 0.42);
  color: #a7f3d0;
}

.action-btn.reset:hover:not(:disabled) {
  background: rgba(16, 185, 129, 0.3);
  border-color: rgba(52, 211, 153, 0.68);
}

.action-btn.pause {
  background: rgba(148, 163, 184, 0.16);
  border-color: rgba(148, 163, 184, 0.32);
  color: #e2e8f0;
}

.action-btn.pause:hover:not(:disabled) {
  background: rgba(148, 163, 184, 0.26);
  border-color: rgba(203, 213, 225, 0.5);
}
</style>
