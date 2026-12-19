import { reactive } from 'vue'
import type { Action, AppConfig, AppSettings, AppState, NativeInputSettings, SaveConfigOptions, SaveConfigResult, SkinPreset, ThemePreset, Wheel } from '../types'
import { builtInThemeTemplates } from '../config/theme'
import { defaultPhysicsConfig, physicsConfig, resetPhysicsConfig, updatePhysicsConfig, type PhysicsConfigPatch } from '../config/physics'
export type {
  Action,
  AppConfig,
  AppSettings,
  FlatSegment,
  GeometrySegment,
  MenuConfig,
  PhysicsConfig,
  Segment,
  SkinPreset,
  ThemeConfig,
  ThemePreset,
  Wheel,
  WheelOpenMode,
} from '../types'

export const store = reactive<AppState>({
  isLoading: true,
  menuConfig: null,
  themeConfig: null,
  appSettings: null,
  currentWheelIndex: 0,
  selectedSegmentIndex: -1,
  segmentSelection: [],
})

export const defaultAppSettings: AppSettings = {
  launchAtLogin: false,
  startMinimized: false,
  closeToTray: true,
  runAsAdmin: false,
  contextMenuIntegration: false,
  radialBackend: 'vue',
  performanceMode: 'balanced',
  enableDebugLog: false,
  wheelScale: 1,
  activeSegmentGrowthScale: 1,
  wheelOpenMode: 'last',
  fixedWheelId: '',
  native: {
    inputSensitivity: 1.25,
    deadzone: 40,
    settleRadius: 60,
    maxRadius: 155,
    turnDamping: 0.58,
    crossDamping: 0.82,
    tickMs: 16,
    decayDelayMs: 200,
    decayFactor: 0.94,
  },
  physics: {
    ...defaultPhysicsConfig,
    radii: { ...defaultPhysicsConfig.radii },
    fallbacks: { ...defaultPhysicsConfig.fallbacks },
  },
}

function createSelectionForWheel(wheel: Wheel | undefined, existingSelection: number[] = []): number[] {
  return Array.from({ length: wheel?.segments.length ?? 0 }, (_, index) => existingSelection[index] ?? 0)
}

function createEmptyWheel(index: number, kind: Wheel['kind'] = 'normal'): Wheel {
  const themeId = getDefaultThemeId() ?? store.themeConfig?.presets?.[0]?.id
  return {
    name: `新轮盘 ${index + 1}`,
    kind,
    themeId,
    skinId: themeId,
    segments: Array.from({ length: 8 }, (_, segmentIndex) => ({
      label: `扇区 ${segmentIndex + 1}`,
      items: [],
    })),
  }
}

function createClipboardWheel(): Wheel {
  const themeId = getDefaultThemeId() ?? store.themeConfig?.presets?.[0]?.id
  return {
    name: '剪切板',
    kind: 'clipboard',
    themeId,
    skinId: themeId,
    segments: Array.from({ length: 8 }, (_, segmentIndex) => ({
      label: `槽位 ${segmentIndex + 1}`,
      items: [],
    })),
  }
}

function cloneConfig<T>(config: T): T {
  return JSON.parse(JSON.stringify(config)) as T
}

