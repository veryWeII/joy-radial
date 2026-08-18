<template>
  <div class="joystick-settings-wrapper">
    <!-- 左侧面板：参数设置台 -->
    <div class="settings-panel">
      <div class="panel-header">
        <div class="header-icon-wrap">
          <SlidersHorizontal :size="20" class="header-icon" />
        </div>
        <div>
          <h2 class="panel-title">摇杆物理参数设置</h2>
          <p class="panel-desc">微调死区、停靠区、最大输入半径以及物理回落阻尼。</p>
        </div>
      </div>

      <div class="settings-scroll-area">
        <!-- 分组 1: 检测范围（三个圈） -->
        <section class="param-group">
          <div class="group-title">
            <Target :size="16" />
            <span>🎯 几何检测范围（三圈半径）</span>
          </div>

          <!-- 白圈：死区半径 -->
          <div class="param-item">
            <div class="param-label-row">
              <div class="param-name-wrap">
                <span class="circle-badge white-badge"></span>
                <span class="param-name">白圈 · 死区半径 (Deadzone)</span>
              </div>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="10"
                  max="80"
                  step="1"
                  v-model.number="physicsConfig.radii.deadzone"
                />
                <span class="unit">px</span>
              </div>
            </div>
            <p class="param-hint">摇杆处于该半径内视为中心待命，不触发任何扇区激活。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider white-slider"
                min="10"
                max="80"
                step="1"
                v-model.number="physicsConfig.radii.deadzone"
              />
              <span class="range-val">{{ physicsConfig.radii.deadzone }} px</span>
            </div>
          </div>

          <!-- 蓝圈：停靠激活半径 -->
          <div class="param-item">
            <div class="param-label-row">
              <div class="param-name-wrap">
                <span class="circle-badge blue-badge"></span>
                <span class="param-name">蓝圈 · 停靠激活半径 (Settle)</span>
              </div>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="40"
                  max="150"
                  step="1"
                  v-model.number="physicsConfig.radii.settle"
                />
                <span class="unit">px</span>
              </div>
            </div>
            <p class="param-hint">扇区激活与标准停靠基准线，黄区释放后自动回落此半径停驻。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider blue-slider"
                min="40"
                max="150"
                step="1"
                v-model.number="physicsConfig.radii.settle"
              />
              <span class="range-val">{{ physicsConfig.radii.settle }} px</span>
            </div>
          </div>

          <!-- 黄圈：最大输入半径 -->
          <div class="param-item">
            <div class="param-label-row">
              <div class="param-name-wrap">
                <span class="circle-badge gold-badge"></span>
                <span class="param-name">黄圈 · 最大输入限制 (Max Input)</span>
              </div>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="80"
                  max="250"
                  step="1"
                  v-model.number="physicsConfig.radii.maxInput"
                />
                <span class="unit">px</span>
              </div>
            </div>
            <p class="param-hint">物理输入位移的硬性约束外边界，超出部分将被直接截断。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider gold-slider"
                min="80"
                max="250"
                step="1"
                v-model.number="physicsConfig.radii.maxInput"
              />
              <span class="range-val">{{ physicsConfig.radii.maxInput }} px</span>
            </div>
          </div>
        </section>

        <!-- 分组 2: 黄区回落（物理阻尼） -->
        <section class="param-group">
          <div class="group-title">
            <Clock :size="16" />
            <span>⏱️ 黄区物理回落（阻尼平滑）</span>
          </div>

          <!-- 回落延迟 -->
          <div class="param-item">
            <div class="param-label-row">
              <span class="param-name">回落静止延迟 (Falloff Delay)</span>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="0"
                  max="500"
                  step="10"
                  v-model.number="physicsConfig.falloffDelay"
                />
                <span class="unit">ms</span>
              </div>
            </div>
            <p class="param-hint">摇杆推至冲程黄区后，停止输入等待多久触发自动向蓝圈滑移。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider"
                min="0"
                max="500"
                step="10"
                v-model.number="physicsConfig.falloffDelay"
              />
              <span class="range-val">{{ physicsConfig.falloffDelay }} ms</span>
            </div>
          </div>

          <!-- 回落衰减速度 -->
          <div class="param-item">
            <div class="param-label-row">
              <span class="param-name">回落速度衰减率 (Decay Rate)</span>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="0.01"
                  max="0.5"
                  step="0.01"
                  v-model.number="physicsConfig.decayRate"
                />
              </div>
            </div>
            <p class="param-hint">每帧向蓝圈停靠的逼近速度比例，数值越大概率收敛越迅捷。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider"
                min="0.01"
                max="0.5"
                step="0.01"
                v-model.number="physicsConfig.decayRate"
              />
              <span class="range-val">{{ Number(physicsConfig.decayRate).toFixed(2) }}</span>
            </div>
          </div>
        </section>

        <!-- 分组 3: 灵敏度与分区防抖 -->
        <section class="param-group">
          <div class="group-title">
            <Zap :size="16" />
            <span>⚡ 灵敏度与防抖容差</span>
          </div>

          <!-- 基础灵敏度 -->
          <div class="param-item">
            <div class="param-label-row">
              <span class="param-name">移动灵敏度 (Sensitivity)</span>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="0.1"
                  max="3.0"
                  step="0.05"
                  v-model.number="physicsConfig.moveSpeed"
                />
                <span class="unit">x</span>
              </div>
            </div>
            <p class="param-hint">摇杆/鼠标物理输入位移的响应放大系数。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider"
                min="0.1"
                max="3.0"
                step="0.05"
                v-model.number="physicsConfig.moveSpeed"
              />
              <span class="range-val">{{ Number(physicsConfig.moveSpeed).toFixed(2) }}x</span>
            </div>
          </div>

          <!-- 分区防抖容差 -->
          <div class="param-item">
            <div class="param-label-row">
              <span class="param-name">分区锁定防抖容差 (Inescapable Margin)</span>
              <div class="param-input-wrap">
                <input
                  type="number"
                  class="number-input"
                  min="0"
                  max="15"
                  step="0.5"
                  v-model.number="physicsConfig.inescapableMargin"
                />
                <span class="unit">°</span>
              </div>
            </div>
            <p class="param-hint">选中扇区后两翼的吸附防抖扩展角，有效过滤手部微小抖动误切换。</p>
            <div class="slider-row">
              <input
                type="range"
                class="range-slider"
                min="0"
                max="15"
                step="0.5"
                v-model.number="physicsConfig.inescapableMargin"
              />
              <span class="range-val">{{ Number(physicsConfig.inescapableMargin).toFixed(1) }}°</span>
            </div>
          </div>
        </section>
      </div>

      <!-- 底部操作栏 -->
      <footer class="panel-footer">
        <div class="footer-actions">
          <button class="btn btn-primary" type="button" @click="handleSave">
            <Save :size="16" />
            <span>保存设置</span>
          </button>
          <button class="btn btn-secondary" type="button" @click="handleRestoreDefaults">
            <RotateCcw :size="16" />
            <span>恢复默认</span>
          </button>
          <button class="btn btn-secondary" type="button" @click="handleResetJoystick">
            <Crosshair :size="16" />
            <span>摇杆归零</span>
          </button>
        </div>

        <transition name="fade">
          <div v-if="saveMessage" class="status-tip" :class="{ success: isSuccess, error: !isSuccess }">
            {{ saveMessage }}
          </div>
        </transition>
      </footer>
    </div>

    <!-- 右侧面板：视觉映射台 -->
    <div class="visual-panel">
      <div class="panel-header">
        <div class="header-icon-wrap visual-icon-wrap">
          <Target :size="20" class="header-icon" />
        </div>
        <div>
          <h2 class="panel-title">摇杆物理与几何视觉映射台</h2>
          <p class="panel-desc">即时双向联动响应参数调节，支持在此区域按住鼠标拖动实测手感。</p>
        </div>
      </div>

      <!-- 图例说明 Bar -->
      <div class="legend-bar">
        <div class="legend-item">
          <span class="legend-dot white-dot"></span>
          <span>白圈: 死区 ({{ physicsConfig.radii.deadzone }}px)</span>
        </div>
        <div class="legend-item">
          <span class="legend-dot blue-dot"></span>
          <span>蓝圈: 停靠激活 ({{ physicsConfig.radii.settle }}px)</span>
        </div>
        <div class="legend-item">
          <span class="legend-dot gold-dot"></span>
          <span>黄圈: 最大限制 ({{ physicsConfig.radii.maxInput }}px)</span>
        </div>
        <div class="legend-item">
          <span class="legend-dot red-dot"></span>
          <span>红点: 实时摇杆</span>
        </div>
      </div>

      <!-- SVG 画布区域 -->
      <div
        class="canvas-container"
        ref="canvasRef"
        @pointerdown="onPointerDown"
        @pointermove="onPointerMove"
        @pointerup="onPointerUp"
        @pointerleave="onPointerUp"
      >
        <svg
          v-if="currentWheel && renderedGeometry.length > 0"
          viewBox="-225 -225 450 450"
          class="joystick-svg"
        >
          <!-- 定义滤镜与渐变 -->
          <defs>
            <radialGradient id="deadzone-gradient" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stop-color="rgba(255,255,255,0.06)" />
              <stop offset="100%" stop-color="rgba(255,255,255,0.18)" />
            </radialGradient>
            <filter id="glow-red" x="-50%" y="-50%" width="200%" height="200%">
              <feDropShadow dx="0" dy="0" stdDeviation="4" flood-color="#ef4444" flood-opacity="0.9" />
            </filter>
            <filter id="glow-gold" x="-50%" y="-50%" width="200%" height="200%">
              <feDropShadow dx="0" dy="0" stdDeviation="3" flood-color="#f59e0b" flood-opacity="0.5" />
            </filter>
          </defs>

          <!-- 背景坐标网格基准线 -->
          <g class="grid-lines" opacity="0.15">
            <line x1="-220" y1="0" x2="220" y2="0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="2 2" />
            <line x1="0" y1="-220" x2="0" y2="220" stroke="#94a3b8" stroke-width="1" stroke-dasharray="2 2" />
            <circle cx="0" cy="0" r="100" fill="none" stroke="#94a3b8" stroke-width="0.5" stroke-dasharray="3 3" />
            <circle cx="0" cy="0" r="180" fill="none" stroke="#94a3b8" stroke-width="0.5" stroke-dasharray="3 3" />
          </g>

          <!-- 扇区几何切片与边界线 -->
          <g
            v-for="geo in renderedGeometry"
            :key="geo.index"
            class="sector-group"
            :class="{ highlighted: selectedIndex === geo.index }"
          >
            <!-- 扇区填充面（外弧随 maxInput 动态缩放） -->
            <path :d="geo.sectorPath" class="sector-fill" />

            <!-- 扇区中心线 -->
            <line x1="0" y1="0" :x2="geo.centerLineX" :y2="geo.centerLineY" class="boundary-line centerline" />

            <!-- 扇区初始进入边界线 (虚线) -->
            <line x1="0" y1="0" :x2="geo.enterLine1X" :y2="geo.enterLine1Y" class="boundary-line enter-boundary" />
            <line x1="0" y1="0" :x2="geo.enterLine2X" :y2="geo.enterLine2Y" class="boundary-line enter-boundary" />

            <!-- 扇区锁定防抖边界线 (实线，随 inescapableMargin 缩放) -->
            <line x1="0" y1="0" :x2="geo.inescapableLine1X" :y2="geo.inescapableLine1Y" class="boundary-line inescapable-boundary" />
            <line x1="0" y1="0" :x2="geo.inescapableLine2X" :y2="geo.inescapableLine2Y" class="boundary-line inescapable-boundary" />
          </g>

          <!-- 蓝圈：停靠激活半径 (动态响应 settle) -->
          <circle
            cx="0"
            cy="0"
            :r="physicsConfig.radii.settle"
            class="settle-circle"
          />

          <!-- 黄圈：最大输入限制半径 (动态响应 maxInput) -->
          <circle
            cx="0"
            cy="0"
            :r="physicsConfig.radii.maxInput"
            class="max-input-circle"
          />

          <!-- 白圈：死区半径 (动态响应 deadzone) -->
          <circle
            cx="0"
            cy="0"
            :r="physicsConfig.radii.deadzone"
            class="deadzone-circle"
            :class="{ 'deadzone-active': selectedIndex === -1 }"
          />

          <!-- 摇杆中心指示与发光红点 -->
          <g class="joystick-pointer">
            <!-- 连线矢量 -->
            <line
              x1="0"
              y1="0"
              :x2="internalCoords.x"
              :y2="internalCoords.y"
              class="pointer-line"
            />
            <!-- 实时发光红点 -->
            <circle
              :cx="internalCoords.x"
              :cy="internalCoords.y"
              r="7"
              class="pointer-dot"
              filter="url(#glow-red)"
            />
            <circle
              :cx="internalCoords.x"
              :cy="internalCoords.y"
              r="3"
              fill="#ffffff"
            />
          </g>
        </svg>

        <div v-else class="placeholder">
          <span>正在加载轮盘配置几何数据...</span>
        </div>

        <!-- 悬浮提示拖拽测试 -->
        <div class="drag-hint">
          <span>💡 可在此画布直接拖拽鼠标模拟物理摇杆</span>
        </div>
      </div>

      <!-- 实时状态与读数面板 -->
      <div class="status-dashboard">
        <div class="status-card">
          <div class="card-label">摇杆实时坐标与模长</div>
          <div class="card-value font-mono">
            <span>X: <strong :class="{ positive: internalCoords.x > 0, negative: internalCoords.x < 0 }">{{ internalCoords.x >= 0 ? '+' : '' }}{{ internalCoords.x.toFixed(1) }}</strong></span>
            <span class="divider">|</span>
            <span>Y: <strong :class="{ positive: internalCoords.y > 0, negative: internalCoords.y < 0 }">{{ internalCoords.y >= 0 ? '+' : '' }}{{ internalCoords.y.toFixed(1) }}</strong></span>
            <span class="divider">|</span>
            <span>模长 R: <strong class="highlight-val">{{ currentDistance.toFixed(1) }}</strong> px</span>
          </div>
        </div>

        <div class="status-card">
          <div class="card-label">物理区域状态</div>
          <div class="card-value">
            <span class="zone-tag" :class="zoneStateClass">
              {{ zoneStateText }}
            </span>
          </div>
        </div>

        <div class="status-card">
          <div class="card-label">当前命中扇区</div>
          <div class="card-value">
            <span v-if="selectedIndex !== -1 && geometry[selectedIndex]" class="active-sector-tag">
              🎯 {{ geometry[selectedIndex]?.label || geometry[selectedIndex]?.action?.name || `扇区 ${selectedIndex + 1}` }}
            </span>
            <span v-else class="inactive-sector-tag">
              ⚪ 无扇区激活（处于死区）
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import {
  Clock,
  Crosshair,
  RotateCcw,
  Save,
  SlidersHorizontal,
  Target,
  Zap,
} from '@lucide/vue'
import { useRadialInput } from '../../../composables/useRadialInput'
import { useRadialMenuLogic } from '../../../composables/useRadialMenuLogic'
import { useMenuState } from '../../../composables/useMenuState'
import { physicsConfig, resetPhysicsConfig } from '../../../config/physics'
import { themeConfig } from '../../../config/theme'
import { resetStorePhysicsConfig, saveConfiguration } from '../../../store'
import type { GeometrySegment } from '../../../types'

