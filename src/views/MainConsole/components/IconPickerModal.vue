<template>
  <Teleport to="body">
    <Transition name="modal-fade">
      <div
        v-if="visible"
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-labelledby="icon-picker-title"
        @click.self="close"
      >
        <div class="icon-modal-card">
          <header class="icon-modal-header">
            <div class="icon-header-left">
              <div class="icon-live-preview" aria-label="当前图标预览">
                <ActionIconHtml :icon="livePreviewIcon" :size="24" />
              </div>
              <div class="icon-title-group">
                <h3 id="icon-picker-title" class="icon-modal-title">选择动作图标</h3>
                <p class="icon-modal-subtitle">支持矢量图标、软件 Logo、本地文件与 Emoji</p>
              </div>
            </div>

            <div class="icon-manual-bar">
              <input
                v-model="draftManual"
                class="manual-input"
                type="text"
                maxlength="16"
                placeholder="输入 Emoji 或短文本"
                @keydown.enter.prevent="applyManualText"
              />
              <button
                class="btn-apply-text"
                type="button"
                :disabled="!draftManual.trim()"
                @click="applyManualText"
              >
                应用文本
              </button>
              <button class="btn-clear-icon" type="button" @click="clearIcon">
                <Eraser :size="14" />
                <span>清除图标</span>
              </button>
              <button class="modal-close-btn" type="button" title="关闭" @click="close">
                <X :size="18" />
              </button>
            </div>
          </header>

          <!-- 顶部当前图标快捷改色条（仅当前已选图标为 lucide 或 brand 时展示） -->
          <div
            v-if="currentParsed.kind === 'lucide' || currentParsed.kind === 'brand'"
            class="quick-color-bar"
          >
            <span class="quick-color-label">当前图标颜色</span>
            <div class="quick-color-controls">
              <button
                class="palette-chip-btn"
                :class="{ active: quickColorMode === 'theme' }"
                type="button"
                @click="quickColorMode = 'theme'"
              >
                随主题
              </button>
              <button
                v-if="currentParsed.kind === 'brand'"
                class="palette-chip-btn"
                :class="{ active: quickColorMode === 'brand' }"
                type="button"
                @click="quickColorMode = 'brand'"
              >
                官方原色
              </button>

              <span class="palette-divider" aria-hidden="true" />

              <div class="color-swatch-list" role="group" aria-label="预设颜色">
                <button
                  v-for="preset in ICON_COLOR_PRESETS"
                  :key="`quick-${preset.hex}`"
                  class="color-swatch-btn"
                  :class="{
                    active: quickColorMode === 'custom' && quickCustomColor === preset.hex,
                    'is-light': preset.hex === '#ffffff',
                  }"
                  :style="{ backgroundColor: preset.hex }"
                  type="button"
                  :title="`${preset.label} (${preset.hex})`"
                  :aria-label="`${preset.label} ${preset.hex}`"
                  @click="selectQuickPreset(preset.hex)"
                />
              </div>

              <span class="palette-divider" aria-hidden="true" />

              <div class="custom-hex-group">
                <input
                  v-model="quickCustomColor"
                  class="native-color-input"
                  type="color"
                  title="自定义当前图标颜色"
                  aria-label="自定义当前图标颜色"
                  @input="quickColorMode = 'custom'"
                />
                <input
                  v-model="quickHexDraft"
                  class="hex-input"
                  type="text"
                  maxlength="7"
                  placeholder="#2563EB"
                  aria-label="当前图标 HEX 颜色"
                  @input="onQuickHexInput"
                  @blur="quickHexDraft = (quickResolvedHex ?? quickCustomColor).toUpperCase()"
                  @keydown.enter.prevent="applyQuickColor"
                />
              </div>
            </div>
            <button class="btn-apply-color" type="button" @click="applyQuickColor">
              应用颜色
            </button>
          </div>

          <nav class="icon-tabs" aria-label="图标分类标签">
            <button
              v-for="tab in tabs"
              :key="tab.id"
              class="icon-tab-btn"
              :class="{ active: activeTab === tab.id }"
              type="button"
              @click="activeTab = tab.id"
            >
              <component :is="tab.icon" :size="15" />
              <span>{{ tab.label }}</span>
            </button>
          </nav>

          <div class="icon-modal-body">
            <!-- 1. 矢量图标 (lucide) -->
            <div v-if="activeTab === 'lucide'" class="tab-panel">
              <div class="filter-toolbar">
                <div class="toolbar-top-row">
                  <div class="search-box">
                    <Search :size="15" class="search-icon" />
                    <input
                      v-model="lucideQuery"
                      type="search"
                      placeholder="搜索 Lucide 图标（中英文名称 / 关键词）..."
                    />
                  </div>
                  <div class="color-mode-switch" role="group" aria-label="矢量图标着色模式">
                    <button
                      class="mode-switch-btn"
                      :class="{ active: lucideColorMode === 'theme' }"
                      type="button"
                      @click="lucideColorMode = 'theme'"
                    >
                      跟随主题
                    </button>
                    <button
                      class="mode-switch-btn"
                      :class="{ active: lucideColorMode !== 'theme' }"
                      type="button"
                      @click="switchLucideToColor"
                    >
                      固定彩色
                    </button>
                  </div>
                </div>
                <div class="category-pills">
                  <button
                    v-for="cat in LUCIDE_CATEGORIES"
                    :key="cat.id"
                    class="pill-btn"
                    :class="{ active: lucideCategory === cat.id }"
                    type="button"
                    @click="lucideCategory = cat.id"
                  >
                    {{ cat.label }}
                  </button>
                </div>
                <div v-if="lucideColorMode !== 'theme'" class="color-palette-bar">
                  <button
                    class="palette-chip-btn"
                    :class="{ active: lucideColorMode === 'category' }"
                    type="button"
                    @click="lucideColorMode = 'category'"
                  >
                    <span
                      class="category-color-dot"
                      :style="{ backgroundColor: LUCIDE_CATEGORY_COLORS[lucideCategory] ?? '#2563eb' }"
                      aria-hidden="true"
                    />
                    <span>按分类着色</span>
                  </button>

                  <span class="palette-divider" aria-hidden="true" />

                  <div class="color-swatch-list" role="group" aria-label="矢量图标预设颜色">
                    <button
                      v-for="preset in ICON_COLOR_PRESETS"
                      :key="`lucide-${preset.hex}`"
                      class="color-swatch-btn"
                      :class="{
                        active: lucideColorMode === 'custom' && lucideCustomColor === preset.hex,
                        'is-light': preset.hex === '#ffffff',
                      }"
                      :style="{ backgroundColor: preset.hex }"
                      type="button"
                      :title="`${preset.label} (${preset.hex})`"
                      :aria-label="`${preset.label} ${preset.hex}`"
                      @click="selectLucidePreset(preset.hex)"
                    />
                  </div>

                  <span class="palette-divider" aria-hidden="true" />

                  <div class="custom-hex-group">
                    <input
                      v-model="lucideCustomColor"
                      class="native-color-input"
                      type="color"
                      title="自定义矢量图标颜色"
                      aria-label="自定义矢量图标颜色"
                      @input="lucideColorMode = 'custom'"
                    />
                    <input
                      v-model="lucideHexDraft"
                      class="hex-input"
                      type="text"
                      maxlength="7"
                      placeholder="#2563EB"
                      aria-label="矢量图标 HEX 颜色"
                      @input="onLucideHexInput"
                      @blur="lucideHexDraft = lucideCustomColor.toUpperCase()"
                    />
                  </div>
                </div>
              </div>

              <div v-if="filteredLucideIcons.length > 0" class="icon-grid">
                <button
                  v-for="item in filteredLucideIcons"
                  :key="item.id"
                  class="icon-cell"
                  :class="{ selected: currentParsed.kind === 'lucide' && currentParsed.id === item.id }"
                  type="button"
                  :title="`${item.label} (${item.id})`"
                  @click="pickIcon(getLucidePreviewValue(item))"
                >
                  <ActionIconHtml :icon="getLucidePreviewValue(item)" :size="22" />
                  <span class="cell-label">{{ item.label }}</span>
                </button>
              </div>
              <div v-else class="empty-tab-state">未找到匹配的矢量图标</div>
            </div>

            <!-- 2. 软件 Logo (brand) -->
            <div v-else-if="activeTab === 'brand'" class="tab-panel">
              <div class="filter-toolbar">
                <div class="toolbar-top-row">
                  <div class="search-box">
                    <Search :size="15" class="search-icon" />
                    <input
                      v-model="brandQuery"
                      type="search"
                      placeholder="搜索软件 Logo（如 QQ、钉钉、微信、Edge、Chrome、Clash）..."
                    />
                  </div>
                  <div class="color-mode-switch" role="group" aria-label="软件 Logo 着色模式">
                    <button
                      class="mode-switch-btn"
                      :class="{ active: brandColorMode !== 'theme' }"
                      type="button"
                      @click="switchBrandToColor"
                    >
                      彩色
                    </button>
                    <button
                      class="mode-switch-btn"
                      :class="{ active: brandColorMode === 'theme' }"
                      type="button"
                      @click="brandColorMode = 'theme'"
                    >
                      跟随主题
                    </button>
                  </div>
                </div>
                <div v-if="brandColorMode !== 'theme'" class="color-palette-bar">
                  <button
                    class="palette-chip-btn"
                    :class="{ active: brandColorMode === 'brand' }"
                    type="button"
                    @click="brandColorMode = 'brand'"
                  >
                    官方原色
                  </button>

                  <span class="palette-divider" aria-hidden="true" />

                  <div class="color-swatch-list" role="group" aria-label="软件 Logo 预设颜色">
                    <button
                      v-for="preset in ICON_COLOR_PRESETS"
                      :key="`brand-${preset.hex}`"
                      class="color-swatch-btn"
                      :class="{
                        active: brandColorMode === 'custom' && brandCustomColor === preset.hex,
                        'is-light': preset.hex === '#ffffff',
                      }"
                      :style="{ backgroundColor: preset.hex }"
                      type="button"
                      :title="`${preset.label} (${preset.hex})`"
                      :aria-label="`${preset.label} ${preset.hex}`"
                      @click="selectBrandPreset(preset.hex)"
                    />
                  </div>

                  <span class="palette-divider" aria-hidden="true" />

                  <div class="custom-hex-group">
                    <input
                      v-model="brandCustomColor"
                      class="native-color-input"
                      type="color"
                      title="自定义软件 Logo 颜色"
                      aria-label="自定义软件 Logo 颜色"
                      @input="brandColorMode = 'custom'"
                    />
                    <input
                      v-model="brandHexDraft"
                      class="hex-input"
                      type="text"
                      maxlength="7"
                      placeholder="#2563EB"
                      aria-label="软件 Logo HEX 颜色"
                      @input="onBrandHexInput"
                      @blur="brandHexDraft = brandCustomColor.toUpperCase()"
                    />
                  </div>
                </div>
              </div>

              <div v-if="filteredBrandIcons.length > 0" class="icon-grid">
                <button
                  v-for="item in filteredBrandIcons"
                  :key="item.id"
                  class="icon-cell"
                  :class="{ selected: currentParsed.kind === 'brand' && currentParsed.id === item.id }"
                  type="button"
                  :title="`${item.label} (${item.id})`"
                  @click="pickIcon(getBrandPreviewValue(item.id))"
                >
                  <ActionIconHtml :icon="getBrandPreviewValue(item.id)" :size="24" />
                  <span class="cell-label">{{ item.label }}</span>
                </button>
              </div>
              <div v-else class="empty-tab-state">未找到匹配的软件 Logo</div>
            </div>

            <!-- 3. 本地 / 软件 (local) -->
            <div v-else-if="activeTab === 'local'" class="tab-panel local-panel">
              <div class="local-action-bar">
                <button
                  class="local-primary-btn"
                  type="button"
                  :disabled="isLocalBusy"
                  @click="handleImportLocalIcon"
                >
                  <Upload :size="15" />
                  <span>{{ isImporting ? '导入中...' : '导入本地图标 (.svg/.png/.ico/.exe)' }}</span>
                </button>
                <button
                  v-if="hasActionPath"
                  class="local-secondary-btn"
                  type="button"
                  :disabled="isLocalBusy"
                  @click="handleExtractCurrentApp"
                >
                  <AppWindow :size="15" />
                  <span>{{ isExtractingPath ? '提取中...' : '提取当前程序图标' }}</span>
                </button>
              </div>

              <div v-if="localError" class="local-error-banner" role="alert">
                <span>{{ localError }}</span>
              </div>

              <!-- 已缓存本地图标区 -->
              <section class="local-section">
                <div class="local-section-header">
                  <h4>已缓存本地图标</h4>
                  <span class="section-count">{{ cachedIcons.length }}</span>
                </div>
                <div v-if="isLoadingCached" class="local-hint">正在读取已缓存图标...</div>
                <div v-else-if="cachedIcons.length > 0" class="cached-grid">
                  <button
                    v-for="item in cachedIcons"
                    :key="item.iconValue"
                    class="cached-cell"
                    :class="{ selected: modelValue === item.iconValue }"
                    type="button"
                    :title="item.filename"
                    @click="pickCachedIcon(item)"
                  >
                    <img :src="item.dataUrl" :alt="item.filename" class="cached-img" />
                    <span class="cell-label">{{ item.filename }}</span>
                  </button>
                </div>
                <div v-else class="local-hint">暂无已缓存的本地图标，可点击上方按钮导入或从下方软件提取。</div>
              </section>

              <!-- 本机开始菜单软件区 -->
              <section class="local-section">
                <div class="local-section-header">
                  <h4>本机开始菜单软件</h4>
                  <div class="section-actions">
                    <span class="section-count">{{ filteredStartMenuApps.length }}</span>
                    <button
                      class="refresh-btn"
                      type="button"
                      :disabled="isScanningApps || isLocalBusy"
                      @click="loadStartMenuApps(true)"
                    >
                      <RefreshCw :size="13" :class="{ spinning: isScanningApps }" />
                      <span>刷新</span>
                    </button>
                  </div>
                </div>

                <div class="search-box local-search">
                  <Search :size="15" class="search-icon" />
                  <input
                    v-model="appQuery"
                    type="search"
                    placeholder="过滤开始菜单软件名称或路径..."
                  />
                </div>

                <div v-if="isScanningApps" class="local-hint">正在扫描本机开始菜单快捷方式...</div>
                <div v-else-if="visibleStartMenuApps.length > 0" class="app-grid">
                  <button
                    v-for="app in visibleStartMenuApps"
                    :key="app.lnkPath"
                    class="app-cell"
                    type="button"
                    :disabled="isLocalBusy"
                    :title="app.targetPath || app.lnkPath"
                    @click="handleSelectStartMenuApp(app)"
                  >
                    <span class="app-icon-wrap">
                      <img
                        v-if="appPreviews[app.lnkPath]"
                        :src="appPreviews[app.lnkPath]"
                        :alt="app.name"
                        class="app-preview-img"
                      />
                      <AppWindow v-else :size="20" class="app-fallback-icon" />
                    </span>
                    <span class="app-name">{{ app.name }}</span>
                  </button>
                </div>
                <div v-else class="local-hint">
                  {{ appQuery.trim() ? '未找到匹配的开始菜单软件' : '未扫描到开始菜单软件' }}
                </div>
                <p v-if="filteredStartMenuApps.length > MAX_APP_PREVIEW_COUNT" class="local-cap-hint">
                  当前仅展示前 {{ MAX_APP_PREVIEW_COUNT }} 项，请输入关键词缩小范围。
                </p>
              </section>
            </div>

            <!-- 4. Emoji (emoji) -->
            <div v-else class="tab-panel">
              <div class="filter-toolbar">
                <div class="search-box">
                  <Search :size="15" class="search-icon" />
                  <input
                    v-model="emojiQuery"
                    type="search"
                    placeholder="搜索 Emoji（中英文名称 / 关键词）..."
                  />
                </div>
                <div class="category-pills">
                  <button
                    v-for="cat in EMOJI_CATEGORIES"
                    :key="cat.id"
                    class="pill-btn"
                    :class="{ active: emojiCategory === cat.id }"
                    type="button"
                    @click="emojiCategory = cat.id"
                  >
                    {{ cat.label }}
                  </button>
                </div>
              </div>

              <div v-if="filteredEmojiIcons.length > 0" class="icon-grid emoji-grid">
                <button
                  v-for="item in filteredEmojiIcons"
                  :key="`${item.category}-${item.char}`"
                  class="icon-cell"
                  :class="{ selected: modelValue === item.char }"
                  type="button"
                  :title="item.label"
                  @click="pickIcon(item.char)"
                >
                  <span class="emoji-char">{{ item.char }}</span>
                  <span class="cell-label">{{ item.label }}</span>
                </button>
              </div>
              <div v-else class="empty-tab-state">未找到匹配的 Emoji</div>
            </div>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  AppWindow,
  Eraser,
  FolderOpen,
  RefreshCw,
  Search,
  Smile,
  Sparkles,
  Upload,
  X,
} from '@lucide/vue'
import ActionIconHtml from '../../../components/ActionIconHtml.vue'
import {
  BRAND_ICONS,
  EMOJI_CATEGORIES,
  EMOJI_ICONS,
  ICON_COLOR_PRESETS,
  LUCIDE_CATEGORIES,
  LUCIDE_CATEGORY_COLORS,
  LUCIDE_ICONS,
  buildBrandIconValue,
  buildLucideIconValue,
  getIconResolvedHex,
  getLucideDefaultColor,
  normalizeHexColor,
  parseIconValue,
  type LucideIconEntry,
} from '../../../constants/iconLibrary'
import { primeIconFileCache } from '../../../utils/iconFileCache'
import type { CachedIconItem, StartMenuApp } from '../../../types'

