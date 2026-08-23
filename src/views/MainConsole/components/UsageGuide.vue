<template>
  <div class="guide-workbench">
    <header class="guide-header">
      <div>
        <h2>使用说明</h2>
        <p>快速了解轮盘呼出、选择、拖动配置和剪切板轮盘的主要操作。</p>
      </div>
    </header>

    <main class="guide-grid">
      <section class="guide-card">
        <div class="guide-visual wheel-visual">
          <div class="keycap">~</div>
          <svg viewBox="0 0 180 180" aria-hidden="true">
            <path v-for="index in 8" :key="index" :d="sectorPath(index - 1)" :class="{ active: index === 2 }" />
            <circle cx="90" cy="90" r="35" />
          </svg>
        </div>
        <div class="guide-copy">
          <h3>呼出与选择</h3>
          <p>按下 <kbd>~</kbd> 呼出轮盘。移动鼠标到扇区后松开呼出键，即执行当前扇区选中的动作。</p>
          <p>在扇区上滚动滚轮，可以切换该扇区里的多个动作。</p>
        </div>
      </section>

      <section class="guide-card">
        <div class="guide-visual cycle-visual">
          <span>常用短语</span>
          <strong>快捷动作</strong>
          <span>剪切板</span>
        </div>
        <div class="guide-copy">
          <h3>切换轮盘</h3>
          <p>呼出键松开后的短时间内再次按下 <kbd>~</kbd>，会在多个轮盘之间循环切换。</p>
          <p>控制台顶部的轮盘标签也可以直接切换和编辑不同轮盘。</p>
        </div>
      </section>

      <section class="guide-card">
        <div class="guide-visual drag-visual">
          <div class="axis horizontal">轮盘顺序</div>
          <div class="axis vertical">主题色</div>
          <div class="center-dot">左键</div>
        </div>
        <div class="guide-copy">
          <h3>轮盘拖动配置</h3>
          <p>呼出轮盘且没有选中扇区时，按住左键拖动进入轮盘配置。</p>
          <p>左右拖动调整轮盘顺序，上下拖动切换当前轮盘主题色，松开后自动保存。</p>
        </div>
      </section>

      <section class="guide-card">
        <div class="guide-visual sector-drag-visual">
          <svg viewBox="0 0 180 180" aria-hidden="true">
            <path v-for="index in 8" :key="index" :d="sectorPath(index - 1)" :class="{ active: index === 4 }" />
            <circle cx="90" cy="90" r="35" />
          </svg>
          <div class="drag-label">长按左键拖动</div>
        </div>
        <div class="guide-copy">
          <h3>扇区排序</h3>
          <p>鼠标停在某个扇区时长按左键，进入扇区排序。</p>
          <p>拖过相邻扇区中心线后交换位置，可跨过轮盘正上方，松开后保存。</p>
        </div>
      </section>

      <section class="guide-card">
        <div class="guide-visual scale-visual">
          <div class="scale-ring large"></div>
          <div class="scale-ring small"></div>
          <div class="middle-button">中键</div>
        </div>
        <div class="guide-copy">
          <h3>显示大小与激活幅度</h3>
          <p>呼出轮盘且未选中扇区时，按住中键向右下拖动放大轮盘，向左上拖动缩小轮盘。</p>
          <p>选中某个扇区时按住中键拖动，可调整激活扇区的变大幅度。</p>
        </div>
      </section>

      <section class="guide-card">
        <div class="guide-visual clipboard-visual">
          <div class="slot filled">文本</div>
          <div class="slot">空</div>
          <div class="slot image">图片</div>
        </div>
        <div class="guide-copy">
          <h3>剪切板轮盘</h3>
          <p>空槽位可用滚轮选择保存选中文本或保存系统剪切板内容。</p>
          <p>已有内容的槽位可输出当前内容，也可以滚轮切换到清空槽位。</p>
        </div>
      </section>

      <section class="guide-card wide">
        <div class="guide-visual console-visual">
          <div class="console-tabs">
            <span>功能菜单</span>
            <span>基础设置</span>
            <span>主题</span>
          </div>
          <div class="console-lines">
            <i></i>
            <i></i>
            <i></i>
          </div>
        </div>
        <div class="guide-copy">
          <h3>控制台配置</h3>
          <p>“功能菜单设置”用于编辑轮盘、扇区和动作；“基础设置”用于开机自启、性能模式、显示面积和激活幅度；“主题设置”用于管理主题的颜色、材质和桌面背景预览。</p>
          <p>动作快捷键录制支持组合键。按住修饰键后再按目标键，例如 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>X</kbd>。</p>
        </div>
      </section>

      <section class="guide-card wide">
        <div class="guide-visual texture-visual">
          <div class="texture-label">GPU 加速渲染</div>
          <div class="texture-label highlight">144Hz 满帧视觉</div>
        </div>
        <div class="guide-copy">
          <h3>高清材质与视觉系统</h3>
          <p>采用统一的高性能渲染架构，支持原生 GPU 硬件加速、亚像素抗锯齿与 144Hz+ 高刷新率满帧动画。</p>
          <p>主题系统全面支持代码生成纹理与高清贴图层叠，无论选用极简扁平还是精美皮肤，均能保持轻量、丝滑且无负担的交互响应。</p>
        </div>
      </section>
    </main>
  </div>