// 轮盘状态与物理链条
const { activeMenuItems, currentWheel } = useMenuState()
const {
  state: inputState,
  handleMove,
  reset: resetInputState,
  stop: stopInputLoop,
} = useRadialInput(physicsConfig)

const {
  state: menuState,
  geometry,
  updateSelection,
} = useRadialMenuLogic(inputState, {
  items: activeMenuItems,
  physics: physicsConfig,
  theme: themeConfig,
})

const selectedIndex = computed(() => menuState.selectedIndex)
const internalCoords = computed(() => inputState.coords)

// 模长与物理状态
const currentDistance = computed(() => {
  return Math.sqrt(internalCoords.value.x ** 2 + internalCoords.value.y ** 2)
})

const zoneStateClass = computed(() => {
  const d = currentDistance.value
  if (d < physicsConfig.radii.deadzone) return 'zone-deadzone'
  if (d <= physicsConfig.radii.settle) return 'zone-settle'
  return 'zone-max'
})

const zoneStateText = computed(() => {
  const d = currentDistance.value
  if (d < physicsConfig.radii.deadzone) return '⚪ 中心死区 (待命中)'
  if (d <= physicsConfig.radii.settle) return '🔵 停靠区 (稳定激活)'
  return '🟡 冲程黄区 (阻尼回落中)'
})