type PickerTab = 'lucide' | 'brand' | 'local' | 'emoji'

const MAX_APP_PREVIEW_COUNT = 24
const PREVIEW_CONCURRENCY = 3

const props = defineProps<{
  visible: boolean
  modelValue?: string
  actionPath?: string
}>()

const emit = defineEmits<{
  'update:visible': [value: boolean]
  select: [iconValue: string]
}>()

const tabs: { id: PickerTab; label: string; icon: typeof Sparkles }[] = [
  { id: 'lucide', label: '矢量图标', icon: Sparkles },
  { id: 'brand', label: '软件 Logo', icon: AppWindow },
  { id: 'local', label: '本地 / 软件', icon: FolderOpen },
  { id: 'emoji', label: 'Emoji', icon: Smile },
]

const activeTab = ref<PickerTab>('lucide')
const draftManual = ref('')

// 图标颜色与快速微调状态
const lucideColorMode = ref<'theme' | 'category' | 'custom'>('theme')
const lucideCustomColor = ref('#2563eb')
const brandColorMode = ref<'brand' | 'custom' | 'theme'>('brand')
const brandCustomColor = ref('#2563eb')
const quickColorMode = ref<'theme' | 'brand' | 'custom'>('theme')
const quickCustomColor = ref('#2563eb')

