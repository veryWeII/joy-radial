<template>
  <div class="joystick-settings-wrapper">
    <!-- 左侧面板：参数设置台 -->
    <div class="settings-panel">
      <div class="panel-header">
        <div class="header-icon-wrap">
          <SlidersHorizontal :size="18" class="header-icon" />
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
            <Target :size="15" />
            <span>几何检测范围（三圈半径）</span>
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
            <Clock :size="15" />
            <span>黄区物理回落（阻尼平滑）</span>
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
            <Zap :size="15" />
            <span>灵敏度与防抖容差</span>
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
            <Save :size="15" />
            <span>保存设置</span>
          </button>
          <button class="btn btn-secondary" type="button" @click="handleRestoreDefaults">
            <RotateCcw :size="15" />
            <span>恢复默认</span>
          </button>
          <button class="btn btn-secondary" type="button" @click="handleResetJoystick">
            <Crosshair :size="15" />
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
          <Target :size="18" class="header-icon" />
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
              <stop offset="0%" stop-color="rgba(255,255,255,0.95)" />
              <stop offset="100%" stop-color="rgba(241,245,249,0.85)" />
            </radialGradient>
            <filter id="glow-red" x="-50%" y="-50%" width="200%" height="200%">
              <feDropShadow dx="0" dy="1" stdDeviation="3" flood-color="#ef4444" flood-opacity="0.6" />
            </filter>
            <filter id="glow-gold" x="-50%" y="-50%" width="200%" height="200%">
              <feDropShadow dx="0" dy="1" stdDeviation="3" flood-color="#f59e0b" flood-opacity="0.4" />
            </filter>
          </defs>

          <!-- 背景坐标网格基准线 -->
          <g class="grid-lines">
            <line x1="-220" y1="0" x2="220" y2="0" stroke="#e2e8f0" stroke-width="1" stroke-dasharray="3 3" />
            <line x1="0" y1="-220" x2="0" y2="220" stroke="#e2e8f0" stroke-width="1" stroke-dasharray="3 3" />
            <circle cx="0" cy="0" r="100" fill="none" stroke="#e2e8f0" stroke-width="0.75" stroke-dasharray="4 4" />
            <circle cx="0" cy="0" r="180" fill="none" stroke="#e2e8f0" stroke-width="0.75" stroke-dasharray="4 4" />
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
            <span>R: <strong class="highlight-val">{{ currentDistance.toFixed(1) }}</strong> px</span>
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
              ⚪ 无扇区激活（中心死区）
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

// 轮盘状态与物理链条
const { activeMenuItems, currentWheel } = useMenuState()
const {
  state: inputState,
  handleMove,
  reset: resetInputState,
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
      showMessage(`保存失败：${result.message || '未知错误'}`, false)
    }
  } catch (error) {
    showMessage(`保存失败：${String(error)}`, false)
  }
}

function handleRestoreDefaults() {
  resetPhysicsConfig()
  resetStorePhysicsConfig()
  showMessage('已恢复至默认物理参数（请点击保存生效）', true)
}

function handleResetJoystick() {
  resetInputState()
}

// 硬件轮盘事件监听与生命周期管理
let cleanupJoystick: (() => void) | null = null
let rafId: number | null = null

onMounted(() => {
  // 1. 注册硬件轮盘事件监听
  if (window.electronAPI?.onJoystickEvent) {
    cleanupJoystick = window.electronAPI.onJoystickEvent((event: any) => {
      if (event && event.type === 'joystickmove') {
        handleMove(event.dx, event.dy)
      }
    })
  }

  // 2. 启动 RAF 循环驱动扇区高亮与实时判定
  const runLogicLoop = () => {
    updateSelection()
    rafId = requestAnimationFrame(runLogicLoop)
  }
  rafId = requestAnimationFrame(runLogicLoop)
})

