// 文件: src/electron-api.d.ts

import type {
  AppConfig,
  AppRuntimeStatus,
  CachedIconItem,
  ConfigUpdatedPayload,
  ImportedIconResult,
  NativeCheckResult,
  NativeRuntimeStatus,
  PathSelectionMode,
  RadialBackend,
  SaveConfigOptions,
  SaveConfigResult,
  StartMenuApp,
} from './types';

export interface IElectronAPI {
  onJoystickEvent: (callback: (event: unknown) => void) => () => void;
  onReset: (callback: (payload?: { targetWheelKind?: string; quickCycle?: boolean }) => void) => () => void;
  onCycleWheel: (callback: () => void) => () => void;
  onConfigUpdated: (callback: (payload: ConfigUpdatedPayload) => void) => () => void;
  getConfig: () => Promise<AppConfig | null>;
  getRuntimeStatus: () => Promise<AppRuntimeStatus>;
  getNativeStatus: () => Promise<NativeRuntimeStatus>;
  checkNativeMode: () => Promise<NativeCheckResult>;
  getDebugLogPath: () => Promise<string>;
  selectionChanged: (action: unknown | null) => void;
  writeDebugLog: (entry: unknown) => void;
  saveConfig: (config: AppConfig, options?: SaveConfigOptions) => Promise<SaveConfigResult>;
  previewConfig: (config: AppConfig) => void;
  openConfigDirectory: () => Promise<SaveConfigResult>;
  restartAsAdmin: () => Promise<SaveConfigResult>;
  registerContextMenu: () => Promise<SaveConfigResult>;
  unregisterContextMenu: () => Promise<SaveConfigResult>;
  isContextMenuRegistered: () => Promise<boolean>;
  setRadialBackend: (backend: RadialBackend, options?: { restart?: boolean }) => Promise<SaveConfigResult & { path?: string }>;
  startNativeMode: (options?: { restart?: boolean }) => Promise<SaveConfigResult & { path?: string }>;
  stopNativeMode: () => Promise<SaveConfigResult>;
  selectPath: (mode?: PathSelectionMode) => Promise<string | null>;
  importIconFile?: () => Promise<ImportedIconResult | null>;
  extractAppIcon?: (path: string) => Promise<ImportedIconResult>;
  previewAppIcon?: (path: string) => Promise<string>;
  loadIconDataUrl?: (filename: string) => Promise<string>;
  listCachedIcons?: () => Promise<CachedIconItem[]>;
  scanStartMenuApps?: () => Promise<StartMenuApp[]>;
  logMessage: (level: string, message: string) => Promise<void>;
  getLogs: () => Promise<string>;
  clearLogs: () => Promise<void>;
}

declare global {
  interface Window {
    electronAPI: IElectronAPI;
  }
}
