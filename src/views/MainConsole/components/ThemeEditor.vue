<template>
  <div v-if="!store.themeConfig" class="theme-loading">正在加载主题...</div>

  <div v-else class="theme-workbench">
    <header class="theme-toolbar">
      <div>
        <h2>主题设置</h2>
        <p>一个主题同时包含颜色和材质；每个轮盘只需要选择一个主题。</p>
      </div>
      <div class="toolbar-actions">
        <button class="primary-button" type="button" @click="handleSave">
          <Save :size="16" />
          <span>保存</span>
        </button>
        <span v-if="saveStatus" class="save-status" :class="{ success: isSuccess, error: !isSuccess }">
          {{ saveStatus }}
        </span>
      </div>
    </header>

    <main class="theme-layout">
      <aside class="theme-list-panel panel" aria-label="主题列表">
        <div class="panel-heading theme-list-heading">
          <div>
            <h3>主题列表</h3>
            <p>{{ presets.length }} 个主题</p>
          </div>
          <button class="icon-button" type="button" title="新增主题" @click="handleAddTheme">
            <Plus :size="15" />
          </button>
        </div>
        <div class="theme-list-body">
          <button
            v-for="preset in presets"
            :key="preset.id"
            class="theme-row"
            :class="{ active: selectedThemeId === preset.id }"
            type="button"
            @click="selectTheme(preset.id)"
          >
            <span class="theme-color" :style="{ background: preset.previewColor }"></span>
            <span class="theme-row-main">
              <strong>{{ preset.name }}</strong>
              <small>{{ preset.id }}</small>
            </span>
            <span class="theme-row-badges">
              <span v-if="isDefaultTheme(preset)" class="default-badge">默认</span>
              <span v-if="isBuiltInThemePreset(preset)" class="built-in-badge">内置</span>
            </span>
          </button>
        </div>
        <div class="theme-list-footer">
          <button class="secondary-button list-button" type="button" @click="handleDuplicateTheme" :disabled="!selectedPreset">
            <Copy :size="15" />
            <span>复制当前</span>
          </button>
          <button class="danger-button list-button" type="button" @click="handleDeleteTheme" :disabled="!canDeleteSelectedTheme">
            <Trash2 :size="15" />
            <span>移除</span>
          </button>
          <small>内置主题可编辑和重置，但不能移除。</small>
        </div>
      </aside>

      <section class="theme-panel panel" aria-label="主题编辑">
        <div class="panel-heading editor-heading">
          <div>
            <h3>{{ selectedPreset?.name || '请选择主题' }}</h3>
            <p>{{ selectedPreset?.id || '当前主题属性编辑' }}</p>
          </div>
          <div class="editor-actions">
            <button class="secondary-button small" type="button" @click="handleRestoreTheme" :disabled="!selectedPreset || !isBuiltInThemePreset(selectedPreset)">
              <RefreshCw :size="15" />
              <span>恢复初始</span>
            </button>
            <button class="secondary-button small" type="button" @click="handleSetDefaultTheme" :disabled="!selectedPreset">
              <Star :size="15" />
              <span>设为默认</span>
            </button>
          </div>
        </div>
        <nav class="editor-tabs" aria-label="主题编辑分页">
          <button
            v-for="section in themeSections"
            :key="section.id"
            type="button"
            :class="{ active: activeThemeSection === section.id }"
            @click="activeThemeSection = section.id"
          >
            <strong>{{ section.title }}</strong>
            <small>{{ section.description }}</small>
          </button>
        </nav>
        <div v-if="selectedPreset && selectedBackdrop" class="editor-body">
          <div class="field-row two-columns theme-meta-row">
            <div class="field-group">
              <label for="theme-name">主题名称</label>
              <input id="theme-name" :value="selectedPreset.name" @input="updateThemeName(($event.target as HTMLInputElement).value)" />
            </div>
            <div class="field-group">
              <label for="theme-preview">标识色</label>
              <div class="color-input">
                <input
                  id="theme-preview"
                  :value="selectedPreset.previewColor"
                  type="color"
                  @input="updatePreviewColor(($event.target as HTMLInputElement).value)"
                />
                <code>{{ selectedPreset.previewColor }}</code>
              </div>
            </div>
          </div>

          <section v-if="activeThemeSection === 'colors'" class="settings-section">
            <h4>轮盘颜色</h4>
            <div class="field-row two-columns">
              <ColorTextField
                label="普通扇区"
                :value="selectedPreset.colors.segmentBackground"
                @update:value="updatePresetColor('segmentBackground', $event)"
              />
              <ColorTextField
                label="激活扇区"
                :value="selectedPreset.colors.activeSegmentBackground || selectedPreset.colors.segmentBackground"
                @update:value="updatePresetColor('activeSegmentBackground', $event)"
              />
              <ColorTextField
                label="中心圆"
                :value="selectedPreset.colors.centerBackground"
                @update:value="updatePresetColor('centerBackground', $event)"
              />
              <ColorTextField
                label="普通文字"
                :value="selectedPreset.colors.text"
                @update:value="updatePresetColor('text', $event)"
              />
              <ColorTextField
                label="激活文字"
                :value="selectedPreset.colors.activeText || selectedPreset.colors.text"
                @update:value="updatePresetColor('activeText', $event)"
              />
            </div>
          </section>

          <section v-if="activeThemeSection === 'colors'" class="settings-section">
            <h4>透明度</h4>
            <div class="field-row two-columns">
              <OpacityField
                label="未选中扇区"
                :value="selectedPreset.colors.segmentUnselectedOpacity ?? 0.72"
                @update:value="updatePresetOpacity('segmentUnselectedOpacity', $event)"
              />
              <OpacityField
                label="激活扇区"
                :value="selectedPreset.colors.segmentSelectedOpacity ?? 0.95"
                @update:value="updatePresetOpacity('segmentSelectedOpacity', $event)"
              />
              <OpacityField
                label="中心默认"
                :value="selectedPreset.colors.centerIdleOpacity ?? 0.58"
                @update:value="updatePresetOpacity('centerIdleOpacity', $event)"
              />
              <OpacityField
                label="中心激活"
                :value="selectedPreset.colors.centerActiveOpacity ?? 0.82"
                @update:value="updatePresetOpacity('centerActiveOpacity', $event)"
              />
            </div>
          </section>

          <section v-if="activeThemeSection === 'colors'" class="settings-section">
            <h4>背景材料</h4>
            <div class="field-row two-columns">
              <div class="field-group">
                <label for="backdrop-material">背景材料</label>
                <select
                  id="backdrop-material"
                  :value="selectedBackdrop.materialKind"
                  @change="updateBackdropField('materialKind', ($event.target as HTMLSelectElement).value as BackdropMaterialOption)"
                >
                  <option v-for="option in backdropMaterialOptions" :key="option.value" :value="option.value">
                    {{ option.label }}
                  </option>
                </select>
              </div>
              <ColorTextField
                label="虚化底色"
                :value="selectedBackdrop.acrylicColor"
                @update:value="updateBackdropField('acrylicColor', $event)"
              />
              <ColorAlphaField
                label="背景不透明度"
                :value="selectedBackdrop.acrylicColor"
                @update:value="updateBackdropField('acrylicColor', $event)"
              />
              <div class="field-group">
                <label for="blur-radius">模糊半径</label>
                <input
                  id="blur-radius"
                  :value="selectedBackdrop.acrylicBlur"
                  placeholder="40px"
                  @input="updateBackdropField('acrylicBlur', ($event.target as HTMLInputElement).value)"
                />
              </div>
              <div class="field-group">
                <label for="gradient-start">渐变起点</label>
                <input
                  id="gradient-start"
                  :value="selectedBackdrop.gradientStartRadius"
                  placeholder="200px"
                  @input="updateBackdropField('gradientStartRadius', ($event.target as HTMLInputElement).value)"
                />
              </div>
              <div class="field-group">
                <label for="gradient-end">渐变终点</label>
                <input
                  id="gradient-end"
                  :value="selectedBackdrop.gradientEndRadius"
                  placeholder="800px"
                  @input="updateBackdropField('gradientEndRadius', ($event.target as HTMLInputElement).value)"
                />
              </div>
            </div>
          </section>

          <div v-if="activeThemeSection === 'materials'" class="field-group">
            <label for="skin-texture-kind">纹理骨架</label>
            <select
              id="skin-texture-kind"
              :value="selectedPreviewSkinTextureKind"
              @change="updateSkinTextureKind(($event.target as HTMLSelectElement).value as SkinTextureKindOption)"
            >
              <option v-for="option in skinTextureKindOptions" :key="option.value" :value="option.value">
                {{ option.label }}
              </option>
            </select>
          </div>
          <div v-if="activeThemeSection === 'materials'" class="skin-runtime-note" :class="{ image: selectedSkinIsImageTexture }">
            <strong>{{ selectedSkinIsImageTexture ? '贴图材质' : '纹理材质' }}</strong>
            <span>{{ selectedSkinRuntimeNote }}</span>
          </div>

          <section v-if="activeThemeSection === 'materials' && selectedPreviewSkinImageTexture" class="settings-section image-texture-section">
            <h4>贴图图层</h4>
            <div class="texture-source-grid">
              <div>
                <span>资源</span>
                <strong>{{ selectedPreviewSkinImageTexture.sourceName || selectedPreset.name }}</strong>
              </div>
              <div>
                <span>协议</span>
                <strong>{{ selectedPreviewSkinImageTexture.license || '未标注' }}</strong>
              </div>
              <div class="wide">
                <span>路径</span>
                <code>{{ selectedPreviewSkinImageTexture.url }}</code>
              </div>
              <div v-if="selectedPreviewSkinImageTexture.sourceUrl" class="wide">
                <span>来源</span>
                <code>{{ selectedPreviewSkinImageTexture.sourceUrl }}</code>
              </div>
            </div>
            <div class="field-row two-columns">
              <RangeNumberField
                label="贴图不透明度"
                :value="selectedPreviewSkinImageTexture.opacity"
                :min="0"
                :max="0.7"
                :step="0.01"
                @update:value="updateSkinImageOpacity"
              />
              <RangeNumberField
                label="平铺大小"
                :value="selectedPreviewSkinImageTileSize"
                :min="72"
                :max="260"
                :step="1"
                @update:value="updateSkinImageTileSize"
              />
              <div class="field-group">
                <label for="skin-image-blend">混合模式</label>
                <select
                  id="skin-image-blend"
                  :value="selectedPreviewSkinImageTexture.blendMode || 'overlay'"
                  @change="updateSkinImageBlendMode(($event.target as HTMLSelectElement).value)"
                >
                  <option v-for="option in skinImageBlendModeOptions" :key="option.value" :value="option.value">
                    {{ option.label }}
                  </option>
                </select>
              </div>
            </div>
            <p class="section-hint">贴图图层支持透明度与混合模式调节，将叠加在基础材质与底色之上呈现层次感。</p>
          </section>

          <section v-if="activeThemeSection === 'materials'" class="settings-section">
            <h4>材质颜色</h4>
            <div class="field-row two-columns">
              <ColorTextField
                label="底色"
                :value="selectedPreset.material?.tintColor ?? defaultThemeMaterial.tintColor"
                @update:value="updateSkinMaterialColor('tintColor', $event)"
              />
              <ColorTextField
                label="边缘"
                :value="selectedPreset.material?.rimColor ?? defaultThemeMaterial.rimColor"
                @update:value="updateSkinMaterialColor('rimColor', $event)"
              />
              <ColorTextField
                label="高光"
                :value="selectedPreset.material?.highlightColor ?? defaultThemeMaterial.highlightColor"
                @update:value="updateSkinMaterialColor('highlightColor', $event)"
              />
              <ColorTextField
                label="阴影"
                :value="selectedPreset.material?.shadowColor ?? defaultThemeMaterial.shadowColor"
                @update:value="updateSkinMaterialColor('shadowColor', $event)"
              />
            </div>
          </section>

          <section v-if="activeThemeSection === 'materials'" class="settings-section">
            <h4>材质强度</h4>
            <div class="field-row two-columns">
              <RangeNumberField
                label="底色不透明度"
                :value="selectedPreset.material?.tintOpacity ?? 0"
                :min="0"
                :max="0.3"
                :step="0.01"
                @update:value="updateSkinMaterialNumber('tintOpacity', $event)"
              />
              <RangeNumberField
                label="颗粒强度"
                :value="selectedPreset.material?.grainOpacity ?? 0"
                :min="0"
                :max="0.4"
                :step="0.01"
                @update:value="updateSkinMaterialNumber('grainOpacity', $event)"
              />
              <RangeNumberField
                label="边缘不透明度"
                :value="selectedPreset.material?.rimOpacity ?? 0"
                :min="0"
                :max="0.6"
                :step="0.01"
                @update:value="updateSkinMaterialNumber('rimOpacity', $event)"
              />
              <RangeNumberField
                label="高光不透明度"
                :value="selectedPreset.material?.highlightOpacity ?? 0"
                :min="0"
                :max="0.5"
                :step="0.01"
                @update:value="updateSkinMaterialNumber('highlightOpacity', $event)"
              />
              <RangeNumberField
                label="阴影不透明度"
                :value="selectedPreset.material?.shadowOpacity ?? 0"
                :min="0"
                :max="0.6"
                :step="0.01"
                @update:value="updateSkinMaterialNumber('shadowOpacity', $event)"
              />
              <RangeNumberField
                label="环境动效强度"
                :value="selectedPreset.material?.shimmerOpacity ?? 0"
                :min="0"
                :max="0.3"
                :step="0.01"
                @update:value="updateSkinMaterialNumber('shimmerOpacity', $event)"
              />
            </div>
          </section>

          <section v-if="activeThemeSection === 'materials'" class="settings-section">
            <h4>形态与动效</h4>
            <div class="field-row two-columns">
              <RangeNumberField
                label="边缘宽度"
                :value="selectedPreset.material?.rimWidth ?? 0"
                :min="0"
                :max="4"
                :step="0.1"
                @update:value="updateSkinMaterialNumber('rimWidth', $event)"
              />
              <RangeNumberField
                label="阴影模糊"
                :value="selectedPreset.material?.shadowBlur ?? 0"
                :min="0"
                :max="90"
                :step="1"
                @update:value="updateSkinMaterialNumber('shadowBlur', $event)"
              />
              <RangeNumberField
                label="环境动效周期"
                :value="selectedPreset.material?.shimmerDurationSeconds ?? 0"
                :min="4"
                :max="24"
                :step="0.5"
                @update:value="updateSkinMaterialNumber('shimmerDurationSeconds', $event)"
              />
            </div>
          </section>
        </div>
      </section>

      <aside class="theme-preview-panel panel" aria-label="预览和轮盘分配">
        <div class="panel-heading preview-heading">
          <h3>预览</h3>
          <div class="preview-actions">
            <button class="icon-button" type="button" title="上一张背景" @click="switchPreviewScene(-1)">
              <ChevronLeft :size="15" />
            </button>
            <button class="icon-button" type="button" title="随机背景" @click="randomPreviewScene">
              <Shuffle :size="15" />
            </button>
            <button class="icon-button" type="button" title="导入截图" @click="openBackgroundPicker">
              <ImagePlus :size="15" />
            </button>
            <button
              v-if="customPreviewScenes.length"
              class="icon-button"
              type="button"
              title="清除导入截图"
              @click="clearImportedScenes"
            >
              <Trash2 :size="15" />
            </button>
            <button class="icon-button" type="button" title="下一张背景" @click="switchPreviewScene(1)">
              <ChevronRight :size="15" />
            </button>
            <input
              ref="backgroundFileInput"
              class="hidden-file-input"
              type="file"
              accept="image/*"
              multiple
              @change="handleBackgroundFileChange"
            />
          </div>
        </div>
        <div class="preview-scene-label">
          <span>{{ currentPreviewScene.imageUrl ? '真实截图' : '背景模拟' }}：{{ currentPreviewScene.name }}</span>
          <span v-if="customPreviewScenes.length" class="preview-import-count">已导入 {{ customPreviewScenes.length }} 张</span>
        </div>
        <div
          v-if="selectedPreset && selectedBackdrop"
          :key="previewRenderKey"
          class="theme-preview"
          :class="[currentPreviewScene.className, { 'has-image-scene': currentPreviewScene.imageUrl }]"
          tabindex="0"
          title="可导入、拖入，或 Ctrl+V 粘贴截图作为预览背景"
          @dragover.prevent
          @drop.prevent="handlePreviewDrop"
          @paste="handlePreviewPaste"
        >
          <div class="desktop-scene" aria-hidden="true">
            <img v-if="currentPreviewScene.imageUrl" class="desktop-screenshot" :src="currentPreviewScene.imageUrl" alt="" />

            <template v-else-if="currentPreviewScene.id === 'terminal'">
              <div class="terminal-tabbar"></div>
              <div class="terminal-body">
                <div v-for="line in terminalPreviewLines" :key="line" class="terminal-line">{{ line }}</div>
              </div>
            </template>

            <template v-else-if="currentPreviewScene.id === 'chrome'">
              <div class="browser-bar"></div>
              <div class="browser-logo">Google</div>
              <div class="browser-search"></div>
              <div class="browser-shortcuts">
                <span v-for="index in 8" :key="index"></span>
              </div>
            </template>

            <template v-else-if="currentPreviewScene.id === 'mail'">
              <div class="mail-sidebar">
                <span v-for="item in mailPreviewLabels" :key="item">{{ item }}</span>
              </div>
              <div class="mail-content">
                <div class="mail-search"></div>
                <div class="mail-alert"></div>
                <div v-for="index in 8" :key="index" class="mail-row"></div>
              </div>
            </template>

            <template v-else>
              <div class="video-sidebar"></div>
              <div class="video-content">
                <div class="video-topbar"></div>
                <div class="video-chips">
                  <span v-for="index in 7" :key="index"></span>
                </div>
                <div class="video-grid">
                  <span v-for="index in 6" :key="index"></span>
                </div>
              </div>
            </template>
          </div>

          <div class="preview-backdrop" :style="previewBackdropStyle"></div>
          <div v-if="selectedPreviewSkin" class="preview-backdrop-texture" :style="previewSkinStyle" aria-hidden="true"></div>
          <div v-if="selectedPreviewSkin" class="preview-ambient-particles" :style="previewSkinStyle" aria-hidden="true">
            <span v-for="particle in previewSkinParticles" :key="particle.key" :style="particle.style"></span>
          </div>
          <svg class="preview-wheel" viewBox="0 0 180 180" :style="previewSkinStyle">
            <defs v-if="selectedPreviewSkin">
              <pattern id="previewSkinGrainPattern" patternUnits="userSpaceOnUse" width="12" height="12" :patternTransform="previewSkinPatternTransform">
                <template v-if="selectedPreviewSkinTextureKind === 'weave'">
                  <path d="M0 2 H12 M0 6 H12 M0 10 H12" class="preview-skin-pattern-line" />
                  <path d="M2 0 V12 M6 0 V12 M10 0 V12" class="preview-skin-pattern-line" />
                  <circle cx="2" cy="2" r="0.35" class="preview-skin-pattern-dot" />
                  <circle cx="6" cy="6" r="0.35" class="preview-skin-pattern-dot" />
                  <circle cx="10" cy="10" r="0.35" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'mineral'">
                  <path d="M1 3 C2.8 1.4 4.8 1.2 6.2 3.1 C7.6 4.8 9.7 5.1 11.2 2.9" class="preview-skin-pattern-line" />
                  <path d="M0.8 8.2 C2.7 6.4 4.7 6.6 6.5 8.5 C8.1 10.2 10.3 10 11.6 7.8" class="preview-skin-pattern-line" />
                  <path d="M2.8 2.4 L4.9 1.8 L6 3.4 L5.4 5.2 L3.6 4.8 Z" class="preview-skin-pattern-dot" />
                  <path d="M7.1 7 L9.5 6.4 L10.7 8.6 L9.8 10.4 L7.8 9.9 Z" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'ceramic'">
                  <circle cx="2.4" cy="3.3" r="0.48" class="preview-skin-pattern-dot" />
                  <circle cx="9.2" cy="2.6" r="0.62" class="preview-skin-pattern-dot" />
                  <circle cx="7.7" cy="8.7" r="0.52" class="preview-skin-pattern-dot" />
                  <path d="M0 7.2 C3 6.4 4.4 4.2 7.8 4.4 C9.6 4.5 10.6 5.2 12 5.8" class="preview-skin-pattern-line" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'fiber'">
                  <path d="M0.8 1.8 L3.3 3.6" class="preview-skin-pattern-line" />
                  <path d="M4.8 0.8 L7.4 3.1" class="preview-skin-pattern-line" />
                  <path d="M2.1 7.1 L4.7 9.4" class="preview-skin-pattern-line" />
                  <path d="M8.2 6.2 L11.1 8.9" class="preview-skin-pattern-line" />
                  <circle cx="5.8" cy="5.4" r="0.42" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'liquid'">
                  <path d="M0 4.8 C2.4 2.3 4.6 2.3 6.2 4.3 C7.7 6.1 9.6 6.5 12 3.6" class="preview-skin-pattern-line" />
                  <path d="M0 9.2 C2 7 4.8 6.9 6.4 8.8 C8.2 10.6 10.2 10.2 12 8" class="preview-skin-pattern-line" />
                  <circle cx="3.4" cy="2.6" r="0.56" class="preview-skin-pattern-dot" />
                  <circle cx="8.7" cy="7.8" r="0.68" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'brushed-metal'">
                  <path d="M0 1.4 H12 M0 3.2 H12 M0 5 H12 M0 7.1 H12 M0 9 H12 M0 10.8 H12" class="preview-skin-pattern-line" />
                  <path d="M1.2 2.1 H4.4 M6 6.2 H11 M2.7 9.8 H8.6" class="preview-skin-pattern-line strong" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'polished-metal'">
                  <path d="M0 3 C3.5 1.4 7.5 1.5 12 3.4" class="preview-skin-pattern-line strong" />
                  <path d="M0 7.4 C3.2 5.8 7.1 6.1 12 8.1" class="preview-skin-pattern-line" />
                  <circle cx="3.2" cy="4.1" r="0.42" class="preview-skin-pattern-dot" />
                  <circle cx="9.4" cy="8.7" r="0.34" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'cream'">
                  <path d="M0 4.2 C2.1 1.8 4.8 1.7 6.4 3.8 C8.1 6 10 6.1 12 3.8" class="preview-skin-pattern-line strong" />
                  <path d="M0 9.8 C2.8 7.4 5.2 7.7 7 9.4 C8.6 10.8 10.3 10.7 12 9.1" class="preview-skin-pattern-line" />
                  <circle cx="2.2" cy="7.1" r="0.78" class="preview-skin-pattern-dot" />
                  <circle cx="8.8" cy="2.6" r="0.62" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'frosting'">
                  <path d="M1 2.4 C2.2 1.5 3.4 1.7 4.1 2.7 C4.9 3.8 6.4 3.8 7.2 2.7 C8 1.7 9.5 1.5 11 2.5" class="preview-skin-pattern-line" />
                  <path d="M1.2 8.4 C2.1 7.2 3.5 7.3 4.2 8.6 C5 9.8 6.8 9.8 7.8 8.5 C8.8 7.2 10.1 7.3 11.3 8.3" class="preview-skin-pattern-line strong" />
                  <circle cx="2.1" cy="5.5" r="0.38" class="preview-skin-pattern-dot" />
                  <circle cx="6" cy="6.1" r="0.34" class="preview-skin-pattern-dot" />
                  <circle cx="10" cy="5.2" r="0.42" class="preview-skin-pattern-dot" />
                </template>
                <template v-else-if="selectedPreviewSkinTextureKind === 'matte-plastic'">
                  <circle cx="1.6" cy="1.8" r="0.26" class="preview-skin-pattern-dot" />
                  <circle cx="4.4" cy="4.3" r="0.3" class="preview-skin-pattern-dot" />
                  <circle cx="8.2" cy="2.9" r="0.24" class="preview-skin-pattern-dot" />
                  <circle cx="10.3" cy="7.8" r="0.28" class="preview-skin-pattern-dot" />
                  <circle cx="5.8" cy="10" r="0.22" class="preview-skin-pattern-dot" />
                </template>
                <template v-else>
                  <circle cx="1.4" cy="2" r="0.34" class="preview-skin-pattern-dot" />
                  <circle cx="4.8" cy="7.2" r="0.46" class="preview-skin-pattern-dot" />
                  <circle cx="9.6" cy="3.8" r="0.38" class="preview-skin-pattern-dot" />
                  <circle cx="7.2" cy="10" r="0.3" class="preview-skin-pattern-dot" />
                  <circle cx="10.8" cy="8.2" r="0.32" class="preview-skin-pattern-dot" />
                </template>
              </pattern>
              <radialGradient id="previewSkinSurfaceHighlight" cx="28%" cy="20%" r="78%">
                <stop offset="0%" class="preview-skin-highlight-stop strong" />
                <stop offset="44%" class="preview-skin-highlight-stop soft" />
                <stop offset="100%" class="preview-skin-highlight-stop transparent" />
              </radialGradient>
              <pattern
                v-if="selectedPreviewSkinImageTexture"
                id="previewSkinImageTexturePattern"
                patternUnits="userSpaceOnUse"
                :width="selectedPreviewSkinImageTileSize"
                :height="selectedPreviewSkinImageTileSize"
              >
                <image
                  :href="selectedPreviewSkinImageTexture.url"
                  x="0"
                  y="0"
                  :width="selectedPreviewSkinImageTileSize"
                  :height="selectedPreviewSkinImageTileSize"
                  preserveAspectRatio="xMidYMid slice"
                />
              </pattern>
            </defs>
            <template v-for="index in 8" :key="index">
              <path :d="getPreviewPath(index - 1)" :style="getPreviewSegmentStyle(index - 1)" />
              <path v-if="selectedPreviewSkin" :d="getPreviewPath(index - 1)" class="preview-skin-segment-tint" :style="getPreviewSkinTintStyle(index - 1)" />
              <path v-if="selectedPreviewSkinImageTexture" :d="getPreviewPath(index - 1)" class="preview-skin-segment-image" :style="getPreviewSkinImageStyle(index - 1)" />
              <path v-if="selectedPreviewSkin" :d="getPreviewPath(index - 1)" class="preview-skin-segment-highlight" :style="getPreviewSkinHighlightStyle(index - 1)" />
              <path v-if="selectedPreviewSkin" :d="getPreviewPath(index - 1)" class="preview-skin-segment-grain" :style="getPreviewSkinGrainStyle(index - 1)" />
              <path v-if="selectedPreviewSkin" :d="getPreviewPath(index - 1)" class="preview-skin-segment-rim" :style="getPreviewSkinRimStyle(index - 1)" />
            </template>
            <circle cx="90" cy="90" r="40" :style="{ fill: selectedPreset.colors.centerBackground, opacity: selectedPreset.colors.centerActiveOpacity ?? 0.82 }" />
            <circle v-if="selectedPreviewSkin" cx="90" cy="90" r="40" class="preview-skin-center-tint" />
            <circle v-if="selectedPreviewSkinImageTexture" cx="90" cy="90" r="40" class="preview-skin-center-image" />
            <circle v-if="selectedPreviewSkin" cx="90" cy="90" r="40" class="preview-skin-center-highlight" />
            <circle v-if="selectedPreviewSkin" cx="90" cy="90" r="40" class="preview-skin-center-grain" />
            <circle v-if="selectedPreviewSkin" cx="90" cy="90" r="40" class="preview-skin-center-rim" />
            <text x="90" y="86" :style="{ fill: selectedPreset.colors.text }">主题</text>
            <text x="90" y="106" :style="{ fill: selectedPreset.colors.activeText || selectedPreset.colors.text }">预览</text>
          </svg>
        </div>

        <div class="preview-scene-strip" aria-label="切换预览背景">
          <button
            v-for="(scene, index) in previewScenes"
            :key="scene.id"
            type="button"
            :class="{ active: index === previewSceneIndex }"
            @click="setPreviewSceneIndex(index)"
          >
            {{ scene.name }}
          </button>
        </div>

        <div class="assignment-block">
          <h3>轮盘主题</h3>
          <div v-for="(wheel, index) in wheels" :key="`${wheel.name}-${index}`" class="wheel-theme-row">
            <span>{{ wheel.name }}</span>
            <select :value="wheel.themeId || store.themeConfig.defaultThemeId || store.themeConfig.defaultPresetId || ''" @change="setWheelTheme(index, ($event.target as HTMLSelectElement).value)">
              <option v-for="preset in presets" :key="preset.id" :value="preset.id">
                {{ preset.name }}
              </option>
            </select>
          </div>
        </div>
      </aside>
    </main>
  </div>