onUnmounted(() => {
  if (cleanupJoystick) {
    cleanupJoystick()
    cleanupJoystick = null
  }
  if (rafId !== null) {
    cancelAnimationFrame(rafId)
    rafId = null
  }
  if (messageTimer) {
    clearTimeout(messageTimer)
    messageTimer = null
  }
})

// 鼠标拖拽模拟摇杆（增量计算）
const canvasRef = ref<HTMLElement | null>(null)
const isDragging = ref(false)
let lastPointerPos = { x: 0, y: 0 }

function onPointerDown(e: PointerEvent) {
  isDragging.value = true
  lastPointerPos = { x: e.clientX, y: e.clientY }
  if (canvasRef.value) {
    canvasRef.value.setPointerCapture(e.pointerId)
  }
}

function onPointerMove(e: PointerEvent) {
  if (!isDragging.value) return
  const dx = e.clientX - lastPointerPos.x
  const dy = e.clientY - lastPointerPos.y
  lastPointerPos = { x: e.clientX, y: e.clientY }
  if (dx !== 0 || dy !== 0) {
    handleMove(dx, dy)
  }
}

function onPointerUp(e: PointerEvent) {
  if (!isDragging.value) return
  isDragging.value = false
  if (canvasRef.value && canvasRef.value.hasPointerCapture(e.pointerId)) {
    canvasRef.value.releasePointerCapture(e.pointerId)
  }
}
// 渲染几何线段与扇区弧线
const maxDisplayRadius = computed(() => Math.max(physicsConfig.radii.maxInput + 15, 140))

function getLineEndX(angleDeg: number) {
  const rad = (angleDeg * Math.PI) / 180
  return maxDisplayRadius.value * Math.cos(rad)
}

function getLineEndY(angleDeg: number) {
  const rad = (angleDeg * Math.PI) / 180
  return maxDisplayRadius.value * Math.sin(rad)
}

function createSectorArcPath(startDeg: number, endDeg: number, outerR: number, innerR = 0) {
  const startRad = (startDeg * Math.PI) / 180
  const endRad = (endDeg * Math.PI) / 180

  const x1 = outerR * Math.cos(startRad)
  const y1 = outerR * Math.sin(startRad)
  const x2 = outerR * Math.cos(endRad)
  const y2 = outerR * Math.sin(endRad)

  const largeArc = endDeg - startDeg > 180 ? 1 : 0

  if (innerR === 0) {
    return `M 0 0 L ${x1} ${y1} A ${outerR} ${outerR} 0 ${largeArc} 1 ${x2} ${y2} Z`
  }

  const ix1 = innerR * Math.cos(endRad)
  const iy1 = innerR * Math.sin(endRad)
  const ix2 = innerR * Math.cos(startRad)
  const iy2 = innerR * Math.sin(startRad)

  return `M ${x1} ${y1} A ${outerR} ${outerR} 0 ${largeArc} 1 ${x2} ${y2} L ${ix1} ${iy1} A ${innerR} ${innerR} 0 ${largeArc} 0 ${ix2} ${iy2} Z`
}

const renderedGeometry = computed(() => {
  return geometry.value.map((item) => ({
    ...item,
    sectorPath: createSectorArcPath(
      item.enter[0],
      item.enter[1],
      physicsConfig.radii.maxInput,
      physicsConfig.radii.deadzone
    ),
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
  grid-template-columns: 1.12fr 1fr;
  gap: 20px;
  height: calc(100vh - 110px);
  min-height: 560px;
  box-sizing: border-box;
}

/* 左右面板通用卡片风格 */
.settings-panel,
.visual-panel {
  background: var(--bg-card);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  padding: 18px 20px;
  display: flex;
  flex-direction: column;
  color: var(--text-main);
  min-width: 0;
  box-shadow: var(--shadow-card);
  box-sizing: border-box;
}

/* 头部样式 */
.panel-header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border-light);
  flex-shrink: 0;
}

.header-icon-wrap {
  width: 36px;
  height: 36px;
  border-radius: var(--radius-md);
  background: var(--primary-light);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--primary);
}

.visual-icon-wrap {
  background: #fef3c7;
  color: #d97706;
}

.panel-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
}

