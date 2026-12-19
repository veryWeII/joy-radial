// src/types/index.ts

export type ActionType =
  | 'OPEN_URL'
  | 'OPEN_PATH'
  | 'ACTIVATE_OR_LAUNCH'
  | 'PASTE_TEXT'
  | 'PASTE_IMAGE'
  | 'COMMAND'
  | 'CLIPBOARD_SAVE_SELECTION'
  | 'CLIPBOARD_SAVE_CLIPBOARD'
  | 'CLIPBOARD_CLEAR_SLOT';

export type WheelKind = 'normal' | 'clipboard';
export type ClipboardSource = 'selection' | 'clipboard';
export type PerformanceMode = 'quality' | 'balanced' | 'performance';
export type WheelOpenMode = 'last' | 'fixed';
export type RadialBackend = 'vue' | 'tauri' | 'electron';
export type BackdropMaterialKind = 'mica' | 'acrylic' | 'frosted-glass';
export type SkinTextureKind =
  | 'noise'
  | 'weave'
  | 'mineral'
  | 'ceramic'
  | 'fiber'
  | 'liquid'
  | 'brushed-metal'
  | 'polished-metal'
  | 'cream'
  | 'frosting'
  | 'matte-plastic';

export interface SkinPreset {
  id: string;
  name: string;
  description?: string;
  previewColor: string;
  textureKind?: SkinTextureKind;
  imageTexture?: {
    url: string;
    opacity: number;
    blendMode?: string;
    tileSize?: number;
    sourceName?: string;
    sourceUrl?: string;
    license?: string;
  };
  material: {
    tintColor: string;
    tintOpacity: number;
    grainOpacity: number;
    rimColor: string;
    rimOpacity: number;
    rimWidth: number;
    highlightColor: string;
    highlightOpacity: number;
    shadowColor: string;
    shadowOpacity: number;
    shadowBlur: number;
    shimmerOpacity: number;
    shimmerDurationSeconds: number;
  };
}

export interface NativeInputSettings {
  triggerVk?: number;
  inputSensitivity: number;
  deadzone: number;
  settleRadius?: number;
  maxRadius?: number;
  turnDamping: number;
  crossDamping?: number;
  tickMs?: number;
  decayDelayMs?: number;
  decayFactor?: number;
}

export interface ThemePreset {
  id: string;
  name: string;
  description?: string;
  previewColor: string;
  templateId?: string;
  colors: {
    segmentBackground: string;
    activeSegmentBackground?: string;
    centerBackground: string;
    text: string;
    activeText?: string;
    segmentUnselectedOpacity?: number;
    segmentSelectedOpacity?: number;
    centerIdleOpacity?: number;
    centerActiveOpacity?: number;
  };
  backdrop?: Partial<{
    materialKind: BackdropMaterialKind;
    acrylicColor: string;
    acrylicBlur: string;
    gradientStartRadius: string;
    gradientEndRadius: string;
  }>;
  textureKind?: SkinTextureKind;
  imageTexture?: SkinPreset['imageTexture'];
  material?: SkinPreset['material'];
}

export interface Action {
  name: string;
  icon?: string;
  type: ActionType;
  url?: string;
  path?: string;
  processName?: string;
  shortcut?: number[];
  text?: string;
  imageDataUrl?: string;
  command?: string;
  wheelIndex?: number;
  segmentIndex?: number;
  slotIndex?: number;
  clipboardSource?: ClipboardSource;
}

export interface WheelSegment {
  label: string;
  items: Action[];
}

export interface Wheel {
  id?: string;
  name: string;
  kind?: WheelKind;
  themeId?: string;
  skinId?: string;
  segments: WheelSegment[];
}

export interface MenuConfig {
  wheels: Wheel[];
}