const builtInThemeTemplateMap = new Map(builtInThemeTemplates.map((theme) => [theme.id, theme] as const))
const fallbackThemeMaterial = builtInThemeTemplates[0]?.material ?? {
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

function getLegacySkinFallback(themeConfig: AppConfig['themeConfig']): Partial<SkinPreset> {
  const skinPresets = themeConfig.skinPresets ?? []
  return skinPresets.find((preset) => preset.id === themeConfig.defaultSkinId) ?? skinPresets[0] ?? {}
}

function ensureThemePresetShape(theme: ThemePreset, themeConfig: AppConfig['themeConfig']) {
  const template = builtInThemeTemplateMap.get(theme.templateId ?? theme.id)
  const fallbackSkin = getLegacySkinFallback(themeConfig)
  const fallbackTheme = template ?? builtInThemeTemplates[0]

  if (!theme.templateId && template) {
    theme.templateId = template.id
  }

  theme.description ||= fallbackTheme?.description ?? '颜色与皮肤材质共同组成一个完整主题。'
  theme.previewColor ||= fallbackTheme?.previewColor ?? '#89b4fa'
  theme.colors.activeSegmentBackground ||= theme.colors.segmentBackground
  theme.colors.activeText ||= theme.colors.text
  theme.backdrop ||= {}
  theme.backdrop.materialKind ??= fallbackTheme?.backdrop?.materialKind ?? themeConfig.backdrop.materialKind
  theme.backdrop.acrylicColor ??= fallbackTheme?.backdrop?.acrylicColor ?? themeConfig.backdrop.acrylicColor
  theme.backdrop.acrylicBlur ??= fallbackTheme?.backdrop?.acrylicBlur ?? themeConfig.backdrop.acrylicBlur
  theme.backdrop.gradientStartRadius ??= fallbackTheme?.backdrop?.gradientStartRadius ?? themeConfig.backdrop.gradientStartRadius
  theme.backdrop.gradientEndRadius ??= fallbackTheme?.backdrop?.gradientEndRadius ?? themeConfig.backdrop.gradientEndRadius
  theme.textureKind ??= template?.textureKind ?? fallbackSkin.textureKind ?? 'noise'
  if (!theme.imageTexture && (template?.imageTexture || fallbackSkin.imageTexture)) {
    theme.imageTexture = cloneConfig(template?.imageTexture ?? fallbackSkin.imageTexture)
  }
  theme.material ??= cloneConfig(template?.material ?? fallbackSkin.material ?? fallbackThemeMaterial)
}

function themePresetToSkinPreset(theme: ThemePreset): SkinPreset {
  return {
    id: theme.id,
    name: theme.name,
    description: theme.description,
    previewColor: theme.previewColor,
    textureKind: theme.textureKind,
    imageTexture: theme.imageTexture ? cloneConfig(theme.imageTexture) : undefined,
    material: cloneConfig(theme.material ?? fallbackThemeMaterial),
  }
}

function ensureThemePresets(themeConfig: AppConfig['themeConfig']) {
  const themes = themeConfig.themes ?? themeConfig.presets ?? cloneConfig(builtInThemeTemplates)
  themeConfig.themes = themes
  themeConfig.presets = themes
  themeConfig.defaultThemeId ||= themeConfig.defaultPresetId ?? themes[0]?.id
  themeConfig.defaultPresetId = themeConfig.defaultThemeId
  themeConfig.defaultSkinId = themeConfig.defaultThemeId

  for (const theme of themes) {
    ensureThemePresetShape(theme, themeConfig)
  }

  themeConfig.skinPresets = themes.map((theme) => themePresetToSkinPreset(theme))

  return themes
}

function normalizeThemeConfig(themeConfig: AppConfig['themeConfig']) {
  ensureThemePresets(themeConfig)
  return themeConfig
}

function getDefaultThemeId() {
  const themeConfig = store.themeConfig
  if (!themeConfig) return undefined
  const themes = ensureThemePresets(themeConfig)
  return themeConfig.defaultThemeId ?? themeConfig.defaultPresetId ?? themes[0]?.id
}

function ensureWheelIds(wheels: Wheel[]) {
  const usedIds = new Set<string>()
  for (const wheel of wheels) {
    const existingId = wheel.id?.trim()
    if (existingId && !usedIds.has(existingId)) {
      wheel.id = existingId
      usedIds.add(existingId)
    } else if (existingId) {
      wheel.id = undefined
    }
  }

  let nextNumber = 1
  for (const wheel of wheels) {
    if (wheel.id?.trim()) continue
    while (usedIds.has(`wheel-${nextNumber}`)) {
      nextNumber += 1
    }
    const generatedId = `wheel-${nextNumber}`
    wheel.id = generatedId
    usedIds.add(generatedId)
    nextNumber += 1
  }
}

function generateWheelId(wheels: Wheel[]): string {
  const existingIds = new Set(wheels.map((wheel) => wheel.id).filter(Boolean))
  let candidate = `wheel-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`
  while (existingIds.has(candidate)) {
    candidate = `wheel-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`
  }
  return candidate
}

function normalizeAppSettings(appSettings?: AppSettings | null): AppSettings {
  const resolved = appSettings ?? cloneConfig(defaultAppSettings)
  if (resolved.wheelOpenMode !== 'last' && resolved.wheelOpenMode !== 'fixed') {
    resolved.wheelOpenMode = 'last'
  }
  if (typeof resolved.fixedWheelId !== 'string') {
    resolved.fixedWheelId = ''
  }
  return resolved
}

export function initState({ menuConfig, themeConfig, appSettings, physicsConfig: customPhysics }: AppConfig) {
  ensureWheelIds(menuConfig.wheels)
  store.menuConfig = menuConfig
  store.themeConfig = normalizeThemeConfig(themeConfig)
  store.appSettings = normalizeAppSettings(appSettings)
  if (appSettings?.physics) {
    updatePhysicsConfig(appSettings.physics)
  } else if (customPhysics) {
    updatePhysicsConfig(customPhysics)
  }
  store.currentWheelIndex = 0
  store.selectedSegmentIndex = -1
  store.segmentSelection = createSelectionForWheel(menuConfig.wheels[0])
  store.isLoading = false
}

export function syncState({ menuConfig, themeConfig, appSettings, physicsConfig: customPhysics }: AppConfig) {
  const previousSelection = [...store.segmentSelection]
  ensureWheelIds(menuConfig.wheels)
  store.menuConfig = menuConfig
  store.themeConfig = normalizeThemeConfig(themeConfig)
  store.appSettings = normalizeAppSettings(appSettings ?? store.appSettings)
  if (appSettings?.physics) {
    updatePhysicsConfig(appSettings.physics)
  } else if (customPhysics) {
    updatePhysicsConfig(customPhysics)
  }

  if (menuConfig.wheels.length === 0) {
    store.currentWheelIndex = 0
    store.selectedSegmentIndex = -1
    store.segmentSelection = []
    store.isLoading = false
    return
  }

  if (store.currentWheelIndex >= menuConfig.wheels.length) {
    store.currentWheelIndex = menuConfig.wheels.length - 1
  }

  store.segmentSelection = createSelectionForWheel(menuConfig.wheels[store.currentWheelIndex], previousSelection)

  const currentWheel = menuConfig.wheels[store.currentWheelIndex]
  if (store.selectedSegmentIndex >= currentWheel.segments.length) {
    store.selectedSegmentIndex = -1
  }

  store.isLoading = false
}

export function switchWheel(index: number) {
  if (!store.menuConfig || !store.menuConfig.wheels[index]) return

  store.currentWheelIndex = index
  store.selectedSegmentIndex = -1
  store.segmentSelection = createSelectionForWheel(store.menuConfig.wheels[index])
}

export function selectSegment(index: number) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  if (index !== -1 && !wheel?.segments[index]) return

  store.selectedSegmentIndex = index
}

