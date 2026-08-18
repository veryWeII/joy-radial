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
  color: #1f2937;
}

.guide-header {
  padding: 10px 0 16px;
  border-bottom: 1px solid #d9dee7;
}

.guide-header h2 {
  margin: 0;
  font-size: 20px;
}

.guide-header p {
  margin: 5px 0 0;
  color: #667085;
}

.guide-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(320px, 1fr));
  gap: 14px;
  padding-top: 14px;
}

.guide-card {
  display: grid;
  grid-template-columns: 190px minmax(0, 1fr);
  gap: 18px;
  min-height: 210px;
  padding: 18px;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #ffffff;
}

.guide-card.wide {
  grid-column: 1 / -1;
}

.guide-visual {
  position: relative;
  display: grid;
  place-items: center;
  min-height: 168px;
  border: 1px solid #edf0f5;
  border-radius: 8px;
  background: #f8fafc;
  overflow: hidden;
}

.guide-copy h3 {
  margin: 2px 0 10px;
  font-size: 16px;
}

.guide-copy p {
  margin: 0 0 9px;
  color: #475467;
  line-height: 1.65;
}

kbd {
  display: inline-grid;
  place-items: center;
  min-width: 24px;
  height: 22px;
  padding: 0 6px;
  border: 1px solid #cfd6e3;
  border-radius: 5px;
  background: #ffffff;
  color: #1f2937;
  font: 12px Consolas, 'Courier New', monospace;
}

.wheel-visual svg,
.sector-drag-visual svg {
  width: 150px;
  height: 150px;
}

.wheel-visual path,
.sector-drag-visual path {
  fill: #dbeafe;
  stroke: #ffffff;
  stroke-width: 2;
}

.wheel-visual path.active,
.sector-drag-visual path.active {
  fill: #2563eb;
}

.wheel-visual circle,
.sector-drag-visual circle {
  fill: #ffffff;
  stroke: #bfdbfe;
  stroke-width: 2;
}

.keycap {
  position: absolute;
  left: 18px;
  top: 18px;
  display: grid;
  place-items: center;
  width: 36px;
  height: 30px;
  border: 1px solid #94a3b8;
  border-radius: 6px;
  background: #ffffff;
  font-weight: 800;
}

.cycle-visual {
  grid-template-columns: 1fr;
  gap: 10px;
}

.cycle-visual span,
.cycle-visual strong {
  width: 132px;
  padding: 9px 12px;
  border-radius: 999px;
  text-align: center;
}

.cycle-visual span {
  background: #e2e8f0;
  color: #64748b;
}

.cycle-visual strong {
  background: #2563eb;
  color: #ffffff;
}

.drag-visual .axis {
  position: absolute;
  display: grid;
  place-items: center;
  border-radius: 999px;
  background: #e0f2fe;
  color: #075985;
  font-weight: 700;
}

.drag-visual .horizontal {
  width: 150px;
  height: 28px;
}

.drag-visual .vertical {
  width: 28px;
  height: 140px;
  writing-mode: vertical-rl;
}

.center-dot,
.middle-button {
  z-index: 1;
  display: grid;
  place-items: center;
  width: 62px;
  height: 42px;
  border-radius: 999px;
  background: #1d4ed8;
  color: #ffffff;
  font-weight: 800;
}

.drag-label {
  position: absolute;
  right: 13px;
  bottom: 13px;
  padding: 6px 9px;
  border-radius: 999px;
  background: #1d4ed8;
  color: #ffffff;
  font-size: 12px;
  font-weight: 700;
}

.scale-ring {
  position: absolute;
  border: 2px solid #93c5fd;
  border-radius: 999px;
}

.scale-ring.large {
  width: 132px;
  height: 132px;
}

.scale-ring.small {
  width: 86px;
  height: 86px;
  border-color: #2563eb;
}

.clipboard-visual {
  grid-template-columns: repeat(3, 48px);
  gap: 10px;
}

.slot {
  display: grid;
  place-items: center;
  width: 48px;
  height: 58px;
  border: 1px dashed #94a3b8;
  border-radius: 8px;
  color: #64748b;
  font-size: 12px;
}

.slot.filled,
.slot.image {
  border-style: solid;
  background: #eff6ff;
  color: #1d4ed8;
  font-weight: 700;
}

.console-visual {
  align-content: center;
  gap: 16px;
}

.console-tabs {
  display: flex;
  gap: 7px;
}

.console-tabs span {
  padding: 7px 10px;
  border-radius: 999px;
  background: #dbeafe;
  color: #1d4ed8;
  font-size: 12px;
  font-weight: 700;
}

.console-lines {
  display: grid;
  gap: 8px;
  width: 150px;
}

.console-lines i {
  height: 12px;
  border-radius: 999px;
  background: #e2e8f0;
}

.texture-visual {
  grid-template-columns: 1fr;
  gap: 12px;
  background:
    radial-gradient(circle at 30% 28%, rgba(59, 130, 246, 0.14), transparent 42%),
    radial-gradient(circle at 70% 70%, rgba(16, 185, 129, 0.12), transparent 40%),
    #f8fafc;
}

.texture-label {
  width: 148px;
  padding: 9px 12px;
  border: 1px solid #cfe0ff;
  border-radius: 999px;
  background: #eff6ff;
  color: #1d4ed8;
  text-align: center;
  font-size: 12px;
  font-weight: 700;
}

.texture-label.highlight {
  margin-left: 22px;
  border-color: #bbf7d0;
  background: #f0fdf4;
  color: #15803d;
}

@media (max-width: 980px) {
  .guide-grid,
  .guide-card {
    grid-template-columns: 1fr;
  }
}
</style>
