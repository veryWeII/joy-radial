<template>
  <div id="backdrop" :style="[backdropStyle, skinStyle]" v-if="geometry.length > 0">
    <div v-if="showSkinBackdropTexture" class="skin-backdrop-texture" aria-hidden="true"></div>

    <div id="radial-menu" :style="radialMenuStyle">
      <div v-if="showSkinParticles" class="skin-particle-field" aria-hidden="true">
        <span
          v-for="particle in skinParticles"
          :key="particle.key"
          :style="particle.style"
        ></span>
      </div>
      <svg :viewBox="`0 0 ${themeConfig.size} ${themeConfig.size}`">
        <defs>
          <clipPath id="center-reel-clip">
            <rect :x="center.x - 76" :y="center.y - 35" width="152" height="72" rx="8" />
          </clipPath>
          <template v-if="showSkinSurface">
          <pattern id="skinGrainPattern" patternUnits="userSpaceOnUse" width="12" height="12" :patternTransform="skinPatternTransform">
            <template v-if="activeSkinTextureKind === 'weave'">
              <path d="M0 2 H12 M0 6 H12 M0 10 H12" class="skin-pattern-line" />
              <path d="M2 0 V12 M6 0 V12 M10 0 V12" class="skin-pattern-line" />
              <circle cx="2" cy="2" r="0.35" class="skin-pattern-dot" />
              <circle cx="6" cy="6" r="0.35" class="skin-pattern-dot" />
              <circle cx="10" cy="10" r="0.35" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'mineral'">
              <path d="M1 3 C2.8 1.4 4.8 1.2 6.2 3.1 C7.6 4.8 9.7 5.1 11.2 2.9" class="skin-pattern-line" />
              <path d="M0.8 8.2 C2.7 6.4 4.7 6.6 6.5 8.5 C8.1 10.2 10.3 10 11.6 7.8" class="skin-pattern-line" />
              <path d="M2.8 2.4 L4.9 1.8 L6 3.4 L5.4 5.2 L3.6 4.8 Z" class="skin-pattern-dot" />
              <path d="M7.1 7 L9.5 6.4 L10.7 8.6 L9.8 10.4 L7.8 9.9 Z" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'ceramic'">
              <circle cx="2.4" cy="3.3" r="0.48" class="skin-pattern-dot" />
              <circle cx="9.2" cy="2.6" r="0.62" class="skin-pattern-dot" />
              <circle cx="7.7" cy="8.7" r="0.52" class="skin-pattern-dot" />
              <path d="M0 7.2 C3 6.4 4.4 4.2 7.8 4.4 C9.6 4.5 10.6 5.2 12 5.8" class="skin-pattern-line" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'fiber'">
              <path d="M0.8 1.8 L3.3 3.6" class="skin-pattern-line" />
              <path d="M4.8 0.8 L7.4 3.1" class="skin-pattern-line" />
              <path d="M2.1 7.1 L4.7 9.4" class="skin-pattern-line" />
              <path d="M8.2 6.2 L11.1 8.9" class="skin-pattern-line" />
              <circle cx="5.8" cy="5.4" r="0.42" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'liquid'">
              <path d="M0 4.8 C2.4 2.3 4.6 2.3 6.2 4.3 C7.7 6.1 9.6 6.5 12 3.6" class="skin-pattern-line" />
              <path d="M0 9.2 C2 7 4.8 6.9 6.4 8.8 C8.2 10.6 10.2 10.2 12 8" class="skin-pattern-line" />
              <circle cx="3.4" cy="2.6" r="0.56" class="skin-pattern-dot" />
              <circle cx="8.7" cy="7.8" r="0.68" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'brushed-metal'">
              <path d="M0 1.4 H12 M0 3.2 H12 M0 5 H12 M0 7.1 H12 M0 9 H12 M0 10.8 H12" class="skin-pattern-line" />
              <path d="M1.2 2.1 H4.4 M6 6.2 H11 M2.7 9.8 H8.6" class="skin-pattern-line strong" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'polished-metal'">
              <path d="M0 3 C3.5 1.4 7.5 1.5 12 3.4" class="skin-pattern-line strong" />
              <path d="M0 7.4 C3.2 5.8 7.1 6.1 12 8.1" class="skin-pattern-line" />
              <circle cx="3.2" cy="4.1" r="0.42" class="skin-pattern-dot" />
              <circle cx="9.4" cy="8.7" r="0.34" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'cream'">
              <path d="M0 4.2 C2.1 1.8 4.8 1.7 6.4 3.8 C8.1 6 10 6.1 12 3.8" class="skin-pattern-line strong" />
              <path d="M0 9.8 C2.8 7.4 5.2 7.7 7 9.4 C8.6 10.8 10.3 10.7 12 9.1" class="skin-pattern-line" />
              <circle cx="2.2" cy="7.1" r="0.78" class="skin-pattern-dot" />
              <circle cx="8.8" cy="2.6" r="0.62" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'frosting'">
              <path d="M1 2.4 C2.2 1.5 3.4 1.7 4.1 2.7 C4.9 3.8 6.4 3.8 7.2 2.7 C8 1.7 9.5 1.5 11 2.5" class="skin-pattern-line" />
              <path d="M1.2 8.4 C2.1 7.2 3.5 7.3 4.2 8.6 C5 9.8 6.8 9.8 7.8 8.5 C8.8 7.2 10.1 7.3 11.3 8.3" class="skin-pattern-line strong" />
              <circle cx="2.1" cy="5.5" r="0.38" class="skin-pattern-dot" />
              <circle cx="6" cy="6.1" r="0.34" class="skin-pattern-dot" />
              <circle cx="10" cy="5.2" r="0.42" class="skin-pattern-dot" />
            </template>
            <template v-else-if="activeSkinTextureKind === 'matte-plastic'">
              <circle cx="1.6" cy="1.8" r="0.26" class="skin-pattern-dot" />
              <circle cx="4.4" cy="4.3" r="0.3" class="skin-pattern-dot" />
              <circle cx="8.2" cy="2.9" r="0.24" class="skin-pattern-dot" />
              <circle cx="10.3" cy="7.8" r="0.28" class="skin-pattern-dot" />
              <circle cx="5.8" cy="10" r="0.22" class="skin-pattern-dot" />
            </template>
            <template v-else>
              <circle cx="1.4" cy="2" r="0.34" class="skin-pattern-dot" />
              <circle cx="4.8" cy="7.2" r="0.46" class="skin-pattern-dot" />
              <circle cx="9.6" cy="3.8" r="0.38" class="skin-pattern-dot" />
              <circle cx="7.2" cy="10" r="0.3" class="skin-pattern-dot" />
              <circle cx="10.8" cy="8.2" r="0.32" class="skin-pattern-dot" />
            </template>
          </pattern>
          <radialGradient id="skinSurfaceHighlight" cx="28%" cy="20%" r="78%">
            <stop offset="0%" class="skin-highlight-stop strong" />
            <stop offset="44%" class="skin-highlight-stop soft" />
            <stop offset="100%" class="skin-highlight-stop transparent" />
          </radialGradient>
          <pattern
            v-if="showSkinImageTexture"
            id="skinImageTexturePattern"
            patternUnits="userSpaceOnUse"
            :width="activeSkinImageTileSize"
            :height="activeSkinImageTileSize"
          >
            <image
              :href="activeSkinImageTexture?.url"
              x="0"
              y="0"
              :width="activeSkinImageTileSize"
              :height="activeSkinImageTileSize"
              preserveAspectRatio="xMidYMid slice"
            />
          </pattern>
          </template>
        </defs>
        <!-- 
          去除了外层的 transform，因为动画现在作用于每个扇形内部的半径，
          整个轮盘的位置保持稳定。
        -->
        <g>
          <!-- 循环遍历由 GSAP 实时更新的 animatedSegments 数组 -->
          <g
            v-for="(segment, segmentIndex) in animatedSegments"
            :key="segment.id"
            :transform="getSegmentDragTransform(segment)"
            :style="getSegmentDragStyle(segment)"
          >
            <path :d="getSegmentPath(segment)" class="shape" :style="getSegmentStyle(segment)"/>
            <path v-if="showSkinSurface" :d="getSegmentPath(segment)" class="skin-segment-tint" :style="getSegmentSkinTintStyle(segment)" />
            <path v-if="showSkinImageTexture" :d="getSegmentPath(segment)" class="skin-segment-image" :style="getSegmentSkinImageStyle(segment)" />
            <path v-if="showSkinSurface" :d="getSegmentPath(segment)" class="skin-segment-highlight" :style="getSegmentSkinHighlightStyle(segment)" />
            <path v-if="showSkinGrain" :d="getSegmentPath(segment)" class="skin-segment-grain" :style="getSegmentSkinGrainStyle(segment)" />
            <path v-if="showSkinSurface" :d="getSegmentPath(segment)" class="skin-segment-rim" :style="getSegmentSkinRimStyle(segment)" />
            <g :ref="(el) => setSectorIconRef(segment.index, el)">
              <RadialSectorIcon
                v-if="segment.icon"
                :icon="segment.icon"
                :x="getTextPosition(segment).x"
                :y="getTextPosition(segment).y"
                :size="Math.round((themeConfig.text.fontSize || 16) * 1.45)"
                :color="getSegmentIconColor(segment)"
                :opacity="segment.isSelected ? 1 : 0.7"
                text-class="segment-text"
                :text-style="getTextStyle(segment)"
              />
            </g>
            <g
              v-if="(segment.actionCount ?? 0) > 1"
              class="sector-action-indicator"
              pointer-events="none"
            >
              <template v-for="(indicator, indIdx) in [sectorIndicators[segmentIndex]]" :key="indIdx">
                <template v-if="indicator.mode === 'idle-dots'">
                  <circle
                    v-for="(dot, dotIdx) in indicator.dots"
                    :key="dotIdx"
                    :cx="dot.cx"
                    :cy="dot.cy"
                    :r="dot.r"
                    :fill="themeConfig.colors.text"
                    fill-opacity="0.24"
                  />
                </template>
                <template v-else-if="indicator.mode === 'dots'">
                  <circle
                    v-for="(dot, dotIndex) in indicator.inactiveDots"
                    :key="dotIndex"
                    :cx="dot.cx"
                    :cy="dot.cy"
                    :r="dot.r"
                    :fill="themeConfig.colors.text"
                    fill-opacity="0.75"
                    :stroke="themeConfig.colors.centerBackground"
                    stroke-width="0.9"
                    stroke-opacity="0.6"
                  />
                  <path
                    :d="indicator.activePillPath"
                    fill="none"
                    :stroke="themeConfig.colors.centerBackground"
                    :stroke-width="indicator.pillWidth + 1.8"
                    stroke-opacity="0.65"
                    stroke-linecap="round"
                  />
                  <path
                    :d="indicator.activePillPath"
                    fill="none"
                    :stroke="themeConfig.colors.activeSegmentBackground ?? themeConfig.colors.segmentBackground"
                    :stroke-width="indicator.pillWidth"
                    stroke-opacity="1"
                    stroke-linecap="round"
                  />
                </template>
                <template v-else-if="indicator.mode === 'track'">
                  <path
                    :d="indicator.trackPath"
                    fill="none"
                    :stroke="themeConfig.colors.text"
                    :stroke-width="indicator.trackWidth"
                    stroke-opacity="0.28"
                    stroke-linecap="round"
                  />
                  <path
                    :d="indicator.thumbPath"
                    fill="none"
                    :stroke="themeConfig.colors.centerBackground"
                    :stroke-width="indicator.thumbWidth + 1.8"
                    stroke-opacity="0.65"
                    stroke-linecap="round"
                  />
                  <path
                    :d="indicator.thumbPath"
                    fill="none"
                    :stroke="themeConfig.colors.activeSegmentBackground ?? themeConfig.colors.segmentBackground"
                    :stroke-width="indicator.thumbWidth"
                    stroke-opacity="1"
                    stroke-linecap="round"
                  />
                </template>
              </template>
            </g>
          </g>
          
          <!-- 中心圆渲染逻辑不变 -->
          <g>
            <circle :cx="center.x" :cy="center.y" :r="themeConfig.radii.center" class="shape" :style="getCenterStyle()"/>
            <circle v-if="showSkinSurface" :cx="center.x" :cy="center.y" :r="themeConfig.radii.center" class="skin-center-tint" :style="centerSkinTintStyle" />
            <circle v-if="showSkinImageTexture" :cx="center.x" :cy="center.y" :r="themeConfig.radii.center" class="skin-center-image" :style="centerSkinImageStyle" />
            <circle v-if="showSkinSurface" :cx="center.x" :cy="center.y" :r="themeConfig.radii.center" class="skin-center-highlight" :style="centerSkinHighlightStyle" />
            <circle v-if="showSkinGrain" :cx="center.x" :cy="center.y" :r="themeConfig.radii.center" class="skin-center-grain" :style="centerSkinGrainStyle" />
            <circle v-if="showSkinSurface" :cx="center.x" :cy="center.y" :r="themeConfig.radii.center" class="skin-center-rim" :style="centerSkinRimStyle" />
            <template v-if="!centerMultiAction">
              <text :x="center.x" :y="center.y - 10" class="segment-text" :style="centerInfoTextStyle">{{ centerInfo.title }}</text>
              <text :x="center.x" :y="center.y + 15" class="segment-text" :style="{...centerInfoTextStyle, fontSize: '12px', fontWeight: 'normal'}">{{ centerInfo.description }}</text>
            </template>
            <template v-else-if="wheelDisplayScale < 0.9">
              <text
                :x="center.x"
                :y="center.y - 22"
                class="segment-text"
                :style="{ fontSize: '12px', opacity: 0.75, fill: themeConfig.colors.text }"
              >{{ centerMultiAction.compactLabel }}</text>
              <text
                :x="center.x"
                :y="center.y + 2"
                class="segment-text"
                :style="{ fontSize: '15px', fontWeight: 'bold', fill: themeConfig.colors.text }"
              >{{ centerMultiAction.compactActionName }}</text>
              <text
                :x="center.x"
                :y="center.y + 26"
                class="segment-text"
                :style="{ fontSize: '11px', opacity: 0.72, fill: themeConfig.colors.text }"
              >{{ `${centerMultiAction.counterText} ↕` }}</text>
            </template>
            <template v-else>
              <text
                :x="center.x"
                :y="center.y - 48"
                class="segment-text"
                :style="{ fontSize: '11px', fontWeight: 600, opacity: 0.72, fill: themeConfig.colors.text }"
              >{{ `${centerMultiAction.headerLabel} · ${centerMultiAction.counterText}` }}</text>
              <rect
                :x="center.x - 68"
                :y="center.y - 12"
                width="136"
                height="26"
                rx="13"
                :fill="themeConfig.colors.activeSegmentBackground ?? themeConfig.colors.segmentBackground"
                fill-opacity="0.18"
                pointer-events="none"
              />
              <g clip-path="url(#center-reel-clip)" pointer-events="none">
                <g ref="centerReelRef">
                  <text
                    v-if="centerMultiAction.prevName"
                    :x="center.x"
                    :y="center.y - 23"
                    class="segment-text"
                    :style="{ fontSize: '11.5px', opacity: 0.38, fill: themeConfig.colors.text }"
                  >{{ centerMultiAction.prevName }}</text>
                  <text
                    :x="center.x"
                    :y="center.y + 1"
                    class="segment-text"
                    :style="{ fontSize: '15px', fontWeight: 700, opacity: 1, fill: themeConfig.colors.text }"
                  >{{ centerMultiAction.currentName }}</text>
                  <text
                    v-if="centerMultiAction.nextName"
                    :x="center.x"
                    :y="center.y + 25"
                    class="segment-text"
                    :style="{ fontSize: '11.5px', opacity: 0.38, fill: themeConfig.colors.text }"
                  >{{ centerMultiAction.nextName }}</text>
                </g>
              </g>
              <g :transform="`translate(${center.x}, ${center.y + 53})`" opacity="0.62" pointer-events="none">
                <rect x="-22" y="-6.5" width="9" height="13" rx="4.5" fill="none" :stroke="themeConfig.colors.text" stroke-width="1.2" />
                <line x1="-17.5" y1="-3.5" x2="-17.5" y2="-0.5" :stroke="themeConfig.colors.text" stroke-width="1.4" stroke-linecap="round" />
                <text x="-8" y="0.5" text-anchor="start" dominant-baseline="middle" font-size="10" :fill="themeConfig.colors.text">滚轮</text>
              </g>
            </template>
          </g>
        </g>
      </svg>
    </div>

    <div v-if="wheelDragPreviewActive && dragState.axis !== 'vertical' && showWheelShadowPreview" class="wheel-drag-stage" aria-hidden="true">
      <div
        v-for="item in wheelPreviewItems"
        :key="`${item.wheel.name}-${item.index}`"
        class="wheel-preview-orbit"
        :class="{ active: item.active }"
        :style="item.style"
      >
        <div class="wheel-preview-disc">
          <svg viewBox="0 0 400 400" aria-hidden="true">
            <g>
              <path
                v-for="segment in item.segments"
                :key="segment.key"
                :d="segment.path"
                class="wheel-preview-segment"
              />
              <circle cx="200" cy="200" r="90" class="wheel-preview-center" />
              <template v-if="showWheelPreviewText">
                <template v-for="segment in item.segments" :key="`${segment.key}-text`">
                  <RadialSectorIcon
                    v-if="segment.icon"
                    :icon="segment.icon"
                    :x="segment.textX"
                    :y="segment.textY"
                    :size="34"
                    color="rgba(248, 250, 252, 0.78)"
                    :opacity="1"
                    text-class="wheel-preview-icon"
                  />
                </template>
              </template>
            </g>
          </svg>
        </div>
        <span class="wheel-preview-name">{{ item.wheel.name }}</span>
      </div>
    </div>

    <div v-if="wheelDragPreviewActive && dragState.axis === 'vertical'" class="theme-drag-rail" aria-label="主题色预览">
      <div
        v-for="preset in themePreviewCards"
        :key="preset.id"
        class="theme-preview-row"
        :class="{ active: preset.active }"
        :style="{ borderColor: preset.active ? preset.previewColor : 'rgba(255,255,255,0.10)' }"
      >
        <span class="theme-preview-swatch" :style="{ background: preset.previewColor }"></span>
        <span>{{ preset.name }}</span>
      </div>
    </div>

    <div v-if="wheelDragPreviewActive" class="wheel-order-tabs" aria-hidden="true">
      <div
        v-for="tab in wheelOrderTabs"
        :key="`${tab.wheel.name}-${tab.index}`"
        class="wheel-order-tab"
        :class="{ active: tab.active }"
        :style="tab.style"
      >
        <span class="wheel-order-index">{{ tab.index + 1 }}</span>
        <span class="wheel-order-name">{{ tab.wheel.name }}</span>
      </div>
    </div>

    <div v-if="interactionPrompt" class="interaction-prompt" role="status" aria-live="polite">
      <strong>{{ interactionPrompt.title }}</strong>
      <span>{{ interactionPrompt.summary }}</span>
      <small>{{ interactionPrompt.detail }}</small>
    </div>

    <div
      v-if="detailBubble"
      class="detail-bubble"
      :style="detailBubbleStyle"
      role="status"
      aria-live="polite"
    >
      <div class="detail-bubble-header">
        <strong>{{ detailBubble.title }}</strong>
        <span>{{ detailBubble.badge }}</span>
      </div>
      <p v-if="detailBubble.summary" class="detail-bubble-summary">{{ detailBubble.summary }}</p>
      <div class="detail-bubble-body">
        <div class="detail-bubble-focus">
          <img v-if="detailBubble.imageDataUrl" :src="detailBubble.imageDataUrl" alt="当前选中项预览图片" />
          <div v-else class="focus-text">{{ detailBubble.focus || detailBubble.title }}</div>
        </div>
        <div v-if="detailBubble.text" class="detail-bubble-text">{{ detailBubble.text }}</div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, watch } from 'vue';