.panel-desc {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--text-muted);
}

/* 左侧滚动区域 */
.settings-scroll-area {
  flex: 1;
  overflow-y: auto;
  padding-right: 6px;
  margin: 14px 0;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.settings-scroll-area::-webkit-scrollbar {
  width: 5px;
}
.settings-scroll-area::-webkit-scrollbar-thumb {
  background: #cbd5e1;
  border-radius: 9999px;
}
.settings-scroll-area::-webkit-scrollbar-thumb:hover {
  background: #94a3b8;
}

/* 参数分组 */
.param-group {
  background: var(--bg-canvas);
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 13px;
}

.group-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-main);
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border-subtle);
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
  width: 9px;
  height: 9px;
  border-radius: 50%;
  flex-shrink: 0;
}

.white-badge {
  background: #ffffff;
  border: 1.5px solid #64748b;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.1);
}
.blue-badge {
  background: #2563eb;
  box-shadow: 0 1px 3px rgba(37, 99, 235, 0.35);
}
.gold-badge {
  background: #f59e0b;
  box-shadow: 0 1px 3px rgba(245, 158, 11, 0.35);
}

.param-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-regular);
}

.param-hint {
  margin: 0;
  font-size: 11px;
  color: var(--text-muted);
  line-height: 1.4;
}

.param-input-wrap {
  display: flex;
  align-items: center;
  gap: 4px;
}

.number-input {
  width: 64px;
  height: 28px;
  background: #ffffff;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  color: var(--text-main);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 12px;
  font-weight: 600;
  text-align: right;
  padding: 0 6px;
  box-sizing: border-box;
  transition: border-color 0.15s, box-shadow 0.15s;
}

.number-input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.unit {
  font-size: 11px;
  color: var(--text-muted);
  font-weight: 500;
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
  background: var(--border-subtle);
  border-radius: 3px;
  outline: none;
  cursor: pointer;
}

.range-slider::-webkit-slider-thumb {
  appearance: none;
  width: 15px;
  height: 15px;
  border-radius: 50%;
  background: var(--primary);
  cursor: pointer;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.18);
  transition: transform 0.1s ease;
  border: 2px solid #ffffff;
}

.white-slider::-webkit-slider-thumb {
  background: #ffffff;
  border: 2px solid #64748b;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
}

.blue-slider::-webkit-slider-thumb {
  background: #2563eb;
  border: 2px solid #ffffff;
  box-shadow: 0 1px 4px rgba(37, 99, 235, 0.4);
}

.gold-slider::-webkit-slider-thumb {
  background: #f59e0b;
  border: 2px solid #ffffff;
  box-shadow: 0 1px 4px rgba(245, 158, 11, 0.4);
}

.range-slider::-webkit-slider-thumb:hover {
  transform: scale(1.2);
}

.range-val {
  min-width: 56px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 11px;
  font-weight: 600;
  color: var(--text-regular);
  text-align: right;
}

/* 底部操作栏 */
.panel-footer {
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 14px;
  border-top: 1px solid var(--border-light);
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
  padding: 7px 14px;
  border-radius: var(--radius-sm);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
  border: 1px solid transparent;
}

.btn-primary {
  background: var(--primary);
  color: #ffffff;
  border-color: var(--primary);
  box-shadow: 0 1px 2px rgba(37, 99, 235, 0.2);
}