export function switchSegmentItem(segmentIndex: number, direction: 'next' | 'prev') {
  if (!store.menuConfig) return

  const wheel = store.menuConfig.wheels[store.currentWheelIndex]
  const segment = wheel?.segments[segmentIndex]
  if (!segment) return

  const itemCount = wheel?.kind === 'clipboard' ? 2 : segment.items.length
  if (itemCount <= 1) return

  const currentSelection = store.segmentSelection[segmentIndex] ?? 0
  const nextSelection =
    direction === 'next'
      ? (currentSelection + 1) % itemCount
      : (currentSelection - 1 + itemCount) % itemCount

  const nextSelectionArray = [...store.segmentSelection]
  nextSelectionArray[segmentIndex] = nextSelection
  store.segmentSelection = nextSelectionArray
}

export function selectSegmentItem(segmentIndex: number, itemIndex: number) {
  if (!store.menuConfig) return

  const wheel = store.menuConfig.wheels[store.currentWheelIndex]
  if (!wheel?.segments[segmentIndex]) return

  const nextSelectionArray = [...store.segmentSelection]
  nextSelectionArray[segmentIndex] = itemIndex
  store.segmentSelection = nextSelectionArray
}

export function resolveFixedWheelIndex(): number {
  const wheels = store.menuConfig?.wheels
  if (!wheels || wheels.length === 0) return 0

  const fixedId = store.appSettings?.fixedWheelId
  if (!fixedId) return 0

  const index = wheels.findIndex((wheel) => wheel.id === fixedId)
  return index === -1 ? 0 : index
}

