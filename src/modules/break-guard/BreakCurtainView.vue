<template>
  <div
    class="break-curtain-root"
    :class="{
      'is-visible': isCurtainActive,
      'is-pre-alert': isPreAlert,
      'is-relaxing': isRetreating,
    }"
    :style="curtainVars"
    aria-hidden="true"
  >
    <!-- 四周独立幕帘层：0 级仅极细边框，满载时单侧重幕推进至 25%（羽化至 36%），中央严格保留约 50%×50% 清晰视窗 -->
    <div class="curtain-edge curtain-edge--top"></div>
    <div class="curtain-edge curtain-edge--bottom"></div>
    <div class="curtain-edge curtain-edge--left"></div>
    <div class="curtain-edge curtain-edge--right"></div>

    <!-- 柔和径向暗角：柔化四角交界，中央 50%×50% 视窗内保持完全透明 -->
    <div class="curtain-radial-vignette"></div>

    <!-- 顶部压迫幕帘条 -->
    <div class="curtain-top-bar">
      <div class="curtain-top-hairline"></div>
    </div>

    <!-- 四周呼吸警示光晕 + 每秒节拍脉冲边框 -->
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

type RgbTuple = [number, number, number]

const DEFAULT_CURTAIN_MAX_LEVEL = 60
const LEGACY_OVERTIME_FULL_SECONDS = 120
const PRE_ALERT_PROGRESS = 0.08
const EPSILON = 0.001

// 强化态 4 段鲜明递进色阶：暖金黄 -> 浓琥珀橙 -> 炽烈橙红 -> 深绯红
const ESCALATION_COLOR_STOPS: RgbTuple[] = [
  [250, 204, 21],
  [245, 130, 11],
  [234, 68, 18],
  [195, 20, 32],
]

// 消退态目标色：温和暖琥珀
const RETREAT_AMBER_RGB: RgbTuple = [245, 168, 42]

const status = ref<BreakGuardStatus>({ ...DEFAULT_BREAK_GUARD_STATUS })
const hasBackendCurtainLevel = ref(false)
const hasBackendCurtainRetreating = ref(false)

let unlistenFn: UnlistenFn | null = null
let isMounted = true

const animatedProgress = ref(0)
const animatedRetreat = ref(0)
const animatedBeat = ref(0)

let rafId: number | null = null
let lastFrameTime = 0
let lastCurtainLevel: number | null = null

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

const isBreakRequiredActive = computed(() => {
  return isCurtainActive.value && !isPreAlertOnly.value
})

const isRetreating = computed(() => {
  if (!isBreakRequiredActive.value) return false
  if (hasBackendCurtainRetreating.value) {
    return Boolean(status.value.curtainRetreating)
  }
  return status.value.breakIdleSeconds >= 10
})

// 不透明度缩放：让默认 0.75 也有饱满遮挡感，1.0 更厚重（范围本身不被缩水）
const intensityScale = computed(() => {
  const clamped = clampNumber(status.value.curtainIntensity, 0.35, 1.0)
  return 0.82 + 0.18 * clamped
})

// 核心挤压进度：优先使用后端同步的 curtainLevel / curtainMaxLevel，缺失时回退旧字段
const targetProgress = computed(() => {
  if (!isCurtainActive.value) return 0
  if (isPreAlertOnly.value) return PRE_ALERT_PROGRESS

  if (hasBackendCurtainLevel.value) {
    const maxLevel = Math.max(1, status.value.curtainMaxLevel ?? DEFAULT_CURTAIN_MAX_LEVEL)
    const level = status.value.curtainLevel ?? 0
    return clampNumber(level / maxLevel, 0, 1)
  }

  // 旧版后端回退逻辑
  const linear = clampNumber(status.value.overtimeSeconds / LEGACY_OVERTIME_FULL_SECONDS, 0, 1)
  const baseProgress = Math.pow(linear, 0.85)
  if (status.value.breakIdleSeconds > 0) {
    const relaxDuration = Math.min(12, Math.max(6, (status.value.breakReleaseSeconds || 45) * 0.35))
    const relaxRatio = clampNumber(status.value.breakIdleSeconds / relaxDuration, 0, 1)
    const easedRelax = 1 - Math.pow(1 - relaxRatio, 3)
    return baseProgress * (1 - easedRelax * 0.85)
  }
  return baseProgress
})