</template>

<script setup lang="ts">
function sectorPath(index: number) {
  const center = 90
  const outerRadius = 78
  const innerRadius = 40
  const anglePerSegment = 45
  const gap = 1.6
  const startAngle = index * anglePerSegment - 90 + gap
  const endAngle = (index + 1) * anglePerSegment - 90 - gap
  const toRad = (angle: number) => (angle * Math.PI) / 180
  const p1 = { x: center + outerRadius * Math.cos(toRad(startAngle)), y: center + outerRadius * Math.sin(toRad(startAngle)) }
  const p2 = { x: center + outerRadius * Math.cos(toRad(endAngle)), y: center + outerRadius * Math.sin(toRad(endAngle)) }
  const p3 = { x: center + innerRadius * Math.cos(toRad(endAngle)), y: center + innerRadius * Math.sin(toRad(endAngle)) }
  const p4 = { x: center + innerRadius * Math.cos(toRad(startAngle)), y: center + innerRadius * Math.sin(toRad(startAngle)) }
  return `M ${p1.x} ${p1.y} A ${outerRadius} ${outerRadius} 0 0 1 ${p2.x} ${p2.y} L ${p3.x} ${p3.y} A ${innerRadius} ${innerRadius} 0 0 0 ${p4.x} ${p4.y} Z`
}
</script>

<style scoped>
.guide-workbench {
  color: var(--text-main);
  min-height: calc(100vh - 100px);
  box-sizing: border-box;
}

.guide-header {
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border-subtle);
}

.guide-header h2 {
  margin: 0;
  font-size: 17px;
  font-weight: 700;
  color: var(--text-main);
}

.guide-header p {
  margin: 3px 0 0;
  color: var(--text-muted);
  font-size: 12px;
}

.guide-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(320px, 1fr));
  gap: 16px;
  padding-top: 14px;
}

.guide-card {
  display: grid;
  grid-template-columns: 190px minmax(0, 1fr);
  gap: 18px;
  min-height: 200px;
  padding: 18px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  box-shadow: var(--shadow-card);
  box-sizing: border-box;
}

.guide-card.wide {
  grid-column: 1 / -1;
}

.guide-visual {
  position: relative;
  display: grid;
  place-items: center;
  min-height: 160px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  overflow: hidden;
}

.guide-copy h3 {
  margin: 2px 0 8px;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
}

.guide-copy p {
  margin: 0 0 8px;
  color: var(--text-regular);
  font-size: 13px;
  line-height: 1.6;
}