import type { CSSProperties } from 'vue';
import { gsap } from 'gsap';
import {
    moveWheel,
    resolveFixedWheelIndex,
    saveConfiguration,
    setWheelTheme,
    store,
    swapSegments,
    updateAppSetting,
} from '../../../store';
import { themeConfig as defaultThemeConfig } from '../../../config/theme';
import { physicsConfig } from '../../../config/physics';
import { useAnimatedSegments } from '../../../composables/useAnimatedSegments';
import { useRadialInput } from '../../../composables/useRadialInput';
import { useRadialMenuLogic } from '../../../composables/useRadialMenuLogic';
import { useMenuState } from '../../../composables/useMenuState';
import RadialSectorIcon from '../../../components/RadialSectorIcon.vue';
import type { PerformanceMode, SkinPreset, SkinTextureKind, ThemeConfig, ThemePreset } from '../../../types';

// 1. Instantiate the entire logic chain
const { activeMenuItems, currentWheel, switchWheel, switchSegmentItem } = useMenuState();
const wheels = computed(() => store.menuConfig?.wheels ?? []);
const baseThemeConfig = computed(() => store.themeConfig ?? defaultThemeConfig);
const performanceMode = computed(() => store.appSettings?.performanceMode ?? 'balanced');
const enableDragDebugLog = computed(() => store.appSettings?.enableDebugLog ?? false);
const performanceTuning = computed(() => getPerformanceTuning(performanceMode.value));
const showWheelShadowPreview = computed(() => performanceTuning.value.showWheelShadowPreview);
const showWheelPreviewText = computed(() => performanceTuning.value.showWheelPreviewText);
const activeSegmentGrowthScale = computed(() => clampActiveSegmentGrowthScale(store.appSettings?.activeSegmentGrowthScale ?? 1));
const legacySkinPresets = computed<SkinPreset[]>(() => {
    const presets = baseThemeConfig.value.skinPresets ?? defaultThemeConfig.skinPresets ?? [];
    return presets.length > 0 ? presets : [];
});
const themePresets = computed<ThemePreset[]>(() => {
    const presets = baseThemeConfig.value.themes ?? baseThemeConfig.value.presets ?? defaultThemeConfig.themes ?? defaultThemeConfig.presets ?? [];
    return presets.length > 0 ? presets : [];
});
const activeThemePreset = computed(() => {
    const fallbackId = baseThemeConfig.value.defaultThemeId ?? baseThemeConfig.value.defaultPresetId ?? themePresets.value[0]?.id;
    const themeId = currentWheel.value?.themeId ?? fallbackId;
    return themePresets.value.find((preset) => preset.id === themeId) ?? themePresets.value[0] ?? null;
});
const activeSkinPreset = computed(() => {
    const theme = activeThemePreset.value
    if (theme?.material) return theme

    const fallbackId = baseThemeConfig.value.defaultSkinId ?? legacySkinPresets.value[0]?.id;
    const skinId = currentWheel.value?.skinId ?? fallbackId;
    return legacySkinPresets.value.find((preset) => preset.id === skinId) ?? legacySkinPresets.value[0] ?? null;
});
const activeSkinTextureKind = computed(() => activeSkinPreset.value?.textureKind ?? 'noise');
const skinPatternTransform = computed(() => getSkinPatternTransform(activeSkinTextureKind.value));
const activeSkinImageTexture = computed(() => activeSkinPreset.value?.imageTexture ?? null);
const activeSkinImageTileSize = computed(() => activeSkinImageTexture.value?.tileSize ?? 160);
const themeConfig = computed<ThemeConfig>(() => {
    const base = baseThemeConfig.value;
    const preset = activeThemePreset.value;
    if (!preset) return applyPerformanceTuning(applyActiveSegmentGrowthScale(base), performanceTuning.value);

    const mergedTheme = applyActiveSegmentGrowthScale({
        ...base,
        backdrop: {
            ...base.backdrop,
            ...preset.backdrop,
        },
        colors: {
            ...base.colors,
            ...preset.colors,
        },
    });

    return applyPerformanceTuning(mergedTheme, performanceTuning.value);
});
const { state: inputState, handleMove, reset: resetInput } = useRadialInput(physicsConfig);
const { state: menuState, geometry, updateSelection } = useRadialMenuLogic(inputState, {
    items: activeMenuItems,
    physics: physicsConfig,
    theme: themeConfig.value
});

// 2. Template-related computed properties
const center = computed(() => ({ x: themeConfig.value.size / 2, y: themeConfig.value.size / 2 }));

type DragMode = 'idle' | 'wheel' | 'segment' | 'scale' | 'growth';
type DragAxis = 'none' | 'horizontal' | 'vertical';
type StepDirection = -1 | 0 | 1;
type PerformanceTuning = {
    acrylicBlurScale: number;
    acrylicBlurMaxPx: number | null;
    animationMaxSeconds: number | null;
    showWheelShadowPreview: boolean;
    showWheelPreviewText: boolean;
    wheelPreviewMaxDistance: number;
    skinIntensityScale: number;
    skinMotionScale: number;
};

const WHEEL_SCALE_MIN = 0.75;
const WHEEL_SCALE_MAX = 2;
const WHEEL_SCALE_DRAG_PIXELS_PER_UNIT = 520;
const ACTIVE_GROWTH_SCALE_MIN = 0.75;
const ACTIVE_GROWTH_SCALE_MAX = 1.5;
const ACTIVE_GROWTH_DRAG_PIXELS_PER_UNIT = 520;
const WHEEL_REORDER_THRESHOLD = 150;
const THEME_SWITCH_THRESHOLD = 68;
const STEP_COOLDOWN_MS = 300;
const SEGMENT_LONG_PRESS_MS = 260;
const DRAG_DEBUG_BUFFER_LIMIT = 400;

