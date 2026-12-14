<template>
  <div
    class="break-curtain-root"
    :class="{ 'is-visible': isCurtainActive, 'is-pre-alert': isPreAlert }"
    :style="curtainVars"
    aria-hidden="true"
  >
    <!-- 四周幕帘式渐进暗角（中间区域保持完全透明清晰） -->
    <div class="curtain-vignette"></div>

    <!-- 顶部压迫幕帘条 -->
    <div class="curtain-top-bar">
      <div class="curtain-top-hairline"></div>
    </div>

    <!-- 四周微弱呼吸警示光晕 -->
    <div class="curtain-breathe-glow"></div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import {
  DEFAULT_BREAK_GUARD_STATUS,
  clampNumber,
  isBreakGuardManualPaused,
  normalizeBreakGuardPhase,
  type BreakGuardStatus,
} from './types'

const status = ref<BreakGuardStatus>({ ...DEFAULT_BREAK_GUARD_STATUS })
let unlistenFn: UnlistenFn | null = null
let isMounted = true

const normalizedPhase = computed(() => normalizeBreakGuardPhase(status.value.phase))

const isManualPaused = computed(() => isBreakGuardManualPaused(status.value.phase))

const isPreAlert = computed(() => {
  return !isManualPaused.value && normalizedPhase.value === 'working' && status.value.warningSentForCycle
})

const isCurtainActive = computed(() => {
  if (status.value.isPreview) return true
  if (!status.value.enabled || isManualPaused.value) return false
  return normalizedPhase.value === 'break_required' || isPreAlert.value
})

const overtimeRatio = computed(() => {
  return clampNumber(status.value.overtimeSeconds / 180, 0, 1)
})

const intensityFactor = computed(() => {
  return clampNumber(status.value.curtainIntensity, 0.1, 1)
})

const effectivePressure = computed(() => {
  if (!isCurtainActive.value) return 0
  if (isPreAlert.value && !status.value.isPreview) {
    return 0.16 * intensityFactor.value
  }
  const base = 0.34 + 0.66 * overtimeRatio.value
  return clampNumber(base * intensityFactor.value, 0.12, 1)
})

const glowRgb = computed(() => {
  const t = isPreAlert.value && !status.value.isPreview ? 0 : overtimeRatio.value
  // 从琥珀金 (245, 158, 11) 平滑过渡到警示赤红 (220, 38, 38)
  const r = Math.round(245 + (220 - 245) * t)
  const g = Math.round(158 + (38 - 158) * t)
  const b = Math.round(11 + (38 - 11) * t)
  return `${r}, ${g}, ${b}`
})