const targetRetreat = computed(() => (isRetreating.value ? 1 : 0))

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t
}

function lerpRgb(a: RgbTuple, b: RgbTuple, t: number): RgbTuple {
  return [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

function sampleColorStops(t: number, stops: RgbTuple[]): RgbTuple {
  const clamped = clampNumber(t, 0, 1)
  const lastIdx = stops.length - 1
  const scaled = clamped * lastIdx
  const idx = Math.min(lastIdx - 1, Math.floor(scaled))
  const localT = scaled - idx
  return lerpRgb(stops[idx], stops[idx + 1], localT)
}

function formatRgb(rgb: RgbTuple): string {
  return `${Math.round(rgb[0])}, ${Math.round(rgb[1])}, ${Math.round(rgb[2])}`
}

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

  const pTarget = targetProgress.value
  const rTarget = targetRetreat.value

  const pDiff = pTarget - animatedProgress.value
  const rDiff = rTarget - animatedRetreat.value

  // 强化推进利落 (6.5)，消退柔和 (2.6)，节拍脉冲快速衰减 (5.5)
  const pLambda = pDiff >= 0 ? 6.5 : 2.6
  const rLambda = rDiff >= 0 ? 2.6 : 5.0
  const bLambda = 5.5

  const nextP =
    Math.abs(pDiff) <= EPSILON
      ? pTarget
      : animatedProgress.value + pDiff * (1 - Math.exp(-pLambda * dt))

  const nextR =
    Math.abs(rDiff) <= EPSILON
      ? rTarget
      : animatedRetreat.value + rDiff * (1 - Math.exp(-rLambda * dt))

  const nextB =
    animatedBeat.value <= EPSILON ? 0 : animatedBeat.value * Math.exp(-bLambda * dt)

  animatedProgress.value = nextP
  animatedRetreat.value = nextR
  animatedBeat.value = nextB

  if (
    Math.abs(pTarget - nextP) <= EPSILON &&
    Math.abs(rTarget - nextR) <= EPSILON &&
    nextB <= EPSILON
  ) {
    animatedProgress.value = pTarget
    animatedRetreat.value = rTarget
    animatedBeat.value = 0
    stopAnimationLoop()
    return
  }

  rafId = requestAnimationFrame(stepAnimation)
}

function ensureAnimationLoop() {
  if (!isMounted || rafId !== null) return
  if (
    Math.abs(targetProgress.value - animatedProgress.value) <= EPSILON &&
    Math.abs(targetRetreat.value - animatedRetreat.value) <= EPSILON &&
    animatedBeat.value <= EPSILON
  ) {
    return
  }
  lastFrameTime = 0
  rafId = requestAnimationFrame(stepAnimation)
}

watch([targetProgress, targetRetreat], () => {
  ensureAnimationLoop()
})

// 监听 curtainLevel 严格递增：在 break_required 且非消退态时每秒触发一次强化节拍脉冲
watch(
  () => status.value.curtainLevel,
  (newLevel) => {
    if (!hasBackendCurtainLevel.value || typeof newLevel !== 'number' || !Number.isFinite(newLevel)) {
      return
    }
    if (
      isBreakRequiredActive.value &&
      !isRetreating.value &&
      lastCurtainLevel !== null &&
      newLevel > lastCurtainLevel
    ) {
      animatedBeat.value = 1
      ensureAnimationLoop()
    }
    lastCurtainLevel = newLevel
  },
)

// 退出激活态时重置基线，确保下次进入 0 -> 1 首秒即可触发脉冲
watch(isCurtainActive, (active) => {
  if (!active) {
    lastCurtainLevel = 0
    animatedBeat.value = 0
  }
})

// 4 段警示色随 progress 明显变深变红，消退态平滑插值回温和暖琥珀
const glowRgbTuple = computed<RgbTuple>(() => {
  const p = isPreAlertOnly.value ? 0 : clampNumber(animatedProgress.value, 0, 1)
  const retreat = clampNumber(animatedRetreat.value, 0, 1)
  const escalated = sampleColorStops(p, ESCALATION_COLOR_STOPS)
  if (retreat <= 0.001) return escalated
  return lerpRgb(escalated, RETREAT_AMBER_RGB, retreat * 0.9)
})

// 暗幕底色同步加深变暗红（避免深色终端背景上纯黑幕帘看不出变厚）
const baseCurtainRgbTuple = computed<RgbTuple>(() => {
  const p = isPreAlertOnly.value ? 0 : clampNumber(animatedProgress.value, 0, 1)
  const retreat = clampNumber(animatedRetreat.value, 0, 1)
  const startBase: RgbTuple = [24, 16, 10]
  const fullBase: RgbTuple = [46, 6, 12]
  const retreatBase: RgbTuple = [26, 17, 10]
  const escalated = lerpRgb(startBase, fullBase, p)
  return retreat <= 0.001 ? escalated : lerpRgb(escalated, retreatBase, retreat * 0.85)
})

const curtainVars = computed<Record<string, string>>(() => {
  const p = clampNumber(animatedProgress.value, 0, 1)
  const retreat = clampNumber(animatedRetreat.value, 0, 1)
  const beat = isRetreating.value ? 0 : clampNumber(animatedBeat.value, 0, 1)
  const scale = intensityScale.value

  // 范围递进（不受 curtainIntensity 缩水）：
  // 0 级：单侧重幕 2%，总羽化 7%
  // 1.0 满载：单侧重幕严格 25%，总羽化 36%，中央清晰视窗严格保留 50%×50%（25% 面积）
  const solidDepth = 2 + p * 23
  const edgeReach = 7 + p * 29
  const solidStopPct = clampNumber((solidDepth / edgeReach) * 100, 15, 72)

  // 不透明度大跨度递进：暗幕主体 0.14 -> 0.92 * scale，中段过渡 0.04 -> 0.58 * scale
  const edgeAlpha = lerp(0.14, 0.92 * scale, p)
  const coreAlpha = lerp(0.04, 0.58 * scale, p)
  const featherAlpha = lerp(0.015, 0.26 * scale, p)
  const radialEdgeAlpha = lerp(0.04, 0.54 * scale, p)

  // 彩色警示边缘叠加层：深色背景下清晰凸显颜色与厚度递进，并承接每秒节拍脉冲
  const tintEdgeAlpha = clampNumber(
    (lerp(0.06, 0.34 * scale, p) + beat * 0.14) * (1 - retreat * 0.32),
    0,
    0.58,
  )
  const tintCoreAlpha = clampNumber(
    (lerp(0.02, 0.16 * scale, p) + beat * 0.06) * (1 - retreat * 0.32),
    0,
    0.3,
  )

  const topBarHeight = Math.round(10 + p * 36)
  const topBarAlpha = lerp(0.32, 0.92 * scale, p)

  // 边缘光晕与边框高亮：叠加每秒节拍脉冲 beatBoost
  const glowSpread = Math.round(20 + p * 98 + beat * 34)
  const glowAlpha = clampNumber(
    (lerp(0.1, 0.48 * scale, p) + beat * 0.26) * (1 - retreat * 0.28),
    0,
    0.82,
  )
  const borderAlpha = clampNumber(
    (lerp(0.24, 0.72, p) + beat * 0.34) * (1 - retreat * 0.3),
    0,
    1,
  )
  const hairlineAlpha = clampNumber(
    (lerp(0.26, 0.88, p) + beat * 0.24) * (1 - retreat * 0.3),
    0,
    1,
  )

  // 呼吸周期：随进度加快以强化紧迫感，消退态显著放慢以舒缓压力
  const pulseDuration = 3.6 - p * 1.8 + retreat * 2.4

  const midBaseRgb: RgbTuple = [
    Math.min(255, baseCurtainRgbTuple.value[0] + 10),
    Math.min(255, baseCurtainRgbTuple.value[1] + 4),
    Math.min(255, baseCurtainRgbTuple.value[2] + 4),
  ]

  return {
    '--curtain-opacity': isCurtainActive.value ? '1' : '0',
    '--curtain-reach': `${edgeReach.toFixed(2)}%`,
    '--curtain-solid-stop': `${solidStopPct.toFixed(2)}%`,
    '--curtain-base-rgb': formatRgb(baseCurtainRgbTuple.value),
    '--curtain-mid-rgb': formatRgb(midBaseRgb),
    '--curtain-edge-alpha': edgeAlpha.toFixed(3),
    '--curtain-core-alpha': coreAlpha.toFixed(3),
    '--curtain-feather-alpha': featherAlpha.toFixed(3),
    '--curtain-tint-edge-alpha': tintEdgeAlpha.toFixed(3),
    '--curtain-tint-core-alpha': tintCoreAlpha.toFixed(3),
    '--curtain-radial-alpha': radialEdgeAlpha.toFixed(3),
    '--curtain-top-bar-height': `${topBarHeight}px`,
    '--curtain-top-bar-alpha': topBarAlpha.toFixed(3),
    '--curtain-glow-rgb': formatRgb(glowRgbTuple.value),
    '--curtain-glow-spread': `${glowSpread}px`,
    '--curtain-glow-alpha': glowAlpha.toFixed(3),
    '--curtain-border-alpha': borderAlpha.toFixed(3),
    '--curtain-hairline-alpha': hairlineAlpha.toFixed(3),
    '--curtain-pulse-duration': `${pulseDuration.toFixed(2)}s`,
  }
})

function applyIncomingStatus(payload: BreakGuardStatus) {
  hasBackendCurtainLevel.value =
    typeof payload.curtainLevel === 'number' && Number.isFinite(payload.curtainLevel)
  hasBackendCurtainRetreating.value = typeof payload.curtainRetreating === 'boolean'
  status.value = { ...DEFAULT_BREAK_GUARD_STATUS, ...payload }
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
    console.error('[BreakCurtainView] Failed to listen to break-guard-state:', error)
  }

  try {
    const initial = await invoke<BreakGuardStatus>('get_break_guard_status')
    if (isMounted && initial && !receivedEvent) {
      applyIncomingStatus(initial)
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

/* 四周独立幕帘层：暗红/黑红底幕 + 彩色警示边缘双层叠加，由 rAF 驱动 60fps 平滑递进 */
.curtain-edge {
  position: absolute;
  pointer-events: none;
  will-change: width, height;
}

.curtain-edge--top {
  top: 0;
  left: 0;
  right: 0;
  height: var(--curtain-reach, 7%);
  background:
    linear-gradient(
      to bottom,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-edge-alpha, 0.08)) 0%,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-core-alpha, 0.03))
        var(--curtain-solid-stop, 28%),
      transparent 100%
    ),
    linear-gradient(
      to bottom,
      rgba(var(--curtain-base-rgb, 24, 16, 10), var(--curtain-edge-alpha, 0.14)) 0%,
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-core-alpha, 0.04))
        var(--curtain-solid-stop, 28%),
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-feather-alpha, 0.015))
        calc(var(--curtain-solid-stop, 28%) + (100% - var(--curtain-solid-stop, 28%)) * 0.48),
      transparent 100%
    );
}