const suppressSelectionReport = ref(false);
const leftButtonPressed = ref(false);
const middleButtonPressed = ref(false);
const pendingSegmentPressIndex = ref(-1);
let pendingSegmentPressTimer: ReturnType<typeof setTimeout> | null = null;
let saveNoticeTimer: ReturnType<typeof setTimeout> | null = null;
let lastWheelStepAt = 0;
let lastThemeStepAt = 0;
let dragDebugSequence = 0;
let dragDebugSession = 0;
let dragDebugLogPathAnnounced = false;
const dragDebugBuffer: unknown[] = [];
let dragRollbackSnapshot: {
    wheels: unknown[];
    currentWheelIndex: number;
    selectedSegmentIndex: number;
    segmentSelection: number[];
    appSettings: unknown;
} | null = null;

function getPerformanceTuning(mode: PerformanceMode): PerformanceTuning {
    if (mode === 'quality') {
        return {
            acrylicBlurScale: 1,
            acrylicBlurMaxPx: null,
            animationMaxSeconds: null,
            showWheelShadowPreview: true,
            showWheelPreviewText: true,
            wheelPreviewMaxDistance: Number.POSITIVE_INFINITY,
            skinIntensityScale: 1,
            skinMotionScale: 1,
        };
    }

    if (mode === 'performance') {
        return {
            acrylicBlurScale: 0,
            acrylicBlurMaxPx: 0,
            animationMaxSeconds: 0.08,
            showWheelShadowPreview: false,
            showWheelPreviewText: false,
            wheelPreviewMaxDistance: 0,
            skinIntensityScale: 0,
            skinMotionScale: 0,
        };
    }

    return {
        acrylicBlurScale: 0.6,
        acrylicBlurMaxPx: 24,
        animationMaxSeconds: 0.12,
        showWheelShadowPreview: true,
        showWheelPreviewText: true,
        wheelPreviewMaxDistance: 1,
        skinIntensityScale: 0.82,
        skinMotionScale: 0.7,
    };
}

function tuneCssPixelValue(value: string, scale: number, maxPx: number | null) {
    const match = /^(-?\d+(?:\.\d+)?)px$/.exec(value.trim());
    if (!match) return value;

    const rawValue = Number(match[1]);
    if (!Number.isFinite(rawValue)) return value;

    const scaledValue = rawValue * scale;
    const tunedValue = maxPx === null ? scaledValue : Math.min(scaledValue, maxPx);
    return `${Math.max(0, Math.round(tunedValue * 10) / 10)}px`;
}

function scaleCssAlpha(value: string, alphaScale: number) {
    const match = value.trim().match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+)\s*)?\)$/i);
    if (!match) return value;

    const baseAlpha = match[4] === undefined ? 1 : Number(match[4]);
    const nextAlpha = Math.max(0, Math.min(1, baseAlpha * alphaScale));
    const alphaText = nextAlpha.toFixed(3).replace(/0+$/, '').replace(/\.$/, '');
    return `rgba(${Number(match[1])}, ${Number(match[2])}, ${Number(match[3])}, ${alphaText})`;
}

function getSkinPatternTransform(kind: SkinTextureKind) {
    if (kind === 'weave' || kind === 'matte-plastic') return 'rotate(0)';
    if (kind === 'brushed-metal') return 'rotate(8)';
    if (kind === 'polished-metal' || kind === 'liquid') return 'rotate(-10)';
    if (kind === 'fiber' || kind === 'frosting') return 'rotate(12)';
    if (kind === 'cream') return 'rotate(-4)';
    return 'rotate(18)';
}

const supportedSkinImageBlendModes = new Set([
    'normal',
    'multiply',
    'screen',
    'overlay',
    'darken',
    'lighten',
    'color-dodge',
    'color-burn',
    'hard-light',
    'soft-light',
    'difference',
    'exclusion',
    'hue',
    'saturation',
    'color',
    'luminosity',
]);

function resolveSkinImageBlendMode(value?: string): CSSProperties['mixBlendMode'] {
    return supportedSkinImageBlendModes.has(value ?? '')
        ? value as CSSProperties['mixBlendMode']
        : 'overlay';
}

function applyPerformanceTuning(theme: ThemeConfig, tuning: PerformanceTuning): ThemeConfig {
    const durationSeconds = tuning.animationMaxSeconds === null
        ? theme.animation.durationSeconds
        : Math.min(theme.animation.durationSeconds, tuning.animationMaxSeconds);

    return {
        ...theme,
        backdrop: {
            ...theme.backdrop,
            acrylicBlur: tuneCssPixelValue(theme.backdrop.acrylicBlur, tuning.acrylicBlurScale, tuning.acrylicBlurMaxPx),
        },
        animation: {
            ...theme.animation,
            durationSeconds,
        },
    };
}

const dragState = reactive({
    mode: 'idle' as DragMode,
    axis: 'none' as DragAxis,
    wheelDx: 0,
    wheelDy: 0,
    wheelStepLock: 0 as StepDirection,
    themeStepLock: 0 as StepDirection,
    segmentIndex: -1,
    segmentAngleOffset: 0,
    scaleStart: 1,
    scaleDragDistance: 0,
    growthStart: 1,
    growthDragDistance: 0,
    wheelStatus: '',
    segmentStatus: '',
    saveStatus: '',
});

const activeSelectedIndex = computed(() => {
    if ((dragState.mode === 'segment' || dragState.mode === 'growth') && dragState.segmentIndex >= 0) {
        return dragState.segmentIndex;
    }

    return menuState.selectedIndex;
});

const { animatedSegments } = useAnimatedSegments(geometry, activeSelectedIndex, themeConfig);
const wheelDragPreviewActive = computed(() => dragState.mode === 'wheel' && leftButtonPressed.value);
const wheelDisplayScale = computed(() => clampWheelScale(store.appSettings?.wheelScale ?? 1));
const wheelDisplaySize = computed(() => Math.round(themeConfig.value.size * wheelDisplayScale.value));
const radialMenuStyle = computed(() => ({
    width: `${wheelDisplaySize.value}px`,
    height: `${wheelDisplaySize.value}px`,
}));
const skinStyle = computed(() => {
    const skin = activeSkinPreset.value;
    const tuning = performanceTuning.value;
    const material = skin?.material;
    if (!material || tuning.skinIntensityScale <= 0) {
        return {
            '--skin-surface-opacity': '0',
            '--skin-grain-opacity': '0',
            '--skin-image-opacity': '0',
            '--skin-shimmer-opacity': '0',
            '--skin-backdrop-texture-opacity': '0',
            '--skin-particle-opacity': '0',
        };
    }

    const scale = tuning.skinIntensityScale;
    const motionScale = tuning.skinMotionScale;
    const intensity = Math.max(0, Math.min(1, scale));
    return {
        '--skin-tint-color': scaleCssAlpha(material.tintColor, material.tintOpacity * (0.9 + intensity * 0.9)),
        '--skin-surface-opacity': String(Math.max(0.08, Math.min(0.58, intensity * 0.56))),
        '--skin-grain-opacity': String(Math.min(1, material.grainOpacity * (0.95 + intensity * 1.05))),
        '--skin-image-opacity': String(Math.min(0.7, (skin?.imageTexture?.opacity ?? 0) * (0.75 + intensity * 0.5))),
        '--skin-rim-color': scaleCssAlpha(material.rimColor, material.rimOpacity * (0.85 + intensity * 0.55)),
        '--skin-rim-width': `${Math.max(0.6, material.rimWidth * (0.9 + intensity * 0.5))}px`,
        '--skin-highlight-color': scaleCssAlpha(material.highlightColor, material.highlightOpacity * (0.95 + intensity * 0.85)),
        '--skin-shadow-color': scaleCssAlpha(material.shadowColor, material.shadowOpacity * (0.75 + intensity * 0.55)),
        '--skin-shadow-blur': `${Math.max(0, material.shadowBlur * (0.75 + intensity * 0.4))}px`,
        '--skin-shimmer-opacity': String(material.shimmerOpacity * (0.8 + intensity * 1.25) * motionScale),
        '--skin-shimmer-duration': `${Math.max(4, material.shimmerDurationSeconds / Math.max(0.2, motionScale || 1))}s`,
        '--skin-backdrop-texture-opacity': String(Math.min(0.18, material.grainOpacity * (0.28 + intensity * 0.42))),
        '--skin-particle-opacity': String(Math.min(0.48, material.shimmerOpacity * (0.8 + intensity * 2.1) * motionScale)),
    };
});
const showSkinSurface = computed(() => Boolean(activeSkinPreset.value && performanceTuning.value.skinIntensityScale > 0));
const showSkinGrain = computed(() => (activeSkinPreset.value?.material?.grainOpacity ?? 0) > 0 && performanceTuning.value.skinIntensityScale > 0);
const showSkinImageTexture = computed(() => Boolean(activeSkinImageTexture.value?.url && performanceTuning.value.skinIntensityScale > 0));
const showSkinBackdropTexture = computed(() => (activeSkinPreset.value?.material?.grainOpacity ?? 0) > 0 && performanceTuning.value.skinIntensityScale > 0);
const showSkinParticles = computed(() => (activeSkinPreset.value?.material?.shimmerOpacity ?? 0) > 0 && performanceTuning.value.skinMotionScale > 0);
const skinParticles = computed(() => {
    const count = performanceMode.value === 'quality' ? 14 : 8;
    const radius = wheelDisplaySize.value * 0.56;
    return Array.from({ length: count }, (_, index) => {
        const angle = (index / count) * Math.PI * 2 - Math.PI / 2;
        const distance = radius + (index % 3) * 16;
        const size = 3 + (index % 4);
        return {
            key: `skin-particle-${index}`,
            style: {
                left: `calc(50% + ${Math.round(Math.cos(angle) * distance)}px)`,
                top: `calc(50% + ${Math.round(Math.sin(angle) * distance)}px)`,
                width: `${size}px`,
                height: `${size}px`,
                animationDelay: `${-(index * 0.47).toFixed(2)}s`,
                animationDuration: `calc(var(--skin-shimmer-duration, 9s) + ${index % 5}s)`,
            },
        };
    });
});

function roundDebugValue(value: number) {
    return Math.round(value * 100) / 100;
}

function getWheelOrderDebugSnapshot() {
    return wheels.value.map((wheel, index) => ({
        index,
        name: wheel.name,
        themeId: wheel.themeId ?? null,
        active: index === store.currentWheelIndex,
    }));
}

function getDragDebugSnapshot() {
    const now = Date.now();

    return {
        mode: dragState.mode,
        axis: dragState.axis,
        wheelDx: roundDebugValue(dragState.wheelDx),
        wheelDy: roundDebugValue(dragState.wheelDy),
        wheelStepLock: dragState.wheelStepLock,
        themeStepLock: dragState.themeStepLock,
        wheelScale: roundDebugValue(wheelDisplayScale.value),
        activeSegmentGrowthScale: roundDebugValue(activeSegmentGrowthScale.value),
        scaleDragDistance: roundDebugValue(dragState.scaleDragDistance),
        growthDragDistance: roundDebugValue(dragState.growthDragDistance),
        currentWheelIndex: store.currentWheelIndex,
        wheelCount: wheels.value.length,
        wheelCooldownRemainingMs: lastWheelStepAt
            ? Math.max(0, STEP_COOLDOWN_MS - (now - lastWheelStepAt))
            : 0,
        themeCooldownRemainingMs: lastThemeStepAt
            ? Math.max(0, STEP_COOLDOWN_MS - (now - lastThemeStepAt))
            : 0,
        order: getWheelOrderDebugSnapshot(),
    };
}

function logDragDebug(event: string, data: Record<string, unknown> = {}) {
    if (!enableDragDebugLog.value) return;

    const entry = {
        seq: ++dragDebugSequence,
        session: dragDebugSession,
        timeMs: Math.round(performance.now()),
        event,
        ...getDragDebugSnapshot(),
        ...data,
    };

    dragDebugBuffer.push(entry);
    if (dragDebugBuffer.length > DRAG_DEBUG_BUFFER_LIMIT) {
        dragDebugBuffer.shift();
    }

    console.debug('[RadialDrag]', entry);
    window.electronAPI.writeDebugLog(entry);
}

async function announceDragDebugLogPath() {
    if (!enableDragDebugLog.value || dragDebugLogPathAnnounced) return;

    dragDebugLogPathAnnounced = true;
    const path = await window.electronAPI.getDebugLogPath();
    console.info(`[RadialDrag] debug log file: ${path}`);
    window.electronAPI.writeDebugLog({
        seq: ++dragDebugSequence,
        session: dragDebugSession,
        timeMs: Math.round(performance.now()),
        event: 'debug-log-path',
        path,
    });
}

const centerInfo = computed(() => {
    const selectedIndex = activeSelectedIndex.value;
    if (selectedIndex !== -1 && geometry.value[selectedIndex]) {
        const item = geometry.value[selectedIndex];
        return {
            title: item.label,
            description: item.action?.name || 'No Action'
        };
    }
    return { title: currentWheel.value?.name || 'Menu', description: 'Move to select' };
});

type AnimatedSegmentWithVisuals = (typeof animatedSegments.value)[number] & {
    visuals?: { startAngle: number; endAngle: number };
};