const curtainVars = computed<Record<string, string>>(() => {
  const p = effectivePressure.value
  const topReach = (10 + p * 14).toFixed(2)
  const bottomReach = (9 + p * 12).toFixed(2)
  const sideReach = (6 + p * 10).toFixed(2)
  const edgeAlpha = (0.28 + p * 0.56).toFixed(3)
  const midAlpha = (0.09 + p * 0.24).toFixed(3)
  const topBarHeight = Math.round(16 + p * 30)
  const glowSpread = Math.round(32 + p * 74)
  const glowAlpha = (0.14 + p * 0.34).toFixed(3)
  const hairlineAlpha = (0.35 + p * 0.55).toFixed(3)
  const pulseDuration = (3.8 - overtimeRatio.value * 1.6).toFixed(2)

  return {
    '--curtain-opacity': isCurtainActive.value ? '1' : '0',
    '--curtain-top-reach': `${topReach}%`,
    '--curtain-bottom-reach': `${bottomReach}%`,
    '--curtain-side-reach': `${sideReach}%`,
    '--curtain-edge-alpha': edgeAlpha,
    '--curtain-mid-alpha': midAlpha,
    '--curtain-top-bar-height': `${topBarHeight}px`,
    '--curtain-glow-rgb': glowRgb.value,
    '--curtain-glow-spread': `${glowSpread}px`,
    '--curtain-glow-alpha': glowAlpha,
    '--curtain-hairline-alpha': hairlineAlpha,
    '--curtain-pulse-duration': `${pulseDuration}s`,
  }
})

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
    console.error('[BreakCurtainView] Failed to listen to break-guard-state:', error)
  }

  try {
    const initial = await invoke<BreakGuardStatus>('get_break_guard_status')
    if (isMounted && initial && !receivedEvent) {
      status.value = { ...DEFAULT_BREAK_GUARD_STATUS, ...initial }
    }
  } catch (error) {
    console.error('[BreakCurtainView] Failed to fetch initial status:', error)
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
.break-curtain-root {
  position: fixed;
  inset: 0;
  width: 100vw;
  height: 100vh;
  pointer-events: none;
  user-select: none;
  -webkit-user-select: none;
  overflow: hidden;
  opacity: var(--curtain-opacity, 0);
  transition: opacity 0.65s ease-out;
}

/* 四周幕帘渐进暗角：仅覆盖边缘区域，确保中央工作区完全透明清晰 */
.curtain-vignette {
  position: absolute;
  inset: 0;
  pointer-events: none;
  background:
    linear-gradient(
      to bottom,
      rgba(12, 9, 12, var(--curtain-edge-alpha, 0.45)) 0%,
      rgba(22, 11, 14, var(--curtain-mid-alpha, 0.16)) calc(var(--curtain-top-reach, 16%) * 0.55),
      transparent var(--curtain-top-reach, 16%)
    ),
    linear-gradient(
      to top,
      rgba(12, 9, 12, var(--curtain-edge-alpha, 0.45)) 0%,
      rgba(22, 11, 14, var(--curtain-mid-alpha, 0.16)) calc(var(--curtain-bottom-reach, 14%) * 0.55),
      transparent var(--curtain-bottom-reach, 14%)
    ),
    linear-gradient(
      to right,
      rgba(12, 9, 12, var(--curtain-edge-alpha, 0.45)) 0%,
      rgba(22, 11, 14, var(--curtain-mid-alpha, 0.16)) calc(var(--curtain-side-reach, 10%) * 0.55),
      transparent var(--curtain-side-reach, 10%)
    ),
    linear-gradient(
      to left,
      rgba(12, 9, 12, var(--curtain-edge-alpha, 0.45)) 0%,
      rgba(22, 11, 14, var(--curtain-mid-alpha, 0.16)) calc(var(--curtain-side-reach, 10%) * 0.55),
      transparent var(--curtain-side-reach, 10%)
    );
  transition: background 0.8s ease-out;
}

/* 顶部压迫幕帘条 */
.curtain-top-bar {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: var(--curtain-top-bar-height, 26px);
  pointer-events: none;
  background: linear-gradient(
    to bottom,
    rgba(16, 10, 12, 0.84) 0%,
    rgba(28, 12, 14, 0.52) 68%,
    rgba(var(--curtain-glow-rgb, 245, 158, 11), 0.12) 100%
  );
  box-shadow: 0 10px 28px rgba(10, 6, 8, 0.42);
  transition: height 0.8s ease-out, background 0.8s ease-out;
}

.curtain-top-hairline {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 1.5px;
  background: linear-gradient(
    90deg,
    transparent 0%,
    rgba(var(--curtain-glow-rgb, 245, 158, 11), var(--curtain-hairline-alpha, 0.55)) 20%,
    rgba(var(--curtain-glow-rgb, 245, 158, 11), 0.92) 50%,
    rgba(var(--curtain-glow-rgb, 245, 158, 11), var(--curtain-hairline-alpha, 0.55)) 80%,
    transparent 100%
  );
  box-shadow: 0 0 14px rgba(var(--curtain-glow-rgb, 245, 158, 11), 0.45);
}

/* 四周微弱呼吸警示红/琥珀色光晕 */
.curtain-breathe-glow {
  position: absolute;
  inset: 0;
  pointer-events: none;
  box-shadow:
    inset 0 0 var(--curtain-glow-spread, 52px)
      rgba(var(--curtain-glow-rgb, 245, 158, 11), var(--curtain-glow-alpha, 0.25)),
    inset 0 0 4px rgba(var(--curtain-glow-rgb, 245, 158, 11), 0.42);
  animation: curtain-breathe var(--curtain-pulse-duration, 3.2s) ease-in-out infinite;
  transition: box-shadow 0.8s ease-out;
}

.is-pre-alert .curtain-top-bar {
  opacity: 0.72;
}

@keyframes curtain-breathe {
  0%,
  100% {
    opacity: 0.52;
  }
  50% {
    opacity: 1;
  }
}
</style>