// 保存与提示状态
const saveMessage = ref<string>('')
const isSuccess = ref<boolean>(true)
let messageTimer: ReturnType<typeof setTimeout> | null = null

function showMessage(msg: string, success = true) {
  saveMessage.value = msg
  isSuccess.value = success
  if (messageTimer) clearTimeout(messageTimer)
  messageTimer = setTimeout(() => {
    saveMessage.value = ''
  }, 3000)
}

async function handleSave() {
  try {
    const result = await saveConfiguration()
    if (result.success) {
      showMessage('摇杆物理配置已成功保存！', true)
    } else {
      showMessage(result.message || '保存配置失败', false)
    }
  } catch (e) {
    showMessage(`保存出错: ${String(e)}`, false)
  }
}

function handleRestoreDefaults() {
  resetStorePhysicsConfig()
  resetPhysicsConfig()
  showMessage('已恢复出厂推荐物理参数', true)
}

function handleResetJoystick() {
  resetInputState()
}

// 视觉映射台：画布交互拖拽测试
const canvasRef = ref<HTMLDivElement | null>(null)
let isDraggingPointer = false
let lastPointerPos = { x: 0, y: 0 }

function onPointerDown(e: PointerEvent) {
  isDraggingPointer = true
  lastPointerPos = { x: e.clientX, y: e.clientY }
  if (canvasRef.value) {
    canvasRef.value.setPointerCapture(e.pointerId)
  }
}