</template>

<script setup lang="ts">
import { computed, defineComponent, h, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import type { CSSProperties } from 'vue'
import { ChevronLeft, ChevronRight, Copy, ImagePlus, Plus, RefreshCw, Save, Shuffle, Star, Trash2 } from '@lucide/vue'
import {
  addThemePreset,
  deleteThemePreset,
  isBuiltInThemePreset,
  saveConfiguration,
  setDefaultThemePreset,
  setWheelTheme,
  restoreThemePreset,
  store,
} from '../../../store'
import type { AppConfig, BackdropMaterialKind, SkinPreset, SkinTextureKind, ThemePreset } from '../../../types'

type ThemeBackdrop = Required<NonNullable<ThemePreset['backdrop']>>
type ThemeColorKey = 'segmentBackground' | 'activeSegmentBackground' | 'centerBackground' | 'text' | 'activeText'
type ThemeOpacityKey = 'segmentUnselectedOpacity' | 'segmentSelectedOpacity' | 'centerIdleOpacity' | 'centerActiveOpacity'
type ThemeBackdropKey = keyof ThemeBackdrop
type BackdropMaterialOption = NonNullable<BackdropMaterialKind>
type SkinMaterial = SkinPreset['material']
type SkinTextureKindOption = NonNullable<SkinTextureKind>
type SkinMaterialColorKey = 'tintColor' | 'rimColor' | 'highlightColor' | 'shadowColor'
type SkinMaterialNumberKey = Exclude<keyof SkinMaterial, SkinMaterialColorKey>
type PreviewSceneId = 'terminal' | 'chrome' | 'mail' | 'video'
type PreviewScene = {
  id: string
  name: string
  className?: string
  imageUrl?: string
}

const builtInPreviewScenes: Array<PreviewScene & { id: PreviewSceneId }> = [
  { id: 'terminal', name: '终端', className: 'scene-terminal' },
  { id: 'chrome', name: '浏览器', className: 'scene-chrome' },
  { id: 'mail', name: '邮件', className: 'scene-mail' },
  { id: 'video', name: '视频流', className: 'scene-video' },
]

const MAX_CUSTOM_PREVIEW_SCENES = 8

const terminalPreviewLines = [
  'Ran node --check src/backend/services/fileAssociationService.js',
  'Running rg -n "function buildInspectionScript"',
  'T-ZipFileAssociation-UserChoice-GuidedDefaultApp-Fix',
  '原因判断：Windows UserChoice 有 hash 保护',
  'build/check 结果：vue-tsc / vite build 通过',
  '手动验证步骤：打开默认应用设置并刷新状态',
]

const mailPreviewLabels = ['Inbox', 'Starred', 'Snoozed', 'Sent', 'Drafts', 'Purchases']
const skinTextureKindOptions: Array<{ value: SkinTextureKindOption; label: string }> = [
  { value: 'noise', label: '喷砂雾面' },
  { value: 'weave', label: '编织纹理' },
  { value: 'mineral', label: '矿物碎晶' },
  { value: 'ceramic', label: '素瓷釉面' },
  { value: 'fiber', label: '纸纤维' },
  { value: 'liquid', label: '流光高光' },
  { value: 'brushed-metal', label: '拉丝金属' },
  { value: 'polished-metal', label: '抛光金属' },
  { value: 'cream', label: '奶油冰激凌' },
  { value: 'frosting', label: '糖霜软质' },
  { value: 'matte-plastic', label: '哑光塑料' },
]
const skinImageBlendModeOptions = [
  { value: 'overlay', label: '叠加' },
  { value: 'soft-light', label: '柔光' },
  { value: 'screen', label: '滤色' },
  { value: 'multiply', label: '正片叠底' },
  { value: 'normal', label: '普通' },
]
const backdropMaterialOptions: Array<{ value: BackdropMaterialOption; label: string }> = [
  { value: 'acrylic', label: '亚克力' },
  { value: 'mica', label: '云母' },
  { value: 'frosted-glass', label: '毛玻璃' },
]

const defaultThemeMaterial = {
  tintColor: 'rgba(255, 255, 255, 0.9)',
  tintOpacity: 0.15,
  grainOpacity: 0.24,
  rimColor: 'rgba(255, 255, 255, 0.92)',
  rimOpacity: 0.28,
  rimWidth: 1.35,
  highlightColor: 'rgba(255, 255, 255, 0.92)',
  highlightOpacity: 0.26,
  shadowColor: 'rgba(2, 6, 23, 0.82)',
  shadowOpacity: 0.32,
  shadowBlur: 34,
  shimmerOpacity: 0.14,
  shimmerDurationSeconds: 8,
}

function clampColorChannel(value: number) {
  return Math.max(0, Math.min(255, Math.round(value)))
}

function componentToHex(value: number) {
  return clampColorChannel(value).toString(16).padStart(2, '0')
}

function rgbToHex(red: number, green: number, blue: number) {
  return `#${componentToHex(red)}${componentToHex(green)}${componentToHex(blue)}`
}

function hexToRgb(hex: string) {
  const normalized = hex.replace('#', '')
  const red = parseInt(normalized.slice(0, 2), 16)
  const green = parseInt(normalized.slice(2, 4), 16)
  const blue = parseInt(normalized.slice(4, 6), 16)
  return { red, green, blue }
}

function parseCssColor(value: string) {
  const color = value.trim()
  const shortHexMatch = color.match(/^#([0-9a-f]{3})$/i)
  if (shortHexMatch) {
    const [, hex] = shortHexMatch
    return {
      hex: `#${hex.split('').map((char) => `${char}${char}`).join('')}`,
      format: 'hex' as const,
    }
  }

  const hexMatch = color.match(/^#([0-9a-f]{6})([0-9a-f]{2})?$/i)
  if (hexMatch) {
    return {
      hex: `#${hexMatch[1]}`,
      format: 'hex' as const,
    }
  }

  const rgbMatch = color.match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+)\s*)?\)$/i)
  if (rgbMatch) {
    return {
      hex: rgbToHex(Number(rgbMatch[1]), Number(rgbMatch[2]), Number(rgbMatch[3])),
      alpha: rgbMatch[4],
      format: rgbMatch[4] === undefined ? 'rgb' as const : 'rgba' as const,
    }
  }

  return null
}