.btn-primary:hover {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.btn-secondary {
  background: #ffffff;
  color: var(--text-regular);
  border: 1px solid var(--border-strong);
}

.btn-secondary:hover {
  background: var(--bg-hover);
  border-color: var(--text-muted);
  color: var(--text-main);
}

.status-tip {
  font-size: 12px;
  padding: 6px 12px;
  border-radius: var(--radius-sm);
  font-weight: 500;
}

.status-tip.success {
  background: var(--success-subtle);
  color: var(--success);
  border: 1px solid rgba(22, 163, 74, 0.25);
}

.status-tip.error {
  background: var(--danger-subtle);
  color: var(--danger);
  border: 1px solid rgba(220, 38, 38, 0.25);
}

/* 右侧图例 */
.legend-bar {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  padding: 8px 12px;
  margin-top: 10px;
  background: var(--bg-canvas);
  border-radius: var(--radius-md);
  border: 1px solid var(--border-subtle);
  font-size: 11px;
  color: var(--text-regular);
  font-weight: 500;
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
  border: 1.5px solid #64748b;
}
.blue-dot {
  background: #2563eb;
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
  background: #f8fafc;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  margin-top: 12px;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: crosshair;
  user-select: none;
  min-height: 280px;
  box-shadow: inset 0 1px 3px rgba(0, 0, 0, 0.02);
}

.joystick-svg {
  width: 100%;
  height: 100%;
  max-height: 380px;
}

.drag-hint {
  position: absolute;
  top: 10px;
  right: 12px;
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-sm);
  padding: 4px 10px;
  font-size: 11px;
  color: var(--text-muted);
  pointer-events: none;
  backdrop-filter: blur(4px);
  box-shadow: var(--shadow-sm);
}

.placeholder {
  color: var(--text-muted);
  font-size: 13px;
}

/* SVG 元素样式 */
.deadzone-circle {
  fill: rgba(255, 255, 255, 0.85);
  stroke: #94a3b8;
  stroke-width: 1.5;
  stroke-dasharray: 4 4;
  transition: all 0.1s ease;
}

.deadzone-active {
  fill: rgba(241, 245, 249, 0.95);
  stroke: #64748b;
  stroke-width: 2;
  stroke-dasharray: none;
}

.settle-circle {
  fill: none;
  stroke: #3b82f6;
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
  stroke: #cbd5e1;
  stroke-width: 0.75;
}

.enter-boundary {
  stroke: #93c5fd;
  stroke-width: 1;
  stroke-dasharray: 4 4;
}

.inescapable-boundary {
  stroke: #fca5a5;
  stroke-width: 1.2;
}

.sector-fill {
  fill: rgba(148, 163, 184, 0.05);
  transition: fill 0.15s ease-out;
}

.sector-group.highlighted .sector-fill {
  fill: rgba(245, 158, 11, 0.12);
}

.sector-group.highlighted .centerline {
  stroke: #0f172a;
  stroke-width: 1.5;
}

.sector-group.highlighted .enter-boundary {
  stroke: #2563eb;
  stroke-width: 1.2;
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
  grid-template-columns: 1.25fr 1fr 1.2fr;
  gap: 10px;
  flex-shrink: 0;
}

.status-card {
  background: var(--bg-canvas);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  padding: 8px 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.card-label {
  font-size: 11px;
  color: var(--text-muted);
  font-weight: 500;
}

.card-value {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-main);
  display: flex;
  align-items: center;
  gap: 6px;
  white-space: nowrap;
}

.font-mono {
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

.divider {
  color: var(--border-strong);
}

.positive {
  color: var(--success);
}

.negative {
  color: var(--danger);
}

.highlight-val {
  color: #d97706;
  font-weight: 700;
}

.zone-tag {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 8px;
  border-radius: 4px;
}

.zone-deadzone {
  background: var(--bg-subtle);
  color: var(--text-regular);
  border: 1px solid var(--border-subtle);
}

.zone-settle {
  background: var(--primary-light);
  color: var(--primary);
  border: 1px solid var(--primary-border);
}

.zone-max {
  background: #fef3c7;
  color: #d97706;
  border: 1px solid #fde68a;
}

.active-sector-tag {
  font-size: 11px;
  font-weight: 600;
  color: var(--success);
  background: var(--success-subtle);
  border: 1px solid rgba(22, 163, 74, 0.2);
  padding: 2px 8px;
  border-radius: 4px;
}

.inactive-sector-tag {
  font-size: 11px;
  color: var(--text-muted);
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
