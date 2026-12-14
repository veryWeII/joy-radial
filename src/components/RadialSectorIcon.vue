<template>
  <g
    v-if="parsed.kind === 'lucide'"
    :transform="`translate(${x - size / 2}, ${y - size / 2})`"
    :style="{
      color: lucideColor,
      opacity,
      pointerEvents: 'none',
      transition: 'color 0.2s ease-out, opacity 0.2s ease-out',
    }"
  >
    <component :is="parsed.component" :width="size" :height="size" :stroke-width="strokeWidth" />
  </g>
  <svg
    v-else-if="parsed.kind === 'brand' && parsed.colorMode === 'brand' && parsed.brand.coloredPaths?.length"
    :x="x - size / 2"
    :y="y - size / 2"
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    :opacity="opacity"
    style="pointer-events: none; transition: opacity 0.2s ease-out;"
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
    :x="x - size / 2"
    :y="y - size / 2"
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    :fill="brandFill"
    :opacity="opacity"
    style="pointer-events: none; transition: fill 0.2s ease-out, opacity 0.2s ease-out;"
  >
    <path v-for="(d, idx) in parsed.brand.paths" :key="idx" :d="d" />
  </svg>
  <template v-else-if="parsed.kind === 'iconfile'">
    <image
      v-if="dataUrl"
      :href="dataUrl"
      :x="x - size / 2"
      :y="y - size / 2"
      :width="size"
      :height="size"
      :opacity="opacity"
      preserveAspectRatio="xMidYMid meet"
      style="pointer-events: none; transition: opacity 0.2s ease-out;"
    />
  </template>
  <text v-else :x="x" :y="y" :class="textClass" :style="textStyle">{{ parsed.text }}</text>
</template>

<script setup lang="ts">
import { computed, watch } from 'vue';
import { parseIconValue } from '../constants/iconLibrary';
import { ensureIconFileLoaded, getIconFileDataUrl } from '../utils/iconFileCache';

const props = withDefaults(
  defineProps<{
    icon: string;
    x: number;
    y: number;
    size: number;
    color?: string;
    opacity?: number;
    textClass?: string;
    textStyle?: Record<string, string | number>;
    strokeWidth?: number;
  }>(),
  {
    opacity: 1,
    strokeWidth: 2,
  },
);

const parsed = computed(() => parseIconValue(props.icon));

// Lucide 图标优先应用自定义固定 HEX，theme 模式回退至扇区传入色或 currentColor
const lucideColor = computed(() => {
  const value = parsed.value;
  if (value.kind === 'lucide' && value.colorMode === 'custom') {
    return value.customColor || props.color || 'currentColor';
  }
  return props.color || 'currentColor';
});

// 单色品牌图标按自定义 HEX > 品牌主色 > 扇区主题色的优先级计算 fill
const brandFill = computed(() => {
  const value = parsed.value;
  if (value.kind !== 'brand') return props.color || 'currentColor';
  if (value.colorMode === 'custom') return value.customColor || props.color || 'currentColor';
  if (value.colorMode === 'brand') return value.brand.brandColor;
  return props.color || 'currentColor';
});

// 径向菜单 SVG 节点需要即时响应本地图标文件的异步解码结果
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