// HEX 输入框草稿，避免用户输入未完整 6 位 HEX 时光标跳动
const lucideHexDraft = ref('#2563EB')
const brandHexDraft = ref('#2563EB')
const quickHexDraft = ref('#2563EB')

// 搜索与分类状态
const lucideQuery = ref('')
const lucideCategory = ref('all')
const brandQuery = ref('')
const emojiQuery = ref('')
const emojiCategory = ref('all')
const appQuery = ref('')

// 本地图标与开始菜单扫描状态
const cachedIcons = ref<CachedIconItem[]>([])
const startMenuApps = ref<StartMenuApp[]>([])
const hasLoadedApps = ref(false)
const appPreviews = ref<Record<string, string>>({})
const isLoadingCached = ref(false)
const isScanningApps = ref(false)
const isImporting = ref(false)
const isExtractingPath = ref(false)
const isExtractingApp = ref(false)
const localError = ref('')

// 用递增版本号防止关闭弹窗或快速切换过滤词后，过期异步响应覆盖新状态
let modalSessionVersion = 0
let previewBatchVersion = 0

const hasActionPath = computed(() => Boolean(props.actionPath?.trim()))
const isLocalBusy = computed(() => isImporting.value || isExtractingPath.value || isExtractingApp.value)
const currentParsed = computed(() => parseIconValue(props.modelValue))