function getCssColorAlpha(value: string, fallback = 1) {
  const parsed = parseCssColor(value)
  if (!parsed?.alpha) return fallback
  const alpha = Number(parsed.alpha)
  return Number.isFinite(alpha) ? Math.max(0, Math.min(1, alpha)) : fallback
}

function applyCssColorAlpha(existingValue: string, nextAlpha: number) {
  const parsed = parseCssColor(existingValue)
  const safeAlpha = Math.max(0, Math.min(1, nextAlpha))
  const alphaText = safeAlpha.toFixed(2).replace(/0+$/, '').replace(/\.$/, '')

  if (!parsed) return existingValue

  const { red, green, blue } = hexToRgb(parsed.hex)
  return `rgba(${red}, ${green}, ${blue}, ${alphaText})`
}

function getColorPickerValue(value: string) {
  return parseCssColor(value)?.hex ?? '#000000'
}

function applyPickedColor(existingValue: string, pickedHex: string) {
  const parsed = parseCssColor(existingValue)
  if (!parsed || parsed.format === 'hex') return pickedHex

  const { red, green, blue } = hexToRgb(pickedHex)
  if (parsed.format === 'rgba') {
    return `rgba(${red}, ${green}, ${blue}, ${parsed.alpha})`
  }
  return `rgb(${red}, ${green}, ${blue})`
}