export interface ThemeConfig {
  size: number;
  defaultThemeId?: string;
  defaultPresetId?: string;
  defaultSkinId?: string;
  themes?: ThemePreset[];
  presets?: ThemePreset[];
  skinPresets?: SkinPreset[];
  backdrop: {
    materialKind: BackdropMaterialKind;
    acrylicColor: string;
    acrylicBlur: string;
    gradientStartRadius: string;
    gradientEndRadius: string;
  };
  colors: {
    segmentBackground: string;
    activeSegmentBackground?: string;
    centerBackground: string;
    text: string;
    activeText?: string;
    segmentUnselectedOpacity: number;
    segmentSelectedOpacity: number;
    centerIdleOpacity?: number;
    centerActiveOpacity?: number;
  };
  radii: {
    outer: number;
    center: number;
  };
  padding: {
    radial: number;
    angular: number;
  };
  animation: {
    durationSeconds: number;
    selectedInnerRadiusGrowth?: number;
    selectedOuterRadiusGrowth?: number;
    selectedRadialGrowth?: number;
  };
  selection?: {
    inescapableZoneExpansionFactor?: number;
  };
  text: {
    fontSize: number;
    fontWeight: string;
  };
}

export interface AppSettings {
  launchAtLogin: boolean;
  startMinimized: boolean;
  closeToTray: boolean;
  runAsAdmin: boolean;
  contextMenuIntegration: boolean;
  radialBackend: RadialBackend;
  performanceMode: PerformanceMode;
  enableDebugLog: boolean;
  wheelScale: number;
  activeSegmentGrowthScale: number;
  wheelOpenMode: WheelOpenMode;
  fixedWheelId: string;
  native: NativeInputSettings;
  physics?: PhysicsConfig;
}
export interface PhysicsConfig {
  radii: {
    deadzone: number;
    settle: number;
    maxInput: number;
  };
  falloffDelay: number;
  decayRate: number;
  moveSpeed: number;
  inescapableMargin: number;
  fallbacks?: {
    fallBackTimeMs?: number;
    delayBeforeFallbackMs?: number;
  };
}

export interface AppConfig {
  menuConfig: MenuConfig;
  themeConfig: ThemeConfig;
  appSettings: AppSettings;
  physicsConfig?: PhysicsConfig;
}

export interface FlatSegment {
  id: string;
  label: string;
  icon: string;
  action: Action;
  actionCount?: number;
  selectedActionIndex?: number;
  prevActionName?: string;
  nextActionName?: string;
}

export type Segment = FlatSegment;

export interface GeometrySegment extends FlatSegment {
  index: number;
  centerAngle: number;
  enter: [number, number];
  inescapable: [number, number];
}

export interface AppState {
  isLoading: boolean;
  menuConfig: MenuConfig | null;
  themeConfig: ThemeConfig | null;
  appSettings: AppSettings | null;
  currentWheelIndex: number;
  selectedSegmentIndex: number;
  segmentSelection: number[];
}

export interface SaveConfigResult {
  success: boolean;
  error?: string;
  message?: string;
}

export interface SaveConfigOptions {
  silent?: boolean;
}

export interface ConfigUpdatedPayload {
  config: AppConfig;
  wheelIndex?: number;
  segmentIndex?: number;
  selectionIndex?: number;
}

export type PathSelectionMode = 'file' | 'directory' | 'both';

export interface AppRuntimeStatus {
  launchAtLoginEnabled: boolean;
  contextMenuRegistered: boolean;
  isElevated: boolean;
  configDirectory: string;
  isPackaged: boolean;
  activeRadialBackend: RadialBackend;
}

export type RuntimeStatus = AppRuntimeStatus;

export interface NativeRuntimeStatus {
  available: boolean;
  running: boolean;
  processIds?: number[];
  workingSetMb?: number;
  privateMemoryMb?: number;
  handleCount?: number;
  threadCount?: number;
  executablePath: string | null;
  configDirectory: string;
  error?: string;
}

export interface NativeRenderBackendReport {
  ok: boolean;
  d3d11: boolean;
  usedWarp: boolean;
  dxgi: boolean;
  direct2d: boolean;
  directWrite: boolean;
  directComposition: boolean;
  compositionTarget: boolean;
  compositionSurface: boolean;
  draw: boolean;
  stage: string;
  hresult: string;
}

export interface NativeDpiAwarenessReport {
  ok: boolean;
  mode: string;
  hresult: string;
}

export interface NativeRuntimeSmokeReport {
  ok: boolean;
  windows: boolean;
  rawInput: boolean;
  renderResources: boolean;
  renderFrame: boolean;
  overlayWidth: number;
  overlayHeight: number;
  stage: string;
  hresult: string;
}