const quickPreviewIconValue = computed(() => {
  const parsed = currentParsed.value
  if (parsed.kind === 'lucide') {
    return quickColorMode.value === 'custom'
      ? buildLucideIconValue(parsed.id, quickCustomColor.value)
      : buildLucideIconValue(parsed.id)
  }
  if (parsed.kind === 'brand') {
    if (quickColorMode.value === 'brand') {
      return buildBrandIconValue(parsed.id, 'brand')
    }
    if (quickColorMode.value === 'custom') {
      return buildBrandIconValue(parsed.id, quickCustomColor.value)
    }
    return buildBrandIconValue(parsed.id, 'theme')
  }
  return props.modelValue ?? ''
})

const quickResolvedHex = computed(() => getIconResolvedHex(quickPreviewIconValue.value))

const livePreviewIcon = computed(() => {
  if (draftManual.value.trim()) {
    return draftManual.value
  }
  if (currentParsed.value.kind === 'lucide' || currentParsed.value.kind === 'brand') {
    return quickPreviewIconValue.value
  }
  return props.modelValue
})

function getLucidePreviewValue(item: LucideIconEntry): string {
  if (lucideColorMode.value === 'category') {
    return buildLucideIconValue(item.id, getLucideDefaultColor(item))
  }
  if (lucideColorMode.value === 'custom') {
    return buildLucideIconValue(item.id, lucideCustomColor.value)
  }
  return buildLucideIconValue(item.id)
}