function onPointerMove(e: PointerEvent) {
  if (!isDraggingPointer) return
  const dx = e.clientX - lastPointerPos.x
  const dy = e.clientY - lastPointerPos.y
  lastPointerPos = { x: e.clientX, y: e.clientY }
  handleMove(dx, dy)
}

function onPointerUp(e: PointerEvent) {
  if (!isDraggingPointer) return
  isDraggingPointer = false
  if (canvasRef.value && canvasRef.value.hasPointerCapture(e.pointerId)) {
    canvasRef.value.releasePointerCapture(e.pointerId)
  }
}

// 动画与系统事件订阅
let rafId: number | null = null
const unsubscribers: Array<() => void> = []

onMounted(() => {
  const syncState = () => {
    updateSelection()
    rafId = requestAnimationFrame(syncState)
  }
  rafId = requestAnimationFrame(syncState)

  const unsubJoystick = window.electronAPI?.onJoystickEvent?.((event: unknown) => {
    if (event && typeof event === 'object' && 'type' in event) {
      const ev = event as { type: string; dx?: number; dy?: number }
      if (ev.type === 'joystickmove' && typeof ev.dx === 'number' && typeof ev.dy === 'number') {
        handleMove(ev.dx, ev.dy)
      }
    }
  })
  if (typeof unsubJoystick === 'function') {
    unsubscribers.push(unsubJoystick)
  }

  const unsubReset = window.electronAPI?.onReset?.(() => {
    resetInputState()
  })
  if (typeof unsubReset === 'function') {
    unsubscribers.push(unsubReset)
  }
})

