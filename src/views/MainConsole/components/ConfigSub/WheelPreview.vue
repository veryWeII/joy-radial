<template>
  <section class="panel left-panel">
    <div class="pie-menu-container">
      <svg v-if="currentWheel && currentWheel.segments" class="pie-menu-svg" viewBox="0 0 200 200">
        <g class="pie-sectors">
          <!-- 修复：将 v-for 移到 template 标签上 -->
          <template v-for="(segment, index) in currentWheel.segments" :key="index">
            <path 
              v-if="segment" 
              :d="getSectorPath(index)" 
              class="pie-sector"
              :class="{ active: selectedSegmentIndex === index }"
              @click="selectSegment(index)"
            />
          </template>
        </g>
        <g class="pie-texts">
          <!-- 修复：将 v-for 移到 template 标签上 -->
           <template v-for="(segment, index) in currentWheel.segments" :key="`text-${index}`">
            <text 
              v-if="segment && segment.label"
              :x="getTextPosition(index).x"
              :y="getTextPosition(index).y"
              class="pie-text"
            >
              {{ segment.label }}
            </text>
          </template>
        </g>
        <circle cx="100" cy="100" r="40" class="pie-center-circle" @click="selectSegment(-1)"></circle>
        <text x="100" y="105" class="pie-center-text">{{ currentWheel.name }}</text>
      </svg>
      <div v-else class="placeholder">请先添加一个轮盘</div>
    </div>
    <div class="wheel-name-editor">
        <label for="wheel-name">轮盘名：</label>
        <input 
          v-if="currentWheel"
          type="text" 
          id="wheel-name"
          :value="currentWheel.name" 
          @input="handleUpdateWheelName"
          placeholder="请输入轮盘名称"
        >
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { store, updateWheelName } from '../../../../store';
import { useMenuState } from '../../../../composables/useMenuState';

const { currentWheel } = useMenuState();
const selectedSegmentIndex = computed(() => store.selectedSegmentIndex);

const numSegments = computed(() => currentWheel.value?.segments.length || 0);
const anglePerSegment = computed(() => numSegments.value > 0 ? 360 / numSegments.value : 0);

const outerRadius = 100;
const innerRadius = 40;
const gapDegrees = 4; // 增加扇区之间的间距

const toRad = (angle: number) => angle * Math.PI / 180;

const getSectorPath = (index: number) => {
  const startAngle = index * anglePerSegment.value - 90 + gapDegrees / 2;
  const endAngle = (index + 1) * anglePerSegment.value - 90 - gapDegrees / 2;
  
  const p1 = { x: 100 + outerRadius * Math.cos(toRad(startAngle)), y: 100 + outerRadius * Math.sin(toRad(startAngle)) };
  const p2 = { x: 100 + outerRadius * Math.cos(toRad(endAngle)), y: 100 + outerRadius * Math.sin(toRad(endAngle)) };
  const p3 = { x: 100 + innerRadius * Math.cos(toRad(endAngle)), y: 100 + innerRadius * Math.sin(toRad(endAngle)) };
  const p4 = { x: 100 + innerRadius * Math.cos(toRad(startAngle)), y: 100 + innerRadius * Math.sin(toRad(startAngle)) };

  const largeArcFlag = anglePerSegment.value > 180 ? 1 : 0;

  return `M ${p1.x} ${p1.y} A ${outerRadius} ${outerRadius} 0 ${largeArcFlag} 1 ${p2.x} ${p2.y} L ${p3.x} ${p3.y} A ${innerRadius} ${innerRadius} 0 ${largeArcFlag} 0 ${p4.x} ${p4.y} Z`;
};

const getTextPosition = (index: number) => {
  const midAngle = index * anglePerSegment.value - 90 + anglePerSegment.value / 2;
  const textRadius = innerRadius + (outerRadius - innerRadius) / 2;
  return {
    x: 100 + textRadius * Math.cos(toRad(midAngle)),
    y: 100 + textRadius * Math.sin(toRad(midAngle)),
  };
};

const selectSegment = (index: number) => {
  store.selectedSegmentIndex = index;
};

const handleUpdateWheelName = (event: Event) => {
  const target = event.target as HTMLInputElement;
  updateWheelName(target.value);
};
</script>

<style scoped>
/* --- 完全照搬 AI Studio 的样式 --- */
.left-panel { 
  flex: 0 0 280px; 
  display: flex; 
  flex-direction: column; 
  align-items: center; 
  justify-content: space-between; 
  background-color: var(--item-bg, #f7f9fc);
  border-radius: var(--radius, 16px);
  padding: 25px;
}
.pie-menu-container { 
  position: relative; 
  width: 220px; 
  height: 220px; 
  margin-bottom: 20px; 
}
.pie-menu-svg { width: 100%; height: 100%; }
.pie-sector { 
  fill: var(--pie-sector-color, #e0e4e9); 
  stroke: var(--item-bg, #f7f9fc); /* 使用背景色作为描边色，制造间隙感 */
  stroke-width: 4; 
  cursor: pointer; 
  transition: fill 0.2s ease; 
}
.pie-sector:hover { fill: #d0d4d9; }
.pie-sector.active { fill: var(--pie-sector-active-color, #6c757d); }
.pie-text { 
  fill: #555; 
  font-size: 14px; 
  text-anchor: middle; 
  dominant-baseline: middle; 
  pointer-events: none; 
  font-weight: 500;
}
.pie-sector.active + .pie-text { fill: white; }
.pie-center-circle { 
  fill: var(--pie-center-color, #ffffff); 
  cursor: pointer; 
  stroke: var(--pie-sector-color, #e0e4e9);
  stroke-width: 2;
}
.pie-center-text { 
  font-size: 16px; 
  fill: #333; 
  text-anchor: middle; 
  font-weight: bold; 
  pointer-events: none;
}
.wheel-name-editor { width: 100%; }
.wheel-name-editor label {
  display: block;
  margin-bottom: 8px;
  font-size: 14px;
  color: var(--text-light, #888);
}
.wheel-name-editor input {
  width: 100%;
  padding: 10px;
  border: 1px solid var(--border-color, #e0e6f0);
  border-radius: 8px;
  background-color: white;
  font-size: 16px;
}
.placeholder { color: #999; text-align: center; width: 100%; }
</style>