export interface NativeInputProfileReport {
  sensitivity: number;
  deadzone: number;
  settleRadius: number;
  maxRadius: number;
  turnDamping: number;
  crossDamping: number;
  tickMs: number;
  decayDelayMs: number;
  decayFactor: number;
}

export interface NativeInputSimulationReport {
  ok: boolean;
  segmentCount: number;
  expectedSegments: number;
  visitedSegments: number;
  deadzoneKeepsCenter: boolean;
  maxRadiusReachable: boolean;
  sampleRadius: number;
  visited: number[];
}

export interface NativePointReport {
  x: number;
  y: number;
}

export interface NativeRectReport {
  left: number;
  top: number;
  right: number;
  bottom: number;
  width: number;
  height: number;
}

export interface NativePlacementReport {
  ok: boolean;
  cursor: NativePointReport;
  cursorAvailable: boolean;
  cursorWin32Error: number;
  monitorSource: 'cursor' | 'foreground' | 'cursor-nearest' | 'virtual-origin' | string;
  monitor: NativeRectReport;
  overlay: NativeRectReport;
  overlayCenter: NativePointReport;
  centerWithinMonitor: boolean;
}

export interface NativeHookProbeReport {
  ok: boolean;
  keyboard: boolean;
  mouse: boolean;
  stage: string;
  hresult: string;
}

export interface NativeUnsupportedActionReport {
  wheel: string;
  segment: string;
  action: string;
  type: string;
  reason: string;
}

export interface NativeActionCompatibilityReport {
  ok: boolean;
  total: number;
  supported: number;
  unsupported: number;
  supportedTypes: string[];
  unsupportedTypes: string[];
  unsupportedActions: NativeUnsupportedActionReport[];
}

export interface NativeSkinEffectsReport {
  available: boolean;
  lowCostApproximation: boolean;
  imageTextureSupported: boolean;
  imageTextureFallback: boolean;
  textureKind: SkinTextureKind | string;
  detailLevel: number;
  tintEnabled: boolean;
  shadowEnabled: boolean;
  rimEnabled: boolean;
  highlightEnabled: boolean;
  textureLayerEnabled: boolean;
  intensityScale: number;
  tintOpacity: number;
  grainOpacity: number;
  rimOpacity: number;
  rimWidth: number;
  highlightOpacity: number;
  shadowOpacity: number;
  shadowBlur: number;
  shimmerOpacity: number;
}

export interface NativeStatusReport {
  ok: boolean;
  exeDirectory: string;
  radialConfigDir: string | null;
  userConfigPath: string | null;
  themeConfigPath: string | null;
  appSettingsPath: string | null;
  userConfigLoaded: boolean;
  themeConfigLoaded: boolean;
  appSettingsLoaded: boolean;
  wheelCount: number;
  clipboardWheelCount?: number;
  clipboardSlotCount?: number;
  clipboardSavedSlotCount?: number;
  clipboardDynamicActionsSupported?: boolean;
  themePresetCount: number;
  defaultThemeId: string;
  skinPresetCount?: number;
  defaultSkinId?: string;
  activeSkinId?: string;
  activeSkinTextureKind?: SkinTextureKind | string;
  imageTextureSupported?: boolean;
  imageTextureFallback?: boolean;
  triggerVk: number;
  wheelScale: number;
  activeSegmentGrowthScale?: number;
  performanceMode: PerformanceMode;
  skinEffects?: NativeSkinEffectsReport;
  inputProfile?: NativeInputProfileReport;
  inputSimulation?: NativeInputSimulationReport;
  dpiAwareness?: NativeDpiAwarenessReport;
  renderBackend?: NativeRenderBackendReport;
  runtimeSmoke?: NativeRuntimeSmokeReport;
  placement?: NativePlacementReport;
  hookProbe?: NativeHookProbeReport;
  actionCompatibility?: NativeActionCompatibilityReport;
  pasteTextSupported?: boolean;
  pasteImageSupported?: boolean;
}

export interface NativeCheckResult extends SaveConfigResult {
  path?: string;
  status?: NativeStatusReport;
}

export interface ImportedIconResult {
  iconValue: string;
  filename: string;
  dataUrl: string;
}

export interface CachedIconItem {
  iconValue: string;
  filename: string;
  dataUrl: string;
}

export interface StartMenuApp {
  name: string;
  lnkPath: string;
  targetPath?: string | null;
}