onUnmounted(() => {
  if (rafId !== null) {
    cancelAnimationFrame(rafId)
    rafId = null
  }
  stopInputLoop?.()
  if (messageTimer) clearTimeout(messageTimer)
  for (const unsub of unsubscribers) {
    unsub()
  }
  unsubscribers.length = 0
})

// 几何渲染计算
const lineLength = 220
const toRadians = (angle: number) => angle * (Math.PI / 180)
const getLineEndX = (angle: number) => lineLength * Math.cos(toRadians(angle))
const getLineEndY = (angle: number) => lineLength * Math.sin(toRadians(angle))

const computeSectorPath = (item: GeometrySegment) => {
  if (!item || !item.enter) return ''
  const r = physicsConfig.radii.maxInput
  const startAngle = item.enter[0]
  const endAngle = item.enter[1]
  const p1 = {
    x: r * Math.cos(toRadians(startAngle)),
    y: r * Math.sin(toRadians(startAngle)),
  }
  const p2 = {
    x: r * Math.cos(toRadians(endAngle)),
    y: r * Math.sin(toRadians(endAngle)),
  }
  const largeArcFlag = endAngle - startAngle <= 180 ? '0' : '1'
  return `M 0 0 L ${p1.x} ${p1.y} A ${r} ${r} 0 ${largeArcFlag} 1 ${p2.x} ${p2.y} Z`
}