.curtain-edge--bottom {
  bottom: 0;
  left: 0;
  right: 0;
  height: var(--curtain-reach, 7%);
  background:
    linear-gradient(
      to top,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-edge-alpha, 0.08)) 0%,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-core-alpha, 0.03))
        var(--curtain-solid-stop, 28%),
      transparent 100%
    ),
    linear-gradient(
      to top,
      rgba(var(--curtain-base-rgb, 24, 16, 10), var(--curtain-edge-alpha, 0.14)) 0%,
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-core-alpha, 0.04))
        var(--curtain-solid-stop, 28%),
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-feather-alpha, 0.015))
        calc(var(--curtain-solid-stop, 28%) + (100% - var(--curtain-solid-stop, 28%)) * 0.48),
      transparent 100%
    );
}

.curtain-edge--left {
  top: 0;
  bottom: 0;
  left: 0;
  width: var(--curtain-reach, 7%);
  background:
    linear-gradient(
      to right,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-edge-alpha, 0.08)) 0%,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-core-alpha, 0.03))
        var(--curtain-solid-stop, 28%),
      transparent 100%
    ),
    linear-gradient(
      to right,
      rgba(var(--curtain-base-rgb, 24, 16, 10), var(--curtain-edge-alpha, 0.14)) 0%,
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-core-alpha, 0.04))
        var(--curtain-solid-stop, 28%),
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-feather-alpha, 0.015))
        calc(var(--curtain-solid-stop, 28%) + (100% - var(--curtain-solid-stop, 28%)) * 0.48),
      transparent 100%
    );
}