const ColorTextField = defineComponent({
  name: 'ColorTextField',
  props: {
    label: { type: String, required: true },
    value: { type: String, required: true },
  },
  emits: ['update:value'],
  setup(props, { emit }) {
    const pickColor = (event: Event) => {
      emit('update:value', applyPickedColor(props.value, (event.target as HTMLInputElement).value))
    }

    return () => h('div', { class: 'field-group' }, [
      h('label', props.label),
      h('div', { class: 'text-color-row' }, [
        h('label', {
          class: 'inline-swatch color-picker-swatch',
          style: { background: props.value },
          title: '点击选择颜色',
        }, [
          h('input', {
            class: 'native-color-input',
            type: 'color',
            value: getColorPickerValue(props.value),
            onInput: pickColor,
            onChange: pickColor,
          }),
        ]),
        h('input', {
          value: props.value,
          onInput: (event: Event) => emit('update:value', (event.target as HTMLInputElement).value),
        }),
      ]),
    ])
  },
})

const ColorAlphaField = defineComponent({
  name: 'ColorAlphaField',
  props: {
    label: { type: String, required: true },
    value: { type: String, required: true },
  },
  emits: ['update:value'],
  setup(props, { emit }) {
    const update = (event: Event) => {
      emit('update:value', applyCssColorAlpha(props.value, Number((event.target as HTMLInputElement).value)))
    }

    return () => h('div', { class: 'field-group' }, [
      h('label', `${props.label} ${Math.round(getCssColorAlpha(props.value, 0.72) * 100)}%`),
      h('input', {
        type: 'range',
        min: '0',
        max: '1',
        step: '0.01',
        value: getCssColorAlpha(props.value, 0.72),
        onInput: update,
      }),
    ])
  },
})

const OpacityField = defineComponent({
  name: 'OpacityField',
  props: {
    label: { type: String, required: true },
    value: { type: Number, required: true },
  },
  emits: ['update:value'],
  setup(props, { emit }) {
    const update = (event: Event) => emit('update:value', Number((event.target as HTMLInputElement).value))
    return () => h('div', { class: 'field-group' }, [
      h('label', `${props.label} ${props.value.toFixed(2)}`),
      h('input', {
        type: 'range',
        min: '0.1',
        max: '1',
        step: '0.01',
        value: props.value,
        onInput: update,
      }),
    ])
  },
})

const RangeNumberField = defineComponent({
  name: 'RangeNumberField',
  props: {
    label: { type: String, required: true },
    value: { type: Number, required: true },
    min: { type: Number, required: true },
    max: { type: Number, required: true },
    step: { type: Number, required: true },
  },
  emits: ['update:value'],
  setup(props, { emit }) {
    const update = (event: Event) => emit('update:value', Number((event.target as HTMLInputElement).value))
    return () => h('div', { class: 'field-group range-number-field' }, [
      h('label', [
        h('span', props.label),
        h('code', props.value.toFixed(props.step < 1 ? 2 : 0)),
      ]),
      h('input', {
        type: 'range',
        min: String(props.min),
        max: String(props.max),
        step: String(props.step),
        value: props.value,
        onInput: update,
      }),
    ])
  },
})

const selectedThemeId = ref('')
const activeThemeSection = ref('colors')
const saveStatus = ref('')
const isSuccess = ref(false)
const previewRenderKey = ref(0)
const previewSceneIndex = ref(0)
const customPreviewScenes = ref<PreviewScene[]>([])
const backgroundFileInput = ref<HTMLInputElement | null>(null)
let statusTimeout: ReturnType<typeof setTimeout> | null = null
let previewUpdateTimer: ReturnType<typeof setTimeout> | null = null

const themeSections = [
  { id: 'colors', title: '颜色', description: '轮盘、文字和背景' },
  { id: 'materials', title: '材质', description: '纹理、贴图和动效' },
]