const renderedGeometry = computed(() => {
  return geometry.value.map((item) => ({
    index: item.index,
    sectorPath: computeSectorPath(item),
    centerLineX: getLineEndX(item.centerAngle),
    centerLineY: getLineEndY(item.centerAngle),
    enterLine1X: getLineEndX(item.enter[0]),
    enterLine1Y: getLineEndY(item.enter[0]),
    enterLine2X: getLineEndX(item.enter[1]),
    enterLine2Y: getLineEndY(item.enter[1]),
    inescapableLine1X: getLineEndX(item.inescapable[0]),
    inescapableLine1Y: getLineEndY(item.inescapable[0]),
    inescapableLine2X: getLineEndX(item.inescapable[1]),
    inescapableLine2Y: getLineEndY(item.inescapable[1]),
  }))
})
</script>

<style scoped>
.joystick-settings-wrapper {
  display: grid;
  grid-template-columns: 1.15fr 1fr;
  gap: 20px;
  height: calc(100vh - 120px);
  min-height: 560px;
  box-sizing: border-box;
}

/* 左右面板通用卡片风格 */
.settings-panel,
.visual-panel {
  background: #1e1e2e;
  border: 1px solid #313244;
  border-radius: 12px;
  padding: 18px 20px;
  display: flex;
  flex-direction: column;
  color: #cdd6f4;
  min-width: 0;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.25);
  box-sizing: border-box;
}

/* 头部样式 */
.panel-header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding-bottom: 14px;
  border-bottom: 1px solid #313244;
  flex-shrink: 0;
}

.header-icon-wrap {
  width: 36px;
  height: 36px;
  border-radius: 8px;
  background: rgba(137, 180, 250, 0.15);
  display: flex;
  align-items: center;
  justify-content: center;
  color: #89b4fa;
}

.visual-icon-wrap {
  background: rgba(245, 158, 11, 0.15);
  color: #f59e0b;
}

.panel-title {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  color: #cdd6f4;
}

.panel-desc {
  margin: 2px 0 0;
  font-size: 12px;
  color: #a6adc8;
}

