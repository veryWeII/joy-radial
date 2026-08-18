<template>
  <section class="panel center-panel">
    <!-- 巨型背景图 -->
    <div class="giant-pie-background">
        <img 
          src="/giant-wheel-background.svg" 
          class="giant-pie-svg"
          :style="backgroundStyle"
          alt="sector background"
        />
    </div>
    <!-- 动作列表 -->
    <div class="action-list">
      <div v-if="selectedSegmentIndex === -1" class="placeholder-full">
        <p>在左侧预览图中选择一个扇区</p>
      </div>
      <template v-else>
        <div
          v-for="(item, index) in items"
          :key="index"
          class="action-item"
          :class="{ active: activeItemIndex === index }"
          @click="selectItem(index)"
        >
          <span class="item-name">{{ item.name }}</span>
          <button class="delete-item-button" @click.stop="handleDeleteItem(index)" title="删除动作">×</button>
        </div>
        <div class="add-item-wrapper">
          <button class="add-btn" @click="handleAddItem" title="添加新动作">+</button>
        </div>
      </template>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { store, selectSegmentItem, addSegmentItem, deleteSegmentItem } from '../../../../store';

const selectedSegmentIndex = computed(() => store.selectedSegmentIndex);

const items = computed(() => {
  if (!store.menuConfig || selectedSegmentIndex.value === -1) return [];
  return store.menuConfig.wheels[store.currentWheelIndex]?.segments[selectedSegmentIndex.value]?.items || [];
});

const activeItemIndex = computed(() => {
  if (selectedSegmentIndex.value === -1) return -1;
  return store.segmentSelection[selectedSegmentIndex.value] ?? 0;
});

const selectItem = (itemIndex: number) => {
  if (selectedSegmentIndex.value === -1) return;
  selectSegmentItem(selectedSegmentIndex.value, itemIndex);
};

const handleAddItem = () => {
  if (selectedSegmentIndex.value === -1) return;
  addSegmentItem(selectedSegmentIndex.value);
};

const handleDeleteItem = (itemIndex: number) => {
  if (selectedSegmentIndex.value === -1) return;
  const itemName = items.value[itemIndex]?.name ?? '此动作';
  if (confirm(`确定要删除动作 "${itemName}"?`)) {
    deleteSegmentItem(selectedSegmentIndex.value, itemIndex);
  }
};

const sectorPositions = [
  { x: '-150%', y: '0%' }, { x: '-210%', y: '-70%' }, { x: '-210%', y: '-150%' },
  { x: '-150%', y: '-225%' }, { x: '-60%', y: '-225%' }, { x: '5%', y: '-150%' },
  { x: '5%', y: '-70%' }, { x: '-60%', y: '0%' }
];

const backgroundStyle = computed(() => {
  const index = store.selectedSegmentIndex;
  if (index < 0 || index >= sectorPositions.length) return { left: '-210%', top: '-70%' };
  const position = sectorPositions[index];
  return { left: position.x, top: position.y };
});
</script>

<style scoped>
/* --- 完全照搬 AI Studio 的样式 --- */
.center-panel {
  flex: 1;
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
  overflow: hidden; 
  background-color: var(--item-bg, #f7f9fc);
  border-radius: var(--radius, 16px);
  padding: 25px;
}

.giant-pie-background {
  position: absolute;
  z-index: 0;
  width: 1600px; 
  height: 1600px;
  pointer-events: none;
}

.giant-pie-svg {
  width: 100%;
  height: 100%;
  transition: top 0.4s ease-out, left 0.4s ease-out;
}

.action-list { 
  position: relative; 
  z-index: 1; 
  display: flex; 
  flex-direction: column; 
  align-items: center; 
  gap: 15px; 
}

.action-item {
  position: relative;
  width: 180px;
  padding: 15px;
  background-color: white;
  border: 2px solid var(--border-color, #e0e6f0);
  border-radius: 12px;
  text-align: center;
  font-size: 18px;
  cursor: pointer;
  transition: all 0.3s cubic-bezier(0.25, 0.8, 0.25, 1);
  box-shadow: 0 2px 4px rgba(0,0,0,0.05);
}
.action-item .item-name { font-weight: 500; }

.action-item.active {
  border-color: var(--primary-blue, #4a8cff);
  transform: scale(1.1);
  box-shadow: 0 0 12px rgba(74, 140, 255, 0.4);
  font-weight: bold;
}

.action-item:not(.active) {
  transform: scale(0.9);
  opacity: 0.7;
}

.add-item-wrapper { width: 100%; display: flex; justify-content: center; }

.add-btn {
  width: 180px;
  height: 40px;
  border-radius: 10px;
  border: 1px dashed var(--border-color, #e0e6f0);
  background-color: var(--item-bg, #f7f9fc);
  font-size: 24px;
  color: var(--text-light, #888);
  cursor: pointer;
  transition: all 0.2s ease;
}
.add-btn:hover {
  border-color: var(--primary-blue, #4a8cff);
  color: var(--primary-blue, #4a8cff);
}

.placeholder-full { color: #999; text-align: center; }

.delete-item-button {
  position: absolute;
  top: -8px;
  right: -8px;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 1px solid #e2e8f0;
  background: #fff;
  color: #999;
  font-size: 14px;
  font-weight: bold;
  cursor: pointer;
  display: flex;
  justify-content: center;
  align-items: center;
  opacity: 0;
  transform: scale(0.8);
  transition: all 0.2s ease;
  z-index: 2;
}
.action-item:hover .delete-item-button { opacity: 1; transform: scale(1); }
.delete-item-button:hover { background: #f56565; color: white; border-color: #f56565; }
</style>