const presets = computed(() => store.themeConfig?.themes ?? store.themeConfig?.presets ?? [])
const wheels = computed(() => store.menuConfig?.wheels ?? [])
const selectedPreset = computed(() => presets.value.find((preset) => preset.id === selectedThemeId.value) ?? presets.value[0] ?? null)
const canDeleteSelectedTheme = computed(() => Boolean(selectedPreset.value && !isBuiltInThemePreset(selectedPreset.value) && presets.value.length > 1))
const selectedPreviewSkin = computed(() => selectedPreset.value)
const selectedPreviewSkinTextureKind = computed<SkinTextureKindOption>(() => selectedPreviewSkin.value?.textureKind ?? 'noise')
const previewSkinPatternTransform = computed(() => getSkinPatternTransform(selectedPreviewSkinTextureKind.value))
const selectedPreviewSkinImageTexture = computed(() => selectedPreviewSkin.value?.imageTexture ?? null)
const selectedPreviewSkinImageTileSize = computed(() => selectedPreviewSkinImageTexture.value?.tileSize ?? 72)
const selectedSkinIsImageTexture = computed(() => hasImageTexture(selectedPreviewSkin.value))
const selectedSkinRuntimeNote = computed(() => selectedSkinIsImageTexture.value
  ? '使用高清图片贴图层叠，支持调节缩放、透明度与混合模式，呈现丰富层次感。'
  : '基于程序化着色器生成纹理与光照参数，轻量高效且色彩过渡细腻。')
const previewScenes = computed<PreviewScene[]>(() => [...customPreviewScenes.value, ...builtInPreviewScenes])
const currentPreviewScene = computed(() => previewScenes.value[previewSceneIndex.value] ?? previewScenes.value[0] ?? builtInPreviewScenes[0])
const selectedBackdrop = computed<ThemeBackdrop | null>(() => {
  return ensureSelectedBackdrop()
})

function ensureSelectedBackdrop(): ThemeBackdrop | null {
  const preset = selectedPreset.value
  const themeConfig = store.themeConfig
  if (!preset || !themeConfig) return null

  preset.colors.activeSegmentBackground ||= preset.colors.segmentBackground
  preset.colors.activeText ||= preset.colors.text
  preset.backdrop ||= {}
  preset.backdrop.materialKind ??= themeConfig.backdrop.materialKind
  preset.backdrop.acrylicColor ??= themeConfig.backdrop.acrylicColor
  preset.backdrop.acrylicBlur ??= themeConfig.backdrop.acrylicBlur
  preset.backdrop.gradientStartRadius ??= themeConfig.backdrop.gradientStartRadius
  preset.backdrop.gradientEndRadius ??= themeConfig.backdrop.gradientEndRadius
  return preset.backdrop as ThemeBackdrop
}

const previewBackdropStyle = computed(() => {
  const backdrop = selectedBackdrop.value
  if (!backdrop) return {}
  const material = getBackdropMaterialProfile(backdrop.materialKind, backdrop.acrylicBlur)
  return {
    background: [
      material.texture,
      `radial-gradient(circle at center, ${backdrop.acrylicColor} 0, ${backdrop.acrylicColor} ${backdrop.gradientStartRadius}, transparent ${backdrop.gradientEndRadius})`,
    ].filter(Boolean).join(', '),
    backgroundBlendMode: material.blendMode,
    backdropFilter: `blur(${material.blur}) saturate(${material.saturate})`,
    webkitBackdropFilter: `blur(${material.blur}) saturate(${material.saturate})`,
  }
})

function getBackdropMaterialProfile(kind: BackdropMaterialOption, blur: string) {
  if (kind === 'mica') {
    return {
      blur: tuneCssPixelValue(blur, 0.32, 16),
      saturate: 1.05,
      blendMode: 'soft-light, normal',
      texture: 'linear-gradient(135deg, rgba(255,255,255,0.04) 0 1px, transparent 1px 18px)',
    }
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
    }
  }

  return {
    blur,
    saturate: 1.18,
    blendMode: 'soft-light, normal',
    texture: 'repeating-linear-gradient(30deg, rgba(255,255,255,0.08) 0 1px, transparent 1px 12px)',
  }
}

function tuneCssPixelValue(value: string, scale: number, maxPx: number | null) {
  const match = /^(-?\d+(?:\.\d+)?)px$/.exec(value.trim())
  if (!match) return value

  const rawValue = Number(match[1])
  if (!Number.isFinite(rawValue)) return value

  const scaledValue = rawValue * scale
  const tunedValue = maxPx === null ? scaledValue : Math.min(scaledValue, maxPx)
  return `${Math.max(0, Math.round(tunedValue * 10) / 10)}px`
}

const previewSkinStyle = computed(() => {
  const skin = selectedPreviewSkin.value
  if (!skin) return {}
  const material = skin.material ?? defaultThemeMaterial
  return {
    '--preview-skin-tint-color': material.tintColor,
    '--preview-skin-tint-opacity': String(Math.min(0.58, material.tintOpacity * 4.1)),
    '--preview-skin-grain-opacity': String(Math.min(1, material.grainOpacity * 1.25)),
    '--preview-skin-image-opacity': String(Math.min(0.7, skin.imageTexture?.opacity ?? 0)),
    '--preview-skin-rim-color': material.rimColor,
    '--preview-skin-rim-opacity': String(material.rimOpacity),
    '--preview-skin-rim-width': `${material.rimWidth}px`,
    '--preview-skin-highlight-color': material.highlightColor,
    '--preview-skin-highlight-opacity': String(material.highlightOpacity),
    '--preview-skin-shadow-color': material.shadowColor,
    '--preview-skin-shadow-opacity': String(material.shadowOpacity),
    '--preview-skin-shadow-blur': `${material.shadowBlur * 0.42}px`,
    '--preview-skin-shimmer-opacity': String(material.shimmerOpacity),
    '--preview-skin-shimmer-duration': `${material.shimmerDurationSeconds}s`,
    '--preview-skin-backdrop-texture-opacity': String(Math.min(0.18, material.grainOpacity * 0.48)),
    '--preview-skin-particle-opacity': String(Math.min(0.48, material.shimmerOpacity * 1.75)),
  }
})

const previewSkinParticles = computed<Array<{ key: string; style: CSSProperties }>>(() => {
  return Array.from({ length: 10 }, (_, index) => {
    const angle = (index / 10) * Math.PI * 2 - Math.PI / 2
    const distance = 104 + (index % 3) * 7
    const size = 3 + (index % 4)
    return {
      key: `preview-skin-particle-${index}`,
      style: {
        left: `calc(50% + ${Math.round(Math.cos(angle) * distance)}px)`,
        top: `calc(50% + ${Math.round(Math.sin(angle) * distance)}px)`,
        width: `${size}px`,
        height: `${size}px`,
        animationDelay: `${-(index * 0.42).toFixed(2)}s`,
      },
    }
  })
})

function cloneConfig<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T
}

function cloneScene(scene: PreviewScene): PreviewScene {
  return { ...scene }
}

function hasImageTexture(skin: SkinPreset | ThemePreset | null | undefined) {
  return Boolean(skin?.imageTexture?.url)
}

function getPreviewConfig(): AppConfig | null {
  if (!store.menuConfig || !store.themeConfig || !store.appSettings) return null

  return {
    menuConfig: cloneConfig(store.menuConfig),
    themeConfig: cloneConfig(store.themeConfig),
    appSettings: cloneConfig(store.appSettings),
  }
}

function scheduleLivePreview() {
  if (previewUpdateTimer) clearTimeout(previewUpdateTimer)

  previewUpdateTimer = setTimeout(() => {
    previewUpdateTimer = null
    const config = getPreviewConfig()
    if (config) {
      window.electronAPI?.previewConfig?.(config)
    }
  }, 40)
}

function refreshPreview(sendLivePreview = true) {
  previewRenderKey.value += 1
  if (sendLivePreview) {
    scheduleLivePreview()
  }
}

function updateThemeName(value: string) {
  const preset = selectedPreset.value
  if (!preset) return
  preset.name = value
  refreshPreview()
}

function updatePreviewColor(value: string) {
  const preset = selectedPreset.value
  if (!preset) return
  preset.previewColor = value
  refreshPreview()
}

function updatePresetColor(key: ThemeColorKey, value: string) {
  const preset = selectedPreset.value
  if (!preset) return
  preset.colors[key] = value
  refreshPreview()
}

function updatePresetOpacity(key: ThemeOpacityKey, value: number) {
  const preset = selectedPreset.value
  if (!preset) return
  preset.colors[key] = value
  refreshPreview()
}

function updateBackdropField(key: ThemeBackdropKey, value: string | BackdropMaterialOption) {
  const backdrop = ensureSelectedBackdrop()
  if (!backdrop) return
  if (key === 'materialKind') {
    backdrop.materialKind = value as BackdropMaterialOption
  } else {
    backdrop[key] = value as string
  }
  refreshPreview()
}

function updateSkinTextureKind(value: SkinTextureKindOption) {
  const skin = selectedPreviewSkin.value
  if (!skin) return
  skin.textureKind = value
  refreshPreview()
}

function updateSkinImageOpacity(value: number) {
  const imageTexture = selectedPreviewSkin.value?.imageTexture
  if (!imageTexture || !Number.isFinite(value)) return
  imageTexture.opacity = Math.max(0, Math.min(0.7, value))
  refreshPreview()
}

function updateSkinImageTileSize(value: number) {
  const imageTexture = selectedPreviewSkin.value?.imageTexture
  if (!imageTexture || !Number.isFinite(value)) return
  imageTexture.tileSize = Math.max(72, Math.min(260, Math.round(value)))
  refreshPreview()
}

function updateSkinImageBlendMode(value: string) {
  const imageTexture = selectedPreviewSkin.value?.imageTexture
  if (!imageTexture) return
  imageTexture.blendMode = supportedSkinImageBlendModes.has(value) ? value : 'overlay'
  refreshPreview()
}

function getSkinPatternTransform(kind: SkinTextureKindOption) {
  if (kind === 'weave' || kind === 'matte-plastic') return 'rotate(0)'
  if (kind === 'brushed-metal') return 'rotate(8)'
  if (kind === 'polished-metal' || kind === 'liquid') return 'rotate(-10)'
  if (kind === 'fiber' || kind === 'frosting') return 'rotate(12)'
  if (kind === 'cream') return 'rotate(-4)'
  return 'rotate(18)'
}

