<template>
  <span class="action-icon-html">
    <component
      v-if="parsed.kind === 'lucide'"
      :is="parsed.component"
      :size="size"
      :stroke-width="2"
      :style="parsed.colorMode === 'custom' ? { color: parsed.customColor } : undefined"
    />
    <svg
      v-else-if="parsed.kind === 'brand' && parsed.colorMode === 'brand' && parsed.brand.coloredPaths?.length"
      :width="size"
      :height="size"
      viewBox="0 0 24 24"
      aria-hidden="true"
    >
      <path
        v-for="(seg, idx) in parsed.brand.coloredPaths"
        :key="idx"
        :d="seg.d"
        :fill="seg.fill"
      />
    </svg>
    <svg
      v-else-if="parsed.kind === 'brand'"
      :width="size"
      :height="size"
      viewBox="0 0 24 24"
      :fill="brandFill"
      aria-hidden="true"
    >
      <path v-for="(d, idx) in parsed.brand.paths" :key="idx" :d="d" />
    </svg>
    <template v-else-if="parsed.kind === 'iconfile'">
      <img
        v-if="dataUrl"
        :src="dataUrl"
        :style="{ width: `${size}px`, height: `${size}px`, objectFit: 'contain' }"
        alt=""
      />
      <span v-else class="action-icon-text">{{ fallbackText || '...' }}</span>
    </template>
    <span v-else class="action-icon-text">{{ parsed.text || fallbackText || '' }}</span>
  </span>
</template>

<script setup lang="ts">
import { computed, watch } from 'vue';
import { parseIconValue } from '../constants/iconLibrary';
import { ensureIconFileLoaded, getIconFileDataUrl } from '../utils/iconFileCache';

const props = withDefaults(
  defineProps<{
    icon?: string;
    fallbackText?: string;
    size?: number;
  }>(),
  {
    size: 18,
  },
);

const parsed = computed(() => parseIconValue(props.icon));

// 非多色品牌分支使用自定义 HEX、品牌主色或继承父级 currentColor
const brandFill = computed(() => {
  const value = parsed.value;
  if (value.kind !== 'brand') return 'currentColor';
  if (value.colorMode === 'custom') return value.customColor || 'currentColor';
  if (value.colorMode === 'brand') return value.brand.brandColor;
  return 'currentColor';
});

// 当图标为本地自定义文件时主动触发异步缓存加载，确保后续响应式 dataUrl 就绪
watch(
  parsed,
  (value) => {
    if (value.kind === 'iconfile') {
      void ensureIconFileLoaded(value.filename);
    }
  },
  { immediate: true },
);

const dataUrl = computed(() =>
  parsed.value.kind === 'iconfile' ? getIconFileDataUrl(parsed.value.filename) : null,
);
</script>

<style scoped>
.action-icon-html {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
  flex-shrink: 0;
}

.action-icon-text {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
}
</style>