export function addWheel() {
  if (!store.menuConfig) return

  const newWheel = createEmptyWheel(store.menuConfig.wheels.length)
  newWheel.id = generateWheelId(store.menuConfig.wheels)
  store.menuConfig.wheels.push(newWheel)
  switchWheel(store.menuConfig.wheels.length - 1)
}

export function deleteWheel(wheelIndex: number) {
  if (!store.menuConfig || !store.menuConfig.wheels[wheelIndex]) return false
  if (store.menuConfig.wheels.length <= 1) {
    console.warn('Cannot delete the only remaining wheel')
    return false
  }

  const [removedWheel] = store.menuConfig.wheels.splice(wheelIndex, 1)
  if (
    removedWheel?.id &&
    store.appSettings &&
    store.appSettings.fixedWheelId === removedWheel.id
  ) {
    store.appSettings.fixedWheelId = store.menuConfig.wheels[0]?.id ?? ''
  }

  const nextIndex = Math.min(
    wheelIndex <= store.currentWheelIndex ? store.currentWheelIndex - 1 : store.currentWheelIndex,
    store.menuConfig.wheels.length - 1,
  )
  switchWheel(Math.max(0, nextIndex))
  return true
}

export function updateWheelName(newName: string) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  if (wheel) {
    wheel.name = newName
  }
}

export function setWheelTheme(wheelIndex: number, themeId: string) {
  const wheel = store.menuConfig?.wheels[wheelIndex]
  if (wheel) {
    wheel.themeId = themeId
    wheel.skinId = themeId
  }
}

export function setWheelSkin(wheelIndex: number, skinId: string) {
  const wheel = store.menuConfig?.wheels[wheelIndex]
  if (wheel) {
    wheel.skinId = skinId
  }
}

export function addSkinPreset(source?: SkinPreset) {
  const themeConfig = store.themeConfig
  if (!themeConfig) return null

  const presets = themeConfig.skinPresets ?? []
  themeConfig.skinPresets = presets
  const baseId = source?.id ? `${source.id}-copy` : 'custom-skin'
  let id = baseId
  let suffix = 1
  while (presets.some((preset) => preset.id === id)) {
    suffix += 1
    id = `${baseId}-${suffix}`
  }

  const fallback: SkinPreset = source
    ? cloneConfig(source)
    : {
        id,
        name: '自定义皮肤',
        description: '自定义材质、纹理和边缘光。',
        previewColor: '#8b5cf6',
        material: {
          tintColor: 'rgba(255, 255, 255, 0.78)',
          tintOpacity: 0.08,
          grainOpacity: 0.1,
          rimColor: 'rgba(221, 214, 254, 0.86)',
          rimOpacity: 0.2,
          rimWidth: 1.1,
          highlightColor: 'rgba(255, 255, 255, 0.82)',
          highlightOpacity: 0.12,
          shadowColor: 'rgba(17, 24, 39, 0.8)',
          shadowOpacity: 0.28,
          shadowBlur: 34,
          shimmerOpacity: 0.06,
          shimmerDurationSeconds: 10,
        },
      }

  fallback.id = id
  fallback.name = source ? `${source.name} 副本` : fallback.name
  fallback.description ||= '自定义材质、纹理和边缘光。'
  fallback.previewColor ||= '#8b5cf6'

  presets.push(fallback)
  return fallback
}