kbd {
  display: inline-grid;
  place-items: center;
  min-width: 22px;
  height: 20px;
  padding: 0 6px;
  border: 1px solid var(--border-strong);
  border-radius: 5px;
  background: #ffffff;
  color: var(--text-main);
  font: 11px ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-weight: 600;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

.wheel-visual svg,
.sector-drag-visual svg {
  width: 140px;
  height: 140px;
}

.wheel-visual path,
.sector-drag-visual path {
  fill: #e2e8f0;
  stroke: #ffffff;
  stroke-width: 2;
}

.wheel-visual path.active,
.sector-drag-visual path.active {
  fill: var(--primary);
}

.wheel-visual circle,
.sector-drag-visual circle {
  fill: #ffffff;
  stroke: #cbd5e1;
  stroke-width: 2;
}

.keycap {
  position: absolute;
  left: 14px;
  top: 14px;
  display: grid;
  place-items: center;
  width: 32px;
  height: 28px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: #ffffff;
  font-weight: 800;
  color: var(--text-main);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

.cycle-visual {
  grid-template-columns: 1fr;
  gap: 8px;
}

.cycle-visual span,
.cycle-visual strong {
  width: 120px;
  padding: 7px 10px;
  border-radius: 999px;
  text-align: center;
  font-size: 12px;
}

.cycle-visual span {
  background: var(--bg-subtle);
  color: var(--text-muted);
  border: 1px solid var(--border-subtle);
}

.cycle-visual strong {
  background: var(--primary);
  color: #ffffff;
}

.drag-visual .axis {
  position: absolute;
  display: grid;
  place-items: center;
  border-radius: 999px;
  background: var(--primary-light);
  color: var(--primary);
  font-weight: 600;
  font-size: 11px;
}

.drag-visual .horizontal {
  width: 140px;
  height: 26px;
}

.drag-visual .vertical {
  width: 26px;
  height: 130px;
  writing-mode: vertical-rl;
}

.center-dot,
.middle-button {
  z-index: 1;
  display: grid;
  place-items: center;
  width: 54px;
  height: 38px;
  border-radius: 999px;
  background: var(--primary);
  color: #ffffff;
  font-weight: 700;
  font-size: 12px;
  box-shadow: 0 2px 6px rgba(37, 99, 235, 0.3);
}

.drag-label {
  position: absolute;
  right: 10px;
  bottom: 10px;
  padding: 4px 8px;
  border-radius: 999px;
  background: var(--primary);
  color: #ffffff;
  font-size: 11px;
  font-weight: 600;
}

.scale-ring {
  position: absolute;
  border: 2px solid #bfdbfe;
  border-radius: 999px;
}

.scale-ring.large {
  width: 124px;
  height: 124px;
}

.scale-ring.small {
  width: 80px;
  height: 80px;
  border-color: var(--primary);
}

.clipboard-visual {
  grid-template-columns: repeat(3, 44px);
  gap: 8px;
}

.slot {
  display: grid;
  place-items: center;
  width: 44px;
  height: 52px;
  border: 1px dashed var(--border-strong);
  border-radius: 8px;
  color: var(--text-muted);
  font-size: 11px;
}

.slot.filled,
.slot.image {
  border-style: solid;
  border-color: var(--primary-border);
  background: var(--primary-light);
  color: var(--primary);
  font-weight: 700;
}

.console-visual {
  align-content: center;
  gap: 14px;
}

.console-tabs {
  display: flex;
  gap: 6px;
}

.console-tabs span {
  padding: 5px 9px;
  border-radius: 999px;
  background: var(--primary-light);
  color: var(--primary);
  font-size: 11px;
  font-weight: 600;
}

.console-lines {
  display: grid;
  gap: 6px;
  width: 140px;
}

.console-lines i {
  height: 10px;
  border-radius: 999px;
  background: var(--border-subtle);
}

.texture-visual {
  grid-template-columns: 1fr;
  gap: 10px;
  background:
    radial-gradient(circle at 30% 28%, rgba(37, 99, 235, 0.08), transparent 42%),
    radial-gradient(circle at 70% 70%, rgba(22, 163, 74, 0.08), transparent 40%),
    var(--bg-canvas);
}

.texture-label {
  width: 136px;
  padding: 7px 10px;
  border: 1px solid var(--primary-border);
  border-radius: 999px;
  background: var(--primary-light);
  color: var(--primary);
  text-align: center;
  font-size: 11px;
  font-weight: 600;
}

.texture-label.highlight {
  margin-left: 20px;
  border-color: #bbf7d0;
  background: #f0fdf4;
  color: var(--success);
}

@media (max-width: 980px) {
  .guide-grid,
  .guide-card {
    grid-template-columns: 1fr;
  }
}
</style>