.curtain-edge--right {
  top: 0;
  bottom: 0;
  right: 0;
  width: var(--curtain-reach, 7%);
  background:
    linear-gradient(
      to left,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-edge-alpha, 0.08)) 0%,
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-tint-core-alpha, 0.03))
        var(--curtain-solid-stop, 28%),
      transparent 100%
    ),
    linear-gradient(
      to left,
      rgba(var(--curtain-base-rgb, 24, 16, 10), var(--curtain-edge-alpha, 0.14)) 0%,
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-core-alpha, 0.04))
        var(--curtain-solid-stop, 28%),
      rgba(var(--curtain-mid-rgb, 34, 20, 14), var(--curtain-feather-alpha, 0.015))
        calc(var(--curtain-solid-stop, 28%) + (100% - var(--curtain-solid-stop, 28%)) * 0.48),
      transparent 100%
    );
}

/* 径向暗角：柔化四侧交界，中央 50%×50% 视窗内保持完全透明 */
.curtain-radial-vignette {
  position: absolute;
  inset: 0;
  pointer-events: none;
  background: radial-gradient(
    ellipse 50% 50% at 50% 50%,
    transparent 0%,
    transparent 50%,
    rgba(var(--curtain-mid-rgb, 34, 20, 14), calc(var(--curtain-radial-alpha, 0.12) * 0.48)) 76%,
    rgba(var(--curtain-base-rgb, 24, 16, 10), var(--curtain-radial-alpha, 0.12)) 100%
  );
}