type SectorIndicator =
    | { mode: 'none' }
    | { mode: 'idle-dots'; dots: Array<{ cx: number; cy: number; r: number }> }
    | {
        mode: 'dots';
        inactiveDots: Array<{ cx: number; cy: number; r: number }>;
        activePillPath: string;
        pillWidth: number;
    }
    | {
        mode: 'track';
        trackPath: string;
        thumbPath: string;
        trackWidth: number;
        thumbWidth: number;
    };

function truncateCenterText(text: string, maxUnits: number): string {
    let units = 0;
    let result = '';
    for (const ch of text) {
        const charUnits = ch.charCodeAt(0) <= 0x7f ? 1 : 2;
        if (units + charUnits > maxUnits) {
            return `${result}…`;
        }
        units += charUnits;
        result += ch;
    }
    return result;
}

function describeArcPath(
    cx: number,
    cy: number,
    radius: number,
    startAngle: number,
    endAngle: number,
): string {
    const startRad = toRadians(startAngle);
    const endRad = toRadians(endAngle);
    const x1 = cx + radius * Math.cos(startRad);
    const y1 = cy + radius * Math.sin(startRad);
    const x2 = cx + radius * Math.cos(endRad);
    const y2 = cy + radius * Math.sin(endRad);
    const largeArc = Math.abs(endAngle - startAngle) > 180 ? 1 : 0;
    return `M ${x1} ${y1} A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2}`;
}

function getSectorIndicator(segment: AnimatedSegmentWithVisuals): SectorIndicator {
    const count = segment.actionCount ?? 0;
    if (count <= 1) {
        return { mode: 'none' };
    }

    const r2 = segment.animatedOuterRadius - themeConfig.value.padding.radial;
    const visuals = segment.visuals ?? { startAngle: segment.enter[0], endAngle: segment.enter[1] };
    const ang1 = visuals.startAngle + themeConfig.value.padding.angular;
    const ang2 = visuals.endAngle - themeConfig.value.padding.angular;
    const midAngle = (visuals.startAngle + visuals.endAngle) / 2;
    const availableArc = Math.max(8, (ang2 - ang1) - 6);

    if (!segment.isSelected) {
        const idleR = r2 + 4.5;
        const displayCount = count <= 7 ? count : 5;
        const stepDeg = Math.min(4.2, availableArc / displayCount);
        const dots: Array<{ cx: number; cy: number; r: number }> = [];
        for (let i = 0; i < displayCount; i += 1) {
            const angle = midAngle + (i - (displayCount - 1) / 2) * stepDeg;
            const rad = toRadians(angle);
            dots.push({
                cx: center.value.x + idleR * Math.cos(rad),
                cy: center.value.y + idleR * Math.sin(rad),
                r: 1.4,
            });
        }
        return { mode: 'idle-dots', dots };
    }

    const selectedIdx = segment.selectedActionIndex ?? 0;
    const indicatorR = r2 + 5.5;

    if (count <= 7) {
        const stepDeg = Math.min(4.2, availableArc / count);
        const pillHalf = Math.min(1.25, stepDeg * 0.28);
        const inactiveDots: Array<{ cx: number; cy: number; r: number }> = [];
        for (let i = 0; i < count; i += 1) {
            if (i === selectedIdx) continue;
            const angle = midAngle + (i - (count - 1) / 2) * stepDeg;
            const rad = toRadians(angle);
            inactiveDots.push({
                cx: center.value.x + indicatorR * Math.cos(rad),
                cy: center.value.y + indicatorR * Math.sin(rad),
                r: 2.1,
            });
        }
        const activeAngle = midAngle + (selectedIdx - (count - 1) / 2) * stepDeg;
        const activePillPath = describeArcPath(
            center.value.x,
            center.value.y,
            indicatorR,
            activeAngle - pillHalf,
            activeAngle + pillHalf,
        );
        return {
            mode: 'dots',
            inactiveDots,
            activePillPath,
            pillWidth: 4.4,
        };
    }

    const trackSpan = Math.min(availableArc * 0.65, 28);
    const trackStart = midAngle - trackSpan / 2;
    const trackEnd = midAngle + trackSpan / 2;
    const thumbSpan = Math.max(4, trackSpan / Math.min(count, 6));
    const ratio = count > 1 ? selectedIdx / (count - 1) : 0;
    const thumbStart = trackStart + ratio * (trackSpan - thumbSpan);

    return {
        mode: 'track',
        trackPath: describeArcPath(center.value.x, center.value.y, indicatorR, trackStart, trackEnd),
        thumbPath: describeArcPath(center.value.x, center.value.y, indicatorR, thumbStart, thumbStart + thumbSpan),
        trackWidth: 3.2,
        thumbWidth: 4.4,
    };
}

const sectorIndicators = computed(() => animatedSegments.value.map(getSectorIndicator));

const centerMultiAction = computed(() => {
    const selectedIndex = activeSelectedIndex.value;
    const item = selectedIndex !== -1 ? geometry.value[selectedIndex] : undefined;
    if (!item || (item.actionCount ?? 0) <= 1) {
        return null;
    }

    return {
        headerLabel: truncateCenterText(item.label || '', 12),
        counterText: `${(item.selectedActionIndex ?? 0) + 1}/${item.actionCount}`,
        prevName: item.prevActionName ? truncateCenterText(item.prevActionName, 14) : '',
        currentName: truncateCenterText(item.action?.name || 'No Action', 14),
        nextName: item.nextActionName ? truncateCenterText(item.nextActionName, 14) : '',
        compactLabel: truncateCenterText(item.label || '', 14),
        compactActionName: truncateCenterText(item.action?.name || 'No Action', 14),
    };
});

const actionScrollSeq = ref(0);
const actionScrollDirection = ref<'next' | 'prev'>('next');
const actionScrollSegmentIndex = ref(-1);
const centerReelRef = ref<SVGGElement | null>(null);
const sectorIconRefs = new Map<number, SVGGElement>();

function setSectorIconRef(index: number, el: unknown) {
    if (el instanceof SVGGElement) {
        sectorIconRefs.set(index, el);
    } else {
        sectorIconRefs.delete(index);
    }
}

watch(actionScrollSeq, async () => {
    await nextTick();
    const mode = performanceMode.value;
    if (mode === 'performance') return;

    const duration = mode === 'balanced' ? 0.09 : 0.12;
    const dirSign = actionScrollDirection.value === 'next' ? 1 : -1;

    const el = centerReelRef.value;
    if (el) {
        gsap.killTweensOf(el);
        gsap.fromTo(
            el,
            { y: dirSign * 14, opacity: 0.35 },
            { y: 0, opacity: 1, duration, ease: 'power2.out', clearProps: 'transform,opacity' },
        );
    }

    const iconEl = sectorIconRefs.get(actionScrollSegmentIndex.value);
    if (iconEl) {
        gsap.killTweensOf(iconEl);
        gsap.fromTo(
            iconEl,
            { y: dirSign * 6, opacity: 0.45 },
            { y: 0, opacity: 1, duration, ease: 'power2.out', clearProps: 'transform,opacity' },
        );
    }
});

const currentAction = computed(() => {
    const selectedIndex = activeSelectedIndex.value;
    if (selectedIndex === -1) return null;
    return geometry.value[selectedIndex]?.action ?? null;
});

function clearPendingSegmentPress() {
    pendingSegmentPressIndex.value = -1;
    if (pendingSegmentPressTimer) {
        clearTimeout(pendingSegmentPressTimer);
        pendingSegmentPressTimer = null;
    }
}

function clearDragMotion() {
    dragState.axis = 'none';
    dragState.wheelDx = 0;
    dragState.wheelDy = 0;
    dragState.wheelStepLock = 0;
    dragState.themeStepLock = 0;
    dragState.segmentAngleOffset = 0;
    dragState.scaleDragDistance = 0;
    dragState.growthDragDistance = 0;
    lastWheelStepAt = 0;
    lastThemeStepAt = 0;
}

function cloneForRollback<T>(value: T): T {
    return JSON.parse(JSON.stringify(value)) as T;
}

function captureDragRollbackSnapshot() {
    if (!store.menuConfig) return;

    dragRollbackSnapshot = {
        wheels: cloneForRollback(store.menuConfig.wheels),
        currentWheelIndex: store.currentWheelIndex,
        selectedSegmentIndex: store.selectedSegmentIndex,
        segmentSelection: [...store.segmentSelection],
        appSettings: cloneForRollback(store.appSettings),
    };
}

function restoreDragRollbackSnapshot() {
    if (!dragRollbackSnapshot || !store.menuConfig) return;

    store.menuConfig.wheels = cloneForRollback(dragRollbackSnapshot.wheels) as typeof store.menuConfig.wheels;
    store.currentWheelIndex = Math.min(
        dragRollbackSnapshot.currentWheelIndex,
        Math.max(0, store.menuConfig.wheels.length - 1),
    );
    store.selectedSegmentIndex = dragRollbackSnapshot.selectedSegmentIndex;
    store.segmentSelection = [...dragRollbackSnapshot.segmentSelection];
    store.appSettings = cloneForRollback(dragRollbackSnapshot.appSettings) as typeof store.appSettings;
}

function cancelActiveDrag(reason: string, restoreSnapshot = true) {
    const activeMode = dragState.mode;
    clearPendingSegmentPress();

    if (activeMode !== 'idle') {
        logDragDebug('drag-cancelled', { activeMode, reason, restoreSnapshot });
    }

    if (restoreSnapshot) {
        restoreDragRollbackSnapshot();
    }

    dragRollbackSnapshot = null;
    dragState.mode = 'idle';
    dragState.segmentIndex = -1;
    dragState.wheelStatus = '';
    dragState.segmentStatus = '';
    dragState.saveStatus = '';
    dragState.scaleStart = wheelDisplayScale.value;
    dragState.growthStart = activeSegmentGrowthScale.value;
    suppressSelectionReport.value = false;
    leftButtonPressed.value = false;
    middleButtonPressed.value = false;
    clearDragMotion();
}

function clampWheelScale(value: number) {
    return Math.max(WHEEL_SCALE_MIN, Math.min(WHEEL_SCALE_MAX, value));
}

function clampActiveSegmentGrowthScale(value: number) {
    return Math.max(0.75, Math.min(1.5, value));
}

function applyActiveSegmentGrowthScale(theme: ThemeConfig): ThemeConfig {
    const scale = activeSegmentGrowthScale.value;
    const innerGrowth = theme.animation.selectedInnerRadiusGrowth ?? 0;
    const outerGrowth = theme.animation.selectedOuterRadiusGrowth ?? 0;
    const radialGrowth = theme.animation.selectedRadialGrowth;

    return {
        ...theme,
        animation: {
            ...theme.animation,
            selectedInnerRadiusGrowth: innerGrowth * scale,
            selectedOuterRadiusGrowth: outerGrowth * scale,
            selectedRadialGrowth: typeof radialGrowth === 'number' ? radialGrowth * scale : radialGrowth,
        },
    };
}

function getThemeIndex(themeId?: string) {
    if (!themePresets.value.length) return -1;
    const fallbackId = baseThemeConfig.value.defaultThemeId ?? baseThemeConfig.value.defaultPresetId ?? themePresets.value[0]?.id;
    return themePresets.value.findIndex((preset) => preset.id === (themeId ?? fallbackId));
}

function switchWheelTheme(delta: number) {
    if (!themePresets.value.length || store.currentWheelIndex < 0) return false;

    const currentThemeIndex = getThemeIndex(currentWheel.value?.themeId);
    const baseIndex = currentThemeIndex >= 0 ? currentThemeIndex : 0;
    const nextIndex = (baseIndex + delta + themePresets.value.length) % themePresets.value.length;
    const nextTheme = themePresets.value[nextIndex];
    if (nextTheme) {
        setWheelTheme(store.currentWheelIndex, nextTheme.id);
        dragState.saveStatus = `主题：${nextTheme.name}`;
        return true;
    }

    return false;
}

function updateWheelDragAxis(): DragAxis {
    if (dragState.axis !== 'none') return dragState.axis;

    const absX = Math.abs(dragState.wheelDx);
    const absY = Math.abs(dragState.wheelDy);
    if (absX >= absY && absX > 14) {
        dragState.axis = 'horizontal';
        logDragDebug('axis-change', { nextAxis: dragState.axis, absX, absY });
    } else if (absY > absX && absY > 14) {
        dragState.axis = 'vertical';
        logDragDebug('axis-change', { nextAxis: dragState.axis, absX, absY });
    }

    return dragState.axis;
}

function stepWheelOrder(direction: StepDirection) {
    if (direction === 0) return false;

    const currentIndex = store.currentWheelIndex;
    const nextIndex = currentIndex + direction;
    if (nextIndex < 0 || nextIndex >= wheels.value.length) {
        dragState.saveStatus = direction > 0 ? '已在最右侧' : '已在最左侧';
        logDragDebug('wheel-step-boundary', { direction, currentIndex, nextIndex });
        return false;
    }

    moveWheel(currentIndex, nextIndex);
    dragState.saveStatus = `当前位置：${store.currentWheelIndex + 1}/${wheels.value.length}`;
    logDragDebug('wheel-step-applied', {
        direction,
        fromIndex: currentIndex,
        toIndex: nextIndex,
        actualIndex: store.currentWheelIndex,
    });
    return true;
}