function getBrandPreviewValue(id: string): string {
  if (brandColorMode.value === 'brand') {
    return buildBrandIconValue(id, 'brand')
  }
  if (brandColorMode.value === 'custom') {
    return buildBrandIconValue(id, brandCustomColor.value)
  }
  return buildBrandIconValue(id, 'theme')
}

function handleHexDraftInput(raw: string, applyHex: (hex: string) => void) {
  const trimmed = raw.trim()
  if (!trimmed) return
  const normalized = normalizeHexColor(trimmed.startsWith('#') ? trimmed : `#${trimmed}`)
  if (normalized) {
    applyHex(normalized)
  }
}

function switchLucideToColor() {
  if (lucideColorMode.value === 'theme') {
    lucideColorMode.value = 'category'
  }
}

function switchBrandToColor() {
  if (brandColorMode.value === 'theme') {
    brandColorMode.value = 'brand'
  }
}

function onQuickHexInput() {
  handleHexDraftInput(quickHexDraft.value, selectQuickPreset)
}

function onLucideHexInput() {
  handleHexDraftInput(lucideHexDraft.value, selectLucidePreset)
}

function onBrandHexInput() {
  handleHexDraftInput(brandHexDraft.value, selectBrandPreset)
}

function selectLucidePreset(hex: string) {
  lucideColorMode.value = 'custom'
  lucideCustomColor.value = hex
}

function selectBrandPreset(hex: string) {
  brandColorMode.value = 'custom'
  brandCustomColor.value = hex
}

function selectQuickPreset(hex: string) {
  quickColorMode.value = 'custom'
  quickCustomColor.value = hex
}

function applyQuickColor() {
  if (currentParsed.value.kind !== 'lucide' && currentParsed.value.kind !== 'brand') return
  pickIcon(quickPreviewIconValue.value)
}

function matchesQuery(query: string, fields: (string | string[] | undefined)[]): boolean {
  const q = query.trim().toLowerCase()
  if (!q) return true
  return fields.some((field) => {
    if (!field) return false
    if (Array.isArray(field)) {
      return field.some((kw) => kw.toLowerCase().includes(q))
    }
    return field.toLowerCase().includes(q)
  })
}

const filteredLucideIcons = computed(() => {
  return LUCIDE_ICONS.filter((item) => {
    if (lucideCategory.value !== 'all' && item.category !== lucideCategory.value) return false
    return matchesQuery(lucideQuery.value, [item.id, item.label, item.keywords])
  })
})

const filteredBrandIcons = computed(() => {
  return BRAND_ICONS.filter((item) => matchesQuery(brandQuery.value, [item.id, item.label, item.keywords]))
})

const filteredEmojiIcons = computed(() => {
  return EMOJI_ICONS.filter((item) => {
    if (emojiCategory.value !== 'all' && item.category !== emojiCategory.value) return false
    return matchesQuery(emojiQuery.value, [item.char, item.label, item.keywords])
  })
})

const filteredStartMenuApps = computed(() => {
  return startMenuApps.value.filter((app) =>
    matchesQuery(appQuery.value, [app.name, app.targetPath ?? undefined]),
  )
})

const visibleStartMenuApps = computed(() => {
  return filteredStartMenuApps.value.slice(0, MAX_APP_PREVIEW_COUNT)
})

function close() {
  modalSessionVersion += 1
  previewBatchVersion += 1
  emit('update:visible', false)
}

function pickIcon(iconValue: string) {
  emit('select', iconValue)
  close()
}

function applyManualText() {
  const trimmed = draftManual.value.trim()
  if (!trimmed) return
  pickIcon(trimmed)
}

function clearIcon() {
  pickIcon('')
}

function pickCachedIcon(item: CachedIconItem) {
  primeIconFileCache(item.filename, item.dataUrl)
  pickIcon(item.iconValue)
}

async function loadCachedIcons() {
  const api = window.electronAPI?.listCachedIcons
  if (!api) return
  const session = modalSessionVersion
  isLoadingCached.value = true
  try {
    const items = await api()
    if (!props.visible || session !== modalSessionVersion) return
    cachedIcons.value = items
    for (const item of items) {
      primeIconFileCache(item.filename, item.dataUrl)
    }
  } catch (err) {
    if (!props.visible || session !== modalSessionVersion) return
    localError.value = `读取已缓存图标失败：${err instanceof Error ? err.message : String(err)}`
  } finally {
    if (session === modalSessionVersion) {
      isLoadingCached.value = false
    }
  }
}

