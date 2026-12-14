<template>
  <div
    class="break-curtain-root"
    :class="{
      'is-visible': isCurtainActive,
      'is-pre-alert': isPreAlert,
      'is-relaxing': isRestingIdle,
    }"
    :style="curtainVars"
    aria-hidden="true"
  >
    <!-- 四周独立幕帘层：满载时向中心挤压至 25% 处并附带柔和羽化，中央保留约 50%×50% 清晰窗口 -->
    <div class="curtain-edge curtain-edge--top"></div>
    <div class="curtain-edge curtain-edge--bottom"></div>
    <div class="curtain-edge curtain-edge--left"></div>
    <div class="curtain-edge curtain-edge--right"></div>

    <!-- 柔和径向暗角：柔化四角交界，保持中央视窗通透 -->
    <div class="curtain-radial-vignette"></div>

    <!-- 顶部压迫幕帘条 -->
    <div class="curtain-top-bar">
      <div class="curtain-top-hairline"></div>
    </div>

    <!-- 四周呼吸警示光晕 -->
    <div class="curtain-breathe-glow"></div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import {
  DEFAULT_BREAK_GUARD_STATUS,
  clampNumber,
  isBreakGuardManualPaused,
  normalizeBreakGuardPhase,
  type BreakGuardStatus,
} from './types'

const OVERTIME_FULL_SECONDS = 120
const EPSILON = 0.001

const status = ref<BreakGuardStatus>({ ...DEFAULT_BREAK_GUARD_STATUS })
let unlistenFn: UnlistenFn | null = null
let isMounted = true

const animatedPressure = ref(0)
const animatedRelax = ref(0)
let rafId: number | null = null
let lastFrameTime = 0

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

const isPreAlertOnly = computed(() => isPreAlert.value && !status.value.isPreview)

const intensityFactor = computed(() => {
  return clampNumber(status.value.curtainIntensity, 0.1, 1)
})

// 超时挤压进度：120s 满载，微前倾缓动让前 30–60s 就能明显感知向内合拢
const overtimeProgress = computed(() => {
  const linear = clampNumber(status.value.overtimeSeconds / OVERTIME_FULL_SECONDS, 0, 1)
  return Math.pow(linear, 0.85)
})

const overtimePressure = computed(() => {
  if (!isCurtainActive.value) return 0
  if (isPreAlertOnly.value) {
    return 0.14 * intensityFactor.value
  }
  const base = 0.24 + 0.76 * overtimeProgress.value
  return clampNumber(base * intensityFactor.value, 0.12, 1)
})

const isRestingIdle = computed(() => {
  return isCurtainActive.value && !isPreAlertOnly.value && status.value.breakIdleSeconds > 0
})

const relaxDuration = computed(() => {
  return Math.min(12, Math.max(6, (status.value.breakReleaseSeconds || 45) * 0.35))
})

// 空闲缓退进度：使用 ease-out 曲线，停手即可感知幕帘舒缓退散
const targetRelax = computed(() => {
  if (!isRestingIdle.value) return 0
  const linear = clampNumber(status.value.breakIdleSeconds / relaxDuration.value, 0, 1)
  return 1 - Math.pow(1 - linear, 3)
})

const targetPressure = computed(() => {
  if (!isCurtainActive.value) return 0
  const basePressure = overtimePressure.value
  if (isPreAlertOnly.value || targetRelax.value <= 0) {
    return basePressure
  }
  const relaxFloor = Math.min(basePressure, 0.14 * intensityFactor.value)
  return basePressure + (relaxFloor - basePressure) * targetRelax.value
})

function stopAnimationLoop() {
  if (rafId !== null) {
    cancelAnimationFrame(rafId)
    rafId = null
  }
  lastFrameTime = 0
}

function stepAnimation(now: number) {
  if (!isMounted) {
    stopAnimationLoop()
    return
  }

  const dt = lastFrameTime > 0 ? clampNumber((now - lastFrameTime) / 1000, 0.001, 0.1) : 1 / 60
  lastFrameTime = now

  const pTarget = targetPressure.value
  const rTarget = targetRelax.value

  const pDiff = pTarget - animatedPressure.value
  const rDiff = rTarget - animatedRelax.value

  // 压迫加剧时阻尼适中，空闲缓退时更柔和流畅
  const pLambda = pDiff >= 0 ? 3.2 : 1.9
  const rLambda = rDiff >= 0 ? 2.2 : 4.2

  const nextP =
    Math.abs(pDiff) <= EPSILON
      ? pTarget
      : animatedPressure.value + pDiff * (1 - Math.exp(-pLambda * dt))

  const nextR =
    Math.abs(rDiff) <= EPSILON
      ? rTarget
      : animatedRelax.value + rDiff * (1 - Math.exp(-rLambda * dt))

  animatedPressure.value = nextP
  animatedRelax.value = nextR

  if (Math.abs(pTarget - nextP) <= EPSILON && Math.abs(rTarget - nextR) <= EPSILON) {
    animatedPressure.value = pTarget
    animatedRelax.value = rTarget
    stopAnimationLoop()
    return
  }

  rafId = requestAnimationFrame(stepAnimation)
}