function isStepCooling(lastStepAt: number) {
    return lastStepAt > 0 && Date.now() - lastStepAt < STEP_COOLDOWN_MS;
}

function lockWheelStep(direction: Exclude<StepDirection, 0>) {
    dragState.wheelDx = 0;
    dragState.wheelStepLock = direction;
}

function lockThemeStep(direction: Exclude<StepDirection, 0>) {
    dragState.wheelDy = 0;
    dragState.themeStepLock = direction;
}

function releaseWheelStepLock(direction: Exclude<StepDirection, 0>, reason: 'cooldown') {
    dragState.wheelStepLock = 0;
    dragState.saveStatus = '节奏锁定结束，可继续步进';
    logDragDebug('wheel-step-lock-release', { direction, reason });
}

function releaseThemeStepLock(direction: Exclude<StepDirection, 0>, reason: 'cooldown') {
    dragState.themeStepLock = 0;
    logDragDebug('theme-step-lock-release', { direction, reason });
}

function applyWheelReorderStep() {
    if (dragState.wheelStepLock === 1) {
        if (isStepCooling(lastWheelStepAt)) {
            dragState.wheelDx = 0;
            return;
        }
        releaseWheelStepLock(1, 'cooldown');
    }

    if (dragState.wheelStepLock === -1) {
        if (isStepCooling(lastWheelStepAt)) {
            dragState.wheelDx = 0;
            return;
        }
        releaseWheelStepLock(-1, 'cooldown');
    }

    if (dragState.wheelDx >= WHEEL_REORDER_THRESHOLD) {
        if (isStepCooling(lastWheelStepAt)) {
            dragState.saveStatus = '节奏锁定：稍等片刻后可继续步进';
            logDragDebug('wheel-step-cooldown-block', {
                direction: 1,
                elapsedMs: Date.now() - lastWheelStepAt,
                cooldownMs: STEP_COOLDOWN_MS,
            });
            lockWheelStep(1);
            return;
        }

        logDragDebug('wheel-step-threshold', { direction: 1 });
        if (stepWheelOrder(1)) {
            lastWheelStepAt = Date.now();
        }
        lockWheelStep(1);
        return;
    }

    if (dragState.wheelDx <= -WHEEL_REORDER_THRESHOLD) {
        if (isStepCooling(lastWheelStepAt)) {
            dragState.saveStatus = '节奏锁定：稍等片刻后可继续步进';
            logDragDebug('wheel-step-cooldown-block', {
                direction: -1,
                elapsedMs: Date.now() - lastWheelStepAt,
                cooldownMs: STEP_COOLDOWN_MS,
            });
            lockWheelStep(-1);
            return;
        }

        logDragDebug('wheel-step-threshold', { direction: -1 });
        if (stepWheelOrder(-1)) {
            lastWheelStepAt = Date.now();
        }
        lockWheelStep(-1);
    }
}

function applyThemeSwitchStep() {
    if (dragState.themeStepLock === 1) {
        if (isStepCooling(lastThemeStepAt)) {
            dragState.wheelDy = 0;
            return;
        }
        releaseThemeStepLock(1, 'cooldown');
    }

    if (dragState.themeStepLock === -1) {
        if (isStepCooling(lastThemeStepAt)) {
            dragState.wheelDy = 0;
            return;
        }
        releaseThemeStepLock(-1, 'cooldown');
    }

    if (dragState.wheelDy >= THEME_SWITCH_THRESHOLD) {
        if (isStepCooling(lastThemeStepAt)) {
            logDragDebug('theme-step-cooldown-block', {
                direction: 1,
                elapsedMs: Date.now() - lastThemeStepAt,
                cooldownMs: STEP_COOLDOWN_MS,
            });
            lockThemeStep(1);
            return;
        }

        logDragDebug('theme-step-threshold', { direction: 1 });
        if (switchWheelTheme(1)) {
            lastThemeStepAt = Date.now();
        }
        lockThemeStep(1);
        return;
    }

    if (dragState.wheelDy <= -THEME_SWITCH_THRESHOLD) {
        if (isStepCooling(lastThemeStepAt)) {
            logDragDebug('theme-step-cooldown-block', {
                direction: -1,
                elapsedMs: Date.now() - lastThemeStepAt,
                cooldownMs: STEP_COOLDOWN_MS,
            });
            lockThemeStep(-1);
            return;
        }

        logDragDebug('theme-step-threshold', { direction: -1 });
        if (switchWheelTheme(-1)) {
            lastThemeStepAt = Date.now();
        }
        lockThemeStep(-1);
    }
}

function beginWheelDrag() {
    clearPendingSegmentPress();
    if (saveNoticeTimer) {
        clearTimeout(saveNoticeTimer);
        saveNoticeTimer = null;
    }
    captureDragRollbackSnapshot();
    dragState.mode = 'wheel';
    dragDebugSession += 1;
    dragState.wheelStatus = '轮盘拖动：横向调整顺序，纵向切换主题';
    dragState.segmentStatus = '松开左键后自动保存';
    dragState.saveStatus = '';
    clearDragMotion();
    void announceDragDebugLogPath();
    logDragDebug('wheel-drag-begin', {
        thresholds: {
            wheel: WHEEL_REORDER_THRESHOLD,
            theme: THEME_SWITCH_THRESHOLD,
            cooldownMs: STEP_COOLDOWN_MS,
        },
    });
    suppressSelectionReport.value = true;
    window.electronAPI.selectionChanged(null);
    resetInput();
}

function beginWheelScaleDrag() {
    clearPendingSegmentPress();
    if (saveNoticeTimer) {
        clearTimeout(saveNoticeTimer);
        saveNoticeTimer = null;
    }
    captureDragRollbackSnapshot();
    dragState.mode = 'scale';
    dragDebugSession += 1;
    dragState.scaleStart = wheelDisplayScale.value;
    dragState.scaleDragDistance = 0;
    dragState.axis = 'none';
    dragState.wheelStatus = '轮盘缩放：向右下拖动放大，向左上拖动缩小';
    dragState.segmentStatus = '松开中键后自动保存';
    dragState.saveStatus = `当前大小：${Math.round(wheelDisplayScale.value * 100)}%`;
    suppressSelectionReport.value = true;
    window.electronAPI.selectionChanged(null);
    resetInput();
    void announceDragDebugLogPath();
    logDragDebug('scale-drag-begin', {
        startScale: roundDebugValue(dragState.scaleStart),
        minScale: WHEEL_SCALE_MIN,
        maxScale: WHEEL_SCALE_MAX,
    });
}

function beginActiveSegmentGrowthDrag(segmentIndex: number) {
    clearPendingSegmentPress();
    if (saveNoticeTimer) {
        clearTimeout(saveNoticeTimer);
        saveNoticeTimer = null;
    }
    captureDragRollbackSnapshot();
    dragState.mode = 'growth';
    dragDebugSession += 1;
    dragState.segmentIndex = segmentIndex;
    dragState.growthStart = activeSegmentGrowthScale.value;
    dragState.growthDragDistance = 0;
    dragState.axis = 'none';
    dragState.wheelStatus = '激活幅度：向右下拖动增大，向左上拖动减小';
    dragState.segmentStatus = '松开中键后自动保存';
    dragState.saveStatus = `当前幅度：${Math.round(activeSegmentGrowthScale.value * 100)}%`;
    suppressSelectionReport.value = true;
    window.electronAPI.selectionChanged(null);
    resetInput();
    void announceDragDebugLogPath();
    logDragDebug('growth-drag-begin', {
        segmentIndex,
        startScale: roundDebugValue(dragState.growthStart),
        minScale: ACTIVE_GROWTH_SCALE_MIN,
        maxScale: ACTIVE_GROWTH_SCALE_MAX,
    });
}

function beginSegmentPress(segmentIndex: number) {
    if (segmentIndex < 0) return;

    clearPendingSegmentPress();
    if (saveNoticeTimer) {
        clearTimeout(saveNoticeTimer);
        saveNoticeTimer = null;
    }
    pendingSegmentPressIndex.value = segmentIndex;
    dragState.wheelStatus = '扇区长按：继续按住可进入排序';
    dragState.segmentStatus = '松开左键则保持当前选择';
    dragState.saveStatus = '';

    pendingSegmentPressTimer = setTimeout(() => {
        if (pendingSegmentPressIndex.value !== segmentIndex) return;
        if (!leftButtonPressed.value) return;
        startSegmentDrag(segmentIndex);
    }, SEGMENT_LONG_PRESS_MS);
}

function startSegmentDrag(segmentIndex: number) {
    captureDragRollbackSnapshot();
    dragState.mode = 'segment';
    dragState.segmentIndex = segmentIndex;
    dragState.segmentAngleOffset = 0;
    dragState.wheelStatus = '扇区拖动：拖过相邻扇区中心线后交换位置';
    dragState.segmentStatus = '松开左键后自动保存';
    dragState.saveStatus = '';
    logDragDebug('segment-drag-begin', {
        segmentIndex,
        segmentCount: currentWheel.value?.segments.length ?? 0,
        segmentStepAngle: getSegmentStepAngle(),
    });
    suppressSelectionReport.value = true;
    window.electronAPI.selectionChanged(null);
    resetInput();
}

function getDragFinishLabel(mode: DragMode) {
    if (mode === 'wheel') return '轮盘调整';
    if (mode === 'segment') return '扇区调整';
    if (mode === 'scale') return '显示大小调整';
    if (mode === 'growth') return '激活幅度调整';
    return '调整';
}

async function finishDrag() {
    const activeMode = dragState.mode;
    clearPendingSegmentPress();

    if (activeMode === 'idle') return;

    logDragDebug('drag-finish-start', { activeMode });
    dragState.wheelStatus = `正在保存${getDragFinishLabel(activeMode)}`;
    dragState.segmentStatus = '';
    dragState.saveStatus = '正在保存...';
    suppressSelectionReport.value = true;
    window.electronAPI.selectionChanged(null);

    dragState.mode = 'idle';
    clearDragMotion();

    const result = await saveConfiguration({ silent: true });
    logDragDebug('drag-finish-saved', {
        activeMode,
        saveSuccess: result.success,
        message: result.message ?? null,
    });
    dragRollbackSnapshot = null;
    dragState.saveStatus = result.success ? '已保存' : `保存失败：${result.message ?? '未知错误'}`;
    dragState.wheelStatus = result.success ? '已保存' : '保存失败';
    dragState.segmentStatus = result.success ? '松开左键即可继续操作' : '请稍后重试';
    suppressSelectionReport.value = false;

    if (saveNoticeTimer) {
        clearTimeout(saveNoticeTimer);
    }
    saveNoticeTimer = setTimeout(() => {
        dragState.saveStatus = '';
        saveNoticeTimer = null;
    }, result.success ? 1400 : 2400);
}

function handleWheelDrag(dx: number, dy: number) {
    let activeAxis = dragState.axis as DragAxis;
    const before = getDragDebugSnapshot();

    if (activeAxis === 'horizontal') {
        dragState.wheelDx += dx;
        applyWheelReorderStep();
    } else if (activeAxis === 'vertical') {
        dragState.wheelDy += dy;
        applyThemeSwitchStep();
    } else {
        dragState.wheelDx += dx;
        dragState.wheelDy += dy;
        activeAxis = updateWheelDragAxis();

        if (activeAxis === 'horizontal') {
            applyWheelReorderStep();
        } else if (activeAxis === 'vertical') {
            applyThemeSwitchStep();
        }
    }

    if (activeAxis === 'vertical') {
        dragState.wheelStatus = '纵向拖动：超过阈值单步切换主题色，间隔 300ms 后可继续';
    } else if (activeAxis === 'horizontal') {
        dragState.wheelStatus = '横向拖动：超过阈值单步调整轮盘顺序，间隔 300ms 后可继续';
    } else {
        dragState.wheelStatus = '轮盘拖动：横向调整顺序，纵向切换主题';
    }

    logDragDebug('wheel-move', {
        dx: roundDebugValue(dx),
        dy: roundDebugValue(dy),
        activeAxis,
        before,
    });
}

function handleWheelScaleDrag(dx: number, dy: number) {
    dragState.scaleDragDistance += dx + dy;
    const nextScale = clampWheelScale(dragState.scaleStart + dragState.scaleDragDistance / WHEEL_SCALE_DRAG_PIXELS_PER_UNIT);
    updateAppSetting('wheelScale', nextScale);
    dragState.wheelStatus = '轮盘缩放：向右下拖动放大，向左上拖动缩小';
    dragState.segmentStatus = '松开中键后自动保存';
    dragState.saveStatus = `当前大小：${Math.round(nextScale * 100)}%`;
    logDragDebug('scale-move', {
        dx: roundDebugValue(dx),
        dy: roundDebugValue(dy),
        scaleDragDistance: roundDebugValue(dragState.scaleDragDistance),
        nextScale: roundDebugValue(nextScale),
    });
}