export function addThemePreset(source?: ThemePreset) {
  const themeConfig = store.themeConfig
  if (!themeConfig) return null

  const presets = ensureThemePresets(themeConfig)
  const baseId = source?.id ? `${source.id}-copy` : 'custom-theme'
  let id = baseId
  let suffix = 1
  while (presets.some((preset) => preset.id === id)) {
    suffix += 1
    id = `${baseId}-${suffix}`
  }

  const fallback: ThemePreset = source
    ? cloneConfig(source)
    : {
        id,
        name: '自定义主题',
        description: '颜色与皮肤材质共同组成一个完整主题。',
        previewColor: '#89b4fa',
        textureKind: 'noise',
        colors: {
          segmentBackground: 'rgba(24, 24, 37, 0.88)',
          activeSegmentBackground: 'rgba(137, 180, 250, 0.94)',
          centerBackground: 'rgba(17, 17, 27, 0.9)',
          text: '#cdd6f4',
          activeText: '#111827',
          segmentUnselectedOpacity: 0.72,
          segmentSelectedOpacity: 0.96,
          centerIdleOpacity: 0.58,
          centerActiveOpacity: 0.84,
        },
        backdrop: {
          acrylicColor: 'rgba(30, 30, 46, 0.72)',
          acrylicBlur: themeConfig.backdrop.acrylicBlur,
          gradientStartRadius: themeConfig.backdrop.gradientStartRadius,
          gradientEndRadius: themeConfig.backdrop.gradientEndRadius,
        },
        material: cloneConfig(builtInThemeTemplates[0]?.material ?? {
          tintColor: 'rgba(255, 255, 255, 0.78)',
          tintOpacity: 0.08,
          grainOpacity: 0.1,
          rimColor: 'rgba(221, 214, 254, 0.86)',
          rimOpacity: 0.2,
          rimWidth: 1.1,
          highlightColor: 'rgba(255, 255, 255, 0.82)',
          highlightOpacity: 0.12,
          shadowColor: 'rgba(17, 24, 39, 0.8)',
          shadowOpacity: 0.28,
          shadowBlur: 34,
          shimmerOpacity: 0.06,
          shimmerDurationSeconds: 10,
        }),
      }

  fallback.id = id
  fallback.name = source ? `${source.name} 副本` : fallback.name
  fallback.templateId = undefined
  fallback.colors.activeSegmentBackground ||= fallback.colors.segmentBackground
  fallback.colors.activeText ||= fallback.colors.text
  fallback.backdrop = {
    acrylicColor: fallback.backdrop?.acrylicColor ?? themeConfig.backdrop.acrylicColor,
    acrylicBlur: fallback.backdrop?.acrylicBlur ?? themeConfig.backdrop.acrylicBlur,
    gradientStartRadius: fallback.backdrop?.gradientStartRadius ?? themeConfig.backdrop.gradientStartRadius,
    gradientEndRadius: fallback.backdrop?.gradientEndRadius ?? themeConfig.backdrop.gradientEndRadius,
  }
  ensureThemePresetShape(fallback, themeConfig)

  presets.push(fallback)
  themeConfig.skinPresets = presets.map((preset) => themePresetToSkinPreset(preset))
  return fallback
}

export function deleteThemePreset(themeId: string) {
  const themeConfig = store.themeConfig
  const menuConfig = store.menuConfig
  const presets = themeConfig?.themes ?? themeConfig?.presets
  if (!themeConfig || !menuConfig || !presets || presets.length <= 1) return false

  const targetIndex = presets.findIndex((preset) => preset.id === themeId)
  if (targetIndex === -1) return false

  const fallbackId = presets.find((preset) => preset.id !== themeId)?.id
  if (!fallbackId) return false

  presets.splice(targetIndex, 1)
  if (themeConfig.defaultThemeId === themeId || themeConfig.defaultPresetId === themeId) {
    themeConfig.defaultThemeId = fallbackId
    themeConfig.defaultPresetId = fallbackId
    themeConfig.defaultSkinId = fallbackId
  }
  for (const wheel of menuConfig.wheels) {
    if (wheel.themeId === themeId) {
      wheel.themeId = fallbackId
      wheel.skinId = fallbackId
    }
  }
  themeConfig.skinPresets = presets.map((preset) => themePresetToSkinPreset(preset))
  return true
}

export function setDefaultThemePreset(themeId: string) {
  const themeConfig = store.themeConfig
  const presets = themeConfig?.themes ?? themeConfig?.presets
  if (!themeConfig || !presets?.some((preset) => preset.id === themeId)) return
  themeConfig.defaultThemeId = themeId
  themeConfig.defaultPresetId = themeId
  themeConfig.defaultSkinId = themeId
}

export function restoreThemePreset(themeId: string) {
  const themeConfig = store.themeConfig
  if (!themeConfig) return false

  const themes = ensureThemePresets(themeConfig)
  const targetIndex = themes.findIndex((preset) => preset.id === themeId)
  if (targetIndex === -1) return false

  const current = themes[targetIndex]
  const template = builtInThemeTemplateMap.get(current.templateId ?? current.id)
  if (!template) return false

  themes[targetIndex] = cloneConfig(template)
  themes[targetIndex].id = current.id
  themes[targetIndex].templateId = template.id
  ensureThemePresetShape(themes[targetIndex], themeConfig)
  themeConfig.skinPresets = themes.map((preset) => themePresetToSkinPreset(preset))
  return true
}