const supportedSkinImageBlendModes = new Set(skinImageBlendModeOptions.map((option) => option.value))

function resolveSkinImageBlendMode(value?: string): CSSProperties['mixBlendMode'] {
  return supportedSkinImageBlendModes.has(value ?? '')
    ? value as CSSProperties['mixBlendMode']
    : 'overlay'
}

function updateSkinMaterialColor(key: SkinMaterialColorKey, value: string) {
  const skin = selectedPreviewSkin.value
  if (!skin) return
  skin.material ||= cloneConfig(defaultThemeMaterial)
  skin.material[key] = value
  refreshPreview()
}

function updateSkinMaterialNumber(key: SkinMaterialNumberKey, value: number) {
  const skin = selectedPreviewSkin.value
  if (!skin || !Number.isFinite(value)) return
  skin.material ||= cloneConfig(defaultThemeMaterial)
  skin.material[key] = value
  refreshPreview()
}

function updatePreviewSceneIndex(nextIndex: number) {
  const total = previewScenes.value.length
  if (!total) return
  previewSceneIndex.value = (nextIndex + total) % total
}

function setPreviewSceneIndex(index: number) {
  updatePreviewSceneIndex(index)
  refreshPreview(false)
}

watch(presets, (nextPresets) => {
  if (!nextPresets.length) {
    selectedThemeId.value = ''
    return
  }
  if (!nextPresets.some((preset) => preset.id === selectedThemeId.value)) {
    selectedThemeId.value = nextPresets[0].id
  }
}, { immediate: true })

watch(
  () => [store.themeConfig, store.menuConfig],
  () => {
    previewRenderKey.value += 1
    scheduleLivePreview()
  },
  { deep: true },
)

onMounted(() => {
  window.addEventListener('paste', handlePreviewPaste)
})

onBeforeUnmount(() => {
  window.removeEventListener('paste', handlePreviewPaste)

  if (previewUpdateTimer) {
    clearTimeout(previewUpdateTimer)
    previewUpdateTimer = null
  }

  for (const scene of customPreviewScenes.value) {
    if (scene.imageUrl?.startsWith('blob:')) {
      URL.revokeObjectURL(scene.imageUrl)
    }
  }
})

function selectTheme(themeId: string) {
  selectedThemeId.value = themeId
  refreshPreview(false)
}

function switchPreviewScene(delta: number) {
  setPreviewSceneIndex(previewSceneIndex.value + delta)
}

function randomPreviewScene() {
  if (previewScenes.value.length <= 1) return

  let nextIndex = previewSceneIndex.value
  while (nextIndex === previewSceneIndex.value) {
    nextIndex = Math.floor(Math.random() * previewScenes.value.length)
  }
  setPreviewSceneIndex(nextIndex)
}

function addCustomPreviewScenes(nextScenes: PreviewScene[]) {
  const incoming = nextScenes.map(cloneScene).filter((scene) => scene.imageUrl)
  if (!incoming.length) return

  const combined = [...incoming, ...customPreviewScenes.value]
  const kept = combined.slice(0, MAX_CUSTOM_PREVIEW_SCENES)
  const dropped = combined.slice(MAX_CUSTOM_PREVIEW_SCENES)
  for (const scene of dropped) {
    if (scene.imageUrl?.startsWith('blob:')) {
      URL.revokeObjectURL(scene.imageUrl)
    }
  }
  customPreviewScenes.value = kept
  setPreviewSceneIndex(0)
}

function openBackgroundPicker() {
  backgroundFileInput.value?.click()
}

function handleBackgroundFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const files = Array.from(input.files ?? [])
  if (!files.length) return

  addCustomPreviewScenes(createPreviewScenesFromFiles(files, 'custom'))
  input.value = ''
}

function createPreviewScenesFromFiles(files: File[], source: 'custom' | 'paste' | 'drop') {
  const timestamp = Date.now()
  return files
    .filter((file) => file.type.startsWith('image/'))
    .map((file, index) => {
      const fileName = file.name.replace(/\.[^.]+$/, '')
      const fallbackName = source === 'paste' ? `粘贴截图 ${index + 1}` : source === 'drop' ? `拖入截图 ${index + 1}` : `截图 ${index + 1}`
      return {
        id: `${source}-${timestamp}-${index}`,
        name: fileName || fallbackName,
        className: 'scene-custom',
        imageUrl: URL.createObjectURL(file),
      }
    })
}

function handlePreviewPaste(event: ClipboardEvent) {
  if (event.defaultPrevented) return

  const files = Array.from(event.clipboardData?.files ?? []).filter((file) => file.type.startsWith('image/'))
  if (!files.length) return

  event.preventDefault()
  addCustomPreviewScenes(createPreviewScenesFromFiles(files, 'paste'))
}

function handlePreviewDrop(event: DragEvent) {
  const files = Array.from(event.dataTransfer?.files ?? [])
  if (!files.length) return

  addCustomPreviewScenes(createPreviewScenesFromFiles(files, 'drop'))
}

function clearImportedScenes() {
  for (const scene of customPreviewScenes.value) {
    if (scene.imageUrl?.startsWith('blob:')) {
      URL.revokeObjectURL(scene.imageUrl)
    }
  }
  customPreviewScenes.value = []
  previewSceneIndex.value = Math.min(previewSceneIndex.value, builtInPreviewScenes.length - 1)
  refreshPreview(false)
}

function handleAddTheme() {
  const nextPreset = addThemePreset()
  if (nextPreset) {
    selectedThemeId.value = nextPreset.id
    activeThemeSection.value = 'colors'
    refreshPreview()
  }
}

function handleDuplicateTheme() {
  if (!selectedPreset.value) return
  const nextPreset = addThemePreset(selectedPreset.value)
  if (nextPreset) {
    selectedThemeId.value = nextPreset.id
    activeThemeSection.value = 'colors'
    refreshPreview()
  }
}

function isDefaultTheme(preset: ThemePreset) {
  const defaultThemeId = store.themeConfig?.defaultThemeId || store.themeConfig?.defaultPresetId
  return defaultThemeId === preset.id
}

function handleDeleteTheme() {
  if (!selectedPreset.value) return
  if (!canDeleteSelectedTheme.value) return
  if (!confirm(`确定要删除主题 "${selectedPreset.value.name}" 吗？使用该主题的轮盘会切换到其他主题。`)) return
  const deletedId = selectedPreset.value.id
  if (deleteThemePreset(deletedId)) {
    selectedThemeId.value = presets.value[0]?.id ?? ''
    refreshPreview()
  }
}

function handleSetDefaultTheme() {
  if (!selectedPreset.value) return
  setDefaultThemePreset(selectedPreset.value.id)
  refreshPreview()
}

function handleRestoreTheme() {
  if (!selectedPreset.value) return
  if (!restoreThemePreset(selectedPreset.value.id)) return
  refreshPreview()
}

async function handleSave() {
  const result = await saveConfiguration()
  isSuccess.value = result.success
  saveStatus.value = result.message || '未知错误'
  if (statusTimeout) clearTimeout(statusTimeout)
  statusTimeout = setTimeout(() => {
    saveStatus.value = ''
  }, 3000)
}

function getPreviewPath(index: number) {
  const center = 90
  const outerRadius = 78
  const innerRadius = 42
  const anglePerSegment = 45
  const gap = 1.5
  const startAngle = index * anglePerSegment - 90 + gap
  const endAngle = (index + 1) * anglePerSegment - 90 - gap
  const toRad = (angle: number) => (angle * Math.PI) / 180
  const p1 = { x: center + outerRadius * Math.cos(toRad(startAngle)), y: center + outerRadius * Math.sin(toRad(startAngle)) }
  const p2 = { x: center + outerRadius * Math.cos(toRad(endAngle)), y: center + outerRadius * Math.sin(toRad(endAngle)) }
  const p3 = { x: center + innerRadius * Math.cos(toRad(endAngle)), y: center + innerRadius * Math.sin(toRad(endAngle)) }
  const p4 = { x: center + innerRadius * Math.cos(toRad(startAngle)), y: center + innerRadius * Math.sin(toRad(startAngle)) }

  return `M ${p1.x} ${p1.y} A ${outerRadius} ${outerRadius} 0 0 1 ${p2.x} ${p2.y} L ${p3.x} ${p3.y} A ${innerRadius} ${innerRadius} 0 0 0 ${p4.x} ${p4.y} Z`
}

function getPreviewSegmentStyle(index: number) {
  if (!selectedPreset.value) return {}
  const colors = selectedPreset.value.colors
  const active = index === 1
  return {
    fill: active ? colors.activeSegmentBackground || colors.segmentBackground : colors.segmentBackground,
    opacity: active ? colors.segmentSelectedOpacity ?? 0.95 : colors.segmentUnselectedOpacity ?? 0.72,
  }
}

function getPreviewSkinTintStyle(index: number): CSSProperties {
  return {
    fill: 'var(--preview-skin-tint-color, rgba(255,255,255,0.2))',
    opacity: index === 1 ? 'calc(var(--preview-skin-tint-opacity, 0.18) * 2.05)' : 'calc(var(--preview-skin-tint-opacity, 0.18) * 1.35)',
    mixBlendMode: 'screen',
  }
}

function getPreviewSkinImageStyle(index: number): CSSProperties {
  return {
    fill: 'url(#previewSkinImageTexturePattern)',
    opacity: index === 1 ? 'calc(var(--preview-skin-image-opacity, 0) * 1.18)' : 'var(--preview-skin-image-opacity, 0)',
    mixBlendMode: resolveSkinImageBlendMode(selectedPreviewSkinImageTexture.value?.blendMode),
  }
}

function getPreviewSkinHighlightStyle(index: number): CSSProperties {
  return {
    fill: 'url(#previewSkinSurfaceHighlight)',
    opacity: index === 1 ? 1 : 0.78,
    mixBlendMode: 'screen',
  }
}