function handleActiveSegmentGrowthDrag(dx: number, dy: number) {
    dragState.growthDragDistance += dx + dy;
    const nextScale = clampActiveSegmentGrowthScale(
        dragState.growthStart + dragState.growthDragDistance / ACTIVE_GROWTH_DRAG_PIXELS_PER_UNIT,
    );
    updateAppSetting('activeSegmentGrowthScale', nextScale);
    dragState.wheelStatus = '激活幅度：向右下拖动增大，向左上拖动减小';
    dragState.segmentStatus = '松开中键后自动保存';
    dragState.saveStatus = `当前幅度：${Math.round(nextScale * 100)}%`;
    logDragDebug('growth-move', {
        dx: roundDebugValue(dx),
        dy: roundDebugValue(dy),
        growthDragDistance: roundDebugValue(dragState.growthDragDistance),
        nextScale: roundDebugValue(nextScale),
    });
}

function getSegmentStepAngle() {
    const count = currentWheel.value?.segments.length ?? geometry.value.length;
    return count > 0 ? 360 / count : 0;
}

function getSegmentDragRadius() {
    const { center: centerRadius, outer } = themeConfig.value.radii;
    return Math.max(1, centerRadius + (outer - centerRadius) * 0.55);
}

function clampSegmentBoundaryOffset() {
    // 扇区是环形列表，0 与最后一个扇区在正上方相邻，不需要边界夹角。
}

function moveDraggedSegment(direction: StepDirection, stepAngle: number) {
    if (direction === 0) return false;

    const segmentCount = currentWheel.value?.segments.length ?? 0;
    if (segmentCount <= 1) {
        return false;
    }

    const nextIndex = (dragState.segmentIndex + direction + segmentCount) % segmentCount;
    const fromIndex = dragState.segmentIndex;
    swapSegments(fromIndex, nextIndex);
    dragState.segmentIndex = store.selectedSegmentIndex;
    dragState.segmentAngleOffset -= direction * stepAngle;
    logDragDebug('segment-step-applied', {
        direction,
        fromIndex,
        toIndex: nextIndex,
        actualIndex: dragState.segmentIndex,
        stepAngle: roundDebugValue(stepAngle),
        remainingAngleOffset: roundDebugValue(dragState.segmentAngleOffset),
    });
    return true;
}

function handleSegmentDrag(dx: number, dy: number) {
    const currentSegment = geometry.value[dragState.segmentIndex];
    if (!currentSegment) return;

    const radians = toRadians(currentSegment.centerAngle);
    const tangentX = -Math.sin(radians);
    const tangentY = Math.cos(radians);
    const projected = dx * tangentX + dy * tangentY;
    const stepAngle = getSegmentStepAngle();
    if (stepAngle <= 0) return;

    const angleDelta = (projected / getSegmentDragRadius()) * (180 / Math.PI);
    dragState.segmentAngleOffset += angleDelta;

    if (dragState.segmentAngleOffset >= stepAngle) {
        moveDraggedSegment(1, stepAngle);
    } else if (dragState.segmentAngleOffset <= -stepAngle) {
        moveDraggedSegment(-1, stepAngle);
    }

    clampSegmentBoundaryOffset();

    dragState.segmentStatus = '拖过相邻扇区中心线后交换位置';
    logDragDebug('segment-move', {
        dx: roundDebugValue(dx),
        dy: roundDebugValue(dy),
        projected: roundDebugValue(projected),
        angleDelta: roundDebugValue(angleDelta),
        segmentAngleOffset: roundDebugValue(dragState.segmentAngleOffset),
        stepAngle: roundDebugValue(stepAngle),
        segmentIndex: dragState.segmentIndex,
    });
}

function handleJoystickMove(dx: number, dy: number) {
    if (dragState.mode === 'wheel') {
        if (!leftButtonPressed.value) {
            cancelActiveDrag('joystick-move-without-left-button');
            handleMove(dx, dy);
            return;
        }
        handleWheelDrag(dx, dy);
        return;
    }

    if (dragState.mode === 'segment') {
        if (!leftButtonPressed.value) {
            cancelActiveDrag('joystick-move-without-left-button');
            handleMove(dx, dy);
            return;
        }
        handleSegmentDrag(dx, dy);
        return;
    }

    if (dragState.mode === 'scale') {
        if (!middleButtonPressed.value) {
            cancelActiveDrag('joystick-move-without-middle-button');
            handleMove(dx, dy);
            return;
        }
        handleWheelScaleDrag(dx, dy);
        return;
    }

    if (dragState.mode === 'growth') {
        if (!middleButtonPressed.value) {
            cancelActiveDrag('joystick-move-without-middle-button');
            handleMove(dx, dy);
            return;
        }
        handleActiveSegmentGrowthDrag(dx, dy);
        return;
    }

    if (pendingSegmentPressIndex.value !== -1) {
        return;
    }

    handleMove(dx, dy);
}

function handleMouseButton(event: any) {
    if (event.button === 3) {
        if (event.type === 'mousedown') {
            middleButtonPressed.value = true;
            if (dragState.mode === 'idle') {
                if (menuState.selectedIndex === -1) {
                    beginWheelScaleDrag();
                } else {
                    beginActiveSegmentGrowthDrag(menuState.selectedIndex);
                }
            }
            return;
        }

        if (event.type === 'mouseup') {
            middleButtonPressed.value = false;
            if (dragState.mode === 'scale' || dragState.mode === 'growth') {
                void finishDrag();
            }
            return;
        }
    }

    if (event.button !== 1) return;

    if (event.type === 'mousedown') {
        leftButtonPressed.value = true;
        if (menuState.selectedIndex === -1) {
            beginWheelDrag();
            return;
        }

        beginSegmentPress(menuState.selectedIndex);
        return;
    }

    if (event.type === 'mouseup') {
        leftButtonPressed.value = false;
        if (dragState.mode === 'wheel' || dragState.mode === 'segment') {
            void finishDrag();
            return;
        }

        clearPendingSegmentPress();
    }
}

const detailBubble = computed(() => {
    if (dragState.mode !== 'idle' || pendingSegmentPressIndex.value !== -1) {
        return null;
    }

    const selectedIndex = menuState.selectedIndex;
    if (selectedIndex === -1) return null;

    const segment = geometry.value[selectedIndex];
    const action = segment?.action;
    if (!segment || !action) return null;

    if (action.type === 'CLIPBOARD_SAVE_SELECTION') {
        return {
            title: segment.label,
            badge: '空槽位',
            summary: '滚轮可切换为“保存选中文本”或“保存剪贴板”。',
            focus: '保存选中文本 / 保存剪贴板',
        };
    }

    if (action.type === 'CLIPBOARD_SAVE_CLIPBOARD') {
        return {
            title: segment.label,
            badge: '空槽位',
            summary: '滚轮可切换为“保存选中文本”或“保存剪贴板”。',
            focus: '保存选中文本 / 保存剪贴板',
        };
    }

    if (action.type === 'CLIPBOARD_CLEAR_SLOT') {
        return {
            title: segment.label,
            badge: '已有内容',
            summary: '滚轮可切换为“输出当前内容”或“清空当前槽位”。',
            focus: '输出当前内容 / 清空当前槽位',
        };
    }

    if (action.type === 'PASTE_TEXT') {
        return {
            title: action.name || segment.label,
            badge: '文本',
            summary: action.text ? `${action.text.length} 字符` : '未设置文本',
            focus: action.text ? action.text.slice(0, 60) : '空文本',
            text: action.text || '',
        };
    }

    if (action.type === 'PASTE_IMAGE') {
        return {
            title: action.name || segment.label,
            badge: '图片',
            summary: '已保存图片剪贴板内容。',
            focus: '图片预览',
            imageDataUrl: action.imageDataUrl || '',
        };
    }

    return {
        title: action.name || segment.label,
        badge: action.type,
        summary: action.command || action.processName || action.path || action.url || '无详细内容',
        focus: action.name || segment.label,
    };
});

const interactionPrompt = computed(() => {
    if (dragState.saveStatus && dragState.mode === 'idle' && pendingSegmentPressIndex.value === -1) {
        return {
            title: '保存状态',
            summary: dragState.saveStatus,
            detail: '拖动结束后配置已同步到本地文件。',
        };
    }

    if (dragState.mode === 'wheel' && leftButtonPressed.value) {
        return {
            title: '轮盘调整模式',
            summary: dragState.wheelStatus || '横向拖动调整轮盘顺序，纵向拖动切换主题色。',
            detail: dragState.saveStatus || '松开左键后自动保存。',
        };
    }

    if (dragState.mode === 'segment') {
        return {
            title: '扇区排序模式',
            summary: dragState.segmentStatus || '拖动当前扇区即可调整顺序。',
            detail: dragState.saveStatus || '经过相邻位置会连续重排，松开左键后自动保存。',
        };
    }

    if (dragState.mode === 'scale') {
        return {
            title: '轮盘缩放模式',
            summary: dragState.wheelStatus || '向右下拖动放大，向左上拖动缩小。',
            detail: dragState.saveStatus || '松开中键后自动保存。',
        };
    }

    if (dragState.mode === 'growth') {
        return {
            title: '激活幅度调整',
            summary: dragState.wheelStatus || '向右下拖动增大激活扇区，向左上拖动减小。',
            detail: dragState.saveStatus || '松开中键后自动保存。',
        };
    }

    if (pendingSegmentPressIndex.value !== -1) {
        return {
            title: '长按可排序',
            summary: '继续按住左键可进入扇区拖动排序。',
            detail: '松开左键则保持当前选择。',
        };
    }

    return null;
});

function getWheelPreviewColor(themeId?: string) {
    const theme = themePresets.value.find((preset) => preset.id === themeId) ?? activeThemePreset.value;
    return theme?.previewColor ?? '#94a3b8';
}

function getPreviewSegmentPath(segmentIndex: number, segmentCount: number) {
    if (segmentCount <= 0) return '';

    const centerX = 200;
    const centerY = 200;
    const innerRadius = 94;
    const outerRadius = 178;
    const anglePerSegment = 360 / segmentCount;
    const centerAngle = segmentIndex * anglePerSegment - 90 + anglePerSegment / 2;
    const startAngle = centerAngle - anglePerSegment / 2 + 1.1;
    const endAngle = centerAngle + anglePerSegment / 2 - 1.1;
    const p1 = {
        x: centerX + innerRadius * Math.cos(toRadians(startAngle)),
        y: centerY + innerRadius * Math.sin(toRadians(startAngle)),
    };
    const p2 = {
        x: centerX + outerRadius * Math.cos(toRadians(startAngle)),
        y: centerY + outerRadius * Math.sin(toRadians(startAngle)),
    };
    const p3 = {
        x: centerX + outerRadius * Math.cos(toRadians(endAngle)),
        y: centerY + outerRadius * Math.sin(toRadians(endAngle)),
    };
    const p4 = {
        x: centerX + innerRadius * Math.cos(toRadians(endAngle)),
        y: centerY + innerRadius * Math.sin(toRadians(endAngle)),
    };
    const largeArcFlag = endAngle - startAngle > 180 ? 1 : 0;

    return `M ${p1.x} ${p1.y} L ${p2.x} ${p2.y} A ${outerRadius} ${outerRadius} 0 ${largeArcFlag} 1 ${p3.x} ${p3.y} L ${p4.x} ${p4.y} A ${innerRadius} ${innerRadius} 0 ${largeArcFlag} 0 ${p1.x} ${p1.y} Z`;
}

function getPreviewTextPosition(segmentIndex: number, segmentCount: number) {
    if (segmentCount <= 0) return { x: 200, y: 200 };

    const anglePerSegment = 360 / segmentCount;
    const angle = segmentIndex * anglePerSegment - 90 + anglePerSegment / 2;
    const textRadius = 136;

    return {
        x: 200 + textRadius * Math.cos(toRadians(angle)),
        y: 200 + textRadius * Math.sin(toRadians(angle)),
    };
}

function getPreviewIcon(segment: { items?: Array<{ icon?: string; name?: string; type?: string }> }) {
    const action = segment.items?.[0];
    if (!action) return '';
    if (action.type === 'PASTE_TEXT') {
        return action.icon || '📝';
    }
    if (action.icon) {
        return action.icon;
    }
    if (action.name && action.name !== '空') {
        return action.name.slice(0, 2);
    }
    return '';
}