function ensureAnimationLoop() {
  if (!isMounted || rafId !== null) return
  if (
    Math.abs(targetPressure.value - animatedPressure.value) <= EPSILON &&
    Math.abs(targetRelax.value - animatedRelax.value) <= EPSILON
  ) {
    return
  }
  lastFrameTime = 0
  rafId = requestAnimationFrame(stepAnimation)
}

watch([targetPressure, targetRelax], () => {
  ensureAnimationLoop()
})

const glowRgb = computed(() => {
  const baseTone = isPreAlertOnly.value ? 0 : overtimeProgress.value
  const relax = clampNumber(animatedRelax.value, 0, 1)
  // 空闲缓退时将警示红回调至温和琥珀色，提供即时减压反馈
  const alertTone = clampNumber(baseTone * (1 - relax * 0.88), 0, 1)

  // 从琥珀金 (245, 158, 11) 平滑过渡到警示赤红 (220, 38, 38)
  let r = 245 + (220 - 245) * alertTone
  let g = 158 + (38 - 158) * alertTone
  let b = 11 + (38 - 11) * alertTone

  // 深度空闲态微调至更温润的暖琥珀 (246, 182, 76)
  if (relax > 0.01) {
    const warmBlend = relax * 0.45
    r += (246 - r) * warmBlend
    g += (182 - g) * warmBlend
    b += (76 - b) * warmBlend
  }

  return `${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)}`
})