async function queueVisibleAppPreviews() {
  const previewApi = window.electronAPI?.previewAppIcon
  if (!previewApi || !props.visible || activeTab.value !== 'local') return

  const targets = visibleStartMenuApps.value.filter((app) => !appPreviews.value[app.lnkPath])
  if (targets.length === 0) return

  const session = modalSessionVersion
  const batch = ++previewBatchVersion
  let cursor = 0

  async function worker() {
    while (cursor < targets.length) {
      if (!props.visible || session !== modalSessionVersion || batch !== previewBatchVersion) return
      const app = targets[cursor++]
      if (!app || appPreviews.value[app.lnkPath]) continue
      try {
        const dataUrl = await previewApi!(app.lnkPath)
        if (!props.visible || session !== modalSessionVersion || batch !== previewBatchVersion) return
        if (dataUrl) {
          appPreviews.value = {
            ...appPreviews.value,
            [app.lnkPath]: dataUrl,
          }
        }
      } catch {
        // 单个软件图标预览失败时静默保留占位图标，不阻断队列
      }
    }
  }

  const workerCount = Math.min(PREVIEW_CONCURRENCY, targets.length)
  await Promise.all(Array.from({ length: workerCount }, () => worker()))
}

async function loadStartMenuApps(force = false) {
  if (hasLoadedApps.value && !force) {
    void queueVisibleAppPreviews()
    return
  }
  const scanApi = window.electronAPI?.scanStartMenuApps
  if (!scanApi) return

  const session = modalSessionVersion
  isScanningApps.value = true
  if (force) {
    appPreviews.value = {}
  }

  try {
    const apps = await scanApi()
    if (!props.visible || session !== modalSessionVersion) return
    startMenuApps.value = apps
    hasLoadedApps.value = true
    void queueVisibleAppPreviews()
  } catch (err) {
    if (!props.visible || session !== modalSessionVersion) return
    localError.value = `扫描开始菜单软件失败：${err instanceof Error ? err.message : String(err)}`
  } finally {
    if (session === modalSessionVersion) {
      isScanningApps.value = false
    }
  }
}

async function handleImportLocalIcon() {
  const importApi = window.electronAPI?.importIconFile
  if (!importApi) {
    localError.value = '当前运行环境不支持导入本地图标'
    return
  }
  const session = modalSessionVersion
  localError.value = ''
  isImporting.value = true
  try {
    const res = await importApi()
    if (!props.visible || session !== modalSessionVersion) return
    if (res) {
      primeIconFileCache(res.filename, res.dataUrl)
      pickIcon(res.iconValue)
    }
  } catch (err) {
    if (!props.visible || session !== modalSessionVersion) return
    localError.value = `导入本地图标失败：${err instanceof Error ? err.message : String(err)}`
  } finally {
    if (session === modalSessionVersion) {
      isImporting.value = false
    }
  }
}

async function extractAndPick(path: string, setBusy: (busy: boolean) => void, actionLabel: string) {
  const extractApi = window.electronAPI?.extractAppIcon
  if (!extractApi) {
    localError.value = '当前运行环境不支持提取程序图标'
    return
  }
  const session = modalSessionVersion
  localError.value = ''
  setBusy(true)
  try {
    const res = await extractApi(path)
    if (!props.visible || session !== modalSessionVersion) return
    primeIconFileCache(res.filename, res.dataUrl)
    pickIcon(res.iconValue)
  } catch (err) {
    if (!props.visible || session !== modalSessionVersion) return
    localError.value = `${actionLabel}失败：${err instanceof Error ? err.message : String(err)}`
  } finally {
    if (session === modalSessionVersion) {
      setBusy(false)
    }
  }
}

function handleExtractCurrentApp() {
  const target = props.actionPath?.trim()
  if (!target) return
  void extractAndPick(target, (busy) => {
    isExtractingPath.value = busy
  }, '提取当前程序图标')
}

function handleSelectStartMenuApp(app: StartMenuApp) {
  void extractAndPick(app.lnkPath, (busy) => {
    isExtractingApp.value = busy
  }, `提取「${app.name}」图标`)
}

watch(
  lucideCustomColor,
  (hex) => {
    lucideHexDraft.value = hex.toUpperCase()
  },
  { immediate: true },
)

watch(
  brandCustomColor,
  (hex) => {
    brandHexDraft.value = hex.toUpperCase()
  },
  { immediate: true },
)

watch(
  quickCustomColor,
  (hex) => {
    quickHexDraft.value = hex.toUpperCase()
  },
  { immediate: true },
)

watch(
  () => props.visible,
  (isVisible) => {
    if (isVisible) {
      modalSessionVersion += 1
      draftManual.value = ''
      localError.value = ''
      isImporting.value = false
      isExtractingPath.value = false
      isExtractingApp.value = false

      const parsed = parseIconValue(props.modelValue)
      if (parsed.kind === 'brand') {
        activeTab.value = 'brand'
        brandColorMode.value = parsed.colorMode
        const resolvedBrandHex = normalizeHexColor(parsed.brand.brandColor) || '#2563eb'
        if (parsed.colorMode === 'custom') {
          brandCustomColor.value = parsed.customColor || '#2563eb'
        } else if (parsed.colorMode === 'brand') {
          brandCustomColor.value = resolvedBrandHex
        } else {
          brandCustomColor.value = '#2563eb'
        }
        lucideColorMode.value = 'theme'
        quickColorMode.value = parsed.colorMode
        quickCustomColor.value =
          parsed.colorMode === 'custom' ? (parsed.customColor || '#2563eb') : resolvedBrandHex
      } else if (parsed.kind === 'lucide') {
        activeTab.value = 'lucide'
        if (parsed.colorMode === 'custom') {
          lucideColorMode.value = 'custom'
          lucideCustomColor.value = parsed.customColor || '#2563eb'
        } else {
          lucideColorMode.value = 'theme'
        }
        brandColorMode.value = 'brand'
        quickColorMode.value = parsed.colorMode
        quickCustomColor.value =
          parsed.colorMode === 'custom' ? (parsed.customColor || '#2563eb') : '#2563eb'
      } else {
        activeTab.value = 'lucide'
        brandColorMode.value = 'brand'
        lucideColorMode.value = 'theme'
        quickColorMode.value = 'theme'
        quickCustomColor.value = '#2563eb'
      }
    } else {
      modalSessionVersion += 1
      previewBatchVersion += 1
    }
  },
  { immediate: true },
)