const wheelPreviewItems = computed(() => {
    const tuning = performanceTuning.value;

    return wheels.value.map((wheel, index) => {
        const currentIndex = store.currentWheelIndex;
        const distance = Math.abs(index - currentIndex);
        const active = index === currentIndex;
        const scale = Math.max(0.56, 0.86 - (distance - 1) * 0.12);
        const opacity = Math.max(0.24, 0.6 - (distance - 1) * 0.12);
        const offsetX = (index - currentIndex) * 318;
        const offsetY = Math.min(26, 10 + distance * 5);
        const accent = getWheelPreviewColor(wheel.themeId);
        const segmentCount = wheel.segments.length;

        return {
            wheel,
            index,
            active,
            segments: wheel.segments.map((segment, segmentIndex) => {
                const textPosition = getPreviewTextPosition(segmentIndex, segmentCount);

                return {
                    key: `${segmentIndex}-${segment.label}`,
                    path: getPreviewSegmentPath(segmentIndex, segmentCount),
                    textX: textPosition.x,
                    textY: textPosition.y,
                    icon: getPreviewIcon(segment),
                };
            }),
            style: {
                transform: `translate3d(${offsetX}px, ${offsetY}px, 0) scale(${scale})`,
                opacity,
                zIndex: 20 - distance,
                '--wheel-accent': accent,
            },
        };
    }).filter((item) => !item.active && Math.abs(item.index - store.currentWheelIndex) <= tuning.wheelPreviewMaxDistance);
});

const wheelOrderTabs = computed(() => wheels.value.map((wheel, index) => {
    const accent = getWheelPreviewColor(wheel.themeId);

    return {
        wheel,
        index,
        active: index === store.currentWheelIndex,
        style: {
            '--tab-accent': accent,
        },
    };
}));

const themePreviewCards = computed(() => themePresets.value.map((preset) => ({
    ...preset,
    active: preset.id === activeThemePreset.value?.id,
})));

function getSegmentDragStyle(segment: any) {
    if (dragState.mode !== 'segment' || segment.index !== dragState.segmentIndex) {
        return {};
    }

    return {
        opacity: 0.96,
        filter: 'brightness(1.08)',
    };
}

function getSegmentDragTransform(segment: any) {
    if (dragState.mode !== 'segment' || segment.index !== dragState.segmentIndex) {
        return undefined;
    }

    const centerPoint = center.value;
    return `rotate(${dragState.segmentAngleOffset} ${centerPoint.x} ${centerPoint.y})`;
}

const detailBubbleStyle = computed(() => {
    const leftOffset = wheelDisplaySize.value / 2 - 36;
    const topOffset = wheelDisplaySize.value / 2 - 34;

    return {
        left: `calc(50% + ${leftOffset}px)`,
        top: `calc(50% + ${topOffset}px)`,
    };
});

const sendSelectedAction = (action: typeof currentAction.value) => {
    if (suppressSelectionReport.value) return;

    if (!action) {
        window.electronAPI.selectionChanged(null);
        return;
    }

    const plainAction = JSON.parse(JSON.stringify(action));
    console.log('[Renderer] Selection Changed, sending action:', plainAction);
    window.electronAPI.selectionChanged(plainAction);
};

// 4. Watch for selection changes and report back to the main process
watch(currentAction, sendSelectedAction, { immediate: true });


// 5. Setup event listeners and the main logic loop
onMounted(() => {
    const runLogicLoop = () => {
        updateSelection();
        requestAnimationFrame(runLogicLoop);
    };
    runLogicLoop();

    window.electronAPI.onJoystickEvent((event: any) => {
        if (event.type === 'joystickmove') {
            handleJoystickMove(event.dx, event.dy);
        } else if (event.type === 'mousedown' || event.type === 'mouseup') {
            handleMouseButton(event);
        } else if (event.type === 'mousewheel') {
            if (dragState.mode !== 'idle' || pendingSegmentPressIndex.value !== -1) return;
            const wheelEvent = { deltaY: event.deltaY * -120 };
            handleWheel(wheelEvent as WheelEvent);
        }
    });

    window.electronAPI.onReset((payload?: { quickCycle?: boolean; reason?: 'show' | 'cancel' }) => {
        cancelActiveDrag('joystick-reset');
        if (payload?.quickCycle) {
            // 快速双击/连击：平滑切换到下一个轮盘！
            cycleWheel(1);
        } else if (payload?.reason !== 'cancel') {
            const openMode = store.appSettings?.wheelOpenMode ?? 'last';
            if (openMode === 'fixed') {
                const targetIndex = resolveFixedWheelIndex();
                if (store.currentWheelIndex !== targetIndex) {
                    switchWheel(targetIndex);
                }
            } else if (
                (store.currentWheelIndex < 0 || store.currentWheelIndex >= wheels.value.length) &&
                wheels.value.length > 0
            ) {
                switchWheel(0);
            }
        }
        resetInput();
    });

    window.electronAPI.onCycleWheel(() => {
        cycleWheel(1);
    });
});

onUnmounted(() => {
    if (centerReelRef.value) {
        gsap.killTweensOf(centerReelRef.value);
    }
    for (const iconEl of sectorIconRefs.values()) {
        gsap.killTweensOf(iconEl);
    }
});

// --- 新增：滚轮事件处理 ---
const handleWheel = (event: WheelEvent) => {
  const direction = event.deltaY > 0 ? 'next' : 'prev';
  const selectedIndex = menuState.selectedIndex;

  if (selectedIndex === -1) {
    // 在中心区域，切换整个轮盘
    cycleWheel(direction === 'next' ? 1 : -1);
  } else {
    // 在扇区内，切换子项
    const targetSegment = geometry.value[selectedIndex];
    switchSegmentItem(selectedIndex, direction);
    if ((targetSegment?.actionCount ?? 0) > 1) {
      actionScrollDirection.value = direction;
      actionScrollSegmentIndex.value = selectedIndex;
      actionScrollSeq.value += 1;
    }
    sendSelectedAction(geometry.value[selectedIndex]?.action ?? null);
  }
};

const cycleWheel = (delta = 1) => {
  if (wheels.value.length === 0) return;

  suppressSelectionReport.value = true;
  const nextIndex = (store.currentWheelIndex + delta + wheels.value.length) % wheels.value.length;
  switchWheel(nextIndex);
  resetInput();
  window.electronAPI.selectionChanged(null);
  void nextTick(() => {
    suppressSelectionReport.value = false;
  });
};


// --- Helper functions for rendering (unchanged) ---
const toRadians = (angle: number) => angle * (Math.PI / 180);

const getSegmentPath = (segment: any) => {
    if (!segment || !segment.visuals) return '';
    
    const { startAngle, endAngle } = segment.visuals;
    const theme = themeConfig.value;
    const r1 = segment.animatedInnerRadius + theme.padding.radial;
    const r2 = segment.animatedOuterRadius - theme.padding.radial;

    const ang1 = startAngle + theme.padding.angular;
    const ang2 = endAngle - theme.padding.angular;
    const centerPoint = center.value;
    const p1 = { x: centerPoint.x + r1 * Math.cos(toRadians(ang1)), y: centerPoint.y + r1 * Math.sin(toRadians(ang1)) };
    const p2 = { x: centerPoint.x + r2 * Math.cos(toRadians(ang1)), y: centerPoint.y + r2 * Math.sin(toRadians(ang1)) };
    const p3 = { x: centerPoint.x + r2 * Math.cos(toRadians(ang2)), y: centerPoint.y + r2 * Math.sin(toRadians(ang2)) };
    const p4 = { x: centerPoint.x + r1 * Math.cos(toRadians(ang2)), y: centerPoint.y + r1 * Math.sin(toRadians(ang2)) };
    const largeArcFlag = (ang2 - ang1) > 180 ? 1 : 0;
    
    return `M ${p1.x} ${p1.y} L ${p2.x} ${p2.y} A ${r2} ${r2} ${largeArcFlag} 0 1 ${p3.x} ${p3.y} L ${p4.x} ${p4.y} A ${r1} ${r1} ${largeArcFlag} 0 0 ${p1.x} ${p1.y} Z`;
};

const getTextPosition = (segment: any) => {
    if (!segment || !segment.visuals) return { x: 0, y: 0 };

    const { startAngle, endAngle } = segment.visuals;
    const textRadius = segment.animatedInnerRadius + (segment.animatedOuterRadius - segment.animatedInnerRadius) / 2;
    const textAngle = startAngle + (endAngle - startAngle) / 2;
    const centerPoint = center.value;
    return { x: centerPoint.x + textRadius * Math.cos(toRadians(textAngle)), y: centerPoint.y + textRadius * Math.sin(toRadians(textAngle)) };
};

const getSegmentStyle = (segment: any) => ({
    fill: segment.isSelected
        ? themeConfig.value.colors.activeSegmentBackground ?? themeConfig.value.colors.segmentBackground
        : themeConfig.value.colors.segmentBackground,
    opacity: segment.isSelected ? themeConfig.value.colors.segmentSelectedOpacity : themeConfig.value.colors.segmentUnselectedOpacity,
});

const getTextStyle = (segment: any) => ({
    fill: segment.isSelected
        ? themeConfig.value.colors.activeText ?? themeConfig.value.colors.text
        : themeConfig.value.colors.text,
    fontSize: `${themeConfig.value.text.fontSize}px`,
    fontWeight: themeConfig.value.text.fontWeight,
    opacity: segment.isSelected ? 1 : 0.7,
    textShadow: '0px 1px 3px rgba(0,0,0,0.7)',
});

const getSegmentIconColor = (segment: any): string => (
    segment.isSelected
        ? themeConfig.value.colors.activeText ?? themeConfig.value.colors.text
        : themeConfig.value.colors.text
);

const getSegmentSkinTintStyle = (segment: any): CSSProperties => ({
    fill: 'var(--skin-tint-color, rgba(255,255,255,0.25))',
    opacity: segment.isSelected ? 0.96 : 0.78,
    mixBlendMode: 'screen',
});

const getSegmentSkinImageStyle = (segment: any): CSSProperties => ({
    fill: 'url(#skinImageTexturePattern)',
    opacity: segment.isSelected
        ? `calc(var(--skin-image-opacity, 0) * 1.18)`
        : 'var(--skin-image-opacity, 0)',
    mixBlendMode: resolveSkinImageBlendMode(activeSkinImageTexture.value?.blendMode),
});

const getSegmentSkinHighlightStyle = (segment: any): CSSProperties => ({
    fill: 'url(#skinSurfaceHighlight)',
    opacity: segment.isSelected ? 1 : 0.78,
    mixBlendMode: 'screen',
});

const getSegmentSkinGrainStyle = (segment: any): CSSProperties => ({
    fill: 'url(#skinGrainPattern)',
    opacity: segment.isSelected ? 'calc(var(--skin-grain-opacity, 0) * 3.2)' : 'calc(var(--skin-grain-opacity, 0) * 2.1)',
    mixBlendMode: 'overlay',
});

const getSegmentSkinRimStyle = (segment: any): CSSProperties => ({
    fill: 'none',
    stroke: 'var(--skin-rim-color, rgba(255,255,255,0.82))',
    strokeWidth: 'var(--skin-rim-width, 1px)',
    opacity: segment.isSelected ? 0.96 : 0.78,
    mixBlendMode: 'screen',
});

const getCenterStyle = () => ({
    fill: themeConfig.value.colors.centerBackground,
    opacity: activeSelectedIndex.value === -1
        ? themeConfig.value.colors.centerIdleOpacity ?? 0.5
        : themeConfig.value.colors.centerActiveOpacity ?? 0.7,
    transitionDuration: themeConfig.value.animation.durationSeconds + 's',
});

const centerInfoTextStyle = computed(() => ({
    fill: themeConfig.value.colors.text,
    fontSize: `${themeConfig.value.text.fontSize}px`,
    fontWeight: themeConfig.value.text.fontWeight,
    transitionDuration: themeConfig.value.animation.durationSeconds + 's',
    transform: `scale(1)`
}));

const centerSkinTintStyle = computed<CSSProperties>(() => ({
    fill: 'var(--skin-tint-color, rgba(255,255,255,0.22))',
    opacity: 0.98,
    mixBlendMode: 'screen',
}));

const centerSkinImageStyle = computed<CSSProperties>(() => ({
    fill: 'url(#skinImageTexturePattern)',
    opacity: 'calc(var(--skin-image-opacity, 0) * 1.08)',
    mixBlendMode: resolveSkinImageBlendMode(activeSkinImageTexture.value?.blendMode),
}));

const centerSkinHighlightStyle = computed<CSSProperties>(() => ({
    fill: 'url(#skinSurfaceHighlight)',
    opacity: 1,
    mixBlendMode: 'screen',
}));

const centerSkinGrainStyle = computed<CSSProperties>(() => ({
    fill: 'url(#skinGrainPattern)',
    opacity: 'calc(var(--skin-grain-opacity, 0) * 2.8)',
    mixBlendMode: 'overlay',
}));

const centerSkinRimStyle = computed<CSSProperties>(() => ({
    fill: 'none',
    stroke: 'var(--skin-rim-color, rgba(255,255,255,0.82))',
    strokeWidth: 'var(--skin-rim-width, 1px)',
    opacity: 0.94,
    mixBlendMode: 'screen',
}));

