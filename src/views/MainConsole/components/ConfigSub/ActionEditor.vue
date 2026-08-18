<template>
  <section class="panel right-panel">
    <h3>编辑动作详情</h3>
    <div v-if="selectedAction" class="action-details-form">
      <div class="form-group">
        <label for="action-name">名称 (Name)</label>
        <input type="text" id="action-name" v-model="selectedAction.name">
      </div>
      <div class="form-group">
        <label for="action-icon">图标 (Icon)</label>
        <div class="icon-picker">
          <span class="icon-picker-preview">{{ selectedAction.icon || ' ' }}</span>
          <input type="text" id="action-icon" v-model="selectedAction.icon" placeholder="输入图标或 Emoji">
        </div>
      </div>
      <div class="form-group">
        <label for="action-type">动作类型 (Type)</label>
        <select id="action-type" v-model="selectedAction.type">
          <option value="ACTIVATE_OR_LAUNCH">激活或启动</option>
          <option value="OPEN_URL">打开网址</option>
          <option value="OPEN_PATH">打开路径</option>
          <option value="PASTE_TEXT">粘贴文本</option>
          <option value="PASTE_IMAGE">粘贴图片</option>
          <option value="COMMAND">执行快捷键</option>
        </select>
      </div>
      
      <!-- Conditional Fields -->
      <div v-if="selectedAction.type === 'OPEN_URL'" class="form-group">
        <label for="action-url">网址 (URL)</label>
        <input type="text" id="action-url" v-model="selectedAction.url">
      </div>
      <div v-if="selectedAction.type === 'OPEN_PATH' || selectedAction.type === 'ACTIVATE_OR_LAUNCH'" class="form-group">
        <label for="action-path">程序/文件路径 (Path)</label>
        <input type="text" id="action-path" v-model="selectedAction.path">
      </div>
       <div v-if="selectedAction.type === 'ACTIVATE_OR_LAUNCH'" class="form-group">
        <label for="action-process">进程名 (Process Name)</label>
        <input type="text" id="action-process" v-model="selectedAction.processName">
      </div>
      <div v-if="selectedAction.type === 'PASTE_TEXT'" class="form-group">
        <label for="action-text">文本内容 (Text)</label>
        <textarea id="action-text" v-model="selectedAction.text" rows="3"></textarea>
      </div>
      <div v-if="selectedAction.type === 'PASTE_IMAGE'" class="form-group">
        <label>图片内容 (Image)</label>
        <img v-if="selectedAction.imageDataUrl" class="image-preview" :src="selectedAction.imageDataUrl" alt="剪贴板图片预览">
        <p v-else>未设置图片。</p>
      </div>

    </div>
    <div v-else class="placeholder">
      <p>{{ placeholderText }}</p>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { store } from '../../../../store';

const selectedAction = computed(() => {
  if (!store.menuConfig || store.selectedSegmentIndex === -1) {
    return null;
  }
  const wheel = store.menuConfig.wheels[store.currentWheelIndex];
  const segment = wheel?.segments[store.selectedSegmentIndex];
  const itemIndex = store.segmentSelection[store.selectedSegmentIndex] || 0;
  return segment?.items[itemIndex] || null;
});

const placeholderText = computed(() => {
  if (store.selectedSegmentIndex === -1) {
    return '请在左侧预览图中选择一个扇区以编辑其动作。';
  }
  const items = store.menuConfig?.wheels[store.currentWheelIndex]?.segments[store.selectedSegmentIndex]?.items;
  if (!items || items.length === 0) {
    return '此扇区为空，请在中间面板添加一个新动作。';
  }
  return '请在中间面板选择一个动作进行编辑。';
});

</script>

<style scoped>
/* --- 完全照搬 AI Studio 的样式 --- */
.right-panel { 
  flex: 0 0 320px; 
  background-color: var(--item-bg, #f7f9fc);
  border-radius: var(--radius, 16px);
  padding: 25px;
  display: flex;
  flex-direction: column;
}

h3 { 
  margin-bottom: 20px; 
  font-weight: 600; 
  font-size: 18px;
  flex-shrink: 0;
}

.action-details-form {
  flex-grow: 1;
  overflow-y: auto;
  min-height: 0;
  padding-right: 10px;
}

.form-group { margin-bottom: 15px; }

.form-group label { 
  display: block; 
  margin-bottom: 6px; 
  font-size: 14px; 
  color: var(--text-light, #888); 
}

.form-group input, .form-group select, .form-group textarea {
  width: 100%;
  padding: 10px 12px;
  border: 1px solid var(--border-color, #e0e6f0);
  border-radius: 8px;
  background-color: white;
  font-size: 15px;
  box-sizing: border-box;
}

.form-group input:focus, .form-group select:focus, .form-group textarea:focus {
  outline: none;
  border-color: var(--primary-blue, #4a8cff);
  box-shadow: 0 0 5px rgba(74, 140, 255, 0.3);
}

.icon-picker {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 4px 12px;
  border: 1px solid var(--border-color, #e0e6f0);
  border-radius: 8px;
  background-color: white;
}

.icon-picker input {
  border: none !important;
  box-shadow: none !important;
  padding: 6px 0 !important;
  flex-grow: 1;
}
.icon-picker input:focus { outline: none; }

.icon-picker-preview {
  font-size: 20px;
  color: var(--primary-blue, #4a8cff);
  width: 24px;
  text-align: center;
}

.image-preview {
  display: block;
  max-width: 100%;
  max-height: 180px;
  object-fit: contain;
  border: 1px solid var(--border-color, #e0e6f0);
  border-radius: 8px;
  background: white;
}

.placeholder { 
  flex-grow: 1; 
  display: flex; 
  justify-content: center; 
  align-items: center; 
  color: #999; 
  text-align: center; 
  padding: 20px; 
}
</style>