watch(activeTab, (tab) => {
  if (props.visible && tab === 'local') {
    localError.value = ''
    void loadCachedIcons()
    void loadStartMenuApps(false)
  } else {
    previewBatchVersion += 1
  }
})

watch(appQuery, () => {
  if (props.visible && activeTab.value === 'local' && hasLoadedApps.value) {
    void queueVisibleAppPreviews()
  }
})
</script>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 99999;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(15, 23, 42, 0.45);
  backdrop-filter: blur(4px);
  padding: 20px;
}

.icon-modal-card {
  width: 100%;
  max-width: 740px;
  max-height: min(86vh, 720px);
  background: var(--bg-card);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-lg);
  color: var(--text-main);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  animation: iconModalPop 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes iconModalPop {
  from {
    opacity: 0;
    transform: scale(0.96) translateY(-8px);
  }
  to {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}

.icon-modal-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 18px;
  border-bottom: 1px solid var(--border-subtle);
  background: var(--bg-card);
}

.icon-header-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.icon-live-preview {
  width: 40px;
  height: 40px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border-subtle);
  background: var(--bg-subtle);
  display: grid;
  place-items: center;
  color: var(--text-main);
  flex-shrink: 0;
}

.icon-title-group {
  min-width: 0;
}

.icon-modal-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-main);
  line-height: 1.3;
}

.icon-modal-subtitle {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--text-muted);
}

.icon-manual-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.manual-input {
  width: 148px;
  height: 32px;
  padding: 0 10px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-main);
  font-size: 13px;
}

.manual-input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.btn-apply-text {
  height: 32px;
  padding: 0 12px;
  border: 1px solid var(--primary);
  border-radius: var(--radius-sm);
  background: var(--primary);
  color: #ffffff;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.btn-apply-text:hover:not(:disabled) {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.btn-apply-text:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.btn-clear-icon {
  height: 32px;
  padding: 0 10px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-regular);
  font-size: 12px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  cursor: pointer;
}

.btn-clear-icon:hover {
  border-color: var(--danger);
  color: var(--danger);
  background: var(--danger-subtle);
}

.modal-close-btn {
  width: 30px;
  height: 30px;
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-muted);
  display: grid;
  place-items: center;
  padding: 0;
  cursor: pointer;
}

.modal-close-btn:hover {
  background: var(--bg-subtle);
  color: var(--text-main);
}

.quick-color-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 10px;
  padding: 8px 18px;
  border-bottom: 1px solid var(--border-subtle);
  background: var(--bg-subtle);
}

.quick-color-label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-regular);
  white-space: nowrap;
}

.quick-color-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  flex: 1;
  min-width: 0;
}

.btn-apply-color {
  height: 26px;
  padding: 0 10px;
  border: 1px solid var(--primary);
  border-radius: var(--radius-sm);
  background: var(--primary);
  color: #ffffff;
  font-size: 12px;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
}

.btn-apply-color:hover {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.icon-tabs {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 10px 18px 0;
  border-bottom: 1px solid var(--border-subtle);
  background: var(--bg-canvas);
}

.icon-tab-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  border: 1px solid transparent;
  border-bottom: none;
  border-radius: var(--radius-sm) var(--radius-sm) 0 0;
  background: transparent;
  color: var(--text-muted);
  font-size: 13px;
  font-weight: 500;
  margin-bottom: -1px;
  cursor: pointer;
}

.icon-tab-btn:hover {
  color: var(--text-main);
  background: rgba(255, 255, 255, 0.6);
}

.icon-tab-btn.active {
  color: var(--primary);
  font-weight: 600;
  background: var(--bg-card);
  border-color: var(--border-subtle);
}

.icon-modal-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 16px 18px;
}

.tab-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.filter-toolbar {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.toolbar-top-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.toolbar-top-row .search-box {
  flex: 1;
  min-width: 0;
}

.search-box {
  position: relative;
  display: flex;
  align-items: center;
}

.color-mode-switch {
  display: inline-flex;
  align-items: center;
  padding: 2px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  flex-shrink: 0;
}

.mode-switch-btn {
  height: 28px;
  padding: 0 10px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 500;
  white-space: nowrap;
  cursor: pointer;
}

.mode-switch-btn:hover {
  color: var(--text-main);
}

.mode-switch-btn.active {
  background: var(--bg-card);
  color: var(--primary);
  font-weight: 600;
  box-shadow: var(--shadow-sm);
}

.color-palette-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
}

.palette-chip-btn {
  height: 24px;
  padding: 0 8px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-regular);
  font-size: 11px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  white-space: nowrap;
  cursor: pointer;
}

.palette-chip-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.palette-chip-btn.active {
  border-color: var(--primary);
  background: var(--primary-light);
  color: var(--primary);
  font-weight: 600;
}

.category-color-dot {
  width: 8px;
  height: 8px;
  border-radius: var(--radius-full);
  flex-shrink: 0;
}

.palette-divider {
  width: 1px;
  height: 16px;
  background: var(--border-strong);
  flex-shrink: 0;
}