const backdropStyle = computed(() => {
    const centerColor = themeConfig.value.backdrop.acrylicColor;
    const startRadius = themeConfig.value.backdrop.gradientStartRadius;
    const endRadius = themeConfig.value.backdrop.gradientEndRadius;
    const material = getBackdropMaterialProfile(themeConfig.value.backdrop.materialKind ?? 'acrylic', themeConfig.value.backdrop.acrylicBlur);

    return {
        background: [
            material.texture,
            `radial-gradient(circle at center, ${centerColor} 0, ${centerColor} ${startRadius}, transparent ${endRadius})`,
        ].filter(Boolean).join(', '),
        backgroundBlendMode: material.blendMode,
        backdropFilter: `blur(${material.blur}) saturate(${material.saturate})`,
        webkitBackdropFilter: `blur(${material.blur}) saturate(${material.saturate})`,
    };
});

function getBackdropMaterialProfile(kind: ThemeConfig['backdrop']['materialKind'], blur: string) {
    if (kind === 'mica') {
        return {
            blur: tuneCssPixelValue(blur, 0.32, 16),
            saturate: 1.05,
            blendMode: 'soft-light, normal',
            texture: 'linear-gradient(135deg, rgba(255,255,255,0.045) 0 1px, transparent 1px 18px)',
        };
    }

    if (kind === 'frosted-glass') {
        return {
            blur: tuneCssPixelValue(blur, 1.18, 56),
            saturate: 1.35,
            blendMode: 'screen, soft-light, normal',
            texture: [
                'radial-gradient(circle at 44% 38%, rgba(255,255,255,0.12), transparent 0 110px)',
                'repeating-linear-gradient(115deg, rgba(255,255,255,0.09) 0 1px, transparent 1px 10px)',
            ].join(', '),
        };
    }

    return {
        blur,
        saturate: 1.18,
        blendMode: 'soft-light, normal',
        texture: 'repeating-linear-gradient(30deg, rgba(255,255,255,0.08) 0 1px, transparent 1px 12px)',
    };
}
</script>

<style scoped>
/* 根元素是全屏蒙版 */
#backdrop {
  width: 100vw;
  height: 100vh;
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
  transition: opacity 0.2s ease-out;
}

.skin-backdrop-texture {
  position: absolute;
  inset: 0;
  z-index: 0;
  pointer-events: none;
  background:
    radial-gradient(circle at center, transparent 0 180px, var(--skin-tint-color, rgba(255, 255, 255, 0.08)) 260px, transparent 760px),
    repeating-linear-gradient(30deg, rgba(255, 255, 255, 0.14) 0 1px, transparent 1px 12px);
  mix-blend-mode: soft-light;
  opacity: var(--skin-backdrop-texture-opacity, 0);
}

/* 轮盘容器 */
#radial-menu {
  position: relative;
  z-index: 1;
  isolation: isolate;
  filter: drop-shadow(0 0 var(--skin-shadow-blur, 0px) var(--skin-shadow-color, rgba(0, 0, 0, 0.8)));
}

#radial-menu > svg {
  position: relative;
  z-index: 2;
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}

.skin-pattern-line {
  stroke: var(--skin-highlight-color, rgba(255, 255, 255, 0.72));
  stroke-width: 1.1;
  stroke-linecap: round;
}

.skin-pattern-line.strong {
  stroke-width: 1.45;
}

.skin-pattern-dot {
  fill: var(--skin-highlight-color, rgba(255, 255, 255, 0.72));
}

.skin-highlight-stop.strong {
  stop-color: var(--skin-highlight-color, rgba(255, 255, 255, 0.84));
  stop-opacity: var(--skin-surface-opacity, 0.25);
}

.skin-highlight-stop.soft {
  stop-color: var(--skin-highlight-color, rgba(255, 255, 255, 0.72));
  stop-opacity: calc(var(--skin-surface-opacity, 0.25) * 0.34);
}

.skin-highlight-stop.transparent {
  stop-color: var(--skin-highlight-color, rgba(255, 255, 255, 0.72));
  stop-opacity: 0;
}

.skin-segment-tint,
.skin-segment-image,
.skin-segment-highlight,
.skin-segment-grain,
.skin-segment-rim,
.skin-center-tint,
.skin-center-image,
.skin-center-highlight,
.skin-center-grain,
.skin-center-rim {
  pointer-events: none;
  transition-duration: inherit;
}

.skin-segment-grain,
.skin-center-grain {
  opacity: var(--skin-grain-opacity, 0);
}

.skin-particle-field {
  position: absolute;
  inset: -24%;
  z-index: 1;
  pointer-events: none;
}

.skin-particle-field span {
  position: absolute;
  border-radius: 999px;
  background: var(--skin-highlight-color, rgba(255, 255, 255, 0.78));
  box-shadow: 0 0 14px var(--skin-highlight-color, rgba(255, 255, 255, 0.72));
  opacity: var(--skin-particle-opacity, 0);
  filter: blur(0.3px);
  mix-blend-mode: screen;
  animation: skin-particle-drift var(--skin-shimmer-duration, 9s) ease-in-out infinite;
}

@keyframes skin-particle-drift {
  0%, 100% {
    transform: translate(-50%, -50%) scale(0.78);
  }
  50% {
    transform: translate(calc(-50% + 8px), calc(-50% - 10px)) scale(1.12);
  }
}

.wheel-drag-stage {
  position: absolute;
  left: 50%;
  top: 50%;
  width: 0;
  height: 0;
  z-index: 0;
  pointer-events: none;
}

.wheel-preview-orbit {
  position: absolute;
  left: -120px;
  top: -120px;
  width: 240px;
  height: 290px;
  box-sizing: border-box;
  transform-origin: center 120px;
  will-change: transform, opacity;
}

.wheel-preview-disc {
  position: relative;
  width: 240px;
  height: 240px;
  border-radius: 999px;
  background: radial-gradient(circle at center, rgba(15, 23, 42, 0.28) 0 45%, rgba(15, 23, 42, 0.08) 70%, transparent 72%);
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.08),
    0 18px 42px rgba(0, 0, 0, 0.16);
}

.wheel-preview-disc svg {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}

.wheel-preview-segment {
  fill: var(--wheel-accent);
  opacity: 0.46;
  stroke: rgba(255, 255, 255, 0.13);
  stroke-width: 1.8;
}

.wheel-preview-center {
  fill: rgba(15, 23, 42, 0.42);
  stroke: rgba(255, 255, 255, 0.14);
  stroke-width: 1.8;
}

.wheel-preview-icon {
  fill: rgba(248, 250, 252, 0.72);
  font-family: 'Segoe UI Emoji', 'Segoe UI Symbol', sans-serif;
  font-size: 29px;
  font-weight: 700;
  dominant-baseline: middle;
  pointer-events: none;
  text-anchor: middle;
  text-shadow: 0 1px 8px rgba(0, 0, 0, 0.3);
}

.wheel-preview-name {
  display: block;
  width: 230px;
  margin: 14px auto 0;
  overflow: hidden;
  color: rgba(241, 245, 249, 0.84);
  font-size: 18px;
  font-weight: 750;
  line-height: 1.25;
  text-align: center;
  text-overflow: ellipsis;
  text-shadow: 0 2px 12px rgba(0, 0, 0, 0.42);
  white-space: nowrap;
}

.wheel-order-tabs {
  position: absolute;
  left: 50%;
  top: min(calc(50% + 318px), calc(100% - 54px));
  z-index: 4;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  max-width: min(640px, calc(100vw - 32px));
  padding: 6px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 999px;
  background: rgba(15, 23, 42, 0.24);
  transform: translateX(-50%);
  pointer-events: none;
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}

.wheel-order-tab {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  max-width: 128px;
  height: 28px;
  padding: 0 10px 0 6px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.035);
  color: rgba(226, 232, 240, 0.68);
  font-size: 12px;
  line-height: 1;
  transform-origin: center center;
  transition: background 0.12s ease-out, border-color 0.12s ease-out, color 0.12s ease-out;
}

.wheel-order-tab.active {
  border-color: var(--tab-accent);
  background: rgba(255, 255, 255, 0.09);
  color: rgba(248, 250, 252, 0.94);
}

.wheel-order-index {
  display: grid;
  place-items: center;
  width: 18px;
  height: 18px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.08);
  color: rgba(226, 232, 240, 0.78);
  font-size: 11px;
  font-weight: 700;
  flex: 0 0 auto;
}

.wheel-order-tab.active .wheel-order-index {
  background: var(--tab-accent);
  color: #fff;
}

.wheel-order-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.theme-drag-rail {
  position: absolute;
  left: calc(50% + 255px);
  top: 50%;
  z-index: 4;
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 128px;
  transform: translateY(-50%);
  pointer-events: none;
}

.theme-preview-row {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 34px;
  padding: 0 10px;
  border: 1px solid rgba(255, 255, 255, 0.10);
  border-radius: 10px;
  background: rgba(15, 23, 42, 0.30);
  color: rgba(226, 232, 240, 0.76);
  font-size: 12px;
  backdrop-filter: blur(7px);
  -webkit-backdrop-filter: blur(7px);
}

.theme-preview-row.active {
  background: rgba(15, 23, 42, 0.50);
  color: rgba(248, 250, 252, 0.96);
  font-weight: 700;
}

.theme-preview-swatch {
  width: 15px;
  height: 15px;
  border: 1px solid rgba(255, 255, 255, 0.22);
  border-radius: 999px;
  flex-shrink: 0;
}

.interaction-prompt {
  position: absolute;
  left: 50%;
  top: calc(50% + 230px);
  z-index: 5;
  display: flex;
  flex-direction: column;
  gap: 4px;
  width: min(420px, calc(100vw - 32px));
  box-sizing: border-box;
  padding: 10px 13px;
  border: 1px solid rgba(255, 255, 255, 0.10);
  border-radius: 10px;
  background: rgba(15, 23, 42, 0.34);
  color: rgba(248, 250, 252, 0.92);
  text-align: center;
  transform: translateX(-50%);
  pointer-events: none;
  backdrop-filter: blur(9px);
  -webkit-backdrop-filter: blur(9px);
}

.interaction-prompt strong {
  font-size: 13px;
  line-height: 1.25;
}

.interaction-prompt span,
.interaction-prompt small {
  color: rgba(203, 213, 225, 0.84);
  font-size: 12px;
  line-height: 1.35;
}

.interaction-prompt small {
  color: rgba(203, 213, 225, 0.68);
}

.detail-bubble {
  position: absolute;
  z-index: 2;
  box-sizing: border-box;
  width: 340px;
  height: 280px;
  padding: 12px 14px;
  border: 1px solid rgba(255, 255, 255, 0.07);
  border-radius: 12px;
  background: rgba(17, 24, 39, 0.32);
  color: #f3f4f6;
  box-shadow: 0 6px 16px rgba(0, 0, 0, 0.08);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  pointer-events: none;
  transform: translate(0, 0);
}

.detail-bubble-header {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 6px;
}

.detail-bubble-header strong {
  min-width: 0;
  font-size: 13px;
  line-height: 1.2;
  color: rgba(249, 250, 251, 0.9);
}

.detail-bubble-header span {
  flex-shrink: 0;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(59, 130, 246, 0.10);
  color: rgba(219, 234, 254, 0.88);
  font-size: 11px;
}

.detail-bubble-summary {
  position: relative;
  z-index: 1;
  margin: 0 0 10px;
  color: rgba(203, 213, 225, 0.78);
  font-size: 12px;
  line-height: 1.45;
  flex: 0 0 auto;
}

.detail-bubble-body {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 8px;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.detail-bubble-focus {
  display: grid;
  place-items: center;
  flex: 1 1 auto;
  min-height: 0;
  padding: 8px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.018);
  overflow: hidden;
}

.detail-bubble-focus .focus-text {
  font-size: 20px;
  font-weight: 700;
  color: rgba(255, 255, 255, 0.9);
  text-align: center;
  line-height: 1.3;
}

.detail-bubble-focus img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: contain;
  border-radius: 10px;
}

.detail-bubble-text {
  flex: 0 1 76px;
  min-height: 0;
  overflow: auto;
  padding: 9px 10px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.018);
  color: rgba(229, 231, 235, 0.86);
  font-size: 12px;
  line-height: 1.55;
  white-space: pre-wrap;
  word-break: break-word;
}

.detail-bubble-image {
  display: grid;
  place-items: center;
  padding: 8px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.04);
}

.detail-bubble-image img {
  display: block;
  max-width: 100%;
  max-height: 200px;
  object-fit: contain;
  border-radius: 8px;
}

/* 
  移除 g, path 上的 transition 属性，以避免与 GSAP 冲突。
  只保留中心圆等少数元素的CSS过渡。
*/
.shape {
  /* 这是一个通用类，我们可以保留它，但不在上面放 transition */
}
circle {
  transition-property: opacity, fill;
  transition-timing-function: ease-out;
  transition-duration: 0.2s;
}

/* 文本元素的样式 */
.segment-text {
  pointer-events: none;
  text-anchor: middle;
  dominant-baseline: middle;
  font-family: 'Segoe UI Emoji', 'Segoe UI Symbol', sans-serif;
  transition-property: opacity, fill;
  transition-timing-function: ease-out;
  transition-duration: 0.2s;
}
</style>
