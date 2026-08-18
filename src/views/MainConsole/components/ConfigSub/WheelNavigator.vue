<template>
  <div class="wheel-tabs">
    <!-- 隐藏的 SVG 定义 -->
    <svg width="0" height="0" style="position:absolute">
      <defs>
        <g id="wheel-icon-svg" viewBox="0 0 24 24">
          <path class="pie-sector" d="M12 2A10 10 0 0 0 3.5 7.5L12 12V2z" />
          <path class="pie-sector" d="M12 2v10l8.5-4.5A10 10 0 0 0 12 2z" />
          <path class="pie-sector" d="M2.5 9.5A10 10 0 0 0 12 22v-10L2.5 9.5z" />
          <path class="pie-sector" d="M21.5 9.5L12 12v10a10 10 0 0 0 9.5-12.5z" />
        </g>
      </defs>
    </svg>

    <div 
      v-for="(wheel, index) in wheels"
      :key="index"
      class="wheel-tab"
      :class="{ active: currentWheelIndex === index }"
      @click="selectWheel(index)"
    >
      <svg class="wheel-icon-svg" viewBox="0 0 24 24">
        <use xlink:href="#wheel-icon-svg"></use>
      </svg>
      <span class="wheel-pill-name">{{ wheel.name }}</span>
      <button class="close-btn" @click.stop="handleDeleteWheel(index)" title="删除此轮盘">×</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { store, switchWheel, deleteWheel } from '../../../../store';

const wheels = computed(() => store.menuConfig?.wheels || []);
const currentWheelIndex = computed(() => store.currentWheelIndex);

const selectWheel = (index: number) => {
  switchWheel(index);
};

const handleDeleteWheel = (index: number) => {
  if (confirm(`确定要删除轮盘 "${wheels.value[index].name}" 吗？此操作无法撤销。`)) {
    deleteWheel(index);
  }
};
</script>

<style scoped>
/* --- 完全照搬 AI Studio 的样式 --- */
.wheel-tabs { 
  display: flex; 
  gap: 10px; 
  flex: 1; 
  min-width: 0; 
  align-items: center; 
  overflow-x: auto; 
}

.wheel-tab { 
  position: relative;
  display: flex; 
  align-items: center; 
  gap: 8px; 
  padding: 8px 12px; 
  border: 2px solid transparent; 
  border-radius: 10px; 
  background-color: var(--item-bg, #f7f9fc); 
  cursor: pointer; 
  transition: all 0.2s ease-in-out; 
  flex-shrink: 0;
}

.wheel-tab:hover { 
  border-color: #cdd8ea; 
}

.wheel-tab.active { 
  border-color: var(--primary-blue, #4a8cff); 
  box-shadow: 0 0 8px rgba(74, 140, 255, 0.3); 
}

.wheel-icon-svg {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
}

.wheel-icon-svg .pie-sector {
  fill: #d0d4d9;
  stroke: none;
}

.wheel-tab.active .wheel-icon-svg .pie-sector {
  fill: var(--primary-blue, #4a8cff);
}

.wheel-pill-name { font-weight: 500; white-space: nowrap; }

.close-btn {
  background: none; 
  border: none; 
  color: var(--text-light, #888); 
  cursor: pointer; 
  font-size: 16px; 
  margin-left: 5px;
  padding: 0 4px;
  border-radius: 4px;
  transition: all 0.2s ease;
}

.close-btn:hover {
  color: #333;
  background-color: rgba(0,0,0,0.1);
}
</style>