export function isBuiltInThemePreset(theme: ThemePreset | null | undefined) {
  return Boolean(theme?.templateId && builtInThemeTemplateMap.has(theme.templateId))
}

export function deleteSkinPreset(skinId: string) {
  const themeConfig = store.themeConfig
  const menuConfig = store.menuConfig
  const presets = themeConfig?.skinPresets
  if (!themeConfig || !menuConfig || !presets || presets.length <= 1) return false

  const targetIndex = presets.findIndex((preset) => preset.id === skinId)
  if (targetIndex === -1) return false

  const fallbackId = presets.find((preset) => preset.id !== skinId)?.id
  if (!fallbackId) return false

  presets.splice(targetIndex, 1)
  if (themeConfig.defaultSkinId === skinId) {
    themeConfig.defaultSkinId = fallbackId
  }
  for (const wheel of menuConfig.wheels) {
    if (wheel.skinId === skinId) {
      wheel.skinId = fallbackId
    }
  }
  return true
}

export function setDefaultSkinPreset(skinId: string) {
  const themeConfig = store.themeConfig
  if (!themeConfig?.skinPresets?.some((preset) => preset.id === skinId)) return
  themeConfig.defaultSkinId = skinId
}

export function updateAppSetting<K extends keyof AppSettings>(key: K, value: AppSettings[K]) {
  if (!store.appSettings) {
    store.appSettings = cloneConfig(defaultAppSettings)
  }
  store.appSettings[key] = value
}

export function updateStorePhysicsConfig(patch: PhysicsConfigPatch) {
  updatePhysicsConfig(patch)
  if (store.appSettings) {
    if (!store.appSettings.physics) {
      store.appSettings.physics = cloneConfig(physicsConfig)
    } else {
      if (patch.radii) {
        Object.assign(store.appSettings.physics.radii, patch.radii)
      }
      if (typeof patch.falloffDelay === 'number') store.appSettings.physics.falloffDelay = patch.falloffDelay
      if (typeof patch.decayRate === 'number') store.appSettings.physics.decayRate = patch.decayRate
      if (typeof patch.moveSpeed === 'number') store.appSettings.physics.moveSpeed = patch.moveSpeed
      if (typeof patch.inescapableMargin === 'number') store.appSettings.physics.inescapableMargin = patch.inescapableMargin
    }
  }
}

export function resetStorePhysicsConfig() {
  resetPhysicsConfig()
  if (store.appSettings) {
    store.appSettings.physics = cloneConfig(defaultPhysicsConfig)
  }
}

export function updateNativeInputSetting<K extends keyof NativeInputSettings>(key: K, value: NativeInputSettings[K]) {
  if (!store.appSettings) {
    store.appSettings = cloneConfig(defaultAppSettings)
  }
  store.appSettings.native = {
    ...cloneConfig(defaultAppSettings.native),
    ...(store.appSettings.native ?? {}),
    [key]: value,
  }
}

export function moveWheel(fromIndex: number, toIndex: number) {
  const wheels = store.menuConfig?.wheels
  if (!wheels || !wheels[fromIndex]) return

  const nextIndex = Math.max(0, Math.min(toIndex, wheels.length - 1))
  if (fromIndex === nextIndex) return

  const [wheel] = wheels.splice(fromIndex, 1)
  if (!wheel) return

  wheels.splice(nextIndex, 0, wheel)
  store.currentWheelIndex = nextIndex
  store.selectedSegmentIndex = -1
  store.segmentSelection = createSelectionForWheel(wheel)
}

export function updateSegmentLabel(segmentIndex: number, newLabel: string) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  const segment = wheel?.segments[segmentIndex]
  if (segment) {
    segment.label = newLabel
  }
}

export function updateSegmentAction(segmentIndex: number, itemIndex: number, patch: Partial<Action>) {
  const action = store.menuConfig?.wheels[store.currentWheelIndex]?.segments[segmentIndex]?.items[itemIndex]
  if (!action) return

  Object.assign(action, patch)
}