function getPreviewSkinGrainStyle(index: number): CSSProperties {
  return {
    fill: 'url(#previewSkinGrainPattern)',
    opacity: index === 1 ? 'calc(var(--preview-skin-grain-opacity, 0.12) * 3.2)' : 'calc(var(--preview-skin-grain-opacity, 0.12) * 2.1)',
    mixBlendMode: 'overlay',
  }
}

function getPreviewSkinRimStyle(index: number): CSSProperties {
  return {
    fill: 'none',
    stroke: 'var(--preview-skin-rim-color, rgba(255,255,255,0.82))',
    strokeWidth: 'var(--preview-skin-rim-width, 1px)',
    opacity: index === 1 ? 0.96 : 0.78,
    mixBlendMode: 'screen',
  }
}
</script>

<style scoped>
.theme-loading {
  display: grid;
  place-items: center;
  min-height: 320px;
  color: #667085;
}

.theme-workbench {
  display: flex;
  flex-direction: column;
  min-height: calc(100vh - 100px);
  color: var(--text-main);
  box-sizing: border-box;
}

.theme-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border-subtle);
  flex-shrink: 0;
}

.theme-toolbar h2 {
  margin: 0;
  font-size: 17px;
  font-weight: 700;
  color: var(--text-main);
}

.theme-toolbar p {
  margin: 3px 0 0;
  color: var(--text-muted);
  font-size: 12px;
}

.toolbar-actions,
.editor-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.theme-layout {
  display: grid;
  grid-template-columns: 280px minmax(0, 1fr) minmax(360px, 460px);
  gap: 16px;
  flex: 1;
  min-height: 0;
  padding-top: 14px;
}

.panel {
  min-width: 0;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  background: var(--bg-card);
  box-shadow: var(--shadow-card);
}

.theme-list-panel,
.theme-panel,
.theme-preview-panel {
  min-height: 0;
  max-height: calc(100vh - 150px);
  overflow: auto;
}

.theme-list-panel {
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.theme-preview-panel {
  position: sticky;
  top: 14px;
  align-self: start;
  background: #ffffff;
}

.theme-list-heading {
  flex-shrink: 0;
}

.theme-list-body {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 4px 0;
}

.theme-list-footer {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  flex-shrink: 0;
  padding: 12px;
  border-top: 1px solid #edf0f5;
  background: #fbfcfe;
}

.theme-list-footer small {
  grid-column: 1 / -1;
  color: #667085;
  font-size: 12px;
  line-height: 1.45;
}

.list-button {
  justify-content: center;
  width: 100%;
}

.editor-tabs {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
  padding: 10px 14px;
  border-bottom: 1px solid #edf0f5;
  background: #fbfcfe;
}

.editor-tabs button {
  display: grid;
  gap: 2px;
  min-height: 48px;
  padding: 0 12px;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #ffffff;
  color: #344054;
  cursor: pointer;
  font: inherit;
  text-align: left;
}

.editor-tabs button:hover,
.editor-tabs button.active {
  border-color: #bfdbfe;
  background: #eff6ff;
  color: #1d4ed8;
}

.editor-tabs button strong {
  font-size: 13px;
}

.editor-tabs button small {
  color: #667085;
  font-size: 11px;
}

.theme-meta-row {
  padding-bottom: 14px;
  border-bottom: 1px solid #edf0f5;
}

.panel-heading {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 54px;
  box-sizing: border-box;
  padding: 12px 14px;
  border-bottom: 1px solid #edf0f5;
}

.panel-heading h3,
.settings-section h4,
.assignment-block h3 {
  margin: 0;
  font-size: 15px;
}

.panel-heading p {
  margin: 4px 0 0;
  color: #667085;
  font-size: 12px;
}

.skin-panel-heading {
  background: #fbfcfe;
}

.skin-group-heading {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 10px 14px 2px;
}

.skin-group-heading strong {
  color: #344054;
  font-size: 12px;
}

.skin-group-heading small {
  color: #667085;
  font-size: 11px;
  line-height: 1.45;
}

.theme-row {
  display: grid;
  grid-template-columns: 24px minmax(0, 1fr) auto;
  align-items: center;
  gap: 9px;
  width: calc(100% - 16px);
  min-height: 50px;
  margin: 8px;
  padding: 7px 9px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: #1f2937;
  text-align: left;
  cursor: pointer;
}

.theme-row:hover {
  background: #f6f8fb;
}

.theme-row.active {
  border-color: #2563eb;
  background: #eff6ff;
}

.theme-color,
.inline-swatch {
  width: 22px;
  height: 22px;
  border: 1px solid #cfd6e3;
  border-radius: 999px;
  box-shadow: inset 0 0 0 3px rgba(255, 255, 255, 0.62);
}

.skin-color {
  background:
    radial-gradient(circle at 32% 24%, rgba(255, 255, 255, 0.84), transparent 45%),
    var(--skin-color, #cbd5e1);
}

.color-picker-swatch {
  position: relative;
  overflow: hidden;
  cursor: pointer;
}

.native-color-input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  padding: 0;
  border: 0;
  opacity: 0;
  cursor: pointer;
}

.theme-row-main {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.theme-row-main strong,
.theme-row-main small {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.theme-row-main small {
  color: #667085;
  font-size: 12px;
}

.default-badge {
  padding: 2px 7px;
  border-radius: 999px;
  background: #dbeafe;
  color: #1d4ed8;
  font-size: 11px;
  font-weight: 700;
}

.built-in-badge {
  padding: 2px 7px;
  border-radius: 999px;
  background: #eef2f7;
  color: #475467;
  font-size: 11px;
  font-weight: 700;
}

.theme-row-badges {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 4px;
}

.skin-kind-tag {
  padding: 2px 7px;
  border-radius: 999px;
  background: #eef2f7;
  color: #475467;
  font-size: 11px;
  font-weight: 700;
}

.skin-kind-tag.image {
  background: #fff7ed;
  color: #c2410c;
}

.editor-heading {
  align-items: flex-start;
}

.editor-body {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding: 14px;
}

.skin-editor-block {
  border-top: 1px solid #edf0f5;
}

.skin-editor-heading {
  background: #fbfcfe;
}

.skin-editor-body {
  gap: 16px;
}

.settings-section {
  display: flex;
  flex-direction: column;
  gap: 11px;
}

.skin-runtime-note {
  display: grid;
  gap: 4px;
  padding: 10px 12px;
  border: 1px solid #d9dee7;
  border-radius: 8px;
  background: #f8fafc;
}

.skin-runtime-note.image {
  border-color: #fed7aa;
  background: #fff7ed;
}

.skin-runtime-note strong {
  color: #344054;
  font-size: 13px;
}

.skin-runtime-note span {
  color: #667085;
  font-size: 12px;
  line-height: 1.55;
}

.texture-source-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.texture-source-grid div {
  display: grid;
  gap: 4px;
  min-width: 0;
  padding: 9px 10px;
  border: 1px solid #edf0f5;
  border-radius: 8px;
  background: #fbfcfe;
}

.texture-source-grid .wide {
  grid-column: 1 / -1;
}

.texture-source-grid span {
  color: #667085;
  font-size: 11px;
  font-weight: 700;
}

.texture-source-grid strong {
  overflow: hidden;
  color: #344054;
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.section-hint {
  margin: 0;
  color: #667085;
  font-size: 12px;
  line-height: 1.55;
}

.field-row.two-columns {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-group label {
  color: #475467;
  font-size: 12px;
  font-weight: 600;
}

.range-number-field label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.range-number-field label code {
  min-width: 46px;
  padding: 3px 7px;
  text-align: right;
}

.text-color-row,
.color-input {
  display: grid;
  grid-template-columns: 22px minmax(0, 1fr);
  align-items: center;
  gap: 8px;
}

.color-input {
  grid-template-columns: 44px minmax(0, 1fr);
}

input,
select {
  width: 100%;
  box-sizing: border-box;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
  background: #ffffff;
  color: #1f2937;
  font: inherit;
}

input:not([type='range']):not([type='color']),
select {
  height: 36px;
  padding: 0 10px;
}

input[type='color'] {
  width: 44px;
  height: 36px;
  padding: 3px;
}

.native-color-input[type='color'] {
  inset: 0;
  width: 100%;
  height: 100%;
  padding: 0;
  border: 0;
  opacity: 0;
}

input[type='range'] {
  height: 28px;
}

code {
  overflow: hidden;
  padding: 9px 10px;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
  background: #f9fafb;
  color: #344054;
  font-family: Consolas, 'Courier New', monospace;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.preview-heading {
  align-items: center;
  min-height: 48px;
  padding: 9px 12px;
}

.preview-actions {
  display: flex;
  align-items: center;
  gap: 5px;
}

.icon-button {
  display: inline-grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border: 1px solid #cfd6e3;
  border-radius: 7px;
  background: #ffffff;
  color: #344054;
  cursor: pointer;
}

.icon-button:hover {
  background: #f6f8fb;
}

.hidden-file-input {
  display: none;
}

.preview-scene-label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 12px 0;
  color: #667085;
  font-size: 12px;
  font-weight: 600;
}

.preview-import-count {
  flex-shrink: 0;
  color: #2563eb;
}

.theme-preview {
  position: relative;
  aspect-ratio: 16 / 9;
  margin: 10px 12px;
  border: 1px solid #edf0f5;
  border-radius: 8px;
  overflow: hidden;
  background: #111827;
  box-shadow: inset 0 0 0 1px rgba(15, 23, 42, 0.04);
}

.desktop-scene,
.preview-backdrop,
.preview-backdrop-texture,
.preview-ambient-particles,
.preview-wheel {
  position: absolute;
  inset: 0;
}

.desktop-scene {
  overflow: hidden;
}

.desktop-screenshot {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.preview-backdrop {
  z-index: 1;
}

.preview-backdrop-texture {
  z-index: 2;
  pointer-events: none;
  background:
    radial-gradient(circle at center, transparent 0 82px, var(--preview-skin-tint-color, rgba(255, 255, 255, 0.08)) 148px, transparent 380px),
    repeating-linear-gradient(30deg, rgba(255, 255, 255, 0.14) 0 1px, transparent 1px 12px);
  mix-blend-mode: soft-light;
  opacity: var(--preview-skin-backdrop-texture-opacity, 0);
}

.preview-ambient-particles {
  z-index: 3;
  pointer-events: none;
}

.preview-ambient-particles span {
  position: absolute;
  border-radius: 999px;
  background: var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.78));
  box-shadow: 0 0 10px var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.72));
  opacity: var(--preview-skin-particle-opacity, 0);
  filter: blur(0.2px);
  mix-blend-mode: screen;
  animation: preview-skin-particle-drift var(--preview-skin-shimmer-duration, 9s) ease-in-out infinite;
}

.preview-wheel {
  z-index: 4;
  display: block;
  width: min(42%, 260px);
  height: auto;
  margin: auto;
  overflow: visible;
}

.preview-wheel path {
  stroke: rgba(255, 255, 255, 0.22);
  stroke-width: 1.6;
}

.preview-wheel circle {
  stroke: rgba(255, 255, 255, 0.22);
  stroke-width: 1.6;
}

.preview-wheel text {
  font-size: 14px;
  font-weight: 700;
  text-anchor: middle;
  dominant-baseline: middle;
}

.preview-skin-pattern-line {
  stroke: var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.72));
  stroke-width: 0.95;
  stroke-linecap: round;
}