/* 左侧滚动区域 */
.settings-scroll-area {
  flex: 1;
  overflow-y: auto;
  padding-right: 8px;
  margin: 14px 0;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.settings-scroll-area::-webkit-scrollbar {
  width: 6px;
}
.settings-scroll-area::-webkit-scrollbar-thumb {
  background: #45475a;
  border-radius: 3px;
}
.settings-scroll-area::-webkit-scrollbar-thumb:hover {
  background: #585b70;
}

/* 参数分组 */
.param-group {
  background: #181825;
  border: 1px solid #313244;
  border-radius: 8px;
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.group-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: #89b4fa;
  padding-bottom: 8px;
  border-bottom: 1px solid #313244;
}

/* 单个参数调节项 */
.param-item {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.param-label-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.param-name-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
}

.circle-badge {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex-shrink: 0;
}

.white-badge {
  background: #ffffff;
  box-shadow: 0 0 6px rgba(255, 255, 255, 0.6);
}
.blue-badge {
  background: #66aaff;
  box-shadow: 0 0 6px rgba(102, 170, 255, 0.6);
}
.gold-badge {
  background: #f59e0b;
  box-shadow: 0 0 6px rgba(245, 158, 11, 0.6);
}

.param-name {
  font-size: 13px;
  font-weight: 500;
  color: #cdd6f4;
}

.param-hint {
  margin: 0;
  font-size: 11px;
  color: #9399b2;
}

.param-input-wrap {
  display: flex;
  align-items: center;
  gap: 4px;
}

.number-input {
  width: 60px;
  height: 26px;
  background: #111827;
  border: 1px solid #45475a;
  border-radius: 4px;
  color: #89b4fa;
  font-family: monospace;
  font-size: 12px;
  text-align: right;
  padding: 0 6px;
  box-sizing: border-box;
}

.number-input:focus {
  outline: none;
  border-color: #89b4fa;
}

.unit {
  font-size: 11px;
  color: #6c7086;
}

/* 滑块 Slider */
.slider-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.range-slider {
  flex: 1;
  height: 5px;
  appearance: none;
  background: #313244;
  border-radius: 3px;
  outline: none;
  cursor: pointer;
}

.range-slider::-webkit-slider-thumb {
  appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: #89b4fa;
  cursor: pointer;
  box-shadow: 0 0 6px rgba(137, 180, 250, 0.6);
  transition: transform 0.1s ease;
}

.white-slider::-webkit-slider-thumb {
  background: #ffffff;
  box-shadow: 0 0 6px rgba(255, 255, 255, 0.8);
}

.blue-slider::-webkit-slider-thumb {
  background: #66aaff;
  box-shadow: 0 0 6px rgba(102, 170, 255, 0.8);
}

.gold-slider::-webkit-slider-thumb {
  background: #f59e0b;
  box-shadow: 0 0 6px rgba(245, 158, 11, 0.8);
}

.range-slider::-webkit-slider-thumb:hover {
  transform: scale(1.2);
}

.range-val {
  min-width: 54px;
  font-family: monospace;
  font-size: 11px;
  color: #a6adc8;
  text-align: right;
}

/* 底部操作栏 */
.panel-footer {
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 12px;
  border-top: 1px solid #313244;
}

.footer-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  border-radius: 6px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
  border: none;
}