const curtainVars = computed<Record<string, string>>(() => {
  const p = clampNumber(animatedPressure.value, 0, 1)
  const relax = clampNumber(animatedRelax.value, 0, 1)
  const alertTone = isPreAlertOnly.value ? 0 : overtimeProgress.value * (1 - relax * 0.85)

  // 满载 (p = 1) 时：单侧幕帘延伸至 37%，重度暗幕覆盖至 25%（对应幕帘内部 67.6% 位置），
  // 25%–37% 为柔和羽化过渡，屏幕中央保留约 50%×50%（25% 面积）的清晰可视窗口。
  const edgeReach = 7 + p * 30
  const solidDepth = p * 25
  const solidStopPct = clampNumber((solidDepth / edgeReach) * 100, 8, 72)

  const edgeAlpha = 0.24 + p * 0.72
  const coreAlpha = 0.06 + p * 0.76
  const featherAlpha = 0.02 + p * 0.26
  const radialEdgeAlpha = 0.08 + p * 0.48

  const topBarHeight = Math.round(14 + p * 34)
  const topBarAlpha = 0.56 + p * 0.36
  const glowSpread = Math.round(28 + p * 92)
  const glowAlpha = (0.12 + p * 0.38) * (1 - relax * 0.22)
  const hairlineAlpha = (0.3 + p * 0.6) * (1 - relax * 0.25)
  const pulseDuration = 3.8 - alertTone * 1.6 + relax * 2.2

  return {
    '--curtain-opacity': isCurtainActive.value ? '1' : '0',
    '--curtain-reach': `${edgeReach.toFixed(2)}%`,
    '--curtain-solid-stop': `${solidStopPct.toFixed(2)}%`,
    '--curtain-edge-alpha': edgeAlpha.toFixed(3),
    '--curtain-core-alpha': coreAlpha.toFixed(3),
    '--curtain-feather-alpha': featherAlpha.toFixed(3),
    '--curtain-radial-alpha': radialEdgeAlpha.toFixed(3),
    '--curtain-top-bar-height': `${topBarHeight}px`,
    '--curtain-top-bar-alpha': topBarAlpha.toFixed(3),
    '--curtain-glow-rgb': glowRgb.value,
    '--curtain-glow-spread': `${glowSpread}px`,
    '--curtain-glow-alpha': glowAlpha.toFixed(3),
    '--curtain-hairline-alpha': hairlineAlpha.toFixed(3),
    '--curtain-pulse-duration': `${pulseDuration.toFixed(2)}s`,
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

  ensureAnimationLoop()
})

onUnmounted(() => {
  isMounted = false
  stopAnimationLoop()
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

/* 四周独立幕帘层：由 rAF 驱动 CSS 变量实现 60fps 平滑挤压与退回 */
.curtain-edge {
  position: absolute;
  pointer-events: none;
  will-change: width, height;
}

.curtain-edge--top {
  top: 0;
  left: 0;
  right: 0;
  height: var(--curtain-reach, 12%);
  background: linear-gradient(
    to bottom,
    rgba(8, 6, 10, var(--curtain-edge-alpha, 0.35)) 0%,
    rgba(14, 9, 13, var(--curtain-core-alpha, 0.2)) var(--curtain-solid-stop, 20%),
    rgba(22, 11, 15, var(--curtain-feather-alpha, 0.08))
      calc(var(--curtain-solid-stop, 20%) + (100% - var(--curtain-solid-stop, 20%)) * 0.45),
    transparent 100%
  );
}

.curtain-edge--bottom {
  bottom: 0;
  left: 0;
  right: 0;
  height: var(--curtain-reach, 12%);
  background: linear-gradient(
    to top,
    rgba(8, 6, 10, var(--curtain-edge-alpha, 0.35)) 0%,
    rgba(14, 9, 13, var(--curtain-core-alpha, 0.2)) var(--curtain-solid-stop, 20%),
    rgba(22, 11, 15, var(--curtain-feather-alpha, 0.08))
      calc(var(--curtain-solid-stop, 20%) + (100% - var(--curtain-solid-stop, 20%)) * 0.45),
    transparent 100%
  );
}

.curtain-edge--left {
  top: 0;
  bottom: 0;
  left: 0;
  width: var(--curtain-reach, 12%);
  background: linear-gradient(
    to right,
    rgba(8, 6, 10, var(--curtain-edge-alpha, 0.35)) 0%,
    rgba(14, 9, 13, var(--curtain-core-alpha, 0.2)) var(--curtain-solid-stop, 20%),
    rgba(22, 11, 15, var(--curtain-feather-alpha, 0.08))
      calc(var(--curtain-solid-stop, 20%) + (100% - var(--curtain-solid-stop, 20%)) * 0.45),
    transparent 100%
  );
}

.curtain-edge--right {
  top: 0;
  bottom: 0;
  right: 0;
  width: var(--curtain-reach, 12%);
  background: linear-gradient(
    to left,
    rgba(8, 6, 10, var(--curtain-edge-alpha, 0.35)) 0%,
    rgba(14, 9, 13, var(--curtain-core-alpha, 0.2)) var(--curtain-solid-stop, 20%),
    rgba(22, 11, 15, var(--curtain-feather-alpha, 0.08))
      calc(var(--curtain-solid-stop, 20%) + (100% - var(--curtain-solid-stop, 20%)) * 0.45),
    transparent 100%
  );
}

/* 径向暗角：柔化四侧交界，中央视窗内保持完全透明 */
.curtain-radial-vignette {
  position: absolute;
  inset: 0;
  pointer-events: none;
  background: radial-gradient(
    ellipse 52% 52% at 50% 50%,
    transparent 0%,
    transparent 52%,
    rgba(16, 8, 12, calc(var(--curtain-radial-alpha, 0.2) * 0.45)) 78%,
    rgba(8, 5, 9, var(--curtain-radial-alpha, 0.2)) 100%
  );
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
    rgba(14, 8, 11, var(--curtain-top-bar-alpha, 0.8)) 0%,
    rgba(28, 12, 14, calc(var(--curtain-top-bar-alpha, 0.8) * 0.62)) 68%,
    rgba(var(--curtain-glow-rgb, 245, 158, 11), 0.14) 100%
  );
  box-shadow: 0 10px 28px rgba(10, 6, 8, 0.42);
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

/* 四周呼吸警示红/琥珀色光晕 */
.curtain-breathe-glow {
  position: absolute;
  inset: 0;
  pointer-events: none;
  box-shadow:
    inset 0 0 var(--curtain-glow-spread, 52px)
      rgba(var(--curtain-glow-rgb, 245, 158, 11), var(--curtain-glow-alpha, 0.25)),
    inset 0 0 4px rgba(var(--curtain-glow-rgb, 245, 158, 11), 0.42);
  animation: curtain-breathe var(--curtain-pulse-duration, 3.2s) ease-in-out infinite;
}

.is-pre-alert .curtain-top-bar,
.is-relaxing .curtain-top-bar {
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