.preview-skin-pattern-line.strong {
  stroke-width: 1.25;
}

.preview-skin-pattern-dot {
  fill: var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.72));
}

.preview-skin-highlight-stop.strong {
  stop-color: var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.84));
  stop-opacity: var(--preview-skin-tint-opacity, 0.22);
}

.preview-skin-highlight-stop.soft {
  stop-color: var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.72));
  stop-opacity: 0.08;
}

.preview-skin-highlight-stop.transparent {
  stop-color: var(--preview-skin-highlight-color, rgba(255, 255, 255, 0.72));
  stop-opacity: 0;
}

.preview-skin-segment-tint,
.preview-skin-segment-image,
.preview-skin-segment-highlight,
.preview-skin-segment-grain,
.preview-skin-segment-rim,
.preview-skin-center-tint,
.preview-skin-center-image,
.preview-skin-center-highlight,
.preview-skin-center-grain,
.preview-skin-center-rim {
  pointer-events: none;
}

.preview-skin-segment-tint,
.preview-skin-segment-image,
.preview-skin-segment-highlight,
.preview-skin-segment-grain,
.preview-skin-center-tint,
.preview-skin-center-image,
.preview-skin-center-highlight,
.preview-skin-center-grain {
  stroke: none;
}

.preview-skin-center-tint {
  fill: var(--preview-skin-tint-color, rgba(255, 255, 255, 0.2));
  opacity: calc(var(--preview-skin-tint-opacity, 0.18) * 2.2);
  mix-blend-mode: screen;
}

.preview-skin-center-image {
  fill: url(#previewSkinImageTexturePattern);
  opacity: calc(var(--preview-skin-image-opacity, 0) * 1.08);
  mix-blend-mode: overlay;
}

.preview-skin-center-highlight {
  fill: url(#previewSkinSurfaceHighlight);
  opacity: 1;
  mix-blend-mode: screen;
}

.preview-skin-center-grain {
  fill: url(#previewSkinGrainPattern);
  opacity: calc(var(--preview-skin-grain-opacity, 0.12) * 2.9);
  mix-blend-mode: overlay;
}

.preview-skin-center-rim {
  fill: none;
  stroke: var(--preview-skin-rim-color, rgba(255, 255, 255, 0.82));
  stroke-width: var(--preview-skin-rim-width, 1px);
  opacity: 0.94;
  mix-blend-mode: screen;
}

@keyframes preview-skin-particle-drift {
  0%, 100% {
    transform: translate(-50%, -50%) scale(0.78);
  }
  50% {
    transform: translate(calc(-50% + 6px), calc(-50% - 7px)) scale(1.12);
  }
}

.preview-scene-strip {
  display: flex;
  gap: 6px;
  padding: 0 12px 10px;
  overflow-x: auto;
  scrollbar-width: thin;
}

.preview-scene-strip button {
  flex: 0 0 auto;
  min-height: 28px;
  padding: 0 8px;
  border: 1px solid #d9dee7;
  border-radius: 999px;
  background: #ffffff;
  color: #475467;
  cursor: pointer;
  font-size: 12px;
}

.preview-scene-strip button.active {
  border-color: #2563eb;
  background: #eff6ff;
  color: #1d4ed8;
  font-weight: 700;
}

.scene-terminal .desktop-scene {
  background: #0b0d12;
  color: #d6deff;
  font-family: Consolas, 'Courier New', monospace;
}

.terminal-tabbar {
  height: 28px;
  background:
    linear-gradient(90deg, rgba(31, 41, 55, 0.95), rgba(17, 24, 39, 0.95)),
    repeating-linear-gradient(90deg, transparent 0 76px, rgba(255,255,255,0.09) 77px 78px);
}

.terminal-body {
  display: flex;
  flex-direction: column;
  gap: 9px;
  padding: 16px 18px;
}

.terminal-line {
  overflow: hidden;
  color: rgba(210, 220, 255, 0.78);
  font-size: 11px;
  line-height: 1.2;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.terminal-line:nth-child(2n) {
  color: rgba(125, 211, 252, 0.78);
}

.terminal-line:nth-child(3n) {
  color: rgba(134, 239, 172, 0.76);
}

.scene-chrome .desktop-scene {
  background: #ffffff;
}

.browser-bar {
  height: 58px;
  background: #f7dbc1;
  box-shadow: inset 0 -1px #f0f0f0;
}

.browser-logo {
  position: absolute;
  left: 50%;
  top: 28%;
  color: #8a5604;
  font-size: 42px;
  font-weight: 700;
  transform: translate(-50%, -50%);
}

.browser-search {
  position: absolute;
  left: 22%;
  right: 22%;
  top: 43%;
  height: 30px;
  border-radius: 999px;
  background: #ffffff;
  box-shadow: 0 2px 8px rgba(15, 23, 42, 0.16);
}

.browser-shortcuts {
  position: absolute;
  left: 18%;
  right: 18%;
  top: 58%;
  display: flex;
  justify-content: space-between;
}

.browser-shortcuts span {
  width: 30px;
  height: 30px;
  border-radius: 999px;
  background: #f3e9e4;
}

.scene-mail .desktop-scene {
  display: grid;
  grid-template-columns: 96px 1fr;
  background: #f8fbff;
}

.mail-sidebar {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 46px 12px 0;
  background: #f3f7fb;
}

.mail-sidebar span {
  height: 18px;
  border-radius: 999px;
  background: #e5eefc;
  color: transparent;
}

.mail-sidebar span:first-child {
  background: #cfe1ff;
}

.mail-content {
  padding: 20px 14px;
}

.mail-search,
.mail-alert,
.mail-row {
  border-radius: 10px;
  background: #ffffff;
  box-shadow: inset 0 0 0 1px #e5e7eb;
}

.mail-search {
  width: 58%;
  height: 34px;
  margin-bottom: 16px;
  background: #eef2f7;
}

.mail-alert {
  height: 42px;
  margin-bottom: 12px;
}

.mail-row {
  height: 24px;
  margin-top: 7px;
}

.scene-video .desktop-scene {
  display: grid;
  grid-template-columns: 92px 1fr;
  background: #ffffff;
}

.video-sidebar {
  background:
    linear-gradient(#f5f5f5 0 34px, transparent 34px),
    repeating-linear-gradient(#ffffff 0 42px, #f4f4f4 43px 44px);
}

.video-content {
  padding: 18px 16px;
}

.video-topbar {
  width: 46%;
  height: 32px;
  margin: 0 auto 16px;
  border-radius: 999px;
  background: #f1f3f4;
}

.video-chips {
  display: flex;
  gap: 7px;
  margin-bottom: 14px;
}

.video-chips span {
  width: 48px;
  height: 22px;
  border-radius: 8px;
  background: #f0f0f0;
}

.video-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 12px;
}

.video-grid span {
  aspect-ratio: 16 / 9;
  border-radius: 10px;
  background:
    linear-gradient(135deg, rgba(15, 23, 42, 0.1), rgba(59, 130, 246, 0.2)),
    linear-gradient(90deg, #111827, #fb923c);
}

.assignment-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px 12px 12px;
  border-top: 1px solid #edf0f5;
  background: #ffffff;
}

.assignment-block h3 {
  color: #344054;
  font-size: 13px;
}

.wheel-theme-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 160px;
  align-items: center;
  gap: 7px;
  min-height: 34px;
}

.wheel-theme-row span {
  overflow: hidden;
  color: #475467;
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.wheel-theme-row select {
  height: 32px;
  padding: 0 8px;
  font-size: 12px;
}

.primary-button,
.secondary-button,
.danger-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  min-height: 36px;
  padding: 0 13px;
  border-radius: 7px;
  cursor: pointer;
  font: inherit;
}

.primary-button {
  border: 1px solid #2563eb;
  background: #2563eb;
  color: #ffffff;
  font-weight: 600;
}

.secondary-button {
  border: 1px solid #cfd6e3;
  background: #ffffff;
  color: #344054;
}

.danger-button {
  border: 1px solid #fecaca;
  background: #fff1f2;
  color: #b42318;
}

.small {
  min-height: 32px;
  padding: 0 10px;
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.save-status {
  max-width: 220px;
  overflow: hidden;
  color: #344054;
  font-size: 12px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.save-status.success {
  color: #027a48;
}

.save-status.error {
  color: #b42318;
}

.empty-state {
  display: grid;
  place-items: center;
  min-height: 260px;
  color: #667085;
}

@media (max-width: 1180px) {
  .theme-layout {
    grid-template-columns: 1fr;
  }

  .theme-toolbar,
  .editor-heading {
    align-items: flex-start;
    flex-direction: column;
  }

  .wheel-theme-row {
    grid-template-columns: 1fr;
  }

  .theme-index,
  .theme-panel,
  .theme-preview-panel {
    max-height: none;
  }

  .theme-preview-panel {
    position: static;
  }
}
</style>