.btn-primary {
  background: linear-gradient(135deg, #3b82f6, #1d4ed8);
  color: #ffffff;
  box-shadow: 0 2px 10px rgba(29, 78, 216, 0.3);
}

.btn-primary:hover {
  filter: brightness(1.1);
}

.btn-secondary {
  background: #313244;
  color: #cdd6f4;
  border: 1px solid #45475a;
}

.btn-secondary:hover {
  background: #45475a;
  color: #ffffff;
}

.status-tip {
  font-size: 12px;
  padding: 6px 12px;
  border-radius: 6px;
  font-weight: 500;
}

.status-tip.success {
  background: rgba(166, 227, 161, 0.15);
  color: #a6e3a1;
  border: 1px solid rgba(166, 227, 161, 0.3);
}

.status-tip.error {
  background: rgba(243, 139, 168, 0.15);
  color: #f38ba8;
  border: 1px solid rgba(243, 139, 168, 0.3);
}

/* 右侧图例 */
.legend-bar {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  padding: 10px 12px;
  margin-top: 10px;
  background: #181825;
  border-radius: 6px;
  border: 1px solid #313244;
  font-size: 11px;
  color: #a6adc8;
}

.legend-item {
  display: flex;
  align-items: center;
  gap: 6px;
}

.legend-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.white-dot {
  background: #ffffff;
}
.blue-dot {
  background: #66aaff;
}
.gold-dot {
  background: #f59e0b;
}
.red-dot {
  background: #ef4444;
}

/* SVG 画布容器 */
.canvas-container {
  flex: 1;
  position: relative;
  background: #111827;
  border: 1px solid #313244;
  border-radius: 8px;
  margin-top: 12px;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: crosshair;
  user-select: none;
  min-height: 280px;
}

.joystick-svg {
  width: 100%;
  height: 100%;
  max-height: 380px;
}

.drag-hint {
  position: absolute;
  top: 8px;
  right: 10px;
  background: rgba(17, 24, 39, 0.75);
  border: 1px solid #313244;
  border-radius: 4px;
  padding: 3px 8px;
  font-size: 11px;
  color: #9399b2;
  pointer-events: none;
}

.placeholder {
  color: #6c7086;
  font-size: 13px;
}

/* SVG 元素样式 */
.deadzone-circle {
  fill: rgba(255, 255, 255, 0.08);
  stroke: #ffffff;
  stroke-width: 1.5;
  stroke-dasharray: 3 3;
  transition: all 0.1s ease;
}

.deadzone-active {
  fill: rgba(255, 255, 255, 0.18);
  stroke-width: 2;
  stroke-dasharray: none;
}

.settle-circle {
  fill: none;
  stroke: #66aaff;
  stroke-width: 1.5;
  stroke-dasharray: 5 4;
}

.max-input-circle {
  fill: none;
  stroke: #f59e0b;
  stroke-width: 2;
}

.boundary-line {
  transition: stroke 0.15s ease-out;
}

.centerline {
  stroke: #45475a;
  stroke-width: 0.75;
}

.enter-boundary {
  stroke: #405c73;
  stroke-width: 1;
  stroke-dasharray: 4 4;
}

.inescapable-boundary {
  stroke: #733d3d;
  stroke-width: 1.5;
}

.sector-fill {
  fill: rgba(147, 153, 178, 0.04);
  transition: fill 0.15s ease-out;
}

.sector-group.highlighted .sector-fill {
  fill: rgba(245, 158, 11, 0.2);
}

.sector-group.highlighted .centerline {
  stroke: #ffffff;
  stroke-width: 1.2;
}

.sector-group.highlighted .enter-boundary {
  stroke: #66aaff;
}

.sector-group.highlighted .inescapable-boundary {
  stroke: #ef4444;
  stroke-width: 2;
}

.pointer-line {
  stroke: rgba(239, 68, 68, 0.5);
  stroke-width: 1.5;
  stroke-dasharray: 3 3;
}

.pointer-dot {
  fill: #ef4444;
  transition: r 0.05s ease;
}

/* 状态 Dashboard */
.status-dashboard {
  margin-top: 12px;
  display: grid;
  grid-template-columns: 1.2fr 1fr 1.2fr;
  gap: 10px;
  flex-shrink: 0;
}

.status-card {
  background: #181825;
  border: 1px solid #313244;
  border-radius: 6px;
  padding: 8px 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.card-label {
  font-size: 11px;
  color: #9399b2;
}

.card-value {
  font-size: 12px;
  display: flex;
  align-items: center;
  gap: 6px;
  white-space: nowrap;
}

.font-mono {
  font-family: monospace;
}

.divider {
  color: #45475a;
}

.positive {
  color: #a6e3a1;
}

.negative {
  color: #f38ba8;
}

.highlight-val {
  color: #f59e0b;
}

.zone-tag {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 6px;
  border-radius: 4px;
}

.zone-deadzone {
  background: rgba(255, 255, 255, 0.1);
  color: #cdd6f4;
}

.zone-settle {
  background: rgba(102, 170, 255, 0.2);
  color: #66aaff;
}

.zone-max {
  background: rgba(245, 158, 11, 0.2);
  color: #f59e0b;
}

.active-sector-tag {
  font-size: 11px;
  font-weight: 600;
  color: #a6e3a1;
  background: rgba(166, 227, 161, 0.15);
  padding: 2px 6px;
  border-radius: 4px;
}

.inactive-sector-tag {
  font-size: 11px;
  color: #9399b2;
}

@media (max-width: 1080px) {
  .joystick-settings-wrapper {
    grid-template-columns: 1fr;
    height: auto;
  }
  .status-dashboard {
    grid-template-columns: 1fr;
  }
}
</style>