.color-swatch-list {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.color-swatch-btn {
  width: 16px;
  height: 16px;
  padding: 0;
  border: 1px solid rgba(15, 23, 42, 0.14);
  border-radius: var(--radius-full);
  cursor: pointer;
  flex-shrink: 0;
  transition: transform 0.12s ease, box-shadow 0.12s ease;
}

.color-swatch-btn.is-light {
  border-color: var(--border-strong);
}

.color-swatch-btn:hover {
  transform: scale(1.12);
}

.color-swatch-btn.active {
  box-shadow: 0 0 0 2px var(--bg-card), 0 0 0 3.5px var(--primary);
}

.custom-hex-group {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.native-color-input {
  width: 24px;
  height: 24px;
  padding: 1px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  cursor: pointer;
}

.native-color-input::-webkit-color-swatch-wrapper {
  padding: 0;
}

.native-color-input::-webkit-color-swatch {
  border: none;
  border-radius: 3px;
}

.hex-input {
  width: 68px;
  height: 24px;
  padding: 0 6px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-main);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 11px;
  text-transform: uppercase;
}

.hex-input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.search-icon {
  position: absolute;
  left: 10px;
  color: var(--text-muted);
  pointer-events: none;
}

.search-box input {
  width: 100%;
  height: 34px;
  padding: 0 12px 0 32px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-main);
  font-size: 13px;
}

.search-box input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.category-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.pill-btn {
  height: 26px;
  padding: 0 10px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-full);
  background: var(--bg-subtle);
  color: var(--text-regular);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
}

.pill-btn:hover {
  border-color: var(--primary-border);
  color: var(--primary);
}

.pill-btn.active {
  background: var(--primary-light);
  border-color: var(--primary);
  color: var(--primary);
  font-weight: 600;
}

.icon-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
  gap: 8px;
}

.icon-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 70px;
  padding: 8px 6px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  color: var(--text-main);
  cursor: pointer;
}

.icon-cell:hover {
  border-color: var(--primary);
  background: var(--primary-light);
  color: var(--primary);
}

.icon-cell.selected {
  border-color: var(--primary);
  background: var(--primary-light);
  box-shadow: 0 0 0 1px var(--primary);
  color: var(--primary);
}

.emoji-char {
  font-size: 22px;
  line-height: 1;
}

.cell-label {
  max-width: 100%;
  font-size: 11px;
  color: var(--text-muted);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.icon-cell:hover .cell-label,
.icon-cell.selected .cell-label {
  color: var(--primary);
}

.empty-tab-state {
  padding: 36px 16px;
  text-align: center;
  color: var(--text-muted);
  font-size: 13px;
}

.local-panel {
  gap: 16px;
}

.local-action-bar {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.local-primary-btn,
.local-secondary-btn {
  height: 34px;
  padding: 0 14px;
  border-radius: var(--radius-sm);
  font-size: 13px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
}

.local-primary-btn {
  border: 1px solid var(--primary);
  background: var(--primary);
  color: #ffffff;
}

.local-primary-btn:hover:not(:disabled) {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.local-secondary-btn {
  border: 1px solid var(--border-strong);
  background: var(--bg-card);
  color: var(--text-regular);
}

.local-secondary-btn:hover:not(:disabled) {
  border-color: var(--primary);
  color: var(--primary);
  background: var(--primary-light);
}

.local-primary-btn:disabled,
.local-secondary-btn:disabled,
.refresh-btn:disabled,
.app-cell:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.local-error-banner {
  padding: 8px 12px;
  border: 1px solid #fecaca;
  border-radius: var(--radius-sm);
  background: #fef2f2;
  color: var(--danger);
  font-size: 12px;
}

.local-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.local-section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.local-section-header h4 {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-main);
}

.section-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.section-count {
  font-size: 11px;
  font-weight: 600;
  color: var(--text-muted);
  background: var(--bg-subtle);
  padding: 2px 8px;
  border-radius: var(--radius-full);
}

.refresh-btn {
  height: 26px;
  padding: 0 9px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-regular);
  font-size: 12px;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  cursor: pointer;
}

.refresh-btn:hover:not(:disabled) {
  border-color: var(--primary);
  color: var(--primary);
}

.spinning {
  animation: spin 0.9s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.cached-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
  gap: 8px;
}

.cached-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 70px;
  padding: 8px 6px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  cursor: pointer;
}

.cached-cell:hover,
.cached-cell.selected {
  border-color: var(--primary);
  background: var(--primary-light);
}

.cached-img {
  width: 26px;
  height: 26px;
  object-fit: contain;
}

.app-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 8px;
}

.app-cell {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  color: var(--text-main);
  text-align: left;
  cursor: pointer;
}

.app-cell:hover:not(:disabled) {
  border-color: var(--primary);
  background: var(--primary-light);
}

.app-icon-wrap {
  width: 26px;
  height: 26px;
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.app-preview-img {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

.app-fallback-icon {
  color: var(--text-subtle);
}

.app-name {
  min-width: 0;
  font-size: 12px;
  font-weight: 500;
  color: var(--text-main);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.local-hint {
  padding: 14px 12px;
  border: 1px dashed var(--border-subtle);
  border-radius: var(--radius-md);
  background: var(--bg-canvas);
  color: var(--text-muted);
  font-size: 12px;
  text-align: center;
}

.local-cap-hint {
  margin: 0;
  font-size: 11px;
  color: var(--text-muted);
}

.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity 0.2s ease;
}

.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}
</style>