/* 顶部压迫幕帘条 */
.curtain-top-bar {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: var(--curtain-top-bar-height, 14px);
  pointer-events: none;
  background: linear-gradient(
    to bottom,
    rgba(var(--curtain-base-rgb, 24, 16, 10), var(--curtain-top-bar-alpha, 0.5)) 0%,
    rgba(var(--curtain-mid-rgb, 34, 20, 14), calc(var(--curtain-top-bar-alpha, 0.5) * 0.65)) 66%,
    rgba(var(--curtain-glow-rgb, 250, 204, 21), calc(var(--curtain-tint-edge-alpha, 0.14) * 0.9))
      100%
  );
  box-shadow: 0 10px 28px rgba(10, 4, 6, 0.42);
}

.curtain-top-hairline {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 2px;
  background: linear-gradient(
    90deg,
    transparent 0%,
    rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-hairline-alpha, 0.55)) 18%,
    rgba(var(--curtain-glow-rgb, 250, 204, 21), 0.96) 50%,
    rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-hairline-alpha, 0.55)) 82%,
    transparent 100%
  );
  box-shadow: 0 0 16px rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-border-alpha, 0.45));
}

/* 四周呼吸警示光晕 + 节拍强化内发光 */
.curtain-breathe-glow {
  position: absolute;
  inset: 0;
  pointer-events: none;
  box-shadow:
    inset 0 0 var(--curtain-glow-spread, 36px)
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-glow-alpha, 0.2)),
    inset 0 0 6px
      rgba(var(--curtain-glow-rgb, 250, 204, 21), var(--curtain-border-alpha, 0.4));
  animation: curtain-breathe var(--curtain-pulse-duration, 3.2s) ease-in-out infinite;
}

.is-pre-alert .curtain-top-bar,
.is-relaxing .curtain-top-bar {
  opacity: 0.72;
}

@keyframes curtain-breathe {
  0%,
  100% {
    opacity: 0.58;
  }
  50% {
    opacity: 1;
  }
}
</style>