export function addSegmentItem(segmentIndex: number) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  const segment = wheel?.segments[segmentIndex]
  if (!segment) return

  const newAction: Action = {
    name: '新动作',
    icon: '✨',
    type: 'PASTE_TEXT',
    text: '这是新动作',
  }

  segment.items.push(newAction)
  selectSegmentItem(segmentIndex, segment.items.length - 1)
}

export function createSpecialClipboardWheel() {
  return createClipboardWheel()
}

export function deleteSegmentItem(segmentIndex: number, itemIndex: number) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  const segment = wheel?.segments[segmentIndex]
  if (!segment?.items[itemIndex]) return

  segment.items.splice(itemIndex, 1)

  const currentSelection = store.segmentSelection[segmentIndex] ?? 0
  const nextSelection = Math.min(
    currentSelection >= itemIndex ? Math.max(0, currentSelection - 1) : currentSelection,
    Math.max(0, segment.items.length - 1),
  )
  selectSegmentItem(segmentIndex, nextSelection)
}

export function moveSegmentItem(segmentIndex: number, itemIndex: number, direction: 'up' | 'down') {
  const items = store.menuConfig?.wheels[store.currentWheelIndex]?.segments[segmentIndex]?.items
  if (!items) return

  const targetIndex = direction === 'up' ? itemIndex - 1 : itemIndex + 1
  if (targetIndex < 0 || targetIndex >= items.length) return

  const [item] = items.splice(itemIndex, 1)
  if (!item) return

  items.splice(targetIndex, 0, item)
  selectSegmentItem(segmentIndex, targetIndex)
}

export function moveSegment(segmentIndex: number, targetIndex: number) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  const segment = wheel?.segments[segmentIndex]
  if (!wheel || !segment) return

  const nextIndex = Math.max(0, Math.min(targetIndex, wheel.segments.length - 1))
  if (segmentIndex === nextIndex) return

  const nextSelection = [...store.segmentSelection]
  const [selectionItem] = nextSelection.splice(segmentIndex, 1)
  const [movedSegment] = wheel.segments.splice(segmentIndex, 1)
  if (!movedSegment) return

  wheel.segments.splice(nextIndex, 0, movedSegment)
  nextSelection.splice(nextIndex, 0, selectionItem ?? 0)
  store.selectedSegmentIndex = nextIndex
  store.segmentSelection = createSelectionForWheel(wheel, nextSelection)
}

export function swapSegments(segmentIndex: number, targetIndex: number) {
  const wheel = store.menuConfig?.wheels[store.currentWheelIndex]
  const sourceSegment = wheel?.segments[segmentIndex]
  const targetSegment = wheel?.segments[targetIndex]
  if (!wheel || !sourceSegment || !targetSegment || segmentIndex === targetIndex) return

  const nextSelection = createSelectionForWheel(wheel, store.segmentSelection)
  const sourceSelection = nextSelection[segmentIndex] ?? 0
  const targetSelection = nextSelection[targetIndex] ?? 0

  wheel.segments[segmentIndex] = targetSegment
  wheel.segments[targetIndex] = sourceSegment
  nextSelection[segmentIndex] = targetSelection
  nextSelection[targetIndex] = sourceSelection
  store.selectedSegmentIndex = targetIndex
  store.segmentSelection = createSelectionForWheel(wheel, nextSelection)
}

export async function saveConfiguration(options: SaveConfigOptions = {}): Promise<SaveConfigResult> {
  if (!store.menuConfig || !store.themeConfig) {
    return { success: false, error: '配置未加载', message: '配置未加载' }
  }

  try {
    if (store.appSettings) {
      store.appSettings.physics = cloneConfig(physicsConfig)
    }
    const configToSave: AppConfig = {
      menuConfig: cloneConfig(store.menuConfig),
      themeConfig: cloneConfig(store.themeConfig),
      appSettings: cloneConfig(store.appSettings ?? defaultAppSettings),
    }
    const result = await window.electronAPI.saveConfig(configToSave, options)

    if (result?.success) {
      return { success: true, message: result.message || '配置已成功保存！' }
    }

    const errorDetail = result?.error || result?.message || '未知错误'
    return { success: false, error: errorDetail, message: `保存失败: ${errorDetail}` }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    return { success: false, error: message, message: `保存时发生错误: ${message}` }
  }
}
